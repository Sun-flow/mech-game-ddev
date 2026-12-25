//! Buying packs (SPECS.md rules R8.33, R19.18 and R19.19) and taking in the
//! round's drops and free copies (R20.33), each placed as it comes
//! ([`Placer`]).

use protocol::message::AiLevel;
use sim::data::{category, pack};
use sim::rules::{
    GivenDrop, MatchState, PlannedDrop, PlannedPack, PlayerState, drops_given, is_banned,
    pack_price, packs_per_round,
};
use sim::{UnitId, UnitKind};

use crate::category::{PerCategory, category_index, chosen_category, pick_in_category};
use crate::draws::Draws;
use crate::opponent::Opponent;
use crate::placer::Placer;
use crate::score::Scoring;

/// R19.19: Hard saves when the best kind it could buy next round scores at
/// least this much above the best it can afford.
const SAVING_MARGIN: i64 = 8;

/// What the AI has bought and been dropped so far this round, with the next
/// free unit counter (R8.22 step 2, R8.25).
pub(crate) struct Purchases<'a> {
    state: &'a MatchState,
    /// The player as the round's card leaves them (R20.34).
    player: &'a PlayerState,
    placer: Placer<'a>,
    /// Every pack placed this round, in the order placed.
    placed: Vec<PlannedPack>,
    /// Those of `placed` that were bought.
    packs: Vec<PlannedPack>,
    /// Those of `placed` that a card gave (R20.14, R20.17).
    drops: Vec<PlannedDrop>,
    next_counter: u32,
}

/// The packs of a round, as its plan holds them.
pub(crate) struct RoundPacks {
    /// The packs bought, in purchase order.
    pub(crate) packs: Vec<PlannedPack>,
    /// The drops and free copies, in the order placed.
    pub(crate) drops: Vec<PlannedDrop>,
    /// Both, in the order placed.
    pub(crate) placed: Vec<PlannedPack>,
}

impl<'a> Purchases<'a> {
    /// A round in which nothing is bought yet and the drops of the card
    /// `player` has just taken are placed; `None` when one of them has no
    /// place (R20.33).
    pub(crate) fn start(
        state: &'a MatchState,
        player: &'a PlayerState,
        placer: Placer<'a>,
        draws: &mut Draws,
    ) -> Option<Purchases<'a>> {
        let mut purchases = Purchases {
            state,
            player,
            placer,
            placed: Vec::new(),
            packs: Vec::new(),
            drops: Vec::new(),
            next_counter: player.next_unit_counter,
        };
        let given = drops_given(state, player, &[]);
        purchases.place_drops(&given, draws).then_some(purchases)
    }

    /// The drops placed so far.
    pub(crate) fn drops(&self) -> &[PlannedDrop] {
        &self.drops
    }

    /// The packs of the round.
    pub(crate) fn finish(self) -> RoundPacks {
        RoundPacks {
            packs: self.packs,
            drops: self.drops,
            placed: self.placed,
        }
    }

    /// Whether the AI has bought fewer than its packs per round (R20.20).
    fn may_buy_more(&self) -> bool {
        let most = packs_per_round(self.state, self.player);
        self.packs.len() < usize::try_from(most).unwrap_or(usize::MAX)
    }

    /// Finds a place for a pack of `kind` and puts it there, with the next
    /// free unit IDs; `None` when it has no place.
    fn put_down(&mut self, kind: UnitKind, draws: &mut Draws) -> Option<PlannedPack> {
        let (centre, rotated) = self.placer.place(&self.placed, kind, draws)?;
        let planned = PlannedPack {
            kind: kind as u8,
            centre,
            rotated,
            first_unit_id: UnitId::from_parts(self.player.slot, self.next_counter),
        };
        self.placed.push(planned);
        self.next_counter = self.next_counter.saturating_add(pack(kind).size);
        Some(planned)
    }

    /// R20.33: places the drops `given` in their order; `false` as soon as
    /// one has no place.
    fn place_drops(&mut self, given: &[GivenDrop], draws: &mut Draws) -> bool {
        given.iter().all(|drop| {
            let planned = self.put_down(drop.kind, draws);
            self.drops.extend(planned.map(|pack| PlannedDrop {
                pack,
                level: drop.level,
            }));
            planned.is_some()
        })
    }

    /// Buys a pack of `kind` and places it, then the free copy it brings, if
    /// it brings one (R20.17). `false` when either has no place: the pack is
    /// not bought then, and no other is this round (R20.33).
    fn buy(&mut self, kind: UnitKind, draws: &mut Draws) -> bool {
        let Some(bought) = self.put_down(kind, draws) else {
            return false;
        };
        self.packs.push(bought);
        let copies: Vec<GivenDrop> = drops_given(self.state, self.player, &self.packs)
            .into_iter()
            .filter(|drop| drop.copy_of == Some(bought.first_unit_id))
            .collect();
        if self.place_drops(&copies, draws) {
            return true;
        }
        self.packs.pop();
        self.placed.pop();
        false
    }
}

/// R8.33, R19.18: the kinds that are not banned and whose price (R20.16) for
/// `player` is no more than `gold`, in the order of section 12.1.
///
/// A stand-in of package 76: no builder buys the Summoner until package 79
/// has run the counter table with it and placed it (sections 12.15, 12.16
/// and 21.12); the AI's plans are those of the fifteen kinds before it.
fn affordable(state: &MatchState, player: &PlayerState, gold: u32) -> Vec<UnitKind> {
    UnitKind::ALL
        .into_iter()
        .filter(|&kind| kind != NOT_BOUGHT_YET)
        .filter(|&kind| !is_banned(state, kind) && pack_price(player, kind) <= gold)
        .collect()
}

/// The kind no builder buys yet (see [`affordable`]).
const NOT_BOUGHT_YET: UnitKind = UnitKind::Summoner;

/// What the packs `bought` cost `player` (R8.22 step 3).
pub(crate) fn price_of(player: &PlayerState, bought: &[PlannedPack]) -> u32 {
    bought
        .iter()
        .filter_map(PlannedPack::kind)
        .fold(0, |spent, kind| {
            spent.saturating_add(pack_price(player, kind))
        })
}

/// R8.33: the packs of the random builder, bought with `gold`: while it has
/// bought fewer than its packs per round, one of the affordable kinds at
/// random, placed by R8.34 and not rotated; buying stops when there is
/// none, or when the chosen pack has no position.
pub(crate) fn buy_packs_at_random(buying: &mut Purchases<'_>, gold: u32, draws: &mut Draws) {
    let mut gold_left = gold;
    while buying.may_buy_more() {
        let affordable = affordable(buying.state, buying.player, gold_left);
        let Some(kind) = draws.pick(&affordable) else {
            break;
        };
        if !buying.buy(kind, draws) {
            break;
        }
        gold_left = gold_left.saturating_sub(pack_price(buying.player, kind));
    }
}

/// R19.18 and R19.19, Easy: the packs bought with `gold`, the B of the
/// rule. Before each pack after the first it buys it picks one of four at
/// random, and on the first it buys no more; then the category by the
/// shares and one of its affordable kinds at random.
pub(crate) fn buy_packs_easy(buying: &mut Purchases<'_>, gold: u32, draws: &mut Draws) {
    let mut gold_left = gold;
    let mut spent_by_category: PerCategory = [0; 4];
    while buying.may_buy_more() {
        let affordable = affordable(buying.state, buying.player, gold_left);
        if affordable.is_empty() {
            break;
        }
        let stops =
            !buying.packs.is_empty() && draws.pick(&[true, false, false, false]) == Some(true);
        if stops {
            break;
        }
        let wanted = chosen_category(gold, &spent_by_category);
        let Some(kind) = pick_in_category(&affordable, wanted, draws) else {
            break;
        };
        if !buying.buy(kind, draws) {
            break;
        }
        let price = pack_price(buying.player, kind);
        gold_left = gold_left.saturating_sub(price);
        spent_by_category[category_index(category(kind))] += i64::from(price);
    }
}

/// R19.19: whether Hard saves this round: the best kind that is not banned
/// and costs no more than its gold plus the next round's grant costs more
/// than its gold and scores at least 8 above the best kind it can afford,
/// the AI has a pack from an earlier round, and it bought a pack in the
/// round before. With no kind it can afford it does not save. The drops of
/// this round, in `drops`, count for its need (R20.34).
pub(crate) fn hard_saves(
    state: &MatchState,
    player: &PlayerState,
    drops: &[PlannedDrop],
    opponent: &Opponent,
) -> bool {
    let bought_last_round = player
        .packs
        .iter()
        .any(|placed| placed.round.checked_add(1) == Some(state.round));
    if !bought_last_round {
        return false;
    }
    let scoring = Scoring {
        level: AiLevel::Hard,
        opponent,
        player,
        bought: &[],
        drops,
    };
    let next_grant = state
        .rules
        .gold_per_round
        .saturating_mul(state.round.saturating_add(1));
    let within_reach = affordable(state, player, player.gold.saturating_add(next_grant));
    let affordable = affordable(state, player, player.gold);
    let best = scoring.ordered(&within_reach).first().copied();
    let best_affordable = scoring.ordered(&affordable).first().copied();
    match (best, best_affordable) {
        (Some(best), Some(affordable)) => {
            pack_price(player, best) > player.gold
                && scoring.score(best) >= scoring.score(affordable) + SAVING_MARGIN
        }
        _ => false,
    }
}

/// R19.18, Medium and Hard: the packs bought with the player's gold, each
/// chosen by score (R19.17).
pub(crate) fn buy_packs_by_score(
    buying: &mut Purchases<'_>,
    level: AiLevel,
    opponent: &Opponent,
    draws: &mut Draws,
) {
    let mut gold_left = buying.player.gold;
    while buying.may_buy_more() {
        let affordable = affordable(buying.state, buying.player, gold_left);
        if affordable.is_empty() {
            break;
        }
        let scoring = Scoring {
            level,
            opponent,
            player: buying.player,
            bought: &buying.packs,
            drops: &buying.drops,
        };
        let ordered = scoring.ordered(&affordable);
        let chosen = if level == AiLevel::Hard {
            ordered.first().copied()
        } else {
            draws.pick(ordered.get(..3).unwrap_or(&ordered))
        };
        let Some(kind) = chosen else {
            break;
        };
        if !buying.buy(kind, draws) {
            break;
        }
        gold_left = gold_left.saturating_sub(pack_price(buying.player, kind));
    }
}

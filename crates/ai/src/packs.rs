//! Buying packs (SPECS.md rules R8.33, R19.18 and R19.19), each placed as
//! it is bought (R8.34, R19.12, R19.14, R19.15).

use protocol::message::AiLevel;
use sim::data::{category, is_fast, pack};
use sim::rules::{MatchState, PlannedPack, PlayerState, is_banned};
use sim::{UnitId, UnitKind};

use crate::category::{PerCategory, category_index, chosen_category, pick_in_category};
use crate::draws::Draws;
use crate::field::{
    Board, Field, Lie, Place, ROW_WINDOW, anchor, flank_place, row_place, row_start,
};
use crate::opponent::Opponent;
use crate::placement::find_position_turned;
use crate::score::Scoring;

/// R19.19: Hard saves when the best kind it could buy next round scores at
/// least this much above the best it can afford.
const SAVING_MARGIN: i64 = 8;

/// The packs bought so far this round, with the gold left and the next
/// free unit counter (R8.22 step 2, R8.25).
struct Purchases {
    packs: Vec<PlannedPack>,
    remaining_gold: u32,
    next_counter: u32,
    most_packs: usize,
}

impl Purchases {
    fn start(state: &MatchState, player: &PlayerState, gold: u32) -> Purchases {
        Purchases {
            packs: Vec::new(),
            remaining_gold: gold,
            next_counter: player.next_unit_counter,
            most_packs: usize::try_from(state.rules.packs_per_round).unwrap_or(usize::MAX),
        }
    }

    /// Whether the AI has bought fewer than the match's packs per round.
    fn may_buy_more(&self) -> bool {
        self.packs.len() < self.most_packs
    }

    /// R8.33, R19.18: the kinds that are not banned and cost no more than
    /// the remaining gold, in the order of section 12.1.
    fn affordable(&self, state: &MatchState) -> Vec<UnitKind> {
        kinds_costing_at_most(state, self.remaining_gold)
    }

    /// Buys a pack of `kind` at `place`.
    fn buy(&mut self, player: &PlayerState, kind: UnitKind, (centre, rotated): Place) {
        let row = pack(kind);
        self.packs.push(PlannedPack {
            kind: kind as u8,
            centre,
            rotated,
            first_unit_id: UnitId::from_parts(player.slot, self.next_counter),
        });
        self.next_counter = self.next_counter.saturating_add(row.size);
        self.remaining_gold = self.remaining_gold.saturating_sub(row.cost);
    }
}

/// The kinds that are not banned and cost no more than `gold`, in the order
/// of section 12.1.
///
/// A stand-in of package 76: no builder buys the Summoner until package 79
/// has run the counter table with it and placed it (sections 12.15, 12.16
/// and 21.12); the AI's plans are those of the fifteen kinds before it.
fn kinds_costing_at_most(state: &MatchState, gold: u32) -> Vec<UnitKind> {
    UnitKind::ALL
        .into_iter()
        .filter(|&kind| kind != NOT_BOUGHT_YET)
        .filter(|&kind| !is_banned(state, kind) && pack(kind).cost <= gold)
        .collect()
}

/// The kind no builder buys yet (see [`kinds_costing_at_most`]).
const NOT_BOUGHT_YET: UnitKind = UnitKind::Summoner;

/// R8.33: the packs of the random builder, bought with `gold`: while it has
/// bought fewer than the match's packs per round, one of the affordable
/// kinds at random, placed by R8.34 and not rotated; buying stops when
/// there is none, or when the chosen pack has no position.
pub(crate) fn buy_packs_at_random(
    state: &MatchState,
    player: &PlayerState,
    gold: u32,
    draws: &mut Draws,
) -> Vec<PlannedPack> {
    let mut bought = Purchases::start(state, player, gold);
    while bought.may_buy_more() {
        let Some(kind) = draws.pick(&bought.affordable(state)) else {
            break;
        };
        let found = find_position_turned(state, player.slot, &bought.packs, kind, false, draws);
        let Some(centre) = found else {
            break;
        };
        bought.buy(player, kind, (centre, false));
    }
    bought.packs
}

/// R19.18 and R19.19, Easy: the packs bought with `gold`, the B of the
/// rule. Before each pack after the round's first it picks one of four at
/// random, and on the first it buys no more; then the category by the
/// shares and one of its affordable kinds at random; the pack is wide and
/// placed by R8.34 (R19.12).
pub(crate) fn buy_packs_easy(
    state: &MatchState,
    player: &PlayerState,
    gold: u32,
    draws: &mut Draws,
) -> Vec<PlannedPack> {
    let field = Field::of(state, player.slot);
    let mut bought = Purchases::start(state, player, gold);
    let mut spent_by_category: PerCategory = [0; 4];
    while bought.may_buy_more() {
        let affordable = bought.affordable(state);
        if affordable.is_empty() {
            break;
        }
        let stops =
            !bought.packs.is_empty() && draws.pick(&[true, false, false, false]) == Some(true);
        if stops {
            break;
        }
        let wanted = chosen_category(gold, &spent_by_category);
        let Some(kind) = pick_in_category(&affordable, wanted, draws) else {
            break;
        };
        let Some(place) = easy_place(state, player, field.as_ref(), &bought.packs, kind, draws)
        else {
            break;
        };
        bought.buy(player, kind, place);
        spent_by_category[category_index(category(kind))] += i64::from(pack(kind).cost);
    }
    bought.packs
}

/// R19.12: R8.34 with the pack wide.
fn easy_place(
    state: &MatchState,
    player: &PlayerState,
    field: Option<&Field>,
    earlier: &[PlannedPack],
    kind: UnitKind,
    draws: &mut Draws,
) -> Option<Place> {
    let rotated = field?.turned(kind, Lie::Wide).rotated;
    find_position_turned(state, player.slot, earlier, kind, rotated, draws)
        .map(|centre| (centre, rotated))
}

/// R19.19: whether Hard saves this round: the best kind that is not banned
/// and costs no more than its gold plus the next round's grant costs more
/// than its gold and scores at least 8 above the best kind it can afford,
/// the AI has a pack from an earlier round, and it bought a pack in the
/// round before. With no kind it can afford it does not save.
pub(crate) fn hard_saves(state: &MatchState, player: &PlayerState, opponent: &Opponent) -> bool {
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
    };
    let next_grant = state
        .rules
        .gold_per_round
        .saturating_mul(state.round.saturating_add(1));
    let within_reach = kinds_costing_at_most(state, player.gold.saturating_add(next_grant));
    let affordable = kinds_costing_at_most(state, player.gold);
    let best = scoring.ordered(&within_reach).first().copied();
    let best_affordable = scoring.ordered(&affordable).first().copied();
    match (best, best_affordable) {
        (Some(best), Some(affordable)) => {
            pack(best).cost > player.gold
                && scoring.score(best) >= scoring.score(affordable) + SAVING_MARGIN
        }
        _ => false,
    }
}

/// R19.18, Medium and Hard: the packs bought with the player's gold, each
/// chosen by score (R19.17) and placed on a flank (R19.15), in its row
/// (R19.14) or, when no row has a place, by R19.12.
pub(crate) fn buy_packs_by_score(
    state: &MatchState,
    player: &PlayerState,
    level: AiLevel,
    opponent: &Opponent,
    draws: &mut Draws,
) -> Vec<PlannedPack> {
    let Some(field) = Field::of(state, player.slot) else {
        return Vec::new();
    };
    // R19.13: "Worked out once per round, before any pack is bought."
    let anchor = anchor(&field, state, player.slot, opponent.mass());
    let exposed = opponent.has_exposed_pack();
    let mut flanked = false;
    let mut bought = Purchases::start(state, player, player.gold);
    while bought.may_buy_more() {
        let affordable = bought.affordable(state);
        if affordable.is_empty() {
            break;
        }
        let scoring = Scoring {
            level,
            opponent,
            player,
            bought: &bought.packs,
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
        let board = Board {
            state,
            slot: player.slot,
            earlier: &bought.packs,
        };
        // R19.15: "Before R19.14, for a pack of a fast kind, when no pack
        // was sent to a flank earlier this round."
        let mut place = None;
        if is_fast(kind) && !flanked && exposed {
            let flanks = level == AiLevel::Hard || draws.pick(&[true, false, false]) == Some(true);
            if flanks {
                place = flank_place(&field, board, kind, opponent.flank_side(&field));
                flanked = place.is_some();
            }
        }
        let place = place
            .or_else(|| {
                // R19.14 (A226): "it picks one of the 31 whole depths from
                // its kind's row depth to 30 more at random".
                let drawn = draws.below(ROW_WINDOW)?;
                let start = row_start(&field, player, kind, drawn);
                row_place(&field, board, kind, anchor, start)
            })
            .or_else(|| easy_place(state, player, Some(&field), &bought.packs, kind, draws));
        let Some(place) = place else {
            break;
        };
        bought.buy(player, kind, place);
    }
    bought.packs
}

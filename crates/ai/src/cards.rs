//! The AI's reinforcement card (SPECS.md rules R20.31 and R20.32): which
//! card of the round's offer it takes, or a skip, and what it chooses for a
//! card that asks for something. Medium and Hard take the card that is
//! worth the most over its cost, by the worths of section 12.18 (A247).
//!
//! What a choice may be is not written here a second time: every choice
//! considered is put to step 0 of the plan's own check (R8.22) with
//! [`player_for_plan`].

use std::cmp::Reverse;

use protocol::message::AiLevel;
use sim::Slot;
use sim::data::{
    Asks, Card, CardCategory, CardWorth, SKIP_GOLD, WORTH_ARMY_GOLD_PER_ROUND,
    WORTH_KIND_GOLD_PER_ROUND, WORTH_LAST_ROUND, WORTH_MOST_KINDS, WORTH_OF_PRICE, card_row,
    card_worth, pack,
};
use sim::rules::{
    MatchState, OfferedCard, PlacedPack, PlayerState, RoundPlan, can_take, card_cost,
    player_for_plan,
};
use sim::{Tech, UnitKind};

use crate::draws::Draws;
use crate::opponent::Opponent;
use crate::score::Scoring;

/// R20.31: the gold a card must leave the AI.
const GOLD_KEPT: u32 = 200;

/// R20.31: Easy picks one of this many at random before it looks at the
/// offer ...
const EASY_ROLL: u64 = 10;

/// ... and skips on the first this many: "a 30% chance to skip".
const EASY_SKIPS: u64 = 3;

/// R20.31: the cards the AI never takes.
const NEVER_TAKEN: [Card; 5] = [
    Card::Redeploy,
    Card::Recycler,
    Card::MobileCommand,
    Card::MobileBeacon,
    Card::CommandBeacon,
];

/// R20.31: the plan of the AI `player` at `level` with its card and what it
/// chose for it, and nothing else: a skip when it takes none, and the empty
/// plan in a round with no offer, for which it draws nothing.
pub(crate) fn choose_card(
    state: &MatchState,
    player: &PlayerState,
    level: AiLevel,
    opponent: &Opponent,
    draws: &mut Draws,
) -> RoundPlan {
    let Some(offer) = &state.offer else {
        return RoundPlan::default();
    };
    if level == AiLevel::Random {
        return RoundPlan::default();
    }
    if level == AiLevel::Easy && draws.below(EASY_ROLL).is_none_or(|roll| roll < EASY_SKIPS) {
        return RoundPlan::default();
    }
    let open: Vec<(u8, OfferedCard)> = (1u8..)
        .zip(offer.cards.iter().copied())
        .filter(|(_, offered)| ai_can_take(state, player, offered))
        .collect();
    let chosen = if level == AiLevel::Easy {
        draws.pick(&open)
    } else {
        // "They take the card with the highest gain, the first in the offer
        // on a tie, if its gain is more than the 50 gold a skip gives".
        open.into_iter()
            .filter(|(_, offered)| is_of_use(player, offered))
            .map(|(position, offered)| (gain(state, player, &offered), position, offered))
            .min_by_key(|&(gain, position, _)| (Reverse(gain), position))
            .filter(|&(gain, ..)| gain > i64::from(SKIP_GOLD))
            .map(|(_, position, offered)| (position, offered))
    };
    let choosing = Choosing {
        state,
        player,
        level,
        opponent,
    };
    chosen
        .and_then(|(position, offered)| choosing.complete(position, offered.card, draws))
        .unwrap_or_default()
}

/// R20.34: the player in `slot` "as the card leaves them" (step 0 of
/// R8.22), with the gold "left once its cost is paid or the skip's 50 is
/// added"; `None` for a slot without a player or a plan step 0 rejects.
pub(crate) fn player_with_card(
    state: &MatchState,
    slot: Slot,
    taking: &RoundPlan,
) -> Option<PlayerState> {
    let before = state.player(slot)?;
    // Step 0 prices the card for the player before it is taken.
    let taken = state.offer.as_ref().and_then(|offer| offer.at(taking.card));
    let cost = taken.map_or(0, |offered| card_cost(before, offered));
    let mut player = player_for_plan(state, slot, taking).ok()?;
    player.gold = player.gold.checked_sub(cost)?;
    Some(player)
}

/// R20.31: whether the AI can take `offered`: the rules let it (R20.3), its
/// cost leaves at least 200 of the AI's gold, and it is not one of the cards
/// the AI has no use for.
fn ai_can_take(state: &MatchState, player: &PlayerState, offered: &OfferedCard) -> bool {
    let left = player.gold.checked_sub(card_cost(player, offered));
    !NEVER_TAKEN.contains(&offered.card)
        && left.is_some_and(|left| left >= GOLD_KEPT)
        && can_take(state, player, offered)
}

/// R20.31, Medium and Hard: whether `offered` is not "a template or a
/// variant for a kind they have placed no pack of".
fn is_of_use(player: &PlayerState, offered: &OfferedCard) -> bool {
    kind_of(offered).is_none_or(|kind| player.packs.iter().any(|placed| placed.kind == kind))
}

/// The kind `offered` is for: the one drawn with a template, or the one a
/// variant names; `None` for any other card.
fn kind_of(offered: &OfferedCard) -> Option<UnitKind> {
    let row = card_row(offered.card);
    let variant_of = row.names.filter(|_| row.category == CardCategory::Variant);
    offered.kind.or(variant_of)
}

/// R20.31, Medium and Hard: the gain of `offered`, "its worth in gold by
/// section 12.18 less its cost", which is below 0 for a card worth less
/// than it costs.
fn gain(state: &MatchState, player: &PlayerState, offered: &OfferedCard) -> i64 {
    let worth = i64::try_from(worth(state, player, offered)).unwrap_or(i64::MAX);
    worth - i64::from(card_cost(player, offered))
}

/// Section 12.18: what `offered` is worth in gold to `player`, read as they
/// are before the card, in the round of `state`: "a whole number, a division
/// rounded down".
fn worth(state: &MatchState, player: &PlayerState, offered: &OfferedCard) -> u64 {
    let round = u64::from(state.round);
    // "The sum over the AI's packs of the pack's cost (section 12.2) x its
    // level", for the packs `counted`.
    let packs_gold = |counted: &dyn Fn(&PlacedPack) -> bool| {
        let counted = player.packs.iter().filter(|placed| counted(placed));
        counted.fold(0u64, |sum, placed| {
            sum.saturating_add(u64::from(pack(placed.kind).cost) * u64::from(placed.level))
        })
    };
    let army_gold =
        || packs_gold(&|_| true).saturating_add(u64::from(WORTH_ARMY_GOLD_PER_ROUND) * round);
    let in_100 = |share: u32, gold: u64| gold.saturating_mul(u64::from(share)) / 100;
    match card_worth(offered.card) {
        CardWorth::Gold(gold) => u64::from(gold),
        CardWorth::Rounds(gold) => {
            u64::from(gold) * u64::from(WORTH_LAST_ROUND.saturating_sub(state.round))
        }
        CardWorth::Army(share) => in_100(share, army_gold()),
        CardWorth::ArmyByKinds(share) => {
            let mut kinds: Vec<UnitKind> = player.packs.iter().map(|placed| placed.kind).collect();
            kinds.sort_unstable();
            kinds.dedup();
            let kinds = u64::try_from(kinds.len()).unwrap_or(u64::MAX);
            in_100(share, army_gold()).saturating_mul(kinds.min(u64::from(WORTH_MOST_KINDS)))
        }
        CardWorth::Kind(share) => {
            let kind = kind_of(offered);
            let gold = packs_gold(&|placed| Some(placed.kind) == kind);
            in_100(
                share,
                gold.saturating_add(u64::from(WORTH_KIND_GOLD_PER_ROUND) * round),
            )
        }
        CardWorth::Price => {
            let cost = u64::from(card_cost(player, offered));
            cost * WORTH_OF_PRICE.n.unsigned_abs() / WORTH_OF_PRICE.d.unsigned_abs().max(1)
        }
    }
}

/// R20.32: who chooses what a card asks for, and from what.
struct Choosing<'a> {
    state: &'a MatchState,
    player: &'a PlayerState,
    level: AiLevel,
    opponent: &'a Opponent,
}

impl Choosing<'_> {
    /// The plan that takes `card`, at `position` of the offer, with a kind,
    /// a tech or a pack chosen where it asks for one; `None` when the check
    /// accepts no choice.
    fn complete(&self, position: u8, card: Card, draws: &mut Draws) -> Option<RoundPlan> {
        let mut plan = RoundPlan {
            card: position,
            ..RoundPlan::default()
        };
        let Asks { kind, tech, pack } = card_row(card).asks;
        if kind {
            let chosen = self.kind(&plan, tech, draws)?;
            plan.card_kind = chosen as u8;
        }
        if tech {
            plan.card_tech = draws.pick(&self.techs(&plan))? as u8;
        }
        if pack {
            plan.card_pack = self.pack(&plan, draws)?.first_unit_id;
        }
        self.accepts(&plan).then_some(plan)
    }

    /// Whether step 0 of R8.22 accepts the card and the choices of `plan`.
    fn accepts(&self, plan: &RoundPlan) -> bool {
        player_for_plan(self.state, self.player.slot, plan).is_ok()
    }

    /// "Easy picks one at random, in the order of section 12.1. Medium and
    /// Hard take the first in the order of R19.18", from the kinds `plan`'s
    /// card accepts, `with_tech` when it asks for a tech too.
    fn kind(&self, plan: &RoundPlan, with_tech: bool, draws: &mut Draws) -> Option<UnitKind> {
        let accepted: Vec<UnitKind> = UnitKind::ALL
            .into_iter()
            .filter(|&kind| {
                let plan = RoundPlan {
                    card_kind: kind as u8,
                    ..plan.clone()
                };
                if with_tech {
                    !self.techs(&plan).is_empty()
                } else {
                    self.accepts(&plan)
                }
            })
            .collect();
        if self.level == AiLevel::Easy {
            return draws.pick(&accepted);
        }
        let scoring = Scoring {
            level: self.level,
            opponent: self.opponent,
            player: self.player,
            bought: &[],
            drops: &[],
        };
        scoring.ordered(&accepted).first().copied()
    }

    /// The techs the card of `plan` accepts for its kind, in the order of
    /// section 12.3.
    fn techs(&self, plan: &RoundPlan) -> Vec<Tech> {
        Tech::ALL
            .into_iter()
            .filter(|&tech| {
                self.accepts(&RoundPlan {
                    card_tech: tech as u8,
                    ..plan.clone()
                })
            })
            .collect()
    }

    /// "Easy picks one at random, in purchase order; Medium and Hard take
    /// the one whose kind costs the most, as a level is worth the pack's
    /// cost, then the one with the highest level, then the first in
    /// purchase order (A247)."
    fn pack(&self, plan: &RoundPlan, draws: &mut Draws) -> Option<PlacedPack> {
        let accepted: Vec<PlacedPack> = self
            .player
            .packs
            .iter()
            .copied()
            .filter(|placed| {
                self.accepts(&RoundPlan {
                    card_pack: placed.first_unit_id,
                    ..plan.clone()
                })
            })
            .collect();
        if self.level == AiLevel::Easy {
            return draws.pick(&accepted);
        }
        // `min_by_key` keeps the first of equals.
        accepted
            .into_iter()
            .min_by_key(|placed| Reverse((pack(placed.kind).cost, placed.level)))
    }
}

#[cfg(test)]
mod tests {
    use sim::LayoutId;

    use super::*;
    use crate::testing::{give, match_on, pack_at, point};

    const AI: Slot = Slot(1);

    /// The worth and the gain of `card`, for `kind` if it is a template, to
    /// an AI with `packs` (kind, level) in `round`.
    fn worth_and_gain(
        round: u32,
        packs: &[(UnitKind, u32)],
        card: Card,
        kind: Option<UnitKind>,
    ) -> (u64, i64) {
        let mut state = match_on(LayoutId::Duel);
        state.round = round;
        let placed: Vec<PlacedPack> = packs
            .iter()
            .map(|&(kind, level)| PlacedPack {
                level,
                ..pack_at(kind, point(1_180, 1_750), false)
            })
            .collect();
        give(&mut state, AI, &placed);
        let player = state.player(AI).expect("the AI's seat");
        let offered = OfferedCard { card, kind };
        (
            worth(&state, player, &offered),
            gain(&state, player, &offered),
        )
    }

    #[test]
    fn section_12_18_each_form_of_worth_by_hand() {
        let army = [
            (UnitKind::Sentinel, 3),
            (UnitKind::Sniper, 2),
            (UnitKind::Sentinel, 1),
        ];
        let of = |round, card, kind| worth_and_gain(round, &army, card, kind);
        // Gold: Elite Drop is worth 600 and costs 300.
        assert_eq!(of(7, Card::EliteDrop, None), (600, 300));
        // Rounds: Field Academy, 120 a round and a cost of 300. Round 6 is
        // the last with a round to come; from round 7 on it is worth 0.
        assert_eq!(of(3, Card::FieldAcademy, None), (480, 180));
        assert_eq!(of(6, Card::FieldAcademy, None), (120, -180));
        assert_eq!(of(7, Card::FieldAcademy, None), (0, -300));
        assert_eq!(of(8, Card::FieldAcademy, None), (0, -300));
        assert_eq!(of(u32::MAX, Card::FieldAcademy, None), (0, -300));
        // Army: 200 x 3 + 100 x 2 + 200 x 1 = 1,000, and 100 x 5 in round
        // 5. Spearhead: 8 in 100 of 1,500 is 120, less 300. Field Repairs:
        // 2 in 100 is 30, less 200.
        assert_eq!(of(5, Card::Spearhead, None), (120, -180));
        assert_eq!(of(5, Card::FieldRepairs, None), (30, -170));
        // Army by kinds: 2 in 100 of 1,500 is 30, times the 2 kinds.
        assert_eq!(of(5, Card::CombinedArms, None), (60, -240));
        // Kind: the Sentinels' 800 and 50 x 5. Plated: 12 in 100 of 1,050
        // is 126, less 100. The Snipers' 200: Hunter's Mark, 7 in 100 of
        // 450 is 31.5, so 31, and it is free. A kind without a pack has the
        // round's 250: Extended, 9 in 100 is 22.5, so 22, less 50.
        let sentinel = Some(UnitKind::Sentinel);
        assert_eq!(of(5, Card::Plated, sentinel), (126, 26));
        assert_eq!(of(5, Card::HuntersMark, None), (31, 31));
        assert_eq!(of(5, Card::Extended, Some(UnitKind::Ranger)), (22, -28));
        // Price: Veteran for the two packs of Sentinels costs 150 x 2, and
        // is worth four thirds of it; for the Snipers 75, worth 100.
        assert_eq!(of(7, Card::Veteran, sentinel), (400, 100));
        assert_eq!(of(7, Card::Veteran, Some(UnitKind::Sniper)), (100, 25));
        // Every other card is worth nothing.
        assert_eq!(of(5, Card::Interest, None), (0, -100));
        assert_eq!(of(5, Card::ForcedMarch, None), (0, 0));
    }

    #[test]
    fn section_12_18_a_worth_never_overflows() {
        // Levels and a round no match reaches: every worth is still a
        // number, and every gain.
        let army = [(UnitKind::Artillery, u32::MAX); 8];
        for card in Card::ALL {
            let kind = Some(UnitKind::Artillery);
            let (worth, gain) = worth_and_gain(u32::MAX, &army, card, kind);
            assert!(gain <= i64::try_from(worth).unwrap_or(i64::MAX), "{card:?}");
        }
    }
}

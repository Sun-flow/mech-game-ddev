//! The AI's reinforcement card (SPECS.md rules R20.31 and R20.32): which
//! card of the round's offer it takes, or a skip, and what it chooses for a
//! card that asks for something.
//!
//! What a choice may be is not written here a second time: every choice
//! considered is put to step 0 of the plan's own check (R8.22) with
//! [`player_for_plan`].

use std::cmp::Reverse;

use protocol::message::AiLevel;
use sim::Slot;
use sim::data::{Asks, Card, CardCategory, card_row};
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
        // "the one with the highest cost, the first in the offer on a tie".
        open.into_iter()
            .filter(|(_, offered)| is_of_use(player, offered))
            .min_by_key(|(position, offered)| (Reverse(card_cost(player, offered)), *position))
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
    let row = card_row(offered.card);
    let variant_of = row.names.filter(|_| row.category == CardCategory::Variant);
    offered
        .kind
        .or(variant_of)
        .is_none_or(|kind| player.packs.iter().any(|placed| placed.kind == kind))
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
    /// the one with the highest level, the first in purchase order on a
    /// tie."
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
            .min_by_key(|placed| Reverse(placed.level))
    }
}

//! The AI opponent's plans (SPECS.md section 8.12).
//!
//! The AI is a player whose round plans are produced by code instead of a
//! person (UN12). [`plan_round`] produces its [`RoundPlan`] for one build
//! phase at one of the levels of R19.1: Easy, Medium or Hard, or by the
//! random builder that tests and the harness keep. The plan goes through
//! `sim`'s validation (R8.22) like any other player's.
//!
//! In a round with an offer the AI first chooses its card (R20.31, R20.32)
//! and places the card's drops (R20.33); everything after reads the player as
//! the card leaves them (R20.34).
//!
//! | Level | Before the packs | Packs | Placement | After the packs |
//! | --- | --- | --- | --- | --- |
//! | Random builder | levels (R17.10), techs (R8.32) | R8.33 | R8.34, not rotated | nothing |
//! | Easy | levels, techs (R19.20) | R19.18, R19.19 | R19.12: R8.34, wide | nothing |
//! | Medium | the anchor (R19.13) | R19.17, R19.18 | R19.15, R19.14 | R19.21 |
//! | Hard | the anchor, saving (R19.19) | R19.17, R19.18 | R19.15, R19.14 | R19.21 |
//!
//! The crate reads no clock and no random source of its own (R5.3): every
//! random choice comes from the round's generator, seeded from the match ID,
//! the round and the AI's slot, and is drawn in the order the rules are
//! written (R19.4), so a replay of the match file gives the same plans. It
//! keeps no state between calls: what a level reads of its opponent (R19.5)
//! is passed in as an [`Opponent`], which [`Opponent::of_round`] reads from
//! the match state.
//!
//! | Module | Holds |
//! | --- | --- |
//! | `draws` | The round's generator and "pick one of n at random" (R8.31) |
//! | `cards` | The round's card and its choices, and the player it leaves (R20.31, R20.32, R20.34) |
//! | `levels` | Buying pack levels before the techs (R17.10, R19.20) |
//! | `techs` | Buying techs before the packs (R8.32) |
//! | `packs` | Buying packs at each level (R8.33, R19.18, R19.19), drops and free copies (R20.33) |
//! | `placer` | Which placing a level uses for a pack (R8.34, R19.12, R19.14, R19.15) |
//! | `category` | The categories' shares and Easy's choice (R8.33, R19.18) |
//! | `score` | A kind's score and the order by it (R19.17) |
//! | `opponent` | The opponent an AI reads (R19.5, R19.6, R19.8) |
//! | `field` | Across and depth, the anchor, rows and flanks (R19.7 to R19.15) |
//! | `placement` | R8.34, for the random builder and Easy (R19.12) |
//! | `upgrades` | Levels and techs after the packs (R19.21) |

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![warn(missing_docs)]

mod cards;
mod category;
mod draws;
mod field;
mod levels;
mod opponent;
mod packs;
mod placement;
mod placer;
mod score;
mod seat;
mod techs;
#[cfg(test)]
mod testing;
mod upgrades;

pub use draws::Draws;
pub use opponent::Opponent;
pub use opponent::OpponentPack;
pub use opponent::Positions;
pub use placement::find_position;
pub use seat::SeatView;

use protocol::hash::MatchId;
use protocol::message::AiLevel;
use sim::Slot;
use sim::rules::{MatchState, OwnedTech, PlannedTech, PlayerState, RoundPlan};

use crate::cards::{choose_card, player_with_card};
use crate::levels::buy_levels;
use crate::packs::{
    Purchases, RoundPacks, buy_packs_at_random, buy_packs_by_score, buy_packs_easy, hard_saves,
    price_of,
};
use crate::placer::Placer;
use crate::techs::buy_techs;
use crate::upgrades::{AfterPacks, buy_upgrades};

/// Section 8.12: the plan of the AI in `slot` for the build phase of the
/// round the match state is in (`state.round`, after `sim`'s `begin_round`
/// has granted the round's gold), at `level`.
///
/// `opponent` is what the AI reads of the opponent it is about to fight
/// (R19.5); Easy and the random builder read none of it (R19.6), and Medium
/// reads no pack level and no tech. The plan passes `sim`'s `validate_plan`
/// for `slot` against `state`. A slot without a player gets the empty plan.
pub fn plan_round(
    state: &MatchState,
    match_id: &MatchId,
    slot: Slot,
    level: AiLevel,
    opponent: &Opponent,
) -> RoundPlan {
    let seat = SeatView::of(state, slot);
    let Some(player) = seat.player() else {
        return RoundPlan::default();
    };
    let mut draws = Draws::for_round(match_id, seat.round(), slot);
    let taking = choose_card(seat, player, level, opponent, &mut draws);
    let round = Round {
        seat,
        level,
        opponent,
    };
    let plan = round.plan(taking, &mut draws);
    // R20.33: "When a drop finds no place the card is not taken, and the AI
    // skips": the plan without a card has no drop to place.
    plan.or_else(|| round.plan(RoundPlan::default(), &mut draws))
        .unwrap_or_default()
}

/// The round the AI in `slot` plans at `level`.
struct Round<'a> {
    seat: SeatView<'a>,
    level: AiLevel,
    opponent: &'a Opponent,
}

impl Round<'_> {
    /// The round's plan with the card `taking` takes, or its skip; `None`
    /// when a drop of that card has no place (R20.33).
    fn plan(&self, taking: RoundPlan, draws: &mut Draws) -> Option<RoundPlan> {
        let player = player_with_card(self.seat, &taking)?;
        let placer = Placer::new(self.seat, &player, self.level, self.opponent)?;
        let buying = Purchases::start(self.seat, &player, placer, draws)?;
        Some(match self.level {
            AiLevel::Random | AiLevel::Easy => {
                plan_with_upgrades_first(taking, &player, buying, self.level, draws)
            }
            AiLevel::Medium | AiLevel::Hard => {
                self.plan_with_packs_first(taking, &player, buying, draws)
            }
        })
    }

    /// Medium and Hard: Hard's saving (R19.19), the packs (R19.18), then
    /// levels and techs with the gold left (R19.21).
    fn plan_with_packs_first(
        &self,
        taking: RoundPlan,
        player: &PlayerState,
        mut buying: Purchases<'_>,
        draws: &mut Draws,
    ) -> RoundPlan {
        // R19.19: "it buys nothing this round", and R19.21: "A round in
        // which Hard saves buys none"; its card and its drops stay (R20.34).
        if self.level == AiLevel::Hard
            && hard_saves(self.seat, player, buying.drops(), self.opponent)
        {
            return RoundPlan {
                drops: buying.finish().drops,
                ..taking
            };
        }
        buy_packs_by_score(&mut buying, self.level, self.opponent, draws);
        let RoundPacks { packs, drops, .. } = buying.finish();
        let after = AfterPacks {
            player,
            packs: &packs,
            drops: &drops,
            gold: player.gold.saturating_sub(price_of(player, &packs)),
        };
        let upgrades = buy_upgrades(&after, self.level, draws);
        RoundPlan {
            packs,
            drops,
            techs: planned_techs(&upgrades.techs),
            levels: upgrades.levels,
            ..taking
        }
    }
}

/// The random builder and Easy: levels (R17.10, R19.20), then techs
/// (R8.32), then packs with the gold left.
fn plan_with_upgrades_first(
    taking: RoundPlan,
    player: &PlayerState,
    mut buying: Purchases<'_>,
    level: AiLevel,
    draws: &mut Draws,
) -> RoundPlan {
    let levels = buy_levels(player, draws);
    // The gold left after the levels is the G of R8.32.
    let gold_after_levels = player.gold.saturating_sub(levels.spent);
    let techs = buy_techs(player, gold_after_levels, draws);
    let gold_after_techs = gold_after_levels.saturating_sub(techs.spent);
    if level == AiLevel::Easy {
        buy_packs_easy(&mut buying, gold_after_techs, draws);
    } else {
        buy_packs_at_random(&mut buying, gold_after_techs, draws);
    }
    let RoundPacks { packs, drops, .. } = buying.finish();
    RoundPlan {
        packs,
        drops,
        techs: planned_techs(&techs.techs),
        levels: levels.levels,
        ..taking
    }
}

/// Techs as a plan carries them.
fn planned_techs(techs: &[OwnedTech]) -> Vec<PlannedTech> {
    techs
        .iter()
        .map(|owned| PlannedTech {
            kind: owned.kind as u8,
            tech: owned.tech as u8,
        })
        .collect()
}

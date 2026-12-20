//! The AI opponent's plans (SPECS.md section 8.12).
//!
//! The AI is a player whose round plans are produced by code instead of a
//! person (UN12). [`plan_round`] produces its [`RoundPlan`] for one build
//! phase, by the rules R8.31 to R8.34: its own generator for the round
//! (R8.31), levels for the packs that can level (R17.10), then techs
//! (R8.32), then up to 3 packs chosen by the random or
//! the counter-picking builder (R8.33), each placed by R8.34. The plan goes
//! through `sim`'s validation (R8.22) like any other player's.
//!
//! The crate reads no clock and no random source of its own (R5.3): every
//! random choice comes from the round's generator, seeded from the match ID,
//! the round and the AI's slot, so a replay of the match file gives the same
//! plans. It keeps no state between calls: what the counter-picking builder
//! needs to know about the last round that counted is passed in as a
//! [`LastRound`], which `session` keeps between rounds.
//!
//! | Module | Holds |
//! | --- | --- |
//! | `draws` | The round's generator and "pick one of n at random" (R8.31) |
//! | `levels` | Buying levels, before the techs (R17.10) |
//! | `techs` | Buying techs (R8.32) |
//! | `packs` | Buying packs, and the random builder (R8.33) |
//! | `counter` | The counter-picking builder's shares and category (R8.33) |
//! | `army` | What the AI knows of the last round that counted (R8.33) |
//! | `placement` | Where a pack goes (R8.34) |

#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![warn(missing_docs)]

mod army;
mod counter;
mod draws;
mod levels;
mod packs;
mod placement;
mod techs;

pub use army::CategoryCounts;
pub use army::LastRound;
pub use army::opposing_army;
pub use army::won_by_another_team;
pub use draws::Draws;
pub use placement::find_position;

use protocol::hash::MatchId;
use protocol::message::AiBuilder;
use sim::Slot;
use sim::rules::{MatchState, PlannedTech, RoundPlan};

use crate::levels::buy_levels;
use crate::packs::buy_packs;
use crate::techs::buy_techs;

/// R8.31 to R8.34: the plan of the AI in `slot` for the build phase of the
/// round the match state is in (`state.round`, after `sim`'s `begin_round`
/// has granted the round's gold), made by `builder`.
///
/// `last_round` is what the counter-picking builder knows of the last round
/// that counted; the random builder ignores it. The plan passes `sim`'s
/// `validate_plan` for `slot` against `state`. A slot without a player gets
/// the empty plan.
pub fn plan_round(
    state: &MatchState,
    match_id: &MatchId,
    slot: Slot,
    builder: AiBuilder,
    last_round: &LastRound,
) -> RoundPlan {
    let Some(player) = state.player(slot) else {
        return RoundPlan::default();
    };
    let mut draws = Draws::for_round(match_id, state.round, slot);
    let levels = buy_levels(player, &mut draws);
    // The gold left after the levels is the G of R8.32.
    let gold_after_levels = player.gold.saturating_sub(levels.spent);
    let techs = buy_techs(player, gold_after_levels, &mut draws);
    let gold_after_techs = gold_after_levels.saturating_sub(techs.spent);
    let packs = buy_packs(
        state,
        player,
        builder,
        last_round,
        gold_after_techs,
        &mut draws,
    );
    RoundPlan {
        packs,
        techs: techs
            .techs
            .iter()
            .map(|owned| PlannedTech {
                kind: owned.kind as u8,
                tech: owned.tech as u8,
            })
            .collect(),
        levels: levels.levels,
    }
}

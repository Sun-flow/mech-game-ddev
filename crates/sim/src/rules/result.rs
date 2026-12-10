//! The round result and the end of the match (SPECS.md rules R8.16 and
//! R8.30).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 15 fills them"
)]

use super::MatchState;
use crate::num::{Slot, TeamId};
use crate::state::BattleState;

/// How a round ended (R8.16). The event log writes `win`, `draw` and
/// `timeout` (section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RoundOutcome {
    /// Exactly one team has a living unit: that team wins the round.
    Win,
    /// No team has a living unit: a draw, and nobody loses LP.
    Draw,
    /// The time ran out with two or more teams alive: a draw in which every
    /// player loses 1 LP for each living enemy unit.
    Timeout,
}

/// The life points one player loses in a round.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LpLoss {
    /// The player.
    pub slot: Slot,
    /// The life points lost; zero or positive.
    pub loss: i32,
}

/// R8.16: the result of a round, computed by every client from its own final
/// state.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RoundResult {
    /// How the round ended.
    pub outcome: RoundOutcome,
    /// The winning team, when the outcome is a win.
    pub winner_team: Option<TeamId>,
    /// What every player of the battle loses, in slot order, zero included.
    pub lp_losses: Vec<LpLoss>,
}

/// Where the match stands after a round or after a player is put out (R8.30).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MatchDecision {
    /// More than one team still has a player who is not out: the match goes
    /// on.
    Undecided,
    /// Exactly one team still has a player who is not out: it wins.
    Won(TeamId),
    /// No team has one: a draw with no winner.
    Draw,
}

/// R8.16: the round result of a battle that is over.
pub fn round_result(battle: &BattleState) -> RoundResult {
    todo!()
}

/// R8.16 and R8.30, for a round that counts (R7.12): subtracts the LP losses,
/// then puts out every player whose LP is 0 or less.
pub fn apply_round_result(state: &mut MatchState, result: &RoundResult) {
    todo!()
}

/// R8.16, statistics (UN15), for a round that counts: each unit's damage
/// dealt, damage soaked and kills are added to its pack's totals for the
/// round and for the match.
pub fn record_statistics(state: &mut MatchState, battle: &BattleState) {
    todo!()
}

/// R8.30: whether the match is decided.
pub fn match_decision(state: &MatchState) -> MatchDecision {
    todo!()
}

/// R8.30: puts out a player who surrenders or forfeits, whatever their LP.
/// The caller then asks [`match_decision`].
pub fn put_out(state: &mut MatchState, slot: Slot) {
    todo!()
}

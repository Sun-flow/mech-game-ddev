//! Round result and game over (SPECS.md sections 7.5, 10.7 and 10.8).

use protocol::StateDigest;
use protocol::event::LpChange;
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use sim::{BattleState, RoundOutcome, RoundResult, Slot, TeamId};

/// The Result state (section 10.7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResultView<'a> {
    /// The round.
    pub round: u32,
    /// The attempt. On attempt 1 a result that is not verified ends the
    /// match (R7.12).
    pub attempt: u8,
    /// The final state of the battle, which stays visible behind the panel.
    pub battle: &'a BattleState,
    /// The round result this client computed from its own final state
    /// (R8.16): the outcome, the winning team, and what each player loses.
    /// A client never takes it from another (HR3).
    pub result: &'a RoundResult,
    /// Each player's life points before the round and as they stand now, in
    /// slot order. They differ only once the changes are applied: when the
    /// round is verified, or against the AI when the battle ends (section
    /// 7.5). Until then, and when the round does not count, `after` equals
    /// `before`, and the pending change is in `result`.
    pub lp: &'a [LpChange],
    /// The confirmation block (UI6).
    pub confirmation: Confirmation,
    /// This client's final digest; its first 8 digits are the result code
    /// (R6.27).
    pub digest: StateDigest,
    /// The screen's clock (R7.22).
    pub clock: ResultClock,
}

/// The states of the confirmation block of the Result screen (section 10.7,
/// HR3). Each carries an icon and a sentence (R11.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Confirmation {
    /// A `last` digest is still awaited from a player who is not gone:
    /// "Checking with the other player...".
    Checking,
    /// Every digest of every other player equals the local one (section
    /// 7.5).
    Verified,
    /// A digest differed or had no counterpart (R7.12). The round does not
    /// count.
    NotVerified,
    /// Another player was gone before their `last` digest arrived (R7.13).
    NotConfirmed,
    /// Against the AI there is nobody to compare with: "Computed by this
    /// game" (section 4.3).
    ComputedLocally,
}

/// The clock of the Result screen (R7.22).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResultClock {
    /// The status is not final: the countdown has not started and Continue
    /// is disabled.
    NotStarted,
    /// The countdown runs.
    Running {
        /// What is left of the 4 s, in milliseconds.
        left_ms: u32,
    },
    /// The screen is done and the host's next phase is awaited: "Waiting for
    /// the host...".
    WaitingForHost,
}

/// The Game over state (section 10.8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GameOverView<'a> {
    /// How the match ended.
    pub end: MatchEnd,
    /// The rounds that reached a battle, in order, for the table of rounds
    /// and for "Verified in every round" or which were not.
    pub rounds: &'a [RoundSummary],
    /// The match code: the final digest of the last round, shown as a result
    /// code (R6.27); `None` when no battle finished.
    pub match_code: Option<StateDigest>,
    /// Whether Rematch is available: not once a player is gone (R7.16).
    pub rematch_available: bool,
}

/// How a match ended: field 9 of the match file (section 13.3), which is the
/// same on every client. Who won "for me" is worked out by the interface
/// from the local slot.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MatchEnd {
    /// Won, a draw, or could not be verified.
    pub outcome: MatchOutcome,
    /// The winning team, when a team won.
    pub winner_team: Option<TeamId>,
    /// Life points, a surrender, a forfeit, both out, or both plans invalid;
    /// none when the results could not be verified.
    pub reason: FileEndReason,
    /// The player who surrendered or forfeited.
    pub out_slot: Option<Slot>,
    /// Why that player forfeited: left, connection lost, overdue, protocol
    /// error or invalid plan; none for a surrender.
    pub out_reason: OutReason,
    /// The round in which the match ended: "... reached 0 LP in round n".
    pub round: u32,
}

/// One row of the Game over screen's table of rounds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RoundSummary {
    /// The round.
    pub round: u32,
    /// How its last battle ended on this client; `None` when it did not
    /// finish.
    pub outcome: Option<RoundOutcome>,
    /// The team that won the round, when one did.
    pub winner_team: Option<TeamId>,
    /// The status of the round's last attempt: verified, not verified, not
    /// confirmed or not finished. Against the AI a finished battle is
    /// verified (section 4.3).
    pub status: AttemptStatus,
}

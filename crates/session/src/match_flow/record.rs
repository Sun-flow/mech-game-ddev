//! The match file's contents (SPECS.md section 13.3).
//!
//! The session produces the contents and `gamelog` writes them: the whole file
//! again, after every Result screen and at Game over, through
//! [`crate::Output::match_files`].

use protocol::event::PairingBoard;
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePair, FilePlacing, FilePlan, FileRound,
    FileSeat, MatchOutcome, NOBODY, OutReason,
};
use protocol::message::{LobbyState, MatchSettings};
use protocol::situation::FileSituation;
use protocol::{MatchFile, MatchId, StateDigest};
use sim::rules::MatchState;
use sim::rules::situation::Situation;
use sim::{Slot, WallLayoutId};

use crate::session::Session;
use crate::view::MatchEnd;

/// The digest of an attempt that is not finished: 16 zero bytes.
const NO_DIGEST: StateDigest = StateDigest([0; 16]);

/// The match file of one match as it grows: every input of the match so far
/// (section 13.3). The flow adds to it as the match goes on, so that the
/// file can be written at any moment.
#[derive(Clone, Debug)]
pub(super) struct MatchRecord {
    /// The file as it stands.
    file: MatchFile,
}

impl MatchRecord {
    /// The record of a match at `Start`: fields 1 to 6, no bans, no rounds,
    /// "not finished" as the outcome, and the situation it starts from, if
    /// it does (field 11).
    pub(super) fn start(
        game_version: &str,
        match_id: MatchId,
        lobby: &LobbyState,
        walls_in_use: WallLayoutId,
        seats: Vec<FileSeat>,
        situation: Option<&Situation>,
    ) -> MatchRecord {
        MatchRecord {
            file: MatchFile {
                game_version: game_version.to_string(),
                match_id,
                layout: lobby.layout,
                settings: lobby.settings,
                walls_in_use: walls_in_use.0,
                seats,
                bans: Vec::new(),
                rounds: Vec::new(),
                outcome: MatchOutcome::NotFinished,
                placings: Vec::new(),
                winner_team: NOBODY,
                reason: FileEndReason::None,
                out_slot: NOBODY,
                out_reason: OutReason::None,
                out_at_end: Vec::new(),
                started: 0,
                situation: situation.map(FileSituation::from),
            },
        }
    }

    /// Field 7: the ban lists as they were revealed, in slot order.
    pub(super) fn set_bans(&mut self, bans: Vec<FilePlan>) {
        self.file.bans = bans;
    }

    /// Field 8: "a round gets its entry when every `Reveal` of it is in":
    /// its plans as they were revealed, valid or not, in slot order, and no
    /// attempt yet; with the round's pairs as its `pairings` event has
    /// them, none outside a round robin (section 16.9).
    ///
    /// `out_at_build` holds the players who were out when the round's
    /// build phase started (section 13.3, R20.4).
    pub(super) fn add_round(
        &mut self,
        round: u32,
        plans: Vec<FilePlan>,
        pairs: &[PairingBoard],
        out_at_build: Vec<u8>,
    ) {
        self.file.rounds.push(FileRound {
            round,
            plans,
            pairs: pairs.iter().map(|pair| FilePair::from(*pair)).collect(),
            attempts: Vec::new(),
            out_at_build,
        });
    }

    /// A battle of the latest round starts: its attempt is in the file from
    /// now on, not finished, at tick 0, with the players who are out as
    /// its battle or boards are created (section 16.9).
    pub(super) fn start_attempt(&mut self, attempt: u8, state: &MatchState) {
        if let Some(round) = self.file.rounds.last_mut() {
            round.attempts.push(FileAttempt {
                attempt,
                final_tick: 0,
                digest: NO_DIGEST,
                status: AttemptStatus::NotFinished,
                out: out_numbers(state),
            });
        }
    }

    /// The tick the battle in flight has reached: what an attempt that is
    /// never finished keeps.
    pub(super) fn set_progress(&mut self, tick: u32) {
        if let Some(attempt) = self.latest_attempt_mut()
            && attempt.status == AttemptStatus::NotFinished
        {
            attempt.final_tick = tick;
        }
    }

    /// The latest attempt's status became final: its final tick, the local
    /// final digest and the status.
    pub(super) fn finish_attempt(
        &mut self,
        final_tick: u32,
        digest: StateDigest,
        status: AttemptStatus,
    ) {
        if let Some(attempt) = self.latest_attempt_mut() {
            attempt.final_tick = final_tick;
            attempt.digest = digest;
            attempt.status = status;
        }
    }

    /// Field 9: how the match ended, with every player's place (section
    /// 16.7) and the players who are out as it ends (section 16.9).
    pub(super) fn set_outcome(
        &mut self,
        end: &MatchEnd,
        placings: Vec<FilePlacing>,
        state: &MatchState,
    ) {
        self.file.outcome = end.outcome;
        self.file.placings = placings;
        self.file.winner_team = end.winner_team.map_or(NOBODY, |team| team.0);
        self.file.reason = end.reason;
        self.file.out_slot = end.out_slot.map_or(NOBODY, |slot| slot.0);
        self.file.out_reason = end.out_reason;
        self.file.out_at_end = out_numbers(state);
    }

    /// The whole file as it stands.
    pub(super) fn file(&self) -> MatchFile {
        self.file.clone()
    }

    /// The latest attempt of the latest round.
    fn latest_attempt_mut(&mut self) -> Option<&mut FileAttempt> {
        self.file.rounds.last_mut()?.attempts.last_mut()
    }
}

/// Section 16.9: the players of `state` who are out, in ascending slot
/// order: who is out as a battle or a round's boards are created (R8.14,
/// R16.6), and as the match ends.
pub(super) fn out_slots(state: &MatchState) -> Vec<Slot> {
    let mut out: Vec<Slot> = state
        .players
        .iter()
        .filter(|player| player.out)
        .map(|player| player.slot)
        .collect();
    out.sort_unstable();
    out
}

/// [`out_slots`] as the match file lists them: slot numbers.
pub(super) fn out_numbers(state: &MatchState) -> Vec<u8> {
    out_slots(state).into_iter().map(|slot| slot.0).collect()
}

/// The match file as it stands at this moment: every input of the match so
/// far (section 13.3), with `outcome` 0 until the match is over. A mismatch
/// report carries it (section 13.4).
///
/// Outside a match there is nothing to record: the file then has this
/// game's version and nothing else (no seats, no rounds, a match ID of zero
/// bytes).
pub(crate) fn match_file(session: &Session) -> MatchFile {
    match session.flow.record() {
        Some(record) => record.file(),
        None => MatchRecord::start(
            &session.config.game_version,
            MatchId([0; 16]),
            &LobbyState {
                layout: 0,
                settings: MatchSettings {
                    walls: 0,
                    draft_ban: false,
                    ..MatchSettings::online_start()
                },
                seats: Vec::new(),
            },
            WallLayoutId::NONE,
            Vec::new(),
            None,
        )
        .file(),
    }
}

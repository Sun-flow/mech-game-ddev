//! Sharing finished matches (SPECS.md section 22): with the player's
//! consent, the file of each match the game finishes goes to the game's own
//! service, for improving and balancing the game.
//!
//! Nothing is sent while `share_matches` is off (R22.1). A match is sent at
//! most once, when its file is written at Game over with the setting on
//! (R22.3). The request is made on a thread of its own, which nothing waits
//! for (R22.6), and no screen tells of it (R22.7).

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::thread;

use protocol::match_file::{AttemptStatus, MatchOutcome, encode_match_file};
use protocol::message::SeatKind;
use protocol::{EventContext, EventKind, GameEvent, MatchFile, MatchId};
use session::view::MatchView;
use settings::NetworkSettings;

use crate::logsink::LogSink;
use crate::upload;
use crate::worker::Sending;

#[cfg(test)]
mod tests;

/// R22.6: the name of the thread that sends one match.
const THREAD_NAME: &str = "match-upload";

/// R22.3, as far as the file says it: the match has an outcome, a battle of
/// it counted, and it did not start from a situation. Whether it is the
/// tutorial's match, and whether the debug tools are on, is the caller's to
/// say.
pub fn can_be_sent(file: &MatchFile) -> bool {
    file.outcome != MatchOutcome::NotFinished
        && file.situation.is_none()
        && file
            .rounds
            .iter()
            .flat_map(|round| &round.attempts)
            .any(|attempt| attempt.status == AttemptStatus::Verified)
}

/// R22.4: the copy a player sends: the file with no clock time of this
/// machine and with the display names of the seats in the slots `named`,
/// the player's own (A269) and those of the players who agreed (R22.12,
/// A274), and no other person's (A273).
pub fn copy_of(file: &MatchFile, named: &[u8]) -> MatchFile {
    file.shared_copy(named)
}

/// What the game remembers of the match its session was last in, for the
/// copy of its file (R22.4): the local player's seat, and the seats of the
/// players whose games last said that they share (R22.12).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Seats {
    /// The match.
    pub match_id: MatchId,
    /// The local player's slot.
    own: u8,
    /// The slots of the people who share, as the match holds them now.
    agreed: Vec<u8>,
}

impl Seats {
    /// The seats of the match the session is in, as it stands.
    pub fn of(in_match: &MatchView<'_>) -> Seats {
        Seats {
            match_id: in_match.match_id,
            own: in_match.local_slot.0,
            agreed: in_match
                .players
                .iter()
                .filter(|player| player.kind == SeatKind::Person && player.shares)
                .map(|player| player.slot.0)
                .collect(),
        }
    }

    /// The slots whose names stay in this player's copy: its own, which is
    /// sent only when this player shares (R22.3), and those of the other
    /// players who agreed.
    pub fn named(&self) -> Vec<u8> {
        let mut named = vec![self.own];
        named.extend(self.agreed.iter().filter(|slot| **slot != self.own));
        named
    }
}

/// R22.5: one attempt to send the bytes of a match's copy, with its
/// `match_sent` event and, when it failed, its diagnostics line, which
/// holds the status or the kind of failure and no address. It blocks: the
/// upload thread calls it (R22.6).
fn send(bytes: &[u8], match_id: MatchId, to: &Sending, log: &dyn LogSink) {
    let sent = panic::catch_unwind(AssertUnwindSafe(|| {
        upload::post_match(&to.service, bytes, &to.game_version)
    }));
    let ok = match sent {
        Ok(Ok(())) => true,
        Ok(Err(failure)) => {
            tracing::warn!("a match was not sent: {}", failure.code());
            false
        }
        Err(_) => {
            tracing::error!("sending a match failed");
            false
        }
    };
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    log.event(sent_event(match_id, size, ok));
}

/// What `game` holds of sharing matches: the last match that could be
/// sent, so that it is sent at most once.
#[derive(Debug, Default)]
pub struct Sharing {
    last: Option<MatchId>,
    /// How many uploads were started, for the tests that nothing was.
    #[cfg(test)]
    started: u32,
    /// The upload thread last started, for the tests that wait for it.
    #[cfg(test)]
    running: Option<thread::JoinHandle<()>>,
}

impl Sharing {
    /// A match file was written. When it is one that can be sent (R22.3)
    /// and `may` (not the tutorial's match, the debug tools off), it is
    /// sent if the player shares their matches, as the copy that keeps the
    /// names of the seats in the slots `named` (R22.4). `to` is `None` in a
    /// build with no service, which sends nothing.
    pub fn match_file_written(
        &mut self,
        file: &MatchFile,
        named: &[u8],
        may: bool,
        network: &NetworkSettings,
        to: Option<&Sending>,
        log: &Arc<dyn LogSink>,
    ) {
        let Some(to) = to else { return };
        if !may || !can_be_sent(file) {
            return;
        }
        // At most once for a match, whatever is written of it later, and
        // not at all when the setting was off at its Game over: turning it
        // on sends no earlier match.
        if self.last == Some(file.match_id) {
            return;
        }
        self.last = Some(file.match_id);
        if network.share_matches {
            self.start(&copy_of(file, named), to, log);
        }
    }

    /// Waits for the upload that was last started to end, for a test.
    #[cfg(test)]
    pub fn wait(&mut self) {
        if let Some(running) = self.running.take() {
            let _ = running.join();
        }
    }

    /// R22.6: sends the copy on a thread of its own, which nothing waits
    /// for and whose end nothing is told of (R22.7): the `match_sent`
    /// event is the record.
    fn start(&mut self, copy: &MatchFile, to: &Sending, log: &Arc<dyn LogSink>) {
        #[cfg(test)]
        {
            self.started += 1;
        }
        let match_id = copy.match_id;
        let bytes = encode_match_file(copy);
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let to = to.clone();
        let thread_log = Arc::clone(log);
        let spawned = thread::Builder::new()
            .name(THREAD_NAME.to_string())
            .spawn(move || send(&bytes, match_id, &to, thread_log.as_ref()));
        match spawned {
            Ok(_running) => {
                #[cfg(test)]
                {
                    self.running = Some(_running);
                }
            }
            Err(_) => {
                tracing::warn!("a match was not sent: no thread");
                log.event(sent_event(match_id, size, false));
            }
        }
    }

    /// How many uploads were started since the game did.
    #[cfg(test)]
    pub fn started(&self) -> u32 {
        self.started
    }
}

/// `match_sent` for one match (section 13.2).
fn sent_event(match_id: MatchId, bytes: u64, ok: bool) -> GameEvent {
    GameEvent {
        context: EventContext {
            match_id: Some(match_id),
            ..EventContext::default()
        },
        kind: EventKind::MatchSent { bytes, ok },
    }
}

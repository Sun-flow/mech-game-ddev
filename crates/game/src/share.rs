//! Sharing finished matches (SPECS.md section 22): with the player's
//! consent, the file of each match the game finishes goes to the game's own
//! service, without names, so that the AI can later learn from real armies.
//!
//! Nothing is sent while `share_matches` is off (R22.1). A match is sent at
//! most once: when its file is written at Game over with the setting on, or
//! when the player answers "Share matches" to the question of that Game
//! over screen (R22.2, R22.3). The request is made on a thread of its own,
//! which nothing waits for (R22.6).

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use protocol::match_file::{AttemptStatus, MatchOutcome, encode_match_file};
use protocol::{EventContext, EventKind, GameEvent, MatchFile, MatchId};
use settings::NetworkSettings;
use ui::frame::MatchShare;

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

/// R22.4: the copy that is sent: the file with every seat's name emptied
/// and no clock time of this machine.
pub fn copy_of(file: &MatchFile) -> MatchFile {
    file.shared_copy()
}

/// R22.5: one attempt to send the bytes of a match's copy, with its
/// `match_sent` event and, when it failed, its diagnostics line, which
/// holds the status or the kind of failure and no address. Returns whether
/// the service took it. It blocks: the upload thread calls it (R22.6).
fn send(bytes: &[u8], match_id: MatchId, to: &Sending, log: &dyn LogSink) -> bool {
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
    ok
}

/// How the sharing of one match stands.
#[derive(Debug)]
enum Stage {
    /// The Game over screen asks (R22.2); the copy waits for the answer.
    Asking(Box<MatchFile>),
    /// The copy is on its way.
    Sending,
    /// The service took it.
    Sent,
    /// It was not sent, and is not tried again (R22.5).
    NotSent,
    /// Nothing to show: the player shares no matches.
    Nothing,
}

/// What `game` holds of sharing matches: the last match that could be sent,
/// and the answers of the upload threads.
#[derive(Debug)]
pub struct Sharing {
    of: Option<(MatchId, Stage)>,
    done: Sender<(MatchId, bool)>,
    answers: Receiver<(MatchId, bool)>,
    /// How many uploads were started, for the tests that nothing was.
    #[cfg(test)]
    started: u32,
}

impl Default for Sharing {
    fn default() -> Sharing {
        let (done, answers) = mpsc::channel();
        Sharing {
            of: None,
            done,
            answers,
            #[cfg(test)]
            started: 0,
        }
    }
}

impl Sharing {
    /// A match file was written. When it is one that can be sent (R22.3)
    /// and `may` (not the tutorial's match, the debug tools off), it is
    /// sent if the player shares their matches, and otherwise the Game over
    /// screen asks once. `to` is `None` in a build with no service, which
    /// sends nothing and asks nothing.
    pub fn match_file_written(
        &mut self,
        file: &MatchFile,
        may: bool,
        network: &NetworkSettings,
        to: Option<&Sending>,
        log: &Arc<dyn LogSink>,
    ) {
        let Some(to) = to else { return };
        if !may || !can_be_sent(file) {
            return;
        }
        // At most once for a match, whatever is written of it later.
        if self
            .of
            .as_ref()
            .is_some_and(|(held, _)| *held == file.match_id)
        {
            return;
        }
        let stage = if network.share_matches {
            self.start(copy_of(file), to, log);
            Stage::Sending
        } else if network.share_asked {
            Stage::Nothing
        } else {
            Stage::Asking(Box::new(copy_of(file)))
        };
        self.of = Some((file.match_id, stage));
    }

    /// R22.2: the player answered the question. With `share` the match
    /// that waited is sent; either way the question is gone. Returns
    /// whether a question was being asked, so that an answer to none
    /// changes no setting.
    pub fn answer(&mut self, share: bool, to: Option<&Sending>, log: &Arc<dyn LogSink>) -> bool {
        let Some((match_id, stage)) = self.of.take() else {
            return false;
        };
        let Stage::Asking(copy) = stage else {
            self.of = Some((match_id, stage));
            return false;
        };
        let stage = match to {
            Some(to) if share => {
                self.start(*copy, to, log);
                Stage::Sending
            }
            _ => Stage::Nothing,
        };
        self.of = Some((match_id, stage));
        true
    }

    /// R22.1: the player chose on the Settings screen. A question that is
    /// showing is taken back, and the match that waited is not sent.
    pub fn chosen_in_settings(&mut self) {
        if let Some((_, stage)) = &mut self.of
            && matches!(stage, Stage::Asking(_))
        {
            *stage = Stage::Nothing;
        }
    }

    /// Takes the upload threads' answers that are in.
    pub fn take_answers(&mut self) {
        while let Ok((match_id, ok)) = self.answers.try_recv() {
            self.take(match_id, ok);
        }
    }

    fn take(&mut self, match_id: MatchId, ok: bool) {
        if let Some((held, stage)) = &mut self.of
            && *held == match_id
            && matches!(stage, Stage::Sending)
        {
            *stage = if ok { Stage::Sent } else { Stage::NotSent };
        }
    }

    /// What the Game over screen of `match_id` shows (section 22.6).
    pub fn status(&self, match_id: Option<MatchId>) -> MatchShare {
        match &self.of {
            Some((held, stage)) if Some(*held) == match_id => match stage {
                Stage::Asking(_) => MatchShare::Ask,
                Stage::Sending => MatchShare::Sending,
                Stage::Sent => MatchShare::Sent,
                Stage::NotSent => MatchShare::NotSent,
                Stage::Nothing => MatchShare::Nothing,
            },
            _ => MatchShare::Nothing,
        }
    }

    /// Waits for the answer of an upload that is on its way, for a test.
    #[cfg(test)]
    pub fn wait(&mut self) {
        if matches!(self.of, Some((_, Stage::Sending)))
            && let Ok((match_id, ok)) = self
                .answers
                .recv_timeout(std::time::Duration::from_secs(60))
        {
            self.take(match_id, ok);
        }
    }

    /// R22.6: sends the copy on a thread of its own, which nothing waits
    /// for; its answer comes back through [`Sharing::take_answers`].
    fn start(&mut self, copy: MatchFile, to: &Sending, log: &Arc<dyn LogSink>) {
        #[cfg(test)]
        {
            self.started += 1;
        }
        let match_id = copy.match_id;
        let bytes = encode_match_file(&copy);
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let (to, done) = (to.clone(), self.done.clone());
        let thread_log = Arc::clone(log);
        let spawned = thread::Builder::new()
            .name(THREAD_NAME.to_string())
            .spawn(move || {
                let ok = send(&bytes, match_id, &to, thread_log.as_ref());
                // The main thread may be gone at close: nothing waits then.
                let _ = done.send((match_id, ok));
            });
        if spawned.is_err() {
            tracing::warn!("a match was not sent: no thread");
            log.event(sent_event(match_id, size, false));
            let _ = self.done.send((match_id, false));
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

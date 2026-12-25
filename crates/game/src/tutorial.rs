//! The tutorial's match (SPECS.md section 10.17; UI26): a match against
//! the AI at Easy on the duel layout, started from the main menu with no
//! lobby shown, under a match ID that is the same every time.
//!
//! Nothing in `session`, `protocol` or `sim` knows the match is a tutorial.
//! `game` starts it with the commands a lobby against the AI takes, and
//! gives it its fixed match ID through the random source it handed the
//! session at start ([`Tutor`]): `session` draws a match ID as 16 bytes
//! from that source (R5.3), and for this one start it gets the constant.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use protocol::MatchId;
use protocol::message::MatchSettings;
use session::{Command, RandomSource, RememberedSettings};

/// The tutorial's match ID: the 16 bytes of the text `mgd-tutorial-001`.
/// With it the AI's plan of round 1 is the same every time on one game
/// version (R8.31).
pub const TUTORIAL_MATCH_ID: MatchId = MatchId(*b"mgd-tutorial-001");

/// The random source `game` hands the session: `inner`, except that while
/// it is armed the next draw of a match ID's 16 bytes gives
/// [`TUTORIAL_MATCH_ID`].
pub struct Tutor {
    inner: Box<dyn RandomSource>,
    armed: Arc<AtomicBool>,
}

/// Arms and disarms a [`Tutor`] from outside the session that owns it.
#[derive(Clone, Debug, Default)]
pub struct Arm(Arc<AtomicBool>);

impl Tutor {
    /// Wraps `inner`, and gives the handle that arms the wrapper.
    pub fn new(inner: Box<dyn RandomSource>) -> (Tutor, Arm) {
        let arm = Arm::default();
        let tutor = Tutor {
            inner,
            armed: Arc::clone(&arm.0),
        };
        (tutor, arm)
    }
}

impl RandomSource for Tutor {
    fn fill(&mut self, bytes: &mut [u8]) {
        if bytes.len() == TUTORIAL_MATCH_ID.0.len() && self.armed.swap(false, Ordering::Relaxed) {
            bytes.copy_from_slice(&TUTORIAL_MATCH_ID.0);
        } else {
            self.inner.fill(bytes);
        }
    }
}

impl Arm {
    /// The next match ID drawn is the tutorial's.
    pub fn arm(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// No draw is replaced any more: for a start the session refused.
    pub fn disarm(&self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

/// Section 10.17: the settings of the tutorial's match: those a lobby
/// against the AI starts with, but with reinforcement cards off, which no
/// step explains.
pub fn match_settings() -> MatchSettings {
    MatchSettings {
        cards: false,
        ..MatchSettings::against_ai_start()
    }
}

/// The commands that take a session from the main menu to the lobby the
/// tutorial's match starts from, with the local player ready: against the
/// AI at Easy, on the duel layout, with the settings a lobby against the
/// AI starts with (section 4.4: no walls, no draft, the build timer at No
/// limit), whatever the settings file remembers. `StartMatch` follows,
/// with the [`Arm`] armed.
pub fn lobby_commands(name: &str) -> [Command; 3] {
    let mut plain = RememberedSettings {
        ai_level: protocol::message::AiLevel::Easy,
        ..RememberedSettings::default()
    };
    if let Some(duel) = RememberedSettings::index(sim::LayoutId::Duel) {
        plain.against_ai[duel] = Some(match_settings());
    }
    [
        Command::Remember(Box::new(plain)),
        Command::PlayAgainstAi {
            name: name.to_string(),
        },
        Command::SetReady(true),
    ]
}

#[cfg(test)]
mod tests {
    use session::RandomSource;

    use super::{TUTORIAL_MATCH_ID, Tutor};
    use crate::random::test_support::Seeded;

    #[test]
    fn section_10_17_only_an_armed_draw_of_sixteen_bytes_is_the_tutorials_id() {
        let (mut tutor, arm) = Tutor::new(Box::new(Seeded::new(7)));
        let mut plain = Seeded::new(7);
        let mut drawn = [0u8; 16];
        let mut expected = [0u8; 16];

        tutor.fill(&mut drawn);
        plain.fill(&mut expected);
        assert_eq!(drawn, expected, "not armed: the source's own bytes");

        arm.arm();
        let mut nonce = [0u8; 32];
        let mut expected_nonce = [0u8; 32];
        tutor.fill(&mut nonce);
        plain.fill(&mut expected_nonce);
        assert_eq!(nonce, expected_nonce, "a draw of another length is left");

        tutor.fill(&mut drawn);
        assert_eq!(drawn, TUTORIAL_MATCH_ID.0);
        assert_eq!(&drawn, b"mgd-tutorial-001");

        tutor.fill(&mut drawn);
        plain.fill(&mut expected);
        assert_eq!(drawn, expected, "one draw only");

        arm.arm();
        arm.disarm();
        tutor.fill(&mut drawn);
        plain.fill(&mut expected);
        assert_eq!(drawn, expected, "disarmed");
    }
}

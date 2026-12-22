//! AC100 and AC101 for a match played from the lobby (SPECS.md sections
//! 13.3, 13.5 and 16.4, rule R19.2): the match file of a match whose AI
//! seats were given different levels in the lobby holds those levels, and
//! `mech-harness verify` makes each AI's plans again at its seat's level.

mod common;

use common::{verify, write_match_file};
use protocol::MatchFile;
use protocol::message::AiLevel;
use session::view::{PhaseView, Place};
use session::{Command, RandomSource, Session, SessionConfig};
use sim::{LayoutId, Slot};

/// SplitMix64, one value a byte: the same bytes on every run.
struct Seeded(u64);

impl RandomSource for Seeded {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut value = self.0;
            value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            *byte = (value ^ (value >> 31)).to_le_bytes()[0];
        }
    }
}

/// A session with no network and a clock the test moves.
struct Played {
    session: Session,
    now_ms: u64,
    files: Vec<MatchFile>,
}

impl Played {
    fn new(seed: u64) -> Played {
        let config = SessionConfig {
            game_version: env!("CARGO_PKG_VERSION").to_string(),
            corrupt_tick: None,
        };
        Played {
            session: Session::new(config, Box::new(Seeded(seed))),
            now_ms: 1_000,
            files: Vec::new(),
        }
    }

    fn step(&mut self, dt_ms: u64) {
        self.now_ms += dt_ms;
        let output = self.session.update(self.now_ms, Vec::new());
        self.files.extend(output.match_files);
    }

    fn ok(&mut self, command: Command) {
        let shown = format!("{command:?}");
        assert_eq!(self.session.command(command), Ok(()), "{shown}");
    }

    /// Whether the match shows a Result screen, and whether it is in a
    /// build phase.
    fn on_result_or_build(&self) -> (bool, bool) {
        match self.session.view().place {
            Place::Match(view) => (
                matches!(view.phase, PhaseView::Result(_)),
                matches!(view.phase, PhaseView::Build(_)),
            ),
            _ => panic!("not in a match"),
        }
    }

    /// The person, who buys nothing, locks in; the battle is fought; the
    /// person continues into the next build phase.
    fn round(&mut self) {
        assert!(self.on_result_or_build().1, "a build phase");
        self.ok(Command::LockIn);
        // At most 8 ticks an update (section 5.4, step 3).
        for _ in 0..3_000 {
            if self.on_result_or_build().0 {
                break;
            }
            self.step(250);
        }
        assert!(self.on_result_or_build().0, "the battle ended");
        self.ok(Command::Continue);
        self.step(16);
    }
}

/// The match file of `rounds` rounds against the AI on `layout`, started
/// from the lobby with the AI seats at `levels`, in seat order.
fn played_from_the_lobby(layout: LayoutId, levels: &[AiLevel], rounds: u32) -> MatchFile {
    let mut played = Played::new(63);
    played.step(0);
    played.ok(Command::PlayAgainstAi {
        name: "Player 1".to_string(),
    });
    played.ok(Command::SetLayout(layout));
    for (slot, &level) in (1u8..).zip(levels) {
        played.ok(Command::SetAiLevel {
            slot: Slot(slot),
            level,
        });
    }
    played.ok(Command::SetReady(true));
    played.ok(Command::StartMatch);
    played.step(16);
    for _ in 0..rounds {
        played.round();
    }
    played.files.last().expect("a match file").clone()
}

/// The `builder` of every seat of `file`, in seat order.
fn builders(file: &MatchFile) -> Vec<AiLevel> {
    file.seats.iter().map(|seat| seat.builder).collect()
}

/// A free-for-all against the AI at Easy, Medium and Hard, three rounds: in
/// rounds 2 and 3 Medium and Hard read boards (R19.5). The file holds each
/// seat's level and verifies.
#[test]
fn ac100_a_free_for_all_at_mixed_levels_from_the_lobby_verifies() {
    let levels = [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard];
    let file = played_from_the_lobby(LayoutId::Ffa4, &levels, 3);
    assert_eq!(file.rounds.len(), 3);
    assert_eq!(
        builders(&file),
        [
            AiLevel::Random,
            AiLevel::Easy,
            AiLevel::Medium,
            AiLevel::Hard
        ]
    );
    let path = write_match_file("lobby-levels-ffa.mgm", &file);
    let (status, _, stderr) = verify(&path);
    assert_eq!(status, Some(0), "{stderr}");
}

/// The same in a round robin, whose AI seats read the player their board
/// pairs them with (R19.5), and in a duel at Hard.
#[test]
fn ac100_a_round_robin_and_a_duel_from_the_lobby_verify() {
    let levels = [
        AiLevel::Hard,
        AiLevel::Easy,
        AiLevel::Medium,
        AiLevel::Hard,
        AiLevel::Medium,
        AiLevel::Easy,
        AiLevel::Hard,
    ];
    let file = played_from_the_lobby(LayoutId::Rr8, &levels, 2);
    assert_eq!(builders(&file)[1..], levels);
    let path = write_match_file("lobby-levels-rr.mgm", &file);
    let (status, _, stderr) = verify(&path);
    assert_eq!(status, Some(0), "{stderr}");

    let file = played_from_the_lobby(LayoutId::Duel, &[AiLevel::Hard], 2);
    assert_eq!(builders(&file), [AiLevel::Random, AiLevel::Hard]);
    let path = write_match_file("lobby-levels-duel.mgm", &file);
    let (status, _, stderr) = verify(&path);
    assert_eq!(status, Some(0), "{stderr}");
}

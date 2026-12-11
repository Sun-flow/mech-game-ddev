//! SPECS.md section 13.3, "Replaying in the game" (DV4), with the fault
//! injection of section 13.7.

use protocol::MatchFile;
use protocol::match_file::{AttemptStatus, MatchOutcome, encode_match_file};
use protocol::message::{AiBuilder, BattleSpeed};
use session::view::{Confirmation, MatchView, PhaseView, Place, PlayMode, ResultClock, View};
use session::{Command, Session, SessionConfig};
use sim::{Slot, TeamId};

use super::{Answer, RESULT_MS, Replay, read_match_file};
use crate::random::test_support::Seeded;

const VERSION: &str = "0.2.0";

/// A frame long enough for the most ticks a frame runs at any speed.
const LONG_FRAME_MS: u64 = 1_000;

/// The most frames a battle can take: 2,700 ticks at 8 a frame, and more.
const MOST_FRAMES: u32 = 1_000;

/// A match between two AI players, played by `session` as `mech-harness
/// play` plays one, until it is decided or has `rounds` rounds: its last
/// match file.
fn played(seed: u64, rounds: usize) -> MatchFile {
    let config = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(Seeded::new(seed)));
    session
        .start_ai_only_match([AiBuilder::Random, AiBuilder::CounterPicking])
        .expect("a session at the main menu");
    let mut now_ms = 0;
    for _ in 0..100_000 {
        let output = session.update(now_ms, Vec::new());
        now_ms += LONG_FRAME_MS;
        for file in output.match_files {
            if file.outcome != MatchOutcome::NotFinished || file.rounds.len() >= rounds {
                return file;
            }
        }
    }
    panic!("the match never wrote a match file");
}

fn in_match<'a>(view: &'a View<'a>) -> &'a MatchView<'a> {
    match &view.place {
        Place::Match(in_match) => in_match,
        _ => panic!("a replay is a match"),
    }
}

/// The phase on screen: "battle", "result" or "game over".
fn phase(replay: &Replay) -> &'static str {
    let view = replay.view().expect("a replay that is not broken");
    match &in_match(&view).phase {
        PhaseView::Battle(_) => "battle",
        PhaseView::Result(_) => "result",
        PhaseView::GameOver(_) => "game over",
        _ => "other",
    }
}

/// Runs long frames until the battle on screen is over.
fn watch_battle(replay: &mut Replay) {
    for _ in 0..MOST_FRAMES {
        if phase(replay) != "battle" {
            return;
        }
        replay.advance(LONG_FRAME_MS);
    }
    panic!("the battle never ended");
}

/// The round and attempt of the battle on screen, with its tick.
fn battle_on_screen(replay: &Replay) -> (u32, u8, u32) {
    let view = replay.view().expect("not broken");
    match &in_match(&view).phase {
        PhaseView::Battle(battle) => (battle.round, battle.attempt, battle.battle.tick),
        _ => panic!("not the Battle screen"),
    }
}

fn last_digest_tick_0(replay: &Replay) -> protocol::StateDigest {
    let view = replay.view().expect("not broken");
    let digest = in_match(&view).last_digest.expect("a digest");
    assert_eq!(digest.tick, 0);
    digest.digest
}

#[test]
fn section_13_3_a_file_that_cannot_be_read_or_is_of_another_version_is_refused() {
    let file = played(3, 1);
    let bytes = encode_match_file(&file);
    assert_eq!(read_match_file(&bytes, VERSION), Some(file.clone()));
    // "whose game_version is not this game's (its rules may differ)".
    assert_eq!(read_match_file(&bytes, "0.1.0"), None);
    // Bytes from a file are not trusted (R5.5): none of this panics.
    for cut in [0, 5, 12, bytes.len() / 2, bytes.len() - 1] {
        assert_eq!(
            read_match_file(&bytes[..cut], VERSION),
            None,
            "cut at {cut}"
        );
    }
    assert_eq!(read_match_file(b"not a match file at all", VERSION), None);
    assert_eq!(super::load(std::path::Path::new(""), VERSION), None);
}

/// DV4: every battle of the file, in order, one per round, ends with the
/// digest and tick the file recorded; the Result screen shows the round's
/// status from the file; Game over shows the file's outcome.
#[test]
fn section_13_3_the_replay_shows_every_battle_in_order_and_reproduces_it() {
    let file = played(5, 3);
    assert!(!file.rounds.is_empty());
    let mut replay = Replay::start(file.clone(), None);

    {
        let view = replay.view().expect("not broken");
        let shown = in_match(&view);
        assert_eq!(shown.mode, PlayMode::Replay);
        assert_eq!(shown.local_slot, Slot(0), "the view is that of slot 0");
        let names: Vec<&str> = shown.players.iter().map(|player| player.name).collect();
        assert_eq!(names, ["Player 1", "Player 2"]);
        assert_eq!(view.online.sync, None, "the sync line is hidden");
        assert!(!shown.escape.leaving_forfeits);
        assert_eq!(shown.match_id, file.match_id);
    }

    for file_round in &file.rounds {
        let Some(attempt) = file_round.attempts.last() else {
            continue;
        };
        assert_eq!(battle_on_screen(&replay).0, file_round.round);
        watch_battle(&mut replay);
        assert_eq!(phase(&replay), "result");
        let view = replay.view().expect("not broken");
        let shown = in_match(&view);
        let check = shown.last_round.expect("the round's status");
        assert_eq!(check.round, file_round.round);
        assert_eq!(check.status, attempt.status);
        assert_eq!(check.digest, attempt.digest, "DV4: the same final digest");
        let PhaseView::Result(result) = &shown.phase else {
            panic!("the Result screen");
        };
        assert_eq!(result.battle.tick, attempt.final_tick);
        // Against the AI a finished battle has the status "verified".
        assert_eq!(result.confirmation, Confirmation::Verified);
        assert_eq!(result.clock, ResultClock::Running { left_ms: RESULT_MS });
        drop(view);
        assert_eq!(replay.command(&Command::Continue), Answer::Stays);
    }

    assert_eq!(phase(&replay), "game over");
    let view = replay.view().expect("not broken");
    let PhaseView::GameOver(over) = &in_match(&view).phase else {
        panic!("Game over");
    };
    assert_eq!(over.end.outcome, file.outcome);
    assert_eq!(
        over.end.winner_team,
        (file.winner_team != 255).then_some(TeamId(file.winner_team))
    );
    assert_eq!(over.end.reason, file.reason);
    assert!(!over.rematch_available);
    assert_eq!(over.rounds.len(), file.rounds.len());
    drop(view);
    // Main menu, Game over's only button, sends Leave.
    assert_eq!(replay.command(&Command::Leave), Answer::Leaves);
}

/// "for 4 s or until Continue", and the escape menu pauses the replay.
#[test]
fn section_13_3_the_result_screen_lasts_4_seconds_and_pauses_with_the_menu() {
    let file = played(8, 2);
    assert!(file.rounds.len() >= 2 || file.outcome != MatchOutcome::NotFinished);
    let mut replay = Replay::start(file, None);
    watch_battle(&mut replay);
    assert_eq!(phase(&replay), "result");

    assert_eq!(replay.command(&Command::SetPaused(true)), Answer::Stays);
    replay.advance(10_000);
    assert_eq!(phase(&replay), "result", "paused: the countdown stops");
    replay.command(&Command::SetPaused(false));
    replay.advance(u64::from(RESULT_MS) - 1);
    assert_eq!(phase(&replay), "result");
    replay.advance(1);
    assert_ne!(phase(&replay), "result", "4 s are over");

    if phase(&replay) == "battle" {
        replay.command(&Command::SetPaused(true));
        assert_eq!(replay.advance(LONG_FRAME_MS).ticks, 0, "a paused battle");
        let paused = in_match(&replay.view().expect("not broken")).paused;
        assert!(paused);
    }
}

/// "The battle controls work as in a match, and the speed buttons act at
/// once": at most 8 ticks a frame.
#[test]
fn section_13_3_the_speed_buttons_act_at_once() {
    let mut replay = Replay::start(played(5, 1), None);
    assert_eq!(replay.advance(100).ticks, 3, "1x");
    replay.command(&Command::SetSpeed(BattleSpeed::X2));
    assert_eq!(replay.advance(100).ticks, 6, "2x");
    replay.command(&Command::SetSpeed(BattleSpeed::X4));
    assert_eq!(
        replay.advance(LONG_FRAME_MS).ticks,
        8,
        "the limit of a frame"
    );
    let view = replay.view().expect("not broken");
    let shown = in_match(&view);
    assert_eq!(shown.players[0].speed, BattleSpeed::X4);
    let PhaseView::Battle(battle) = &shown.phase else {
        panic!("the Battle screen");
    };
    assert_eq!(battle.speed_in_use, BattleSpeed::X4);
}

/// Section 13.7: the fault injection applies to replays: with TICK 0 the
/// tick-0 digest differs.
#[test]
fn section_13_7_a_replay_goes_through_the_fault_injection() {
    let file = played(5, 1);
    let clean = Replay::start(file.clone(), None);
    let faulty = Replay::start(file, Some(0));
    assert_eq!(battle_on_screen(&faulty).2, 0);
    assert_ne!(last_digest_tick_0(&clean), last_digest_tick_0(&faulty));
}

/// A file that decodes but cannot be replayed to the end: its rounds out of
/// order, or a layout that does not exist.
#[test]
fn section_13_3_a_file_whose_rounds_do_not_follow_is_broken() {
    let mut file = played(5, 1);
    file.rounds[0].round = 2;
    assert!(Replay::start(file.clone(), None).is_broken());
    assert!(Replay::start(file.clone(), None).view().is_none());

    file.rounds[0].round = 1;
    file.layout = 99;
    assert!(Replay::start(file, None).is_broken());
}

/// The attempt that counted is shown, or the last one; only a verified
/// attempt changes life points; a battle that never finished stops at the
/// tick it had reached and has no Result screen.
#[test]
fn section_13_3_which_attempt_is_shown_and_what_it_changes() {
    let file = played(5, 1);
    let first = file.rounds[0].attempts[0];

    // Attempt 0 not verified, attempt 1 verified: attempt 1 is shown.
    let mut replayed = file.clone();
    replayed.rounds[0].attempts = vec![
        protocol::match_file::FileAttempt {
            status: AttemptStatus::NotVerified,
            ..first
        },
        protocol::match_file::FileAttempt {
            attempt: 1,
            ..first
        },
    ];
    let replay = Replay::start(replayed, None);
    assert_eq!(battle_on_screen(&replay).1, 1);

    // Only attempt 0, not verified: shown, and no life points change.
    let mut not_verified = file.clone();
    not_verified.rounds[0].attempts[0].status = AttemptStatus::NotVerified;
    let mut replay = Replay::start(not_verified, None);
    watch_battle(&mut replay);
    let view = replay.view().expect("not broken");
    let PhaseView::Result(result) = &in_match(&view).phase else {
        panic!("the Result screen");
    };
    assert_eq!(result.confirmation, Confirmation::NotVerified);
    for change in result.lp {
        assert_eq!(change.before, change.after);
    }
    drop(view);

    // A battle that never finished, at tick 10.
    let mut unfinished = file;
    unfinished.rounds[0].attempts[0].status = AttemptStatus::NotFinished;
    unfinished.rounds[0].attempts[0].final_tick = 10;
    unfinished.rounds.truncate(1);
    let mut replay = Replay::start(unfinished, None);
    replay.command(&Command::SetSpeed(BattleSpeed::X4));
    replay.advance(LONG_FRAME_MS);
    assert_eq!(battle_on_screen(&replay).2, 8);
    replay.advance(LONG_FRAME_MS);
    assert_eq!(phase(&replay), "game over");
    let view = replay.view().expect("not broken");
    let PhaseView::GameOver(over) = &in_match(&view).phase else {
        panic!("Game over");
    };
    assert_eq!(over.rounds.len(), 1);
    assert_eq!(over.rounds[0].status, AttemptStatus::NotFinished);
    assert_eq!(over.rounds[0].outcome, None);
}

/// A round whose plans were not all valid has no battle (R7.11).
#[test]
fn section_13_3_a_round_with_an_invalid_plan_has_no_battle() {
    let mut file = played(5, 1);
    file.rounds.truncate(1);
    file.rounds[0].plans[0].plan = vec![0xFF; 3];
    let replay = Replay::start(file, None);
    assert_eq!(phase(&replay), "game over");
}

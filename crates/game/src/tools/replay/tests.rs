//! SPECS.md section 13.3, "Replaying in the game" (DV4), with the fault
//! injection of section 13.7.

use protocol::MatchFile;
use protocol::match_file::{AttemptStatus, MatchOutcome, encode_match_file};
use protocol::message::{AiLevel, BattleSpeed};
use session::view::{
    Confirmation, DamageRow, MatchView, PhaseView, Place, PlayMode, ResultClock, RoundStatistics,
    View,
};
use session::{Command, Session, SessionConfig};
use sim::{Slot, TeamId};

use super::{Answer, RESULT_MS, Replay, read_match_file};
use crate::random::test_support::Seeded;

mod leavers;
mod spending;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A frame long enough for the most ticks a frame runs at any speed.
const LONG_FRAME_MS: u64 = 1_000;

/// The most frames a battle can take: 5,400 ticks at 8 a frame, and more.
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
        .start_ai_only_match([AiLevel::Random, AiLevel::Hard])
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

/// A match between two AI players played by `session` until it is decided:
/// its last match file, and the match statistics its Game over screen shows
/// (UI11), which hold each counted round's "Damage this round" rows (UI10).
fn played_to_the_end(seed: u64) -> (MatchFile, Vec<RoundStatistics>) {
    let (file, statistics, _) = played_to_the_end_with_totals(seed);
    (file, statistics)
}

/// As [`played_to_the_end`], also with the live match's pack totals at Game
/// over, from which section 10.8 picks the best packs.
fn played_to_the_end_with_totals(
    seed: u64,
) -> (MatchFile, Vec<RoundStatistics>, Vec<sim::rules::PackTotals>) {
    let config = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(Seeded::new(seed)));
    session
        .start_ai_only_match([AiLevel::Random, AiLevel::Hard])
        .expect("a session at the main menu");
    let mut now_ms = 0;
    for _ in 0..100_000 {
        let output = session.update(now_ms, Vec::new());
        now_ms += LONG_FRAME_MS;
        let decided = output
            .match_files
            .into_iter()
            .find(|file| file.outcome != MatchOutcome::NotFinished);
        if let Some(file) = decided {
            let view = session.view();
            let PhaseView::GameOver(over) = &in_match(&view).phase else {
                panic!("a decided match is on Game over");
            };
            let totals = in_match(&view).state.pack_totals.clone();
            return (file, over.statistics.to_vec(), totals);
        }
    }
    panic!("the match was never decided");
}

/// The rows of the chart on the Result screen, or `None` when it shows no
/// chart.
fn chart_on_screen(replay: &Replay) -> Option<Vec<DamageRow>> {
    let view = replay.view().expect("not broken");
    let PhaseView::Result(result) = &in_match(&view).phase else {
        panic!("the Result screen");
    };
    result.damage.map(<[DamageRow]>::to_vec)
}

/// The match statistics on the Game over screen.
fn statistics_on_screen(replay: &Replay) -> Vec<RoundStatistics> {
    let view = replay.view().expect("not broken");
    let PhaseView::GameOver(over) = &in_match(&view).phase else {
        panic!("Game over");
    };
    over.statistics.to_vec()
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

/// Section 13.3 and A133: the players are named as the file names its
/// seats; an empty name reads "Player" and the slot number plus 1.
#[test]
fn section_13_3_the_replay_names_the_players_from_the_file() {
    let mut file = played(5, 1);
    file.seats[0].name = "Kestrel".to_string();
    file.seats[1].name = String::new();
    let replay = Replay::start(file, None);
    let view = replay.view().expect("not broken");
    let names: Vec<&str> = in_match(&view)
        .players
        .iter()
        .map(|player| player.name)
        .collect();
    assert_eq!(names, ["Kestrel", "Player 2"]);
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

/// "for 10 s or until Continue", and the escape menu pauses the replay.
#[test]
fn section_13_3_the_result_screen_lasts_10_seconds_and_pauses_with_the_menu() {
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
    assert_ne!(phase(&replay), "result", "10 s are over");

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
    let first = file.rounds[0].attempts[0].clone();

    // Attempt 0 not verified, attempt 1 verified: attempt 1 is shown.
    let mut replayed = file.clone();
    replayed.rounds[0].attempts = vec![
        protocol::match_file::FileAttempt {
            status: AttemptStatus::NotVerified,
            ..first.clone()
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

/// "Both show the same charts as a live match: the Result screen its
/// "Damage this round" chart (section 10.7) and Game over the match
/// statistics (section 10.8), which the replay works out from the battles
/// it plays" (Q223). The live match's statistics hold each counted round's
/// chart, so they are what both screens of the replay are compared with.
#[test]
fn section_13_3_a_replay_shows_the_charts_of_the_live_match() {
    let (file, live) = played_to_the_end(5);
    assert!(!live.is_empty(), "the match reached a battle");
    let mut replay = Replay::start(file, None);

    for entry in &live {
        assert_eq!(battle_on_screen(&replay).0, entry.round);
        watch_battle(&mut replay);
        let chart = chart_on_screen(&replay);
        // Against the AI every finished round counts, so each has a chart.
        assert!(entry.damage.is_some(), "round {}", entry.round);
        assert_eq!(chart, entry.damage, "round {}", entry.round);
        let rows = chart.expect("a chart");
        // UI10: a row for each kind each player fielded, the highest first.
        assert!(!rows.is_empty());
        assert!(
            rows.windows(2)
                .all(|pair| pair[0].total() >= pair[1].total())
        );
        replay.command(&Command::Continue);
    }

    assert_eq!(phase(&replay), "game over");
    assert_eq!(statistics_on_screen(&replay), live);
    // The comparison is not one of empty charts: damage was dealt.
    assert!(
        live.iter()
            .filter_map(|entry| entry.damage.as_ref())
            .flatten()
            .any(|row| row.total() > 0)
    );
}

/// "A round that did not count shows no chart and is a gap in the
/// statistics, as in a match" (Q223): not verified or not confirmed in the
/// file. Its army values, which follow from the plans, are those of the
/// live match (section 10.8).
#[test]
fn section_13_3_a_round_that_did_not_count_shows_no_chart_and_is_a_gap() {
    let (file, live) = played_to_the_end(5);
    assert!(live.len() >= 2, "a match of two rounds or more");
    for status in [AttemptStatus::NotVerified, AttemptStatus::NotConfirmed] {
        let mut file = file.clone();
        file.rounds[0].attempts[0].status = status;
        file.rounds.truncate(2);
        let mut replay = Replay::start(file, None);

        watch_battle(&mut replay);
        assert_eq!(chart_on_screen(&replay), None, "{status:?}");
        replay.command(&Command::Continue);
        watch_battle(&mut replay);
        assert!(chart_on_screen(&replay).is_some(), "round 2 counted");
        replay.command(&Command::Continue);

        let shown = statistics_on_screen(&replay);
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].round, live[0].round);
        assert_eq!(shown[0].damage, None, "a gap: {status:?}");
        assert_eq!(shown[0].players, live[0].players);
        assert_eq!(shown[1].round, live[1].round);
        assert!(shown[1].damage.is_some());
    }
}

/// An attempt with status 4 has no Result screen, so no chart; like the
/// round a live match ended in, it is a gap in the statistics. A round whose
/// plans were not all valid reached no battle and has no entry (section
/// 10.8: "one entry per round that reached a battle").
#[test]
fn section_13_3_a_battle_that_never_finished_is_a_gap_in_the_statistics() {
    let mut unfinished = played(5, 1);
    unfinished.rounds.truncate(1);
    let mut invalid = unfinished.clone();
    unfinished.rounds[0].attempts[0].status = AttemptStatus::NotFinished;
    unfinished.rounds[0].attempts[0].final_tick = 10;
    unfinished.rounds[0].attempts[0].digest = protocol::StateDigest([0; 16]);
    let mut replay = Replay::start(unfinished, None);
    watch_battle(&mut replay);
    assert_eq!(phase(&replay), "game over", "no Result screen (Q224)");
    let shown = statistics_on_screen(&replay);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].round, 1);
    assert_eq!(shown[0].damage, None);
    assert_eq!(shown[0].players.len(), 2);

    invalid.rounds[0].plans[0].plan = vec![0xFF; 3];
    let replay = Replay::start(invalid, None);
    assert_eq!(statistics_on_screen(&replay), []);
}

/// "A file that decodes but cannot be replayed to the end (its rounds out
/// of order, for example)": the replay "shows the battles it can replay",
/// and is broken only after them (Q225).
#[test]
fn section_13_3_a_file_that_breaks_later_shows_the_battles_before_the_break() {
    let mut file = played(5, 1);
    file.rounds.truncate(1);
    let mut out_of_order = file.rounds[0].clone();
    out_of_order.round = 3;
    file.rounds.push(out_of_order);
    let mut replay = Replay::start(file, None);
    assert!(!replay.is_broken());
    assert_eq!(battle_on_screen(&replay).0, 1);
    watch_battle(&mut replay);
    assert_eq!(phase(&replay), "result", "round 1 is shown whole");
    assert!(chart_on_screen(&replay).is_some());
    assert_eq!(replay.command(&Command::Continue), Answer::Stays);
    assert!(replay.is_broken());
    assert!(replay.view().is_none());
}

/// "A replay shows what a match shows" (A117): Game over's best packs of
/// the match (section 10.8) come from the pack totals of the rounds that
/// counted, so the replay keeps them as the live match does.
#[test]
fn section_13_3_a_replay_keeps_the_pack_totals_of_the_live_match() {
    let (file, _, live) = played_to_the_end_with_totals(5);
    assert!(!live.is_empty(), "the live match recorded pack totals");
    let mut replay = Replay::start(file, None);
    while phase(&replay) != "game over" {
        if phase(&replay) == "battle" {
            watch_battle(&mut replay);
        } else {
            replay.command(&Command::Continue);
        }
    }
    let view = replay.view().expect("not broken");
    assert_eq!(in_match(&view).state.pack_totals, live);
}

// ---------------------------------------------------------------------------
// Section 16.9, "Replaying in the game": the larger battles.
// ---------------------------------------------------------------------------

/// What Game over of a live match of AI seats showed, to compare a replay
/// of its file with.
struct LiveEnd {
    file: MatchFile,
    points: Vec<u32>,
    went_out: Vec<Option<session::view::WentOut>>,
    placings: Vec<protocol::event::Placing>,
    life_points: Vec<i32>,
    statistics: Vec<RoundStatistics>,
    rounds: Vec<session::view::RoundBoards>,
}

/// A match of AI seats on `layout`, played by `session` until it is
/// decided. The tests pass seeds whose match is a short one (A262).
fn larger_match_played_to_the_end(layout: sim::LayoutId, seed: u64) -> LiveEnd {
    let config = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(Seeded::new(seed)));
    session
        .start_ai_only_match_on(layout, [AiLevel::Random, AiLevel::Hard])
        .expect("a session at the main menu");
    let mut now_ms = 0;
    for _ in 0..100_000 {
        let output = session.update(now_ms, Vec::new());
        now_ms += LONG_FRAME_MS;
        let decided = output
            .match_files
            .into_iter()
            .find(|file| file.outcome != MatchOutcome::NotFinished);
        if let Some(file) = decided {
            let view = session.view();
            let shown = in_match(&view);
            let PhaseView::GameOver(over) = &shown.phase else {
                panic!("a decided match is on Game over");
            };
            return LiveEnd {
                file,
                points: shown.players.iter().map(|player| player.points).collect(),
                went_out: shown.players.iter().map(|player| player.went_out).collect(),
                placings: over.placings.to_vec(),
                life_points: shown.state.players.iter().map(|player| player.lp).collect(),
                statistics: over.statistics.to_vec(),
                rounds: shown
                    .round_robin
                    .as_ref()
                    .map(|robin| robin.rounds.to_vec())
                    .unwrap_or_default(),
            };
        }
    }
    panic!("the match was never decided");
}

/// Section 16.9: "A replay of a free-for-all shows the points it works out,
/// on the standings and the Result screen", and "Game over shows the
/// placings the file holds". The points are those the live match reached
/// (R16.3), and the file's battles are reproduced.
#[test]
fn section_16_9_a_replay_of_a_free_for_all_shows_its_points_and_placings() {
    let live = larger_match_played_to_the_end(sim::LayoutId::Ffa4, 5);
    let file = &live.file;
    let mut replay = Replay::start(file.clone(), None);
    {
        let view = replay.view().expect("not broken");
        let shown = in_match(&view);
        let names: Vec<&str> = shown.players.iter().map(|player| player.name).collect();
        assert_eq!(names, ["Player 1", "Player 2", "Player 3", "Player 4"]);
        assert!(shown.round_robin.is_none());
        assert!(shown.players.iter().all(|player| player.points == 0));
    }
    let mut standing = vec![0u32; 4];
    for file_round in &file.rounds {
        let attempt = file_round.attempts.last().expect("an attempt");
        assert_eq!(battle_on_screen(&replay).0, file_round.round);
        watch_battle(&mut replay);
        let view = replay.view().expect("not broken");
        let shown = in_match(&view);
        let check = shown.last_round.expect("the round's status");
        assert_eq!(check.digest, attempt.digest, "DV4: the same final digest");
        let PhaseView::Result(result) = &shown.phase else {
            panic!("the Result screen");
        };
        assert_eq!(result.battle.tick, attempt.final_tick);
        // R16.3: "no player has LP": the screen is shown points.
        assert!(result.lp.is_empty());
        let points = result.points.expect("the points of a free-for-all");
        assert_eq!(points.len(), 4);
        for (change, held) in points.iter().zip(&mut standing) {
            assert_eq!(change.before, *held);
            assert!(change.after >= change.before);
            *held = change.after;
        }
        let on_standings: Vec<u32> = shown.players.iter().map(|player| player.points).collect();
        assert_eq!(on_standings, standing);
        assert!(
            result.damage.is_some(),
            "a round that counted has its chart"
        );
        drop(view);
        assert_eq!(replay.command(&Command::Continue), Answer::Stays);
    }
    assert_eq!(phase(&replay), "game over");
    assert_eq!(standing, live.points, "the points of the live match");
    assert!(standing.iter().any(|points| *points >= 3_000));
    let view = replay.view().expect("not broken");
    let shown = in_match(&view);
    let PhaseView::GameOver(over) = &shown.phase else {
        panic!("Game over");
    };
    assert_eq!(over.placings, live.placings.as_slice());
    assert_eq!(over.placings.len(), 4);
    assert_eq!(over.end.outcome, file.outcome);
    assert_eq!(over.statistics, live.statistics.as_slice());
    // Nobody goes out on points (R16.3).
    assert!(shown.players.iter().all(|player| player.went_out.is_none()));
}

/// Sections 16.8 and 16.9: "A replay of a round robin shows every board,
/// with the tabs, from slot 0's view": the round-robin view is filled as a
/// live match fills it. "The board in view at the start of a battle is slot
/// 0's own, or board 1 when slot 0 is out"; every round's digest is the
/// file's (`mgd/round/1`); Game over shows the file's placings, who went
/// out on life points and when, and the Rounds panel of the live match.
#[test]
fn section_16_9_a_replay_of_a_round_robin_shows_every_board_and_the_placings() {
    let live = larger_match_played_to_the_end(sim::LayoutId::Rr8, 3);
    let file = &live.file;
    let mut replay = Replay::start(file.clone(), None);
    let mut slot_0_out = false;
    let mut copies = 0;
    for file_round in &file.rounds {
        let attempt = file_round.attempts.last().expect("an attempt");
        assert_eq!(battle_on_screen(&replay).0, file_round.round);
        {
            let view = replay.view().expect("not broken");
            let shown = in_match(&view);
            let robin = shown.round_robin.as_ref().expect("a round robin");
            assert_eq!(robin.boards.len(), robin.pairs.len());
            assert!(!robin.boards.is_empty());
            let in_view = robin.board_in_view.expect("a board in view");
            let own = robin
                .pairs
                .iter()
                .find(|pair| pair.seat0 == Slot(0) || (pair.seat1 == Slot(0) && !pair.copy));
            match own {
                Some(pair) if !slot_0_out => assert_eq!(in_view, pair.board),
                _ => assert_eq!(in_view, 1, "a player who is out starts on board 1"),
            }
            copies += robin.pairs.iter().filter(|pair| pair.copy).count();
            for (number, board) in (1u8..).zip(&robin.boards) {
                assert_eq!(board.pair.board, number);
                assert_eq!(board.battle.tick, 0);
                assert!(board.result.is_none());
            }
            // The match's view shows the board in view.
            let PhaseView::Battle(battle) = &shown.phase else {
                panic!("the Battle screen");
            };
            let board = &robin.boards[usize::from(in_view) - 1];
            assert_eq!(battle.battle, board.battle);
        }
        watch_battle(&mut replay);
        assert_eq!(phase(&replay), "result");
        let view = replay.view().expect("not broken");
        let shown = in_match(&view);
        let check = shown.last_round.expect("the round's status");
        assert_eq!(check.round, file_round.round);
        assert_eq!(check.digest, attempt.digest, "the round's digest");
        let robin = shown.round_robin.as_ref().expect("a round robin");
        let last_tick = robin
            .boards
            .iter()
            .map(|board| board.battle.tick)
            .max()
            .expect("a board");
        assert_eq!(last_tick, attempt.final_tick);
        assert!(robin.boards.iter().all(|board| board.result.is_some()));
        assert!(robin.boards.iter().all(|board| board.damage.is_some()));
        let PhaseView::Result(result) = &shown.phase else {
            panic!("the Result screen");
        };
        assert_eq!(result.lp.len(), 8);
        assert!(result.points.is_none());
        let in_view = usize::from(robin.board_in_view.expect("a board in view")) - 1;
        assert_eq!(Some(result.result), robin.boards[in_view].result);
        slot_0_out = shown.state.player(Slot(0)).is_none_or(|player| player.out);
        drop(view);
        assert_eq!(replay.command(&Command::Continue), Answer::Stays);
    }
    assert!(copies > 0, "a player went out and another fought a copy");

    assert_eq!(phase(&replay), "game over");
    let view = replay.view().expect("not broken");
    let shown = in_match(&view);
    let PhaseView::GameOver(over) = &shown.phase else {
        panic!("Game over");
    };
    assert_eq!(over.placings, live.placings.as_slice());
    assert_eq!(over.placings.len(), 8);
    assert_eq!(over.end.outcome, file.outcome);
    assert_eq!(over.statistics, live.statistics.as_slice());
    let went_out: Vec<_> = shown.players.iter().map(|player| player.went_out).collect();
    assert_eq!(
        went_out, live.went_out,
        "AI seats go out on life points only"
    );
    assert_eq!(went_out.iter().filter(|out| out.is_none()).count(), 1);
    let life_points: Vec<i32> = shown.state.players.iter().map(|player| player.lp).collect();
    assert_eq!(life_points, live.life_points);
    let robin = shown.round_robin.as_ref().expect("a round robin");
    assert_eq!(robin.rounds, live.rounds.as_slice());
    assert!(robin.boards.is_empty());
}

/// Section 16.9: of how a player went out a replay shows "the player of
/// the file's `out_slot`, with the last round of the file", on Game over.
#[test]
fn section_16_9_game_over_names_the_player_the_file_says_surrendered() {
    use protocol::match_file::{FileEndReason, OutReason};
    use session::view::{OutHow, WentOut};

    let mut file = played(5, 2);
    file.outcome = MatchOutcome::Won;
    file.winner_team = 0;
    file.reason = FileEndReason::Surrender;
    file.out_slot = 1;
    file.out_reason = OutReason::None;
    let rounds = file.rounds.len() as u32;
    let mut replay = Replay::start(file, None);
    let out_of = |replay: &Replay| {
        let view = replay.view().expect("not broken");
        let outs: Vec<Option<WentOut>> = in_match(&view)
            .players
            .iter()
            .map(|player| player.went_out)
            .collect();
        outs
    };
    assert_eq!(out_of(&replay), [None, None], "nobody is out yet");
    while phase(&replay) != "game over" {
        watch_battle(&mut replay);
        replay.command(&Command::Continue);
    }
    assert_eq!(
        out_of(&replay),
        [
            None,
            Some(WentOut {
                round: rounds,
                how: OutHow::Surrender
            })
        ]
    );
}

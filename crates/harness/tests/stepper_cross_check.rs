//! `mech-harness run` against `session`'s stepper (SPECS.md section 13.3,
//! "One stepper"): the harness rebuilds a match from its file with its own
//! code, "so that `run` and `verify` are a second opinion", and the game's
//! replay and the mismatch report's re-run with the stepper. "A test puts
//! the same match files, of each mode, through both and compares what they
//! give": here every line `run` prints before its `end` line is made again
//! from what the stepper gives, for a duel, a free-for-all and a round
//! robin, and the two readings of a file must agree.

mod api {
    pub use session::*;
}
mod common;
#[path = "../../session/tests/support/mod.rs"]
mod support;

use common::{
    battle_of, duel_file, fight, file_plan, file_plan_bytes, harness, round_1_plan, round_2_plan,
    state_after_round_1_plans, stdout_of, temp_path, write_match_file,
};
use protocol::event::PairingBoard;
use protocol::hash::{round_digest, to_hex};
use protocol::match_file::{AttemptStatus, FileAttempt, FileRound, decode_match_file};
use protocol::{MatchFile, StateDigest};
use session::replay::{BattleRun, Stepper, stop_tick};
use sim::rules::{RoundOutcome, RoundResult, apply_plan, apply_round_result, begin_round};
use sim::{BattleState, LayoutId, Slot, UnitKind};

/// The words of a result as `run` prints them: the outcome and the
/// winning team (section 13.5).
fn outcome_and_winner(result: &RoundResult) -> String {
    let outcome = match result.outcome {
        RoundOutcome::Win => "win",
        RoundOutcome::Draw => "draw",
        RoundOutcome::Timeout => "timeout",
    };
    let winner = result
        .winner_team
        .map_or_else(|| "-".to_string(), |team| team.0.to_string());
    format!("{outcome} {winner}")
}

/// Runs `run` to its end, or to the tick an attempt that never finished
/// had reached, and gives its `digest` lines: one at each tick of R6.28,
/// each ending in `board`, which is empty or a space and the board's number
/// (sections 13.5 and 16.9).
fn digest_lines(
    run: &mut BattleRun,
    held: &FileAttempt,
    round: u32,
    board: &str,
    bytes: &mut Vec<u8>,
) -> String {
    let mut lines = String::new();
    run.run_to(stop_tick(held), |run| {
        if run.digest_due() {
            lines += &format!(
                "digest {round} {} {} {}{board}\n",
                held.attempt,
                run.battle().tick,
                to_hex(&run.digest(bytes).0)
            );
        }
    });
    lines
}

/// The lines of `mech-harness run` for `file` without the `end` line, made
/// from the stepper: `forfeit` for each plan that is not valid, `pairs` for
/// each board of a round robin's round, `digest` at each tick of R6.28 of
/// each attempt, and for each attempt that finished its `result` with the
/// life points or points after it, or in a round robin each board's
/// `result` and the `round` line (sections 13.5 and 16.9). Every attempt
/// that finished must also end as the file records.
fn lines_of_the_stepper(file: &MatchFile) -> String {
    let mut lines = String::new();
    let mut stepper = Stepper::start(file, None).expect("a known layout");
    let round_robin = stepper.state().layout == LayoutId::Rr8;
    for slot in stepper.ban_forfeits() {
        lines += &format!("forfeit 0 {} invalid_plan\n", slot.0);
    }
    let mut bytes = Vec::new();
    for file_round in &file.rounds {
        let begun = stepper.begin_round(file_round).expect("rounds in order");
        let round = begun.round;
        for slot in &begun.forfeits {
            lines += &format!("forfeit {round} {} invalid_plan\n", slot.0);
        }
        for pair in &begun.pairs {
            let kind = if pair.copy { "copy" } else { "pair" };
            lines += &format!(
                "pairs {round} {} {} {} {kind}\n",
                pair.board, pair.seat0.0, pair.seat1.0
            );
        }
        for held in &file_round.attempts {
            let attempt = held.attempt;
            let finished = held.status != AttemptStatus::NotFinished;
            if round_robin {
                let Some(mut boards) = stepper.boards(&begun, held) else {
                    break;
                };
                let digests: Vec<String> = boards
                    .iter_mut()
                    .map(|board| {
                        let number = format!(" {}", board.pair.board);
                        digest_lines(&mut board.run, held, round, &number, &mut bytes)
                    })
                    .collect();
                if !finished {
                    lines += &digests.concat();
                    continue;
                }
                let ended: Vec<(PairingBoard, &BattleState)> = boards
                    .iter()
                    .map(|board| (board.pair, board.run.battle()))
                    .collect();
                let counted = stepper.count_boards(held.status, &ended);
                for ((pair, _), (digests, result)) in
                    ended.iter().zip(digests.iter().zip(&counted.results))
                {
                    lines += digests;
                    lines += &format!(
                        "result {round} {attempt} {} {}\n",
                        outcome_and_winner(result),
                        pair.board
                    );
                }
                // Section 16.9: "the tick on which the last board ended, the
                // round's digest as the match file holds it, and every
                // player's life points after the round in slot order".
                let finals: Vec<StateDigest> = boards
                    .iter()
                    .map(|board| board.run.digest(&mut bytes))
                    .collect();
                let tick = ended.iter().map(|(_, battle)| battle.tick).max();
                let digest = round_digest(&finals);
                assert_eq!(tick, Some(held.final_tick), "round {round}");
                assert_eq!(digest, held.digest, "round {round}");
                let lp: String = counted
                    .lp
                    .iter()
                    .map(|change| format!(" {}", change.after))
                    .collect();
                lines += &format!(
                    "round {round} {attempt} {} {}{lp}\n",
                    held.final_tick,
                    to_hex(&digest.0)
                );
            } else {
                let Some(mut run) = stepper.battle(&begun, held) else {
                    break;
                };
                lines += &digest_lines(&mut run, held, round, "", &mut bytes);
                if !finished {
                    continue;
                }
                assert_eq!(run.battle().tick, held.final_tick, "round {round}");
                assert_eq!(run.digest(&mut bytes), held.digest, "round {round}");
                let counted = stepper.count(held.status, run.battle());
                // A free-for-all's line holds points where a duel's holds
                // life points (section 16.9).
                let after: String = match &counted.points {
                    Some(points) => points
                        .iter()
                        .map(|change| format!(" {}", change.after))
                        .collect(),
                    None => counted
                        .lp
                        .iter()
                        .map(|change| format!(" {}", change.after))
                        .collect(),
                };
                lines += &format!(
                    "result {round} {attempt} {}{after}\n",
                    outcome_and_winner(&counted.result)
                );
            }
        }
    }
    lines
}

/// What `run` prints for the file at `path`, without its last line, which
/// is read from field 9 of the file and not rebuilt.
fn lines_of_the_harness(path: &str) -> String {
    let printed = stdout_of(&["run", path]);
    let mut lines = common::lines(&printed);
    let end = lines.pop().expect("an end line");
    assert!(end.starts_with("end "), "{end}");
    lines.concat()
}

/// A match of AI seats on `layout`, played by `mech-harness play` until it
/// is decided or has `rounds` rounds: the path of its file, and the file.
fn played(name: &str, layout: &str, seed: u64, rounds: u32) -> (String, MatchFile) {
    let path = temp_path(name);
    let _ = std::fs::remove_file(&path);
    let out = path.to_string_lossy().into_owned();
    let played = harness(&[
        "play",
        "--layout",
        layout,
        "--seed",
        &seed.to_string(),
        "--rounds",
        &rounds.to_string(),
        "--builder",
        "random",
        "--builder",
        "counter",
        "--out",
        &out,
    ]);
    assert_eq!(played.status.code(), Some(0));
    let bytes = std::fs::read(&path).expect("the match file was written");
    (out, decode_match_file(&bytes).expect("a match file"))
}

/// The match file of `name`, a match in which a person left mid-round and
/// the match went on, as client 0 wrote it, played here on the in-memory
/// transport with the table of `session`'s tests (A144), and its path.
fn fixture(name: &str) -> (String, MatchFile) {
    let table = match name {
        "leaver-ffa" => support::leavers::free_for_all_with_a_leaver(),
        "leaver-rr" => support::leavers::round_robin_with_leavers(),
        other => panic!("no match {other}"),
    };
    let file = support::leavers::live_end(&table).file;
    (
        write_match_file(&format!("stepper-{name}.mgm"), &file),
        file,
    )
}

/// A duel between two AI seats played by `mech-harness play`: every
/// round's plans, its battles and the life points after each are the same
/// from the harness's replay and from the stepper.
#[test]
fn section_13_3_the_harness_and_the_stepper_rebuild_a_played_duel_alike() {
    let (path, file) = played("stepper-duel", "duel", 11, 4);
    assert!(file.rounds.len() > 1);
    let from_the_stepper = lines_of_the_stepper(&file);
    assert_eq!(lines_of_the_harness(&path), from_the_stepper);
    assert!(from_the_stepper.lines().count() > 8);
    assert!(from_the_stepper.contains("\nresult 1 0 "));
}

/// Three rounds of a free-for-all of four AI seats: the points after each
/// round (R16.3) are the same from both.
#[test]
fn section_16_9_the_harness_and_the_stepper_rebuild_a_played_free_for_all_alike() {
    let (path, file) = played("stepper-ffa", "ffa-4", 7, 3);
    assert_eq!(file.layout, LayoutId::Ffa4 as u8);
    assert_eq!(file.rounds.len(), 3);
    let from_the_stepper = lines_of_the_stepper(&file);
    assert_eq!(lines_of_the_harness(&path), from_the_stepper);
    // The last result line holds four numbers, and somebody has points.
    let last = from_the_stepper
        .lines()
        .rfind(|line| line.starts_with("result 3 0 "))
        .expect("a result line of round 3");
    let points: Vec<u32> = last
        .split(' ')
        .skip(5)
        .map(|points| points.parse().expect("a number"))
        .collect();
    assert_eq!(points.len(), 4, "{last}");
    assert!(points.iter().any(|points| *points > 0), "{last}");
}

/// Three rounds of a round robin of eight AI seats: each round's pairs,
/// every board's digests and result, and the life points after each round
/// (R16.8) are the same from both. The round robin of the next test has a
/// round with a bye (R16.5).
#[test]
fn section_16_9_the_harness_and_the_stepper_rebuild_a_played_round_robin_alike() {
    let (path, file) = played("stepper-rr", "rr-8", 7, 3);
    assert_eq!(file.layout, LayoutId::Rr8 as u8);
    assert_eq!(file.rounds.len(), 3);
    let from_the_stepper = lines_of_the_stepper(&file);
    assert_eq!(lines_of_the_harness(&path), from_the_stepper);
    assert!(from_the_stepper.contains("\npairs 1 4 "));
    assert!(from_the_stepper.contains("\nresult 3 0 "));
    assert!(from_the_stepper.contains("\nround 3 0 "));
}

/// Section 16.9: a replay "uses what the file records, so that it matches
/// the live match also when a player went out mid-round". The files of the
/// two matches with leavers, a free-for-all with a round fought again and
/// a round robin with a bye, give the same lines from both.
#[test]
fn section_16_9_the_harness_and_the_stepper_agree_on_the_matches_with_leavers() {
    for name in ["leaver-ffa", "leaver-rr"] {
        let (path, file) = fixture(name);
        let has_someone_out = file
            .rounds
            .iter()
            .flat_map(|round| &round.attempts)
            .any(|attempt| !attempt.out.is_empty());
        assert!(has_someone_out, "{name}");
        let from_the_stepper = lines_of_the_stepper(&file);
        assert_eq!(lines_of_the_harness(&path), from_the_stepper, "{name}");
        assert!(from_the_stepper.contains("\nresult 1 "), "{name}");
        let has_a_bye = from_the_stepper.contains(" copy\n");
        assert_eq!(has_a_bye, name == "leaver-rr", "{name}");
    }
}

/// A file made by hand with what a played match between AI seats does not
/// hold: an attempt that was not verified before the one that counted
/// (R7.12), a round whose battle never finished (section 13.5), and in
/// another file a plan that is not valid (R7.11).
#[test]
fn section_13_3_the_harness_and_the_stepper_agree_on_attempts_that_did_not_count() {
    let mut state = state_after_round_1_plans();
    let first = fight(battle_of(&state, 1, 0));
    let second = fight(battle_of(&state, 1, 1));
    apply_round_result(&mut state, &second.result);
    begin_round(&mut state);
    for slot in 0..2 {
        apply_plan(&mut state, Slot(slot), &round_2_plan(slot)).expect("the plan is valid");
    }
    let third = fight(battle_of(&state, 2, 0));
    assert!(third.final_tick() > 45);
    let round_1 = FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan(1, 1, &round_1_plan(1)),
        ],
        pairs: Vec::new(),
        attempts: vec![
            first.attempt(0, AttemptStatus::NotVerified),
            second.attempt(1, AttemptStatus::Verified),
        ],
    };
    let round_2 = FileRound {
        round: 2,
        plans: vec![
            file_plan(0, 2, &round_2_plan(0)),
            file_plan(1, 2, &round_2_plan(1)),
        ],
        pairs: Vec::new(),
        attempts: vec![FileAttempt {
            attempt: 0,
            final_tick: 45,
            // "An attempt that is not finished has 16 zero bytes as its
            // digest" (section 13.3, field 8).
            digest: StateDigest([0; 16]),
            status: AttemptStatus::NotFinished,
            out: Vec::new(),
        }],
    };
    let file = duel_file(vec![round_1, round_2]);
    let path = write_match_file("stepper-attempts", &file);
    let from_the_stepper = lines_of_the_stepper(&file);
    assert_eq!(lines_of_the_harness(&path), from_the_stepper);
    // Round 2 stops at tick 45: digests at 0 and 30, and no result line.
    assert!(from_the_stepper.contains("digest 2 0 30 "));
    assert!(!from_the_stepper.contains("digest 2 0 60 "));
    assert!(!from_the_stepper.contains("result 2 "));
    assert_eq!(from_the_stepper.matches("result 1 ").count(), 2);

    // Slot 1 places a kind that does not exist.
    let mut bad = round_1_plan(1);
    bad.packs[0].kind = 200;
    assert_ne!(bad.packs[0].kind, UnitKind::Chaff as u8);
    let forfeited = duel_file(vec![FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan_bytes(1, 1, protocol::plan::encode_round_plan(&bad)),
        ],
        pairs: Vec::new(),
        attempts: Vec::new(),
    }]);
    let path = write_match_file("stepper-forfeit", &forfeited);
    let from_the_stepper = lines_of_the_stepper(&forfeited);
    assert_eq!(from_the_stepper, "forfeit 1 1 invalid_plan\n");
    assert_eq!(lines_of_the_harness(&path), from_the_stepper);
}

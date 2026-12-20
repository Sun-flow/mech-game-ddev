//! `run` and `verify` on the match file of a match in which a person left
//! mid-round and the match went on (SPECS.md section 16.9, A134): "A replay
//! of a match file ... uses what the file records, so that it matches the
//! live match also when a player went out mid-round."
//!
//! The matches are played here by sessions on the in-memory transport, with
//! the table of `session`'s own tests (A144); the file is the one client 0
//! wrote at Game over.

mod api {
    pub use session::*;
}
mod common;
#[path = "../../session/tests/support/mod.rs"]
mod support;

use common::{harness, lines_of, stdout_of, verify, write_match_file};
use protocol::hash::to_hex;
use protocol::match_file::{FileEndReason, NOBODY, OutReason};
use protocol::plan::decode_round_plan;

use support::leavers::{
    LiveEnd, free_for_all_with_a_leaver, round_robin_with_an_offender, round_robin_with_leavers,
};

/// The live end of the match `name`: `leaver-ffa`, a free-for-all with a
/// round fought again, `leaver-rr`, a round robin with a bye, or
/// `offender-rr`, a round robin with a plan that is not valid.
fn live_end(name: &str) -> LiveEnd {
    let table = match name {
        "leaver-ffa" => free_for_all_with_a_leaver(),
        "leaver-rr" => round_robin_with_leavers(),
        "offender-rr" => round_robin_with_an_offender(),
        other => panic!("no match {other}"),
    };
    support::leavers::live_end(&table)
}

/// Section 16.9: "Before a replay creates an attempt's battle ..., it puts
/// out every player of that attempt's `out` who is not out yet". Slot 1
/// surrendered during attempt 0 of round 1, which was then fought again
/// without their Sniper: `verify` finds no difference, and the points `run`
/// prints are those of the match (R16.3).
#[test]
fn section_16_9_a_free_for_all_with_a_leaver_verifies_and_gives_the_live_points() {
    let live = live_end("leaver-ffa");
    let path = write_match_file("leaver-ffa.mgm", &live.file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);

    let results = lines_of(&printed, "result");
    // Round 1 twice, round 2 once: `result ROUND ATTEMPT OUTCOME WINNER
    // POINTS...`.
    let heads: Vec<&[&str]> = results.iter().map(|words| &words[1..3]).collect();
    assert_eq!(heads, [["1", "0"], ["1", "1"], ["2", "0"]]);
    let points_after = |words: &Vec<&str>| -> Vec<u32> {
        words[5..]
            .iter()
            .map(|points| points.parse().expect("a number"))
            .collect()
    };
    // The attempt that was not verified gave no points.
    assert_eq!(points_after(&results[0]), [0, 0, 0, 0]);
    assert_eq!(points_after(&results[1]), [100, 0, 0, 0]);
    assert_eq!(points_after(&results[2]), live.points);
    assert_eq!(printed.lines().last(), Some("end win 0 surrender"));
}

/// Section 13.5, `xp`: "Every player's packs are listed, also those of a
/// player who is out." Slot 1 of the free-for-all above placed its packs in
/// round 1 and surrendered during that round's first attempt: the lines of
/// round 1, fought again without them, and of round 2 still hold each of
/// their packs, at level 1 with the experience they had, none.
#[test]
fn section_13_5_xp_lists_the_packs_of_a_player_who_is_out() {
    let live = live_end("leaver-ffa");
    assert!(live.out.contains(&1), "slot 1 is out");
    let path = write_match_file("leaver-ffa-xp.mgm", &live.file);
    let text = stdout_of(&["xp", &path]);
    let lines = lines_of(&text, "xp");
    let placed: Vec<String> = live.file.rounds[0]
        .plans
        .iter()
        .filter(|plan| plan.slot == 1)
        .flat_map(|plan| decode_round_plan(&plan.plan).expect("a plan").packs)
        .map(|pack| pack.first_unit_id.0.to_string())
        .collect();
    assert!(!placed.is_empty(), "slot 1 placed a pack before it left");
    for round in ["1", "2"] {
        let of_slot_1: Vec<&Vec<&str>> = lines
            .iter()
            .filter(|line| line[1] == round && line[2] == "1")
            .collect();
        let packs: Vec<&str> = of_slot_1.iter().map(|line| line[3]).collect();
        assert_eq!(packs, placed, "round {round}");
        for line in of_slot_1 {
            // LEVEL and XP: out before a round counted, it earned nothing.
            assert_eq!(line[5..7], ["1", "0"], "{line:?}");
        }
    }
    // Round 1 is listed once, though it was fought twice: only its second
    // attempt counted.
    let rounds: Vec<&str> = lines.iter().map(|line| line[1]).collect();
    let mut once = rounds.clone();
    once.dedup();
    assert_eq!(once, ["1", "2"]);
}

/// Section 16.9: "A round robin's pairs are those of the round's `pairs`; a
/// replay works none out." Slot 5 went out in Build 2 after the pairs were
/// worked out, and slot 2 during the battle of round 3: `verify` finds no
/// difference, the `pairs` lines are the file's, every `round` line is the
/// file's attempt, and the last one holds the life points of the match.
#[test]
fn section_16_9_a_round_robin_with_leavers_verifies_and_gives_the_live_life_points() {
    let live = live_end("leaver-rr");
    let file = &live.file;
    let path = write_match_file("leaver-rr.mgm", file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);

    let expected_pairs: Vec<Vec<String>> = file
        .rounds
        .iter()
        .flat_map(|round| {
            round.pairs.iter().map(|pair| {
                vec![
                    "pairs".to_string(),
                    round.round.to_string(),
                    pair.board.to_string(),
                    pair.seat0.to_string(),
                    pair.seat1.to_string(),
                    if pair.copy { "copy" } else { "pair" }.to_string(),
                ]
            })
        })
        .collect();
    assert_eq!(lines_of(&printed, "pairs"), expected_pairs);

    let rounds = lines_of(&printed, "round");
    assert_eq!(rounds.len(), file.rounds.len());
    for (words, round) in rounds.iter().zip(&file.rounds) {
        let attempt = &round.attempts[0];
        assert_eq!(
            words[1..5],
            [
                round.round.to_string(),
                "0".to_string(),
                attempt.final_tick.to_string(),
                to_hex(&attempt.digest.0),
            ]
        );
    }
    let last: Vec<i32> = rounds.last().expect("a round")[5..]
        .iter()
        .map(|lp| lp.parse().expect("a number"))
        .collect();
    assert_eq!(last, live.life_points);
    assert_eq!(printed.lines().last(), Some("end win 0 surrender"));
}

/// Section 16.9: "Where the file's reason is `lp`, the replayed life points
/// are judged with the players of `out_at_end` out." The file of the round
/// robin above is changed by hand to say what a match says in which the
/// last players left were put out by the last round's life points: reason
/// `lp`, nobody named. With `out_at_end` as the match wrote it, only slot 0
/// is left and `verify` agrees; without the players who surrendered, the
/// replayed life points leave several teams in and decide nothing, and the
/// players the replay has out (slots 2 and 5) are missing from the file.
#[test]
fn section_16_9_verify_judges_life_points_with_the_players_out_at_the_end() {
    let mut file = live_end("leaver-rr").file;
    file.reason = FileEndReason::LifePoints;
    file.out_slot = NOBODY;
    file.out_reason = OutReason::None;
    let path = write_match_file("leaver-rr-lp.mgm", &file);
    let (status, _, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));

    file.out_at_end.clear();
    let path = write_match_file("leaver-rr-lp-nobody-out.mgm", &file);
    let (status, _, errors) = verify(&path);
    assert_eq!(status, Some(1));
    assert_eq!(
        errors,
        "difference: the replay has slot 2 out at the end, but the file's out_at_end does not list it\n\
         difference: the replay has slot 5 out at the end, but the file's out_at_end does not list it\n\
         difference: the file says the match was decided on life points, but the replayed life points give no decision\n"
    );
}

/// Section 16.9: "A file whose round of a round robin has an attempt and
/// no pairs cannot be replayed to the end (13.3)": `run` prints the lines
/// of the rounds before it, then the sentence, and exits with status 1.
#[test]
fn section_16_9_a_round_robin_round_without_pairs_cannot_be_replayed() {
    let mut file = live_end("leaver-rr").file;
    let whole = stdout_of(&["run", &write_match_file("leaver-rr-whole.mgm", &file)]);
    file.rounds[1].pairs.clear();
    let path = write_match_file("leaver-rr-no-pairs.mgm", &file);
    let output = harness(&["run", &path]);
    assert_eq!(output.status.code(), Some(1));
    let printed = String::from_utf8(output.stdout).expect("text");
    let round_1: String = whole
        .lines()
        .take_while(|line| line.split(' ').nth(1) == Some("1"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(!round_1.is_empty());
    assert_eq!(printed, round_1);
    assert_eq!(
        String::from_utf8(output.stderr).expect("text"),
        format!("{}\n", common::CANNOT_READ)
    );
}

/// Section 13.5 and 16.9 (A176): "A round with a plan that is not valid has
/// its `forfeit` and `pairs` lines, and then the attempts the file holds
/// for it, fought without that player (R7.11)." The player in slot 7
/// revealed a plan that does not decode in round 1 of a round robin, and
/// the round was fought by the seven who were left: `verify` finds no
/// difference, and the life points `run` prints are those of the match.
#[test]
fn r7_11_a_round_robin_fought_without_the_player_of_an_invalid_plan_verifies() {
    let live = live_end("offender-rr");
    let file = &live.file;
    let path = write_match_file("offender-rr.mgm", file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);

    assert_eq!(
        lines_of(&printed, "forfeit"),
        [["forfeit", "1", "7", "invalid_plan"]]
    );
    // The forfeit comes before the round's pairs and its battles.
    let order: Vec<&str> = printed
        .lines()
        .filter_map(|line| line.split(' ').next())
        .filter(|word| ["forfeit", "pairs", "round"].contains(word))
        .collect();
    assert_eq!(
        order[..6],
        ["forfeit", "pairs", "pairs", "pairs", "pairs", "round"]
    );
    let rounds = lines_of(&printed, "round");
    assert_eq!(rounds.len(), 2);
    for (words, round) in rounds.iter().zip(&file.rounds) {
        let attempt = &round.attempts[0];
        assert_eq!(
            words[1..5],
            [
                round.round.to_string(),
                "0".to_string(),
                attempt.final_tick.to_string(),
                to_hex(&attempt.digest.0),
            ]
        );
    }
    let last: Vec<i32> = rounds.last().expect("a round")[5..]
        .iter()
        .map(|lp| lp.parse().expect("a number"))
        .collect();
    assert_eq!(last, live.life_points);
    assert_eq!(printed.lines().last(), Some("end win 0 surrender"));
}

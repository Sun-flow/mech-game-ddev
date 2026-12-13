//! `run` and `verify` on the match file of a match in which a person left
//! mid-round and the match went on (SPECS.md section 16.9, A134): "A replay
//! of a match file ... uses what the file records, so that it matches the
//! live match also when a player went out mid-round."
//!
//! The matches were played by sessions on the in-memory transport, with the
//! table of `session`'s own tests; the harness has no transport (section
//! 5.1), so their files are read from `tests/fixtures/`, each the file client
//! 0 wrote at Game over, with the live match's life points and points beside
//! it. `session`'s test `section_16_9_the_harness_fixtures_are_the_live_matches`
//! keeps them those of the live matches.

mod common;

use common::{harness, stdout_of, write_match_file};
use protocol::MatchFile;
use protocol::hash::to_hex;
use protocol::match_file::{FileEndReason, NOBODY, OutReason, decode_match_file};

/// A match's file and the live match's numbers, in slot order.
struct LiveEnd {
    file: MatchFile,
    life_points: Vec<i32>,
    points: Vec<u32>,
}

/// The fixture `name`: `name.mgm` and `name.txt` in `tests/fixtures/`.
fn live_end(name: &str) -> LiveEnd {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let bytes = std::fs::read(dir.join(format!("{name}.mgm"))).expect("the fixture");
    let file = decode_match_file(&bytes).expect("a match file");
    let numbers = std::fs::read_to_string(dir.join(format!("{name}.txt"))).expect("the fixture");
    let line = |word: &str| -> Vec<String> {
        numbers
            .lines()
            .find_map(|line| line.strip_prefix(word))
            .expect("the line")
            .split_whitespace()
            .map(str::to_string)
            .collect()
    };
    LiveEnd {
        file,
        life_points: line("lp ")
            .iter()
            .map(|n| n.parse().expect("a number"))
            .collect(),
        points: line("points ")
            .iter()
            .map(|n| n.parse().expect("a number"))
            .collect(),
    }
}

/// `verify FILE`: its status, standard output and error stream.
fn verify(path: &str) -> (Option<i32>, String, String) {
    let output = harness(&["verify", path]);
    (
        output.status.code(),
        String::from_utf8(output.stdout).expect("text"),
        String::from_utf8(output.stderr).expect("text"),
    )
}

/// The lines of `text` whose first word is `word`, each split into words.
fn lines_of<'a>(text: &'a str, word: &str) -> Vec<Vec<&'a str>> {
    text.lines()
        .map(|line| line.split(' ').collect::<Vec<_>>())
        .filter(|words| words.first() == Some(&word))
        .collect()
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

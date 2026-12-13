//! `mech-harness play --layout`, and `run` and `verify` on the match files
//! of the larger battles (SPECS.md section 16.9): "`mech-harness play` takes
//! `--layout ffa-4` or `--layout rr-8`, and `run` and `verify` replay both
//! modes."
//!
//! The files are those `play` writes: the match flow of `session` played
//! them, so a `verify` with no difference says the replay reaches what the
//! match did, digest for digest.

mod common;

use common::{fight, harness, stdout_of, temp_path, write_match_file};
use protocol::MatchFile;
use protocol::hash::{round_seed, to_hex};
use protocol::match_file::{
    AttemptStatus, FileEndReason, FileSeat, MatchOutcome, NOBODY, decode_match_file,
};
use protocol::message::{AiBuilder, SeatKind};
use protocol::plan::decode_round_plan;
use protocol::{Nonce, StateDigest};
use sim::data::pack;
use sim::rules::{apply_plan, begin_round, new_match};
use sim::state::create_battle;
use sim::{LayoutId, Slot, UnitKind, WallLayoutId};

/// Runs `play` with `--layout`, slot 0's builder `random` and slot 1's
/// `counter`, and answers the path of its file and the file.
fn played(name: &str, layout: &str, seed: u64, rounds: u32) -> (String, MatchFile) {
    let path = temp_path(name);
    let _ = std::fs::remove_file(&path);
    let out = path.to_string_lossy().into_owned();
    let output = harness(&[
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
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stdout.is_empty(),
        "play prints nothing when it works"
    );
    let bytes = std::fs::read(&path).expect("the match file was written");
    (out, decode_match_file(&bytes).expect("a match file"))
}

/// The seats `play` gives a layout: "Every seat of the layout is an AI ...
/// the seats with an even slot use A and those with an odd slot B".
fn ai_seats(count: u8) -> Vec<FileSeat> {
    (0..count)
        .map(|slot| FileSeat {
            slot,
            team: slot,
            kind: SeatKind::Ai,
            colour: slot + 1,
            name: String::new(),
            builder: if slot % 2 == 0 {
                AiBuilder::Random
            } else {
                AiBuilder::CounterPicking
            },
        })
        .collect()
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

/// Section 16.9: "`--layout` is given at most once, and without it the
/// layout is `duel`"; a layout no match is played on is not understood.
#[test]
fn section_16_9_play_takes_one_layout_and_the_duel_without_it() {
    let args = |extra: &[&str], out: &str| {
        let mut args = vec![
            "play",
            "--seed",
            "5",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
        ];
        args.extend_from_slice(extra);
        args.extend_from_slice(&["--out", out]);
        args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>()
    };
    let run = |extra: &[&str], name: &str| {
        let path = temp_path(name);
        let _ = std::fs::remove_file(&path);
        let args = args(extra, &path.to_string_lossy());
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        (harness(&args).status.code(), std::fs::read(&path).ok())
    };
    let (status, plain) = run(&[], "layout-none");
    assert_eq!(status, Some(0));
    let (status, duel) = run(&["--layout", "duel"], "layout-duel");
    assert_eq!(status, Some(0));
    assert!(plain.is_some());
    assert_eq!(plain, duel);
    for extra in [
        &["--layout", "test-8"][..],
        &["--layout", "ffa"],
        &["--layout", "ffa-4", "--layout", "ffa-4"],
        &["--layout"],
    ] {
        let (status, file) = run(extra, "layout-refused");
        assert_eq!(status, Some(2), "{extra:?}");
        assert!(file.is_none(), "{extra:?}");
    }
}

/// Section 16.9, `run` on a free-for-all, with R16.3: a match of four AI
/// seats played until a player reaches 3,000 points replays with no
/// difference; its `result` lines hold "every player's points after the
/// round, in slot order", and round 1's are those of R16.3 worked out here
/// with `sim` alone.
#[test]
fn section_16_9_a_free_for_all_is_played_to_its_end_and_replays_the_same() {
    let (path, file) = played("ffa-full", "ffa-4", 7, 60);
    assert_eq!(file.layout, LayoutId::Ffa4 as u8);
    assert_eq!(file.seats, ai_seats(4));
    assert_eq!(file.reason, FileEndReason::LifePoints, "decided on points");
    assert!(matches!(
        file.outcome,
        MatchOutcome::Won | MatchOutcome::Draw
    ));
    assert_eq!(file.placings.len(), 4);

    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);

    let results = lines_of(&printed, "result");
    assert_eq!(results.len(), file.rounds.len());
    let mut before = [0u32; 4];
    for (words, round) in results.iter().zip(&file.rounds) {
        assert_eq!(words.len(), 9, "{words:?}");
        assert_eq!(words[1], round.round.to_string());
        let after: Vec<u32> = words[5..]
            .iter()
            .map(|word| word.parse().expect("points"))
            .collect();
        for (after, before) in after.iter().zip(&mut before) {
            assert!(*after >= *before, "points are only gained");
            *before = *after;
        }
    }
    // R16.3: "if any player has 3,000 points or more, the player with the
    // most points wins the match", and no earlier round reached 3,000.
    let most = *before.iter().max().expect("four players");
    assert!(most >= 3_000);
    let leaders: Vec<usize> = (0..4).filter(|slot| before[*slot] == most).collect();
    if file.outcome == MatchOutcome::Won {
        assert_eq!(leaders, [usize::from(file.winner_team)]);
        assert_eq!(
            printed.lines().last(),
            Some(format!("end win {} lp", file.winner_team).as_str())
        );
    } else {
        assert!(leaders.len() > 1);
        assert_eq!(file.winner_team, NOBODY);
        assert_eq!(printed.lines().last(), Some("end draw - lp"));
    }
    let earlier = &results[results.len() - 2];
    assert!(
        earlier[5..]
            .iter()
            .all(|word| word.parse::<u32>().expect("points") < 3_000)
    );

    // Round 1 by hand: the plans applied in slot order, the battle of the
    // round seed, and each player's living units at their unit values.
    let mut state = new_match(LayoutId::Ffa4, WallLayoutId(file.walls_in_use));
    begin_round(&mut state);
    let round = &file.rounds[0];
    let mut nonces: Vec<Nonce> = Vec::new();
    for revealed in &round.plans {
        let plan = decode_round_plan(&revealed.plan).expect("a plan");
        apply_plan(&mut state, Slot(revealed.slot), &plan).expect("a valid plan");
        nonces.push(revealed.nonce);
    }
    let fought = fight(create_battle(
        &state,
        round_seed(&file.match_id, 1, 0, &nonces),
    ));
    let points: Vec<String> = (0..4u8)
        .map(|slot| {
            fought
                .battle
                .units
                .iter()
                .filter(|unit| unit.alive && unit.owner == Slot(slot))
                .map(|unit| {
                    let kind = if unit.id.is_spawned() {
                        UnitKind::Chaff
                    } else {
                        unit.kind
                    };
                    pack(kind).unit_value
                })
                .sum::<u32>()
                .to_string()
        })
        .collect();
    assert_eq!(results[0][5..], points);
    assert_eq!(round.attempts[0].final_tick, fought.final_tick());
    assert_eq!(round.attempts[0].digest, fought.final_digest());

    // "`verify` checks that the replayed points decide the match as the
    // file says": another winner is a difference.
    let mut other = file.clone();
    other.outcome = MatchOutcome::Won;
    other.winner_team = (leaders[0] as u8 + 1) % 4;
    let path = write_match_file("ffa-other-winner", &other);
    let (status, _, errors) = verify(&path);
    assert_eq!(status, Some(1));
    assert!(
        errors.contains("difference: the file says the match was decided on points"),
        "{errors}"
    );
}

/// Section 16.9, `run` on a round robin: a match of eight AI seats played
/// until one is left replays with no difference: the pairs, the copies once
/// a player is out, every board, and the round's digest as the file holds
/// it (`mgd/round/1`).
#[test]
fn section_16_9_a_round_robin_is_played_to_its_end_and_replays_the_same() {
    let (path, file) = played("rr-full", "rr-8", 7, 60);
    assert_eq!(file.layout, LayoutId::Rr8 as u8);
    assert_eq!(file.seats, ai_seats(8));
    assert_eq!(file.outcome, MatchOutcome::Won);
    assert_eq!(file.reason, FileEndReason::LifePoints);
    assert_eq!(file.placings.len(), 8);

    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);
    assert_eq!(
        printed.lines().last(),
        Some(format!("end win {} lp", file.winner_team).as_str())
    );

    let pairs = lines_of(&printed, "pairs");
    let digests = lines_of(&printed, "digest");
    let results = lines_of(&printed, "result");
    let rounds = lines_of(&printed, "round");
    assert_eq!(rounds.len(), file.rounds.len());
    let mut out: Vec<bool> = vec![false; 8];
    let mut copies = 0;
    for (words, round) in rounds.iter().zip(&file.rounds) {
        // `round ROUND ATTEMPT TICK HEX LP...`: the file's attempt.
        let attempt = round.attempts[0].clone();
        assert_eq!(attempt.status, AttemptStatus::Verified);
        assert_eq!(words.len(), 13, "{words:?}");
        assert_eq!(
            words[1..5],
            [
                round.round.to_string(),
                "0".to_string(),
                attempt.final_tick.to_string(),
                to_hex(&attempt.digest.0),
            ]
        );

        // `pairs ROUND BOARD SEAT0 SEAT1 KIND`: boards 1, 2, ... hold
        // every player who is in once as a real player; with an odd
        // number of them one fights a copy on the last board (R16.5).
        let number = round.round.to_string();
        let of_round: Vec<&Vec<&str>> = pairs.iter().filter(|w| w[1] == number).collect();
        let players_in = out.iter().filter(|out| !**out).count();
        assert_eq!(of_round.len(), players_in.div_ceil(2), "round {number}");
        let mut real: Vec<usize> = Vec::new();
        for (index, words) in of_round.iter().enumerate() {
            assert_eq!(words.len(), 6);
            assert_eq!(words[2], (index + 1).to_string());
            let seat0: usize = words[3].parse().expect("a slot");
            let seat1: usize = words[4].parse().expect("a slot");
            real.push(seat0);
            match words[5] {
                "pair" => {
                    assert!(seat0 < seat1, "the lower slot takes board seat 0");
                    real.push(seat1);
                }
                "copy" => {
                    copies += 1;
                    assert_eq!(index + 1, of_round.len(), "the copy is the last board");
                    assert!(!out[seat1] && seat1 != seat0);
                }
                other => panic!("{other}"),
            }
        }
        real.sort_unstable();
        let expected: Vec<usize> = (0..8).filter(|slot| !out[*slot]).collect();
        assert_eq!(real, expected, "round {number}");
        assert_eq!(of_round.iter().any(|w| w[5] == "copy"), players_in % 2 == 1);

        // One `result ROUND ATTEMPT OUTCOME WINNER_TEAM BOARD` per board,
        // and each board's digests from tick 0.
        let boards: Vec<&str> = results
            .iter()
            .filter(|w| w[1] == number)
            .map(|w| {
                assert_eq!(w.len(), 6);
                w[5]
            })
            .collect();
        let expected: Vec<String> = (1..=of_round.len()).map(|b| b.to_string()).collect();
        assert_eq!(boards, expected);
        for board in &expected {
            let ticks: Vec<&str> = digests
                .iter()
                .filter(|w| w[1] == number && w.len() == 6 && w[5] == board)
                .map(|w| w[3])
                .collect();
            assert_eq!(ticks.first(), Some(&"0"));
            assert!(ticks.len() >= 2);
        }

        for (slot, lp) in words[5..].iter().enumerate() {
            out[slot] = lp.parse::<i32>().expect("life points") <= 0;
        }
    }
    assert!(digests.iter().all(|w| w.len() == 6));
    assert!(copies > 0, "a player went out and another fought a copy");
    // R8.30: the last team with a player in wins.
    let left: Vec<usize> = (0..8).filter(|slot| !out[*slot]).collect();
    assert_eq!(left, [usize::from(file.winner_team)]);

    // A round digest that is not the boards' is a difference.
    let mut other = file.clone();
    other.rounds[1].attempts[0].digest = StateDigest([0x5A; 16]);
    let path = write_match_file("rr-other-digest", &other);
    let (status, same_lines, errors) = verify(&path);
    assert_eq!(status, Some(1));
    assert_eq!(same_lines, printed, "verify prints what run prints");
    assert!(
        errors.starts_with("difference: round 2 attempt 0: the replay ends at tick"),
        "{errors}"
    );
    assert_eq!(errors.lines().count(), 1);
}

/// Section 13.5: "Run twice, or on two machines, the output must be
/// byte-for-byte identical", and so is the file `play` writes.
#[test]
fn section_16_9_play_and_run_give_the_same_bytes_twice() {
    for (layout, name) in [("ffa-4", "ffa"), ("rr-8", "rr")] {
        let (first_path, first) = played(&format!("{name}-twice-a"), layout, 11, 2);
        let (second_path, second) = played(&format!("{name}-twice-b"), layout, 11, 2);
        assert_eq!(first, second, "{layout}");
        assert_eq!(first.rounds.len(), 2);
        let (_, other_seed) = played(&format!("{name}-twice-c"), layout, 12, 1);
        assert_ne!(first.match_id, other_seed.match_id);
        let run = harness(&["run", &first_path]);
        let again = harness(&["run", &second_path]);
        assert_eq!(run.status.code(), Some(0));
        assert!(!run.stdout.is_empty());
        assert_eq!(run.stdout, again.stdout, "{layout}");
    }
}

/// Section 16.9: "An attempt with `status` 4 has every board run to the
/// tick the file records, or to its end if that comes first, and gets
/// `digest` lines and no `result` or `round` line."
#[test]
fn section_16_9_an_unfinished_attempt_of_a_round_robin_stops_at_its_tick() {
    let (_, mut file) = played("rr-unfinished-source", "rr-8", 11, 2);
    assert_eq!(file.outcome, MatchOutcome::NotFinished);
    let attempt = &mut file.rounds[1].attempts[0];
    attempt.status = AttemptStatus::NotFinished;
    attempt.final_tick = 45;
    attempt.digest = StateDigest([0; 16]);
    let path = write_match_file("rr-unfinished", &file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "", "an attempt with status 4 is not compared");
    assert_eq!(status, Some(0));
    assert_eq!(printed.lines().last(), Some("end unfinished - -"));
    let digests = lines_of(&printed, "digest");
    for board in ["1", "2", "3", "4"] {
        let ticks: Vec<&str> = digests
            .iter()
            .filter(|w| w[1] == "2" && w[5] == board)
            .map(|w| w[3])
            .collect();
        // The ticks of R6.28 up to tick 45, as for a duel: the stopped
        // state is no final state and has no line of its own.
        assert_eq!(ticks, ["0", "30"], "board {board}");
    }
    assert_eq!(lines_of(&printed, "pairs").len(), 8);
    assert_eq!(lines_of(&printed, "result").len(), 4, "round 1's boards");
    assert_eq!(lines_of(&printed, "round").len(), 1);
}

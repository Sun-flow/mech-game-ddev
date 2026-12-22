//! `mech-harness play --seed N --rounds R --builder A --builder B --out FILE`
//! (SPECS.md section 13.5): "plays an offline match between two AI players
//! on the `duel` layout, walls random, without draft/ban, until it is
//! decided or R rounds were played, and writes its match file."

mod common;

use common::{VERSION, fresh_path, harness, seat, temp_path, usage_of};
use protocol::hash::random_wall_layout;
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, NOBODY, decode_match_file};
use protocol::message::{AiLevel, MatchSettings, SeatKind};
use protocol::plan::decode_round_plan;
use protocol::{MatchFile, MatchId, Nonce};
use sim::data::pack;
use sim::{LayoutId, Rng, UnitKind};

/// Runs `play` and answers the status and the file it wrote, if any.
fn play(name: &str, seed: &str, rounds: &str, a: &str, b: &str) -> (Option<i32>, Option<Vec<u8>>) {
    let out = fresh_path(name);
    let output = harness(&[
        "play",
        "--seed",
        seed,
        "--rounds",
        rounds,
        "--builder",
        a,
        "--builder",
        b,
        "--out",
        &out,
    ]);
    assert!(
        output.stdout.is_empty() || output.status.code() == Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.code(), std::fs::read(&out).ok())
}

/// A match that must be played: its file, read back.
fn played(name: &str, seed: u64, rounds: u32, a: &str, b: &str) -> (String, MatchFile) {
    let (status, bytes) = play(name, &seed.to_string(), &rounds.to_string(), a, b);
    assert_eq!(status, Some(0));
    let bytes = bytes.expect("the match file was written");
    let file = decode_match_file(&bytes).expect("the match file can be read");
    (temp_path(name).to_string_lossy().into_owned(), file)
}

/// Section 13.5: "the random source handed to `session` is a generator of
/// section 6.4 seeded with N, giving each of its values as 8 bytes,
/// little-endian".
fn random_bytes(seed: u64, count: usize) -> Vec<u8> {
    let mut rng = Rng::from_seed(seed);
    let mut bytes = Vec::new();
    while bytes.len() < count {
        bytes.extend_from_slice(&rng.next_u64().to_le_bytes());
    }
    bytes.truncate(count);
    bytes
}

/// "`session` draws the match ID first (16 bytes), then in each round the
/// nonces in slot order (32 bytes each)."
#[test]
fn section_13_5_play_writes_the_match_file_of_two_ai_seats() {
    let (_, file) = played("play-two-rounds", 42, 2, "easy", "hard");
    let drawn = random_bytes(42, 16 + 2 * 64);
    let mut id = [0; 16];
    id.copy_from_slice(&drawn[..16]);
    let id = MatchId(id);

    assert_eq!(file.game_version, VERSION);
    assert_eq!(file.match_id, id);
    assert_eq!(file.layout, 0, "duel");
    // "Walls random, without draft/ban".
    assert_eq!(
        file.settings,
        MatchSettings {
            walls: 6,
            draft_ban: false,
            ..MatchSettings::against_ai_start()
        }
    );
    assert_eq!(file.walls_in_use, random_wall_layout(LayoutId::Duel, &id).0);
    let seat = |slot: u8, builder| seat(slot, SeatKind::Ai, builder);
    // Section 13.3, field 6: each seat's level, slot 0's A and slot 1's B.
    assert_eq!(
        file.seats,
        vec![seat(0, AiLevel::Easy), seat(1, AiLevel::Hard)]
    );
    assert!(file.bans.is_empty());

    // "Until it is decided or R rounds were played."
    let decided = file.outcome != MatchOutcome::NotFinished;
    if decided {
        assert!(file.rounds.len() <= 2);
    } else {
        assert_eq!(file.rounds.len(), 2);
    }
    for (index, round) in file.rounds.iter().enumerate() {
        assert_eq!(round.round, index as u32 + 1);
        let slots: Vec<u8> = round.plans.iter().map(|plan| plan.slot).collect();
        assert_eq!(slots, [0, 1]);
        for (slot, plan) in round.plans.iter().enumerate() {
            let from = 16 + 64 * index + 32 * slot;
            let mut nonce = [0; 32];
            nonce.copy_from_slice(&drawn[from..from + 32]);
            assert_eq!(
                plan.nonce,
                Nonce(nonce),
                "round {} slot {slot}",
                round.round
            );
        }
        // "In a file written by `mech-harness play`, a finished battle has
        // `status` 1."
        assert_eq!(round.attempts.len(), 1);
        assert_eq!(round.attempts[0].attempt, 0);
        assert_eq!(round.attempts[0].status, AttemptStatus::Verified);
    }
}

/// The file `play` writes replays as it was recorded: `verify` passes, and
/// `run` prints a result line for each round.
#[test]
fn section_13_5_the_file_play_writes_verifies() {
    let (path, file) = played("play-verify", 3, 2, "hard", "random");
    assert_eq!(file.seats[0].builder, AiLevel::Hard);
    assert_eq!(file.seats[1].builder, AiLevel::Random);
    let output = harness(&["verify", &path]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    let results = text
        .lines()
        .filter(|line| line.starts_with("result "))
        .count();
    assert_eq!(results, file.rounds.len());
    assert!(text.ends_with("end unfinished - -\n") || file.outcome != MatchOutcome::NotFinished);
}

/// Section 13.5: `--builder` takes `random`, `easy`, `medium` and `hard`,
/// the levels of R19.1; the file holds each seat's level, and a replay
/// makes each AI's plans again at that level, with the opponent it reads
/// (R19.5; section 13.3).
#[test]
fn section_13_5_play_takes_every_level_and_its_file_verifies() {
    let levels = [
        ("random", AiLevel::Random),
        ("easy", AiLevel::Easy),
        ("medium", AiLevel::Medium),
        ("hard", AiLevel::Hard),
    ];
    for (index, (name, level)) in levels.iter().enumerate() {
        let (other_name, other) = levels[(index + 1) % levels.len()];
        let (path, file) = played(&format!("play-level-{name}"), 9, 6, name, other_name);
        assert_eq!(
            file.seats,
            vec![seat(0, SeatKind::Ai, *level), seat(1, SeatKind::Ai, other)]
        );
        let output = harness(&["verify", &path]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// Played until it is decided: the outcome is a win on life points or a
/// draw with both out, and `verify` passes.
#[test]
fn section_13_5_play_runs_until_the_match_is_decided() {
    let (path, file) = played("play-decided", 1, 1_000, "random", "random");
    // R8.30: a team left with a player is the winner on life points; with
    // none left it is a draw, "both out".
    assert!(
        matches!(
            (file.outcome, file.reason),
            (MatchOutcome::Won, FileEndReason::LifePoints)
                | (MatchOutcome::Draw, FileEndReason::BothOut)
        ),
        "{:?} {:?}",
        file.outcome,
        file.reason
    );
    assert_eq!(file.out_slot, NOBODY);
    assert!(file.rounds.len() < 1_000);
    let output = harness(&["verify", &path]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// "Everything follows from N": the same seed writes the same bytes, and
/// another seed another match.
#[test]
fn section_13_5_everything_follows_from_the_seed() {
    let first = play("play-same-1", "77", "1", "random", "medium");
    let second = play("play-same-2", "77", "1", "random", "medium");
    assert_eq!(first.0, Some(0));
    assert!(first.1.is_some());
    assert_eq!(first.1, second.1);
    let other = play("play-other", "78", "1", "random", "medium");
    assert_eq!(other.0, Some(0));
    let read = |bytes: Option<Vec<u8>>| {
        decode_match_file(&bytes.expect("written"))
            .expect("readable")
            .match_id
    };
    assert_ne!(read(first.1), read(other.1));
}

/// Section 13.1: "2, after a usage text, for arguments they do not
/// understand", and nothing is written.
#[test]
fn section_13_1_play_with_arguments_it_does_not_understand_gives_status_2() {
    let out = temp_path("play-not-written").to_string_lossy().into_owned();
    let _ = std::fs::remove_file(&out);
    let o = out.as_str();
    let cases: Vec<Vec<&str>> = vec![
        vec!["play"],
        // A missing option.
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
        ],
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--out",
            o,
        ],
        vec![
            "play",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
        ],
        vec![
            "play",
            "--seed",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
        ],
        // A value missing at the end.
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
        ],
        // A builder that is none of `random`, `easy`, `medium` and `hard`.
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "clever",
            "--out",
            o,
        ],
        // The counter-picking builder was removed with its name (R19.2).
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "counter",
            "--out",
            o,
        ],
        // Numbers that are not.
        vec![
            "play",
            "--seed",
            "x",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
        ],
        vec![
            "play",
            "--seed",
            "-1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
        ],
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "0",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
        ],
        // An option given twice, a third builder, an unknown option.
        vec![
            "play",
            "--seed",
            "1",
            "--seed",
            "2",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
        ],
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
        ],
        vec![
            "play",
            "--seed",
            "1",
            "--rounds",
            "1",
            "--builder",
            "random",
            "--builder",
            "random",
            "--out",
            o,
            "--fast",
        ],
    ];
    for args in cases {
        let usage = usage_of(&args);
        assert!(
            usage.contains(
                "mech-harness play --seed N --rounds R --builder A --builder B --out FILE"
            ),
            "{usage}"
        );
        assert!(!std::path::Path::new(&out).exists(), "{args:?}");
    }
}

/// The options may come in any order; the first `--builder` is slot 0's.
#[test]
fn section_13_5_play_takes_its_options_in_any_order() {
    let path = temp_path("play-any-order");
    let _ = std::fs::remove_file(&path);
    let out = path.to_string_lossy().into_owned();
    let output = harness(&[
        "play",
        "--out",
        &out,
        "--builder",
        "hard",
        "--rounds",
        "1",
        "--seed",
        "5",
        "--builder",
        "random",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let file = decode_match_file(&std::fs::read(&path).expect("written")).expect("readable");
    assert_eq!(file.seats[0].builder, AiLevel::Hard);
    assert_eq!(file.seats[1].builder, AiLevel::Random);
}

/// Section 13.1: status 1 when the file cannot be written.
#[test]
fn section_13_1_play_gives_status_1_when_the_file_cannot_be_written() {
    let out = temp_path("play-no-such-folder")
        .join("match.mgm")
        .to_string_lossy()
        .into_owned();
    let output = harness(&[
        "play",
        "--seed",
        "1",
        "--rounds",
        "1",
        "--builder",
        "random",
        "--builder",
        "random",
        "--out",
        &out,
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty());
}

/// `play` with `--starting-gold GOLD`, or without the option: its status
/// and the file it wrote.
fn play_with_starting_gold(name: &str, gold: Option<&str>) -> (Option<i32>, Option<MatchFile>) {
    let out = fresh_path(name);
    let mut args = vec![
        "play",
        "--seed",
        "5",
        "--rounds",
        "1",
        "--builder",
        "random",
        "--builder",
        "medium",
        "--out",
        &out,
    ];
    if let Some(gold) = gold {
        args.extend(["--starting-gold", gold]);
    }
    let output = harness(&args);
    let file = std::fs::read(&out)
        .ok()
        .map(|bytes| decode_match_file(&bytes).expect("the match file can be read"));
    (output.status.code(), file)
}

/// The gold the plans of round 1 spend, in slot order: each pack's cost
/// (section 12.2) and each tech's price, 200 + 200 for each tech already in
/// the plan for that kind (R8.22). A round 1 plan buys no level.
fn round_1_spending(file: &MatchFile) -> Vec<u32> {
    file.rounds[0]
        .plans
        .iter()
        .map(|revealed| {
            let plan = decode_round_plan(&revealed.plan).expect("a plan");
            assert!(plan.levels.is_empty());
            let packs: u32 = plan
                .packs
                .iter()
                .map(|bought| {
                    let kind = UnitKind::ALL[usize::from(bought.kind)];
                    pack(kind).cost
                })
                .sum();
            let techs: u32 = (0..plan.techs.len())
                .map(|index| {
                    let kind = plan.techs[index].kind;
                    let owned = plan.techs[..index]
                        .iter()
                        .filter(|tech| tech.kind == kind)
                        .count();
                    200 + 200 * u32::try_from(owned).expect("few")
                })
                .sum();
            packs + techs
        })
        .collect()
}

/// Section 13.5: "`--starting-gold G` sets the Starting gold setting
/// (R17.13) to 0, 100 or 200; without it the setting is 100"; the match is
/// played with it and its file verifies. AC93: "With Starting gold at 100,
/// every client gives each player 300 gold in round 1": the plans of round
/// 1 were accepted, a player spent all of the 300, and none more; at 0 it
/// is 200 and at 200 it is 400 (R8.20).
#[test]
fn section_13_5_play_takes_the_starting_gold() {
    for (gold, expected) in [
        (None, 100),
        (Some("0"), 0),
        (Some("100"), 100),
        (Some("200"), 200),
    ] {
        let name = format!("play-starting-gold-{expected}-{}", gold.is_some());
        let (status, file) = play_with_starting_gold(&name, gold);
        assert_eq!(status, Some(0), "{gold:?}");
        let file = file.expect("the match file was written");
        assert_eq!(file.settings.starting_gold, expected, "{gold:?}");
        let spent = round_1_spending(&file);
        assert_eq!(spent.len(), 2, "{gold:?}");
        assert_eq!(
            spent.iter().max(),
            Some(&(u32::from(expected) + 200)),
            "{gold:?}: {spent:?}"
        );
        let path = temp_path(&name).to_string_lossy().into_owned();
        assert_eq!(
            harness(&["verify", &path]).status.code(),
            Some(0),
            "{gold:?}"
        );
    }
    // The gold changes what the builders can buy in round 1 (R8.20).
    let (_, none) = play_with_starting_gold("play-starting-gold-a", Some("0"));
    let (_, most) = play_with_starting_gold("play-starting-gold-b", Some("200"));
    let plans = |file: Option<MatchFile>| file.expect("written").rounds[0].plans.clone();
    assert_ne!(plans(none), plans(most));
}

/// Section 13.5: a Starting gold that is not 0, 100 or 200, or given
/// twice, is an argument not understood.
#[test]
fn section_13_1_play_with_a_starting_gold_it_does_not_offer_gives_status_2() {
    for gold in ["50", "300", "-100", "lots", ""] {
        let (status, file) = play_with_starting_gold("play-starting-gold-refused", Some(gold));
        assert_eq!(status, Some(2), "{gold}");
        assert!(file.is_none(), "{gold}");
    }
    let out = fresh_path("play-starting-gold-twice");
    let usage = usage_of(&[
        "play",
        "--seed",
        "1",
        "--rounds",
        "1",
        "--builder",
        "random",
        "--builder",
        "random",
        "--starting-gold",
        "100",
        "--starting-gold",
        "100",
        "--out",
        &out,
    ]);
    assert!(usage.contains("--starting-gold G"), "{usage}");
}

//! `mech-harness run FILE` (SPECS.md section 13.5): replays a match file and
//! prints its digests, results, invalid plans and end, the same on every run.
//!
//! The expected lines are worked out here with `sim`'s own functions from
//! match files made by hand (section 13.3).

mod common;

use common::{
    CANNOT_READ, VERSION, battle_of, duel_file, fight, file_plan, file_plan_bytes, harness,
    life_points, round_1_plan, round_2_plan, state_after_round_1_plans, stdout_of, usage_of,
    write_match_file, write_temp,
};
use protocol::StateDigest;
use protocol::hash::to_hex;
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FileRound, MatchOutcome, NOBODY, OutReason,
};
use protocol::plan::encode_ban_list;
use sim::rules::{apply_plan, apply_round_result, begin_round};
use sim::{Slot, UnitKind};

/// Round 1 with both plans and `attempts`.
fn round_1(attempts: Vec<FileAttempt>) -> FileRound {
    FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan(1, 1, &round_1_plan(1)),
        ],
        pairs: Vec::new(),
        attempts,
        out_at_build: Vec::new(),
    }
}

/// Section 13.5: one `digest ROUND ATTEMPT TICK HEX` line for each tick of
/// R6.28, then `result ROUND ATTEMPT OUTCOME WINNER_TEAM LP...` with every
/// player's life points after the round, then `end OUTCOME WINNER_TEAM
/// REASON` from field 9; "`end unfinished - -` for `outcome` 0".
#[test]
fn section_13_5_run_prints_the_digests_the_result_and_the_end() {
    let mut state = state_after_round_1_plans();
    let fought = fight(battle_of(&state, 1, 0));
    // "Life points change only after an attempt with status 1."
    apply_round_result(&mut state, &fought.result);
    let file = duel_file(vec![round_1(vec![
        fought.attempt(0, AttemptStatus::Verified),
    ])]);
    let path = write_match_file("run-one-round", &file);

    let expected = fought.digest_lines(1, 0)
        + &fought.result_line(1, 0, &life_points(&state))
        + "end unfinished - -\n";
    assert_eq!(stdout_of(&["run", &path]), expected);
    // The battle is a real one: it ran past several 30th ticks.
    assert!(fought.digests.len() > 4);
}

/// Section 13.5: "Life points change only after an attempt with status 1,
/// so the LP of a `result` line for status 2 or 3 are unchanged"; attempt 1
/// of R7.12 runs with its own seed.
#[test]
fn section_13_5_life_points_change_only_after_an_attempt_with_status_1() {
    let mut state = state_after_round_1_plans();
    let first = fight(battle_of(&state, 1, 0));
    let second = fight(battle_of(&state, 1, 1));
    let before = life_points(&state);
    apply_round_result(&mut state, &second.result);
    let file = duel_file(vec![round_1(vec![
        first.attempt(0, AttemptStatus::NotVerified),
        second.attempt(1, AttemptStatus::Verified),
    ])]);
    let path = write_match_file("run-replayed-round", &file);

    let expected = first.digest_lines(1, 0)
        + &first.result_line(1, 0, &before)
        + &second.digest_lines(1, 1)
        + &second.result_line(1, 1, &life_points(&state))
        + "end unfinished - -\n";
    assert_eq!(stdout_of(&["run", &path]), expected);
    assert_eq!(before, vec![3_000, 3_000]);

    // Status 3, not confirmed: also unchanged.
    let file = duel_file(vec![round_1(vec![
        first.attempt(0, AttemptStatus::NotConfirmed),
    ])]);
    let path = write_match_file("run-not-confirmed", &file);
    let expected =
        first.digest_lines(1, 0) + &first.result_line(1, 0, &before) + "end unfinished - -\n";
    assert_eq!(stdout_of(&["run", &path]), expected);
}

/// Section 13.5: "An attempt with `status` 4 is run to the tick the file
/// records and gets `digest` lines but no `result` line." The digests are
/// those of R6.28 up to that tick: the battle is not over there.
#[test]
fn section_13_5_an_attempt_with_status_4_is_run_to_its_tick_without_a_result() {
    let state = state_after_round_1_plans();
    let fought = fight(battle_of(&state, 1, 0));
    assert!(fought.final_tick() > 75);
    let file = duel_file(vec![round_1(vec![FileAttempt {
        attempt: 0,
        final_tick: 75,
        digest: StateDigest([0; 16]),
        status: AttemptStatus::NotFinished,
        out: Vec::new(),
    }])]);
    let path = write_match_file("run-unfinished", &file);

    let expected: String = fought
        .digests
        .iter()
        .filter(|(tick, _)| *tick <= 75)
        .map(|(tick, digest)| format!("digest 1 0 {tick} {}\n", to_hex(&digest.0)))
        .collect::<String>()
        + "end unfinished - -\n";
    assert_eq!(stdout_of(&["run", &path]), expected);
}

/// A later round's battle is built from every earlier round (section 13.3):
/// the packs of round 1 fight again in round 2 with the new ones.
#[test]
fn section_13_5_a_later_round_is_built_from_the_earlier_rounds() {
    let mut state = state_after_round_1_plans();
    let round_1_fight = fight(battle_of(&state, 1, 0));
    apply_round_result(&mut state, &round_1_fight.result);
    let after_1 = life_points(&state);
    begin_round(&mut state);
    for slot in 0..2 {
        apply_plan(&mut state, Slot(slot), &round_2_plan(slot)).expect("the plan is valid");
    }
    let round_2_fight = fight(battle_of(&state, 2, 0));
    apply_round_result(&mut state, &round_2_fight.result);
    assert_eq!(round_2_fight.battle.units.len(), 40);

    let file = duel_file(vec![
        round_1(vec![round_1_fight.attempt(0, AttemptStatus::Verified)]),
        FileRound {
            round: 2,
            plans: vec![
                file_plan(0, 2, &round_2_plan(0)),
                file_plan(1, 2, &round_2_plan(1)),
            ],
            pairs: Vec::new(),
            attempts: vec![round_2_fight.attempt(0, AttemptStatus::Verified)],
            out_at_build: Vec::new(),
        },
    ]);
    let path = write_match_file("run-two-rounds", &file);
    let expected = round_1_fight.digest_lines(1, 0)
        + &round_1_fight.result_line(1, 0, &after_1)
        + &round_2_fight.digest_lines(2, 0)
        + &round_2_fight.result_line(2, 0, &life_points(&state))
        + "end unfinished - -\n";
    assert_eq!(stdout_of(&["run", &path]), expected);
}

/// Section 13.5: "one for each plan that its own validation finds invalid
/// (`forfeit ROUND SLOT invalid_plan`)"; R7.11: the battle is not run. The
/// `end` line is read from field 9.
#[test]
fn section_13_5_an_invalid_plan_prints_a_forfeit_and_no_battle() {
    // Slot 1 buys a second Chaff pack it cannot pay for: 300 gold of 200.
    let mut too_dear = round_1_plan(1);
    too_dear.packs.push(common::pack(
        1,
        UnitKind::Chaff,
        20,
        common::in_zone(1, 100, 400),
    ));
    let mut file = duel_file(vec![FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan(1, 1, &too_dear),
        ],
        pairs: Vec::new(),
        attempts: Vec::new(),
        out_at_build: Vec::new(),
    }]);
    // R17.13: with Starting gold at 0, round 1 has 200 gold.
    file.settings.starting_gold = 0;
    file.outcome = MatchOutcome::Won;
    file.winner_team = 0;
    file.reason = FileEndReason::Forfeit;
    file.out_slot = 1;
    file.out_reason = OutReason::InvalidPlan;
    let path = write_match_file("run-invalid-plan", &file);
    assert_eq!(
        stdout_of(&["run", &path]),
        "forfeit 1 1 invalid_plan\nend win 0 forfeit\n"
    );

    // Bytes that are no plan at all are invalid too; both plans invalid is
    // a draw for "both_invalid".
    let mut file = duel_file(vec![FileRound {
        round: 1,
        plans: vec![
            file_plan_bytes(0, 1, vec![0xFF, 0xFF, 0xFF]),
            file_plan_bytes(1, 1, Vec::new()),
        ],
        pairs: Vec::new(),
        attempts: Vec::new(),
        out_at_build: Vec::new(),
    }]);
    file.outcome = MatchOutcome::Draw;
    file.reason = FileEndReason::BothInvalid;
    let path = write_match_file("run-both-invalid", &file);
    assert_eq!(
        stdout_of(&["run", &path]),
        "forfeit 1 0 invalid_plan\nforfeit 1 1 invalid_plan\nend draw - both_invalid\n"
    );
}

/// An invalid ban list (R8.29) is a forfeit of the ban phase, round 0.
#[test]
fn section_13_5_an_invalid_ban_list_prints_a_forfeit_in_round_0() {
    let mut file = duel_file(Vec::new());
    file.settings.draft_ban = true;
    file.bans = vec![
        file_plan_bytes(0, 0, encode_ban_list(&[2])),
        // Kind 16, the Thrall, cannot be banned (R8.29, R21.13).
        file_plan_bytes(1, 0, encode_ban_list(&[16])),
    ];
    file.outcome = MatchOutcome::Won;
    file.winner_team = 0;
    file.reason = FileEndReason::Forfeit;
    file.out_slot = 1;
    file.out_reason = OutReason::InvalidPlan;
    let path = write_match_file("run-invalid-bans", &file);
    assert_eq!(
        stdout_of(&["run", &path]),
        "forfeit 0 1 invalid_plan\nend win 0 forfeit\n"
    );
}

/// Section 13.5: the words of the `end` line are those of `match_ended`
/// (section 13.2): "`end not_verified - not_verified` for `outcome` 3", a
/// team is its number, and what does not apply is `-`.
#[test]
fn section_13_5_the_end_line_uses_the_words_of_the_event_log() {
    let cases = [
        (
            MatchOutcome::NotVerified,
            NOBODY,
            FileEndReason::None,
            "end not_verified - not_verified\n",
        ),
        (
            MatchOutcome::Won,
            1,
            FileEndReason::LifePoints,
            "end win 1 lp\n",
        ),
        (
            MatchOutcome::Won,
            0,
            FileEndReason::Surrender,
            "end win 0 surrender\n",
        ),
        (
            MatchOutcome::Won,
            1,
            FileEndReason::Forfeit,
            "end win 1 forfeit\n",
        ),
        (
            MatchOutcome::Draw,
            NOBODY,
            FileEndReason::BothOut,
            "end draw - both_out\n",
        ),
        (
            MatchOutcome::Draw,
            NOBODY,
            FileEndReason::BothInvalid,
            "end draw - both_invalid\n",
        ),
        (
            MatchOutcome::NotFinished,
            NOBODY,
            FileEndReason::None,
            "end unfinished - -\n",
        ),
    ];
    for (outcome, winner_team, reason, expected) in cases {
        let mut file = duel_file(Vec::new());
        file.outcome = outcome;
        file.winner_team = winner_team;
        file.reason = reason;
        let path = write_match_file("run-end-line", &file);
        assert_eq!(
            stdout_of(&["run", &path]),
            expected,
            "{outcome:?} {reason:?}"
        );
    }
}

/// Section 13.5: "Run twice, or on two machines, the output must be
/// byte-for-byte identical."
#[test]
fn section_13_5_two_runs_print_the_same_bytes() {
    let state = state_after_round_1_plans();
    let fought = fight(battle_of(&state, 1, 0));
    let file = duel_file(vec![round_1(vec![
        fought.attempt(0, AttemptStatus::Verified),
    ])]);
    let path = write_match_file("run-twice", &file);
    let first = harness(&["run", &path]);
    let second = harness(&["run", &path]);
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(first.status.code(), Some(0));
}

/// Section 13.3: "A file that cannot be read, or whose `game_version` is not
/// this game's (its rules may differ), ... the harness prints the same
/// sentence and exits with status 1."
#[test]
fn section_13_3_a_file_that_cannot_be_read_gives_the_sentence_and_status_1() {
    let garbage = write_temp("run-garbage", &[0x4D, 0x47, 0x00, 0x01, 0xFF, 0xFF]);
    let empty = write_temp("run-empty", &[]);
    let missing = common::temp_path("run-no-such-file")
        .to_string_lossy()
        .into_owned();
    let mut truncated = protocol::match_file::encode_match_file(&duel_file(Vec::new()));
    truncated.truncate(truncated.len() - 3);
    let truncated = write_temp("run-truncated", &truncated);

    for command in ["run", "verify"] {
        for path in [&garbage, &empty, &missing, &truncated] {
            let output = harness(&[command, path]);
            assert_eq!(output.status.code(), Some(1), "{command} {path}");
            assert!(output.stdout.is_empty(), "{command} {path}");
            let errors = String::from_utf8_lossy(&output.stderr);
            assert_eq!(errors.trim_end(), CANNOT_READ, "{command} {path}");
        }
    }
}

/// Section 13.3 (Q303): "For a file of another version the harness then
/// prints a second line, "The file is from version X; this is version Y."
/// ... when the file's `game_version` is not 1 to 32 characters of
/// printable ASCII (space to `~`), the line reads "The file is from another
/// version; this is version Y."" The status stays 1.
#[test]
fn section_13_3_a_file_of_another_version_names_both_versions() {
    let cases = [
        ("0.1.9", "The file is from version 0.1.9;".to_string()),
        (
            "0.2.0-test build",
            "The file is from version 0.2.0-test build;".to_string(),
        ),
        (
            "12345678901234567890123456789012",
            "The file is from version 12345678901234567890123456789012;".to_string(),
        ),
        ("", "The file is from another version;".to_string()),
        (
            "123456789012345678901234567890123",
            "The file is from another version;".to_string(),
        ),
        ("0.1\n9", "The file is from another version;".to_string()),
        (
            "0.1.9\u{e9}",
            "The file is from another version;".to_string(),
        ),
    ];
    for (index, (version, start)) in cases.into_iter().enumerate() {
        let mut file = duel_file(Vec::new());
        file.game_version = version.to_string();
        let path = write_match_file(&format!("run-other-version-{index}"), &file);
        let expected = format!("{CANNOT_READ}\n{start} this is version {VERSION}.\n");
        for command in ["run", "verify"] {
            let output = harness(&[command, &path]);
            assert_eq!(output.status.code(), Some(1), "{command} {version:?}");
            assert!(output.stdout.is_empty(), "{command} {version:?}");
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                expected,
                "{command} {version:?}"
            );
        }
    }
}

/// A file whose rounds do not follow from `Start` decodes but cannot be
/// replayed to its end. treemom's decision on package 24: `run` and `verify`
/// print the lines they could replay up to the round that does not follow,
/// then the sentence of section 13.3 on the error stream, with status 1.
#[test]
fn section_13_3_rounds_out_of_order_print_what_was_replayed_then_the_sentence() {
    // Round 2 with no round 1: nothing could be replayed.
    let file = duel_file(vec![FileRound {
        round: 2,
        plans: Vec::new(),
        pairs: Vec::new(),
        attempts: Vec::new(),
        out_at_build: Vec::new(),
    }]);
    let path = write_match_file("run-rounds-out-of-order", &file);
    for command in ["run", "verify"] {
        let output = harness(&[command, &path]);
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert!(output.stdout.is_empty(), "{command}");
        assert_eq!(
            String::from_utf8_lossy(&output.stderr).trim_end(),
            CANNOT_READ,
            "{command}"
        );
    }

    // Round 1, then round 3: round 1's lines are printed, and no `end` line.
    let mut state = state_after_round_1_plans();
    let fought = fight(battle_of(&state, 1, 0));
    apply_round_result(&mut state, &fought.result);
    let file = duel_file(vec![
        round_1(vec![fought.attempt(0, AttemptStatus::Verified)]),
        FileRound {
            round: 3,
            plans: vec![
                file_plan(0, 3, &round_2_plan(0)),
                file_plan(1, 3, &round_2_plan(1)),
            ],
            pairs: Vec::new(),
            attempts: Vec::new(),
            out_at_build: Vec::new(),
        },
    ]);
    let path = write_match_file("run-round-3-after-round-1", &file);
    let expected = fought.digest_lines(1, 0) + &fought.result_line(1, 0, &life_points(&state));
    for command in ["run", "verify"] {
        let output = harness(&[command, &path]);
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{command}"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr).trim_end(),
            CANNOT_READ,
            "{command}"
        );
    }
}

/// Section 13.1: "2, after a usage text, for arguments they do not
/// understand".
#[test]
fn section_13_1_run_and_verify_with_other_arguments_give_the_usage_and_status_2() {
    let cases: [&[&str]; 4] = [
        &["run"],
        &["run", "a", "b"],
        &["verify"],
        &["verify", "a", "b"],
    ];
    for args in cases {
        let usage = usage_of(args);
        assert!(usage.contains("mech-harness run FILE"), "{usage}");
        assert!(usage.contains("mech-harness verify FILE"), "{usage}");
    }
}

/// Section 13.1: an argument that is not valid UTF-8 is an argument the
/// program does not understand: the usage text on the error stream and
/// status 2, never a panic.
#[cfg(unix)]
#[test]
fn section_13_1_an_argument_that_is_not_utf_8_gives_the_usage_and_status_2() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::process::Command;

    let not_utf_8 = OsStr::from_bytes(&[0x66, 0x80, 0xFF, 0x2E, 0x6D]);
    let cases: [Vec<&OsStr>; 5] = [
        vec![not_utf_8],
        vec![OsStr::new("run"), not_utf_8],
        vec![OsStr::new("verify"), not_utf_8],
        vec![OsStr::new("compare"), not_utf_8, OsStr::new("b")],
        vec![OsStr::new("scenario"), not_utf_8],
    ];
    for args in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_mech-harness"))
            .args(&args)
            .output()
            .expect("mech-harness runs");
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let usage = String::from_utf8_lossy(&output.stderr);
        assert!(usage.starts_with("usage:"), "{args:?}: {usage}");
        assert!(usage.contains("mech-harness run FILE"), "{args:?}: {usage}");
    }
}

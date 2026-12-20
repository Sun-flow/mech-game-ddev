//! `mech-harness xp FILE` (SPECS.md section 13.5): "replays a match file
//! and prints, for each round that counted and each placed pack, one line
//! `xp ROUND SLOT PACK KIND LEVEL XP THRESHOLD` with the values after that
//! round's battle, in slot and purchase order; PACK is the pack's first
//! unit ID. Its output is the same on every run."

mod common;

use common::{
    CANNOT_READ, duel_file, fight, file_plan, fresh_path, harness, lines_of, round_1_plan,
    state_after_round_1_plans, stdout_of, usage_of, write_match_file, write_temp,
};
use protocol::match_file::{AttemptStatus, FileRound, decode_match_file};
use protocol::plan::decode_round_plan;
use sim::data::pack;
use sim::rules::{level_threshold, record_experience};
use sim::{Slot, UnitKind};

/// A match of two AI seats with Starting gold at 200, so that packs level
/// within a few rounds: the path of its file.
fn played(name: &str, seed: u64, rounds: u32) -> String {
    let out = fresh_path(name);
    let output = harness(&[
        "play",
        "--seed",
        &seed.to_string(),
        "--rounds",
        &rounds.to_string(),
        "--builder",
        "counter",
        "--builder",
        "random",
        "--starting-gold",
        "200",
        "--out",
        &out,
    ]);
    assert_eq!(output.status.code(), Some(0));
    out
}

/// The kind named `name` in lower case, as the event log writes it.
fn kind_named(name: &str) -> UnitKind {
    UnitKind::ALL
        .into_iter()
        .find(|kind| kind.name().to_lowercase() == name)
        .unwrap_or_else(|| panic!("no kind {name}"))
}

/// The lines of one hand-made round: each placed pack of each slot, in
/// slot and purchase order, with the experience its units earned in the
/// battle and the threshold of its level (R17.9, R17.10).
#[test]
fn section_13_5_xp_prints_each_placed_pack_after_a_round_that_counted() {
    let mut state = state_after_round_1_plans();
    let fought = fight(common::battle_of(&state, 1, 0));
    record_experience(&mut state, &fought.battle);
    let round = FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan(1, 1, &round_1_plan(1)),
        ],
        attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
        pairs: Vec::new(),
    };
    let path = write_match_file("xp-one-round", &duel_file(vec![round]));
    let expected: String = state
        .players
        .iter()
        .flat_map(|player| {
            player.packs.iter().map(|placed| {
                format!(
                    "xp 1 {} {} {} {} {} {}\n",
                    player.slot.0,
                    placed.first_unit_id.0,
                    placed.kind.name().to_lowercase(),
                    placed.level,
                    placed.xp,
                    level_threshold(placed.kind, placed.level),
                )
            })
        })
        .collect();
    assert!(
        state
            .players
            .iter()
            .any(|player| player.packs.iter().any(|placed| placed.xp > 0)),
        "the battle gives experience"
    );
    assert_eq!(stdout_of(&["xp", &path]), expected);
}

/// A round whose attempt was not verified did not count: it prints
/// nothing.
#[test]
fn section_13_5_xp_prints_nothing_for_a_round_that_did_not_count() {
    let state = state_after_round_1_plans();
    let fought = fight(common::battle_of(&state, 1, 0));
    let round = FileRound {
        round: 1,
        plans: vec![
            file_plan(0, 1, &round_1_plan(0)),
            file_plan(1, 1, &round_1_plan(1)),
        ],
        attempts: vec![fought.attempt(0, AttemptStatus::NotVerified)],
        pairs: Vec::new(),
    };
    let path = write_match_file("xp-not-counted", &duel_file(vec![round]));
    assert_eq!(stdout_of(&["xp", &path]), "");
}

/// A played match: one line per pack placed so far after every round, in
/// slot and purchase order; a pack's level follows the `levels` of the
/// plans, its threshold its kind and level, and the output is the same on
/// every run.
#[test]
fn section_13_5_xp_follows_the_levels_of_a_played_match() {
    let path = played("xp-played", 2, 4);
    let text = stdout_of(&["xp", &path]);
    assert_eq!(stdout_of(&["xp", &path]), text, "the same on every run");
    let file = decode_match_file(&std::fs::read(&path).expect("written")).expect("a match file");
    let lines = lines_of(&text, "xp");
    assert_eq!(lines.len(), text.lines().count(), "only xp lines");
    // Per slot: the packs placed so far and the levels bought so far.
    let mut placed: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    let mut levels: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    let mut next = lines.iter();
    let mut levelled = false;
    for round in &file.rounds {
        for plan in &round.plans {
            let slot = usize::from(plan.slot);
            let plan = decode_round_plan(&plan.plan).expect("a plan");
            placed[slot].extend(plan.packs.iter().map(|pack| pack.first_unit_id.0));
            levels[slot].extend(plan.levels.iter().map(|id| id.0));
        }
        if !round
            .attempts
            .iter()
            .any(|attempt| attempt.status == AttemptStatus::Verified)
        {
            continue;
        }
        for slot in 0..2 {
            for &first in &placed[slot] {
                let line = next.next().expect("a line per placed pack");
                let level = 1 + levels[slot].iter().filter(|&&id| id == first).count();
                let kind = kind_named(line[4]);
                assert_eq!(line.len(), 8, "{line:?}");
                assert_eq!(line[1], round.round.to_string(), "{line:?}");
                assert_eq!(line[2], slot.to_string(), "{line:?}");
                assert_eq!(line[3], first.to_string(), "{line:?}");
                assert_eq!(line[5], level.to_string(), "{line:?}");
                let threshold = level_threshold(kind, u32::try_from(level).expect("small"));
                assert_eq!(line[7], threshold.to_string(), "{line:?}");
                // R17.10: 720 x the tier x the level squared.
                let squared = u64::try_from(level * level).expect("small");
                assert_eq!(threshold, 720 * u64::from(pack(kind).tier) * squared);
                assert_eq!(
                    Slot(u8::try_from(slot).expect("0 or 1")).0,
                    plan_slot(first)
                );
                levelled |= level > 1;
            }
        }
    }
    assert!(next.next().is_none(), "no line more");
    assert!(levelled, "a pack levels in this match");
}

/// The slot a unit ID belongs to (R6.19): its highest byte.
fn plan_slot(first_unit_id: u32) -> u8 {
    u8::try_from(first_unit_id >> 24).expect("a byte")
}

/// Section 13.1: one argument, a file; anything else is not understood. A
/// file that cannot be read gives the sentence of section 13.3 and status
/// 1.
#[test]
fn section_13_1_xp_with_other_arguments_gives_status_2_and_an_unreadable_file_status_1() {
    for args in [vec!["xp"], vec!["xp", "a", "b"]] {
        let usage = usage_of(&args);
        assert!(usage.contains("mech-harness xp FILE"), "{usage}");
    }
    let path = write_temp("xp-not-a-match-file", b"not a match file");
    let output = harness(&["xp", &path]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).expect("text"),
        format!("{CANNOT_READ}\n")
    );
}

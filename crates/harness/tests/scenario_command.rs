//! `mech-harness scenario` (SPECS.md sections 13.5 and 13.8): the names it
//! lists, the lines it prints and its exit statuses (section 13.1).
//!
//! These tests run the program itself. The golden digests are not
//! committed (A144): CI compares every listed scenario's lines with those
//! `main` prints, and `python3 context/golden_digests.py` does the same on
//! a developer's machine.

mod common;

use std::sync::Mutex;
use std::thread;

use common::{harness, usage_of};
use protocol::hash::{state_digest, to_hex};
use sim::scenario;
use sim::state::{BattleStatus, TickFrame, step, write_state_bytes};

/// The standard output of a run that must succeed and, stricter than
/// `common::stdout_of`, write nothing to the error stream.
fn stdout_of(args: &[&str]) -> String {
    let output = harness(args);
    assert_eq!(output.status.code(), Some(0), "mech-harness {args:?}");
    assert!(
        output.stderr.is_empty(),
        "mech-harness {args:?} wrote errors"
    );
    String::from_utf8(output.stdout).expect("the output is text")
}

/// Section 16.9: "`mech-harness scenario --list` names the new scenarios
/// after those of the first milestone, in this order: `ffa4-1`,
/// `ffa4-3000`, `rr8-4000`, `rr8-1`". `sim` lists those of one battle that
/// are golden, the last `ffa4-1` and, since section 13.8 adds them,
/// `variants-1`, `beacon-1`, `summoners-1` and those of the techs of section 21,
/// `tech-regeneration` last.
fn listed_names() -> Vec<&'static str> {
    let mut names = scenario::names();
    let before_the_techs = names.split(|name| name.starts_with("tech-")).next();
    let before_the_techs = before_the_techs.expect("the list is not empty");
    assert!(before_the_techs.ends_with(&["ffa4-1", "variants-1", "beacon-1", "summoners-1"]));
    assert_eq!(names.last(), Some(&"tech-regeneration"));
    names.extend(["ffa4-3000", "rr8-4000", "rr8-1"]);
    // Section 13.8: the third milestone's scenario comes last.
    names.push("third-1");
    // Section 13.8: package 79's benchmark of the Summoner is listed last.
    names.push("summoners-200");
    names
}

/// The second word of a line: the scenario's name.
fn name_of(line: &str) -> &str {
    line.split(' ').nth(1).unwrap_or("")
}

#[test]
fn list_prints_every_scenario_name_in_order() {
    let expected: String = listed_names()
        .iter()
        .map(|name| format!("{name}\n"))
        .collect();
    assert_eq!(stdout_of(&["scenario", "--list"]), expected);
}

#[test]
fn arguments_it_does_not_understand_print_the_usage_and_give_status_2() {
    let cases: [&[&str]; 7] = [
        &[],
        &["nonsense"],
        &["scenario"],
        &["scenario", "no-such-scenario"],
        &["scenario", "--list", "extra"],
        &["scenario", "duel-2000", "extra"],
        &["scenario", "--lists"],
    ];
    for args in cases {
        let usage = usage_of(args);
        assert!(usage.contains("mech-harness scenario NAME"));
    }
}

/// The ticks R6.28 takes a digest at, for a battle that ends after `last`
/// ticks: 0, every multiple of 30 up to `last`, and `last` itself, once.
fn digest_ticks(last: u32) -> Vec<u32> {
    let mut ticks: Vec<u32> = (0..=last).step_by(30).collect();
    if !last.is_multiple_of(30) {
        ticks.push(last);
    }
    ticks
}

/// A scenario's lines are `digest NAME TICK HEX` at the ticks of R6.28 and
/// a last line `result NAME TICK OUTCOME WINNER_TEAM`. The tick-0 digest is
/// R6.27's digest of the scenario's state, and the battle ends on the tick
/// the simulation says.
#[test]
fn a_scenario_prints_its_digests_at_the_ticks_of_r6_28_then_its_result() {
    let name = "kinds-striker-vs-sentinel";
    let text = stdout_of(&["scenario", name]);
    let lines: Vec<&str> = text.lines().collect();
    assert!(text.ends_with('\n'));

    // The battle, run here.
    let mut state = scenario::build(name).expect("the scenario").state;
    let mut start = Vec::new();
    write_state_bytes(&state, &mut start);
    let mut frame = TickFrame::default();
    while step(&mut state, &mut frame) == BattleStatus::Running {}
    let last = state.tick;
    assert!(
        last > 30 && !last.is_multiple_of(30),
        "pick a scenario that ends between digests"
    );

    let (result, digests) = lines.split_last().expect("some lines");
    let ticks: Vec<u32> = digests
        .iter()
        .map(|line| {
            let words: Vec<&str> = line.split(' ').collect();
            assert_eq!(words.len(), 4, "{line}");
            assert_eq!(words[0], "digest");
            assert_eq!(words[1], name);
            assert_eq!(words[3].len(), 32, "{line}");
            assert!(
                words[3]
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "{line}"
            );
            words[2].parse().expect("a tick")
        })
        .collect();
    assert_eq!(ticks, digest_ticks(last));
    assert_eq!(
        digests[0],
        format!("digest {name} 0 {}", to_hex(&state_digest(&start).0))
    );

    let words: Vec<&str> = result.split(' ').collect();
    assert_eq!(words.len(), 5, "{result}");
    assert_eq!(&words[..3], ["result", name, &last.to_string()]);
    assert_eq!(words[3], "win", "{result}");
    assert!(words[4] == "0" || words[4] == "1", "{result}");
}

/// Section 13.8: `duel-2000` is pinned over its first 600 ticks.
#[test]
fn duel_2000_is_run_for_600_ticks() {
    let text = stdout_of(&["scenario", "duel-2000"]);
    let ticks: Vec<u32> = text
        .lines()
        .filter(|line| line.starts_with("digest "))
        .map(|line| {
            line.split(' ')
                .nth(2)
                .and_then(|t| t.parse().ok())
                .expect("a tick")
        })
        .collect();
    assert_eq!(ticks, digest_ticks(600));
    assert_eq!(text.lines().last(), Some("result duel-2000 600 stopped -"));
}

/// Section 13.5: run twice, the output is byte-for-byte identical.
#[test]
fn running_a_scenario_twice_prints_the_same_bytes() {
    for name in ["techs-berserker", "walls-2"] {
        let first = harness(&["scenario", name]);
        let second = harness(&["scenario", name]);
        assert_eq!(first.status.code(), Some(0));
        assert_eq!(first.stdout, second.stdout, "{name}");
    }
}

/// Section 13.8: every listed scenario runs and prints lines of its own
/// name only, its `result` line last; what they hold is compared with
/// `main`'s by CI (A144).
#[test]
fn every_golden_scenario_prints_its_own_lines() {
    let names = listed_names();

    // The scenarios run side by side, as the debug build is slow; the
    // list is taken from its end, so the two long benchmarks start first.
    let queue = Mutex::new(names.iter().rev().copied().collect::<Vec<_>>());
    let failures = Mutex::new(Vec::new());
    let workers = thread::available_parallelism().map_or(2, |n| n.get());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    // The lock is let go before the scenario runs.
                    let next = queue.lock().expect("the queue").pop();
                    let Some(name) = next else { break };
                    let printed = stdout_of(&["scenario", name]);
                    let lines: Vec<&str> = printed.lines().collect();
                    let own = lines.iter().all(|line| name_of(line) == name);
                    let last_is_result =
                        lines.last().is_some_and(|line| line.starts_with("result "));
                    if !own || !last_is_result {
                        failures.lock().expect("the failures").push(name);
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().expect("the failures");
    failures.sort_unstable();
    assert!(
        failures.is_empty(),
        "these scenarios print lines not their own or no result last: {failures:?}"
    );
}

/// The lines of a scenario of several boards, split into words, per board
/// in the order printed: section 16.9, "its boards one after another in
/// board order, each as section 13.5 prints a scenario, with the board's
/// number as one more word at the end of every line".
fn boards_of(name: &str, text: &str) -> Vec<Vec<Vec<String>>> {
    let mut boards: Vec<Vec<Vec<String>>> = Vec::new();
    for line in text.lines() {
        let words: Vec<String> = line.split(' ').map(str::to_string).collect();
        assert_eq!(words[1], name, "{line}");
        let board: usize = words.last().and_then(|w| w.parse().ok()).expect("a board");
        match words[0].as_str() {
            "digest" => assert_eq!(words.len(), 5, "{line}"),
            "result" => assert_eq!(words.len(), 6, "{line}"),
            other => panic!("{other}"),
        }
        if board == boards.len() + 1 {
            boards.push(Vec::new());
        }
        assert_eq!(board, boards.len(), "the boards come one after another");
        let own = boards.last_mut().expect("a board");
        assert!(
            own.last().is_none_or(|last| last[0] == "digest"),
            "a board ends with its result"
        );
        own.push(words);
    }
    boards
}

/// Section 16.9: the two benchmarks of the second milestone "join the
/// golden set for their first 600 ticks".
#[test]
fn section_16_9_the_new_benchmarks_are_run_for_600_ticks() {
    let text = stdout_of(&["scenario", "ffa4-3000"]);
    let ticks: Vec<u32> = text
        .lines()
        .filter(|line| line.starts_with("digest "))
        .map(|line| {
            line.split(' ')
                .nth(2)
                .and_then(|t| t.parse().ok())
                .expect("a tick")
        })
        .collect();
    assert_eq!(ticks, digest_ticks(600));
    assert_eq!(text.lines().last(), Some("result ffa4-3000 600 stopped -"));

    let text = stdout_of(&["scenario", "rr8-4000"]);
    let boards = boards_of("rr8-4000", &text);
    assert_eq!(boards.len(), 4);
    let built = scenario::build_boards("rr8-4000").expect("rr8-4000");
    for (lines, board) in boards.iter().zip(built) {
        // Tick 0 is the state `sim` builds for the board.
        let mut bytes = Vec::new();
        write_state_bytes(&board.state, &mut bytes);
        assert_eq!(lines[0][2], "0");
        assert_eq!(lines[0][3], to_hex(&state_digest(&bytes).0));
        let last: u32 = lines.last().expect("a result")[2].parse().expect("a tick");
        assert!(last <= 600);
        let ticks: Vec<u32> = lines[..lines.len() - 1]
            .iter()
            .map(|words| words[2].parse().expect("a tick"))
            .collect();
        assert_eq!(ticks, digest_ticks(last));
    }
}

/// Section 16.9: `rr8-1` is "round 1 of a round robin with eight fixed
/// plans and wall layout 2, which checks the half turn of R16.6 and the
/// board seeds". Its four boards hold the eight players once; each board's
/// state at tick 0 is built here with `sim` and `protocol` alone: the
/// pair's two players, the seed of `mgd/board/1` over the match ID, round
/// 1, attempt 0, the board and the two nonces in slot order, and the
/// higher slot's units turned a half turn about (480, 840).
#[test]
fn section_16_9_rr8_1_checks_the_half_turn_and_the_board_seeds() {
    use protocol::hash::board_seed;
    use protocol::{MatchId, Nonce};
    use sim::data::{layout, packs};
    use sim::field::build_fields;
    use sim::rules::{apply_plan, begin_round, new_match};
    use sim::state::create_battle;
    use sim::{Fx, LayoutId, PlannedPack, RoundPlan, Slot, UnitId, Vec2, WallLayoutId};

    let text = stdout_of(&["scenario", "rr8-1"]);
    let boards = boards_of("rr8-1", &text);
    assert_eq!(boards.len(), 4);

    let id = MatchId(*b"mgd/golden/rr8-1");
    let mut state = new_match(LayoutId::Rr8, WallLayoutId(2));
    begin_round(&mut state);
    for slot in 0..8u8 {
        let row = &packs()[usize::from(slot)];
        let corner = layout(LayoutId::Rr8).seats[usize::from(slot)]
            .deploy_zone
            .min;
        let count = 200 / row.cost;
        assert!(count >= 1);
        let plan = RoundPlan {
            packs: (0..count)
                .map(|index| PlannedPack {
                    kind: row.kind as u8,
                    centre: Vec2 {
                        x: corner.x + Fx::from_int(300),
                        y: corner.y + Fx::from_int(500 + 60 * i32::from(slot) + 300 * index as i32),
                    },
                    rotated: false,
                    first_unit_id: UnitId::from_parts(Slot(slot), 1 + row.size * index),
                })
                .collect(),
            techs: Vec::new(),
            levels: Vec::new(),
            ..RoundPlan::default()
        };
        // R17.13: the starting 100 is left over.
        assert_eq!(apply_plan(&mut state, Slot(slot), &plan), Ok(100));
    }

    let mut seen: Vec<u8> = Vec::new();
    let mut matched = 0;
    for (number, lines) in (1u8..).zip(&boards) {
        assert_eq!(lines[0][2], "0");
        // The pair is not printed: it is the one pair of slots whose board
        // gives this digest at tick 0.
        for low in 0..8u8 {
            for high in low + 1..8 {
                let mut board_state = state.clone();
                board_state
                    .players
                    .retain(|player| player.slot == Slot(low) || player.slot == Slot(high));
                let seed = board_seed(
                    &id,
                    1,
                    0,
                    number,
                    &[Nonce([low + 1; 32]), Nonce([high + 1; 32])],
                );
                let mut battle = create_battle(&board_state, seed);
                let mut turned = 0;
                for unit in &mut battle.units {
                    if unit.owner == Slot(high) {
                        unit.pos = Vec2 {
                            x: Fx::from_int(2_000) - unit.pos.x,
                            y: Fx::from_int(3_500) - unit.pos.y,
                        };
                        unit.start_pos = unit.pos;
                        unit.anchor = unit.pos;
                        turned += 1;
                    }
                }
                assert!(turned > 0);
                build_fields(&mut battle);
                let mut bytes = Vec::new();
                write_state_bytes(&battle, &mut bytes);
                if to_hex(&state_digest(&bytes).0) == lines[0][3] {
                    matched += 1;
                    seen.extend([low, high]);
                }
            }
        }
        // Each board's battle ends, with a winner or a draw.
        let result = lines.last().expect("a result");
        assert_eq!(result[0], "result");
        assert!(["win", "draw", "timeout"].contains(&result[3].as_str()));
    }
    assert_eq!(matched, 4, "each board is one pair's");
    seen.sort_unstable();
    assert_eq!(seen, [0, 1, 2, 3, 4, 5, 6, 7]);
}

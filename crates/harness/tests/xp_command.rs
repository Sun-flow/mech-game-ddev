//! `mech-harness xp FILE` (SPECS.md section 13.5): "replays a match file
//! and prints, for each round that counted and each placed pack, one line
//! `xp ROUND SLOT PACK KIND LEVEL XP THRESHOLD` with the values after that
//! round's battle, in slot and purchase order; PACK is the pack's first
//! unit ID. Its output is the same on every run."

mod common;

use common::{
    CANNOT_READ, Source, duel_file, fight, file_plan, harness, in_zone, lines_of, play, played_on,
    round_1_plan, state_after_round_1_plans, stdout_of, usage_of, write_match_file, write_temp,
};
use protocol::MatchFile;
use protocol::match_file::{AttemptStatus, FileRound};
use protocol::message::{AiLevel, MatchSettings};
use protocol::plan::decode_round_plan;
use protocol::situation::FileSituation;
use sim::data::pack;
use sim::rules::situation::Situation;
use sim::rules::{
    apply_plan, apply_round_result, begin_round, level_threshold, new_match, record_experience,
};
use sim::state::{BattleEvent, BattleStatus, TickFrame, step};
use sim::{Fx, LayoutId, RoundPlan, Slot, UnitId, UnitKind, WallLayoutId};

/// The file of a match of three rounds between two AI seats that starts
/// from a situation (section 13.11) in which each player has eight Sniper
/// packs with the experience of their next level and the gold to buy them
/// all. These AIs buy each with a chance of a half in every round (R17.10),
/// so over the match every player buys some. It is played without cards,
/// because some of them give levels no plan names.
fn match_with_levels() -> MatchFile {
    let settings = MatchSettings {
        walls: 0,
        draft_ban: false,
        cards: false,
        ..MatchSettings::online_start()
    };
    let mut situation = Situation::new(LayoutId::Duel, &settings.rules(), 3);
    for (player, level) in situation.players.iter_mut().zip([1, 2]) {
        player.gold = 10_000;
        for column in 0..8 {
            let centre = in_zone(player.slot.0, 100 + 100 * column, 100);
            player.place(UnitKind::Sniper, level, centre);
        }
        for placed in &mut player.packs {
            let needed = level_threshold(UnitKind::Sniper, level);
            placed.xp = u32::try_from(needed).expect("a low level");
        }
    }
    let levels = [AiLevel::Easy, AiLevel::Random];
    play(
        LayoutId::Duel,
        levels,
        settings,
        Source::seeded(2),
        3,
        Some(situation),
    )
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
        out_at_build: Vec::new(),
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
        out_at_build: Vec::new(),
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
    let file = match_with_levels();
    let path = write_match_file("xp-played", &file);
    let text = stdout_of(&["xp", &path]);
    assert_eq!(stdout_of(&["xp", &path]), text, "the same on every run");
    let lines = lines_of(&text, "xp");
    assert_eq!(lines.len(), text.lines().count(), "only xp lines");
    // Per slot: the packs placed so far, each with the level it came at,
    // and the levels bought so far.
    let starts_from = file.situation.as_ref().and_then(FileSituation::read);
    let starts_from = starts_from.expect("the match starts from a situation");
    let mut placed: Vec<Vec<(u32, usize)>> = starts_from
        .players
        .iter()
        .map(|player| {
            let packs = player.packs.iter();
            packs
                .map(|pack| (pack.first_unit_id.0, pack.level as usize))
                .collect()
        })
        .collect();
    let mut levels: [Vec<u32>; 2] = [Vec::new(), Vec::new()];
    let mut next = lines.iter();
    let mut bought_levels = [false; 2];
    for round in &file.rounds {
        for plan in &round.plans {
            let slot = usize::from(plan.slot);
            let plan = decode_round_plan(&plan.plan).expect("a plan");
            placed[slot].extend(plan.packs.iter().map(|pack| (pack.first_unit_id.0, 1)));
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
            for &(first, came_at) in &placed[slot] {
                let line = next.next().expect("a line per placed pack");
                let level = came_at + levels[slot].iter().filter(|&&id| id == first).count();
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
                bought_levels[slot] |= level > came_at;
            }
        }
    }
    assert!(next.next().is_none(), "no line more");
    assert_eq!(bought_levels, [true; 2], "a pack of each player levels");
}

/// A duel's match state after `rounds`, each a pair of plans, and the
/// file's rounds: every round fought once and verified. The experience is
/// carried from round to round with `sim`'s own function, so that the next
/// round's battle is the match's; what the tests below expect of `xp` is
/// written out by hand.
fn verified_rounds(rounds: &[[RoundPlan; 2]]) -> Vec<FileRound> {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let mut file_rounds = Vec::new();
    for (plans, round) in rounds.iter().zip(1u32..) {
        begin_round(&mut state);
        for (plan, slot) in plans.iter().zip(0u8..) {
            apply_plan(&mut state, Slot(slot), plan).expect("the plan is valid");
        }
        let fought = fight(common::battle_of(&state, round, 0));
        apply_round_result(&mut state, &fought.result);
        record_experience(&mut state, &fought.battle);
        file_rounds.push(FileRound {
            round,
            plans: vec![
                file_plan(0, round, &plans[0]),
                file_plan(1, round, &plans[1]),
            ],
            attempts: vec![fought.attempt(0, AttemptStatus::Verified)],
            pairs: Vec::new(),
            out_at_build: Vec::new(),
        });
    }
    file_rounds
}

/// A plan that buys `packs`, each a kind, the counter of its first unit
/// and where it stands in its player's zone, and the levels of `levels`.
fn plan_of(slot: u8, packs: &[(UnitKind, u32, i32, i32)], levels: &[u32]) -> RoundPlan {
    RoundPlan {
        packs: packs
            .iter()
            .map(|&(kind, counter, dx, dy)| {
                common::pack(slot, kind, counter, in_zone(slot, dx, dy))
            })
            .collect(),
        techs: Vec::new(),
        levels: levels
            .iter()
            .map(|&counter| UnitId::from_parts(Slot(slot), counter))
            .collect(),
        ..RoundPlan::default()
    }
}

/// One Sniper each, 640 apart on one line, and nothing more bought.
fn sniper_duel_round_1() -> [RoundPlan; 2] {
    [
        plan_of(0, &[(UnitKind::Sniper, 1, 680, 1_260)], &[]),
        plan_of(1, &[(UnitKind::Sniper, 1, 320, 1_260)], &[]),
    ]
}

/// The first unit of slot 1 (R6.19): the slot in the highest byte.
const SLOT_1_FIRST: u32 = (1 << 24) | 1;

/// R17.8 to R17.10, worked by hand. Two Snipers walk towards each other
/// and fire in the same tick, at range 500: 800 damage against 650 HP, so
/// each kills the other (R8.11: both land their blow), alone.
///
/// - Rounds 1 and 2: each kill gives w = 360 x tier 1 x level 1 / a pack
///   of 1 = 360, all of it to the killer, as nobody else damaged the
///   victim (n = 0). A pack has 360 after round 1 and 720 after round 2;
///   its threshold is 720 x tier 1 x 1 x 1 = 720.
/// - Round 3: each player buys the level (720 is at least 720), which
///   takes the 720. A level 2 Sniper has 1,300 HP and 1,600 damage, so
///   they kill each other again, and the death of a level 2 unit gives
///   w = 360 x 1 x 2 / 1 = 720. The next threshold is 720 x 1 x 2 x 2 =
///   2,880.
#[test]
fn r17_8_two_snipers_that_kill_each_other_earn_360_each_and_level_at_720() {
    let nothing = || [plan_of(0, &[], &[]), plan_of(1, &[], &[])];
    let levels = [plan_of(0, &[], &[1]), plan_of(1, &[], &[1])];
    let rounds = verified_rounds(&[sniper_duel_round_1(), nothing(), levels]);
    let path = write_match_file("xp-sniper-duel", &duel_file(rounds));
    assert_eq!(
        stdout_of(&["xp", &path]),
        format!(
            "xp 1 0 1 sniper 1 360 720\n\
             xp 1 1 {SLOT_1_FIRST} sniper 1 360 720\n\
             xp 2 0 1 sniper 1 720 720\n\
             xp 2 1 {SLOT_1_FIRST} sniper 1 720 720\n\
             xp 3 0 1 sniper 2 720 2880\n\
             xp 3 1 {SLOT_1_FIRST} sniper 2 720 2880\n"
        )
    );
}

/// Strikers (units 1 to 3) and Skirmishers (units 4 to 15) against one
/// Sniper, which stands within its range of them.
fn strikers_and_skirmishers_against_a_sniper() -> [RoundPlan; 2] {
    [
        plan_of(
            0,
            &[
                (UnitKind::Striker, 1, 780, 1_230),
                (UnitKind::Skirmisher, 4, 780, 1_300),
            ],
            &[],
        ),
        plan_of(1, &[(UnitKind::Sniper, 1, 300, 1_260)], &[]),
    ]
}

/// R17.8, worked by hand: "each unit of A gains s = (w / 2) / n, both
/// divisions rounded down, and k gains w - n x s".
///
/// The course of the battle, which the test reads from its events: the
/// Sniper kills one Striker with its first shot (800 against 600 HP) and
/// is then shot down by everything else, before its second shot; the
/// last hit is a Striker's, after the other living Striker and all twelve
/// Skirmishers have damaged it.
///
/// - The Sniper's pack: w = 720 (tier 2) x 1 / 3 Strikers = 240, alone.
///   Its threshold is 720 x tier 1 = 720.
/// - The Sniper's death: w = 360 x 1 / 1 = 360; A has n = 13 units;
///   s = (360 / 2) / 13 = 13, rounded down from 13.8; the killer gains
///   360 - 13 x 13 = 191.
/// - The Strikers' pack: 191 + 13 = 204, of a threshold of 720 x tier 2 =
///   1,440. The Skirmishers' pack: 12 x 13 = 156, of 720.
#[test]
fn r17_8_the_killer_keeps_half_and_thirteen_assisting_units_share_the_rest() {
    let plans = strikers_and_skirmishers_against_a_sniper();

    // The course, from the battle's events: who was damaged by whom, and
    // who killed whom.
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    for (plan, slot) in plans.iter().zip(0u8..) {
        apply_plan(&mut state, Slot(slot), plan).expect("the plan is valid");
    }
    let mut battle = common::battle_of(&state, 1, 0);
    let mut frame = TickFrame::default();
    let mut damaged_the_sniper: Vec<u32> = Vec::new();
    let mut deaths: Vec<(u32, u32)> = Vec::new();
    loop {
        let over = step(&mut battle, &mut frame) == BattleStatus::Over;
        for event in &frame.events {
            match *event {
                BattleEvent::Hit {
                    victim,
                    attacker,
                    removed,
                    ..
                } if victim.0 == SLOT_1_FIRST && removed > Fx::ZERO => {
                    damaged_the_sniper.push(attacker.0);
                }
                BattleEvent::Died { victim, killer, .. } => deaths.push((victim.0, killer.0)),
                _ => {}
            }
        }
        if over {
            break;
        }
    }
    damaged_the_sniper.sort_unstable();
    damaged_the_sniper.dedup();
    let striker_shot = deaths[0].0;
    assert!((1..=3).contains(&striker_shot), "a Striker dies first");
    let killer = deaths[1].1;
    assert_eq!(
        deaths,
        [(striker_shot, SLOT_1_FIRST), (SLOT_1_FIRST, killer)]
    );
    assert!((1..=3).contains(&killer), "a Striker lands the last hit");
    let all_but_the_dead: Vec<u32> = (1..=15).filter(|&unit| unit != striker_shot).collect();
    assert_eq!(damaged_the_sniper, all_but_the_dead);

    let path = write_match_file("xp-assists", &duel_file(verified_rounds(&[plans])));
    assert_eq!(
        stdout_of(&["xp", &path]),
        format!(
            "xp 1 0 1 striker 1 204 1440\n\
             xp 1 0 4 skirmisher 1 156 720\n\
             xp 1 1 {SLOT_1_FIRST} sniper 1 240 720\n"
        )
    );
}

/// Section 13.5: "a file that cannot be read or replayed to its end is
/// answered as `run` answers it, with the `xp` lines of the part that
/// could be replayed". Round 1 of the Snipers above, then a round 3 with
/// no round 2: round 1's lines, the sentence of section 13.3 and status 1.
#[test]
fn section_13_5_xp_prints_the_lines_of_the_part_that_could_be_replayed() {
    let mut rounds = verified_rounds(&[sniper_duel_round_1()]);
    rounds.push(FileRound {
        round: 3,
        plans: vec![
            file_plan(0, 3, &plan_of(0, &[], &[])),
            file_plan(1, 3, &plan_of(1, &[], &[])),
        ],
        attempts: Vec::new(),
        pairs: Vec::new(),
        out_at_build: Vec::new(),
    });
    let path = write_match_file("xp-round-3-after-round-1", &duel_file(rounds));
    let output = harness(&["xp", &path]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).expect("text"),
        format!(
            "xp 1 0 1 sniper 1 360 720\n\
             xp 1 1 {SLOT_1_FIRST} sniper 1 360 720\n"
        )
    );
    assert_eq!(
        String::from_utf8(output.stderr).expect("text"),
        format!("{CANNOT_READ}\n")
    );
}

/// Section 13.5: "a round robin's round prints its lines once, after its
/// boards". A played round robin of eight: each round that counted has
/// one line for each pack placed so far, in slot and purchase order, and
/// no pack twice, though its player may fight on one board and stand as a
/// copy on another (R16.5); round 1's lines hold the experience of every
/// board, so players of all four boards have earned some.
#[test]
fn section_13_5_xp_prints_a_round_robins_round_once_after_its_boards() {
    let (path, file) = played_on("xp-rr", "rr-8", 7, 3);
    let text = stdout_of(&["xp", &path]);
    let lines = lines_of(&text, "xp");
    assert_eq!(lines.len(), text.lines().count(), "only xp lines");
    let mut placed: Vec<(u8, u32)> = Vec::new();
    let mut expected: Vec<(String, String, String)> = Vec::new();
    for round in &file.rounds {
        for plan in &round.plans {
            // The drops of a card are placed after the packs bought (R8.22).
            let decoded = decode_round_plan(&plan.plan).expect("a plan");
            let dropped = decoded.drops.iter().map(|drop| &drop.pack);
            let packs = decoded.packs.iter().chain(dropped);
            placed.extend(packs.map(|pack| (plan.slot, pack.first_unit_id.0)));
        }
        assert_eq!(round.attempts.len(), 1);
        assert_eq!(round.attempts[0].status, AttemptStatus::Verified);
        // Slot order, and within a slot the order bought: the sort keeps
        // the order of equal slots.
        placed.sort_by_key(|&(slot, _)| slot);
        expected.extend(
            placed
                .iter()
                .map(|&(slot, id)| (round.round.to_string(), slot.to_string(), id.to_string())),
        );
    }
    let printed: Vec<(String, String, String)> = lines
        .iter()
        .map(|line| {
            (
                line[1].to_string(),
                line[2].to_string(),
                line[3].to_string(),
            )
        })
        .collect();
    assert_eq!(printed, expected);
    assert_eq!(file.rounds.len(), 3);

    // Round 1: four boards of two players (`pairs 1 BOARD SEAT0 SEAT1
    // pair`), and on each board somebody's pack has experience.
    let run = stdout_of(&["run", &path]);
    let boards: Vec<[String; 2]> = lines_of(&run, "pairs")
        .iter()
        .filter(|pair| pair[1] == "1")
        .map(|pair| [pair[3].to_string(), pair[4].to_string()])
        .collect();
    assert_eq!(boards.len(), 4);
    for seats in &boards {
        let earned = lines.iter().any(|line| {
            line[1] == "1" && seats.iter().any(|seat| seat == line[2]) && line[6] != "0"
        });
        assert!(earned, "board of {seats:?}");
    }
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

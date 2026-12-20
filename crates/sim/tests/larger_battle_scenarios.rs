//! The two benchmark scenarios of the second milestone (SPECS.md section
//! 16.9): `ffa4-3000` and `rr8-4000`, exactly as written there, on top of
//! `ffa-5000` and `duel-2000` of section 9.3.

mod common;

use common::run;
use sim::data::{LayoutId, layout, techs_for, wall_layout};
use sim::field::{cell_of, field_size, is_blocked};
use sim::num::{Fx, PackId, Rng, Slot, TeamId, UnitId, Vec2};
use sim::scenario::{self, Scenario};
use sim::state::{effective_stats, tech_levels};
use sim::{BattleState, UnitKind, WallLayoutId};

const FFA4_3000: &str = "ffa4-3000";
const RR8_4000: &str = "rr8-4000";

fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// Each player's 750 units in `ffa4-3000`: the counts of `ffa-5000` (254,
/// 93, 62, 37, 37, 31, 25, 25, 25, 12, 12, 6, 6) times 6, divided by 5 and
/// rounded down: 304, 111, 74, 44, 44, 37, 30, 30, 30, 14, 14, 7, 7, which
/// add up to 746; the remainder of 4 joins the Chaff.
const FFA4_3000_ARMY: [(UnitKind, u32); 13] = [
    (UnitKind::Chaff, 308),
    (UnitKind::Skirmisher, 111),
    (UnitKind::Scout, 74),
    (UnitKind::Striker, 44),
    (UnitKind::Ranger, 44),
    (UnitKind::Bruiser, 37),
    (UnitKind::Sentinel, 30),
    (UnitKind::Dragoon, 30),
    (UnitKind::Berserker, 30),
    (UnitKind::Interceptor, 14),
    (UnitKind::Artillery, 14),
    (UnitKind::Shield, 7),
    (UnitKind::Sniper, 7),
];

/// The kind of unit p of an army given as (kind, count) in order.
fn kind_of_unit(army: &[(UnitKind, u32)], p: u32) -> UnitKind {
    let mut first = 0;
    for &(kind, count) in army {
        if p < first + count {
            return kind;
        }
        first += count;
    }
    panic!("unit {p} is past the army");
}

/// What every scenario's state holds at tick 0 (R8.14), and section 9.3's
/// one limit: no unit in a blocked cell; nor outside the arena.
fn assert_starts_as_a_battle(name: &str, state: &BattleState) {
    assert_eq!(state.tick, 0, "{name}");
    assert_eq!(state.next_projectile_id, 1, "{name}");
    assert_eq!(state.spawn_count, [0; Slot::COUNT], "{name}");
    assert!(state.projectiles.is_empty(), "{name}");
    assert!(
        state.units.windows(2).all(|pair| pair[0].id < pair[1].id),
        "{name}: the units are not in ascending ID order, each once"
    );
    let teams: Vec<TeamId> = state.players.iter().map(|p| p.team).collect();
    let field_teams: Vec<TeamId> = state.fields.iter().map(|f| f.team).collect();
    assert_eq!(field_teams, teams, "{name}: one field per team");
    let size = field_size(state.arena_width, state.arena_height);
    for unit in &state.units {
        assert!(unit.alive, "{name}");
        assert_eq!(unit.start_pos, unit.pos, "{name}");
        assert_eq!(unit.anchor, unit.pos, "{name}");
        assert_eq!(unit.target, UnitId::NONE, "{name}");
        let owner = state.player(unit.owner).expect("the unit's owner");
        let stats = owner.stats[unit.kind as usize];
        assert_eq!((unit.hp, unit.barrier_hp), (stats.max_hp, stats.barrier_hp));
        assert!(
            !is_blocked(&state.walls, cell_of(size, unit.pos)),
            "{name}: unit {:?} stands in a blocked cell",
            unit.id
        );
        assert!(
            unit.pos.x > Fx::ZERO
                && unit.pos.y > Fx::ZERO
                && unit.pos.x < state.arena_width
                && unit.pos.y < state.arena_height,
            "{name}: unit {:?} stands outside the arena",
            unit.id
        );
    }
}

/// Section 16.9, `ffa4-3000`: "the `ffa-4` layout without walls, 750 units
/// for each of the four players, in the order and proportions of `ffa-5000`
/// scaled by 6/5 ..., standing in rows from the inner edge of their zone in
/// the pattern of `ffa-5000`".
///
/// The pattern of `ffa-5000` (section 9.3) is rows 16 apart, the first 48
/// from the zone's edge, of units 16 apart, the first 18 from the row's
/// end; a row holds as many as leave at least 18 at its far end too: 25 in a zone
/// 420 wide, and so 100 in one 1,620 long (18 + 16 x 99 = 1,602). Slot 0's
/// zone is x 630 to 2,250 and y 2,250 to 2,880, its inner edge y = 2,250:
/// unit p stands at x = 630 + 18 + 16 x (p % 100), y = 2,250 + 48 + 16 x
/// (p / 100). Every other seat is the one before it turned a quarter turn
/// about (1,440, 1,440) (section 16.1), its units with it.
#[test]
fn section_16_9_ffa4_3000() {
    let scenario = scenario::build(FFA4_3000).expect("ffa4-3000 is built by name");
    assert_eq!(scenario.name, FFA4_3000);
    assert_eq!(scenario.ticks, 900);
    let state = &scenario.state;
    assert_starts_as_a_battle(FFA4_3000, state);

    // The `ffa-4` layout without walls; no techs and round seed 1, as in
    // `ffa-5000`.
    let ffa_4 = layout(LayoutId::Ffa4);
    assert_eq!(state.arena_width, Fx::from_int(2_880));
    assert_eq!(state.arena_height, Fx::from_int(2_880));
    assert!(state.walls.is_empty());
    assert_eq!(state.rng, Rng::from_seed(1));
    assert_eq!(state.players.len(), 4);
    for (player, slot) in state.players.iter().zip(0u8..) {
        assert_eq!(player.slot, Slot(slot));
        assert_eq!(player.team, TeamId(slot), "a team of their own");
        for kind in UnitKind::ALL {
            assert_eq!(player.stats[kind as usize], effective_stats(kind, &[]));
            assert_eq!(player.techs[kind as usize], tech_levels(&[]));
        }
    }

    assert_eq!(FFA4_3000_ARMY.iter().map(|(_, n)| n).sum::<u32>(), 750);
    assert_eq!(state.units.len(), 3_000);
    for seat in ffa_4.seats {
        let slot = seat.slot;
        for p in 0u32..750 {
            let id = UnitId::from_parts(slot, p + 1);
            let unit = state.unit(id).unwrap_or_else(|| panic!("no unit {id:?}"));
            let along = 18 + 16 * (p % 100) as i32;
            let inward = 48 + 16 * (p / 100) as i32;
            let expected = match slot.0 {
                0 => point(630 + along, 2_250 + inward),
                1 => point(630 - inward, 630 + along),
                2 => point(2_250 - along, 630 - inward),
                _ => point(2_250 + inward, 2_250 - along),
            };
            assert_eq!(unit.pos, expected, "slot {slot:?} unit {p}");
            assert_eq!(unit.kind, kind_of_unit(&FFA4_3000_ARMY, p), "unit {p}");
            assert_eq!(unit.owner, slot);
            assert_eq!(unit.team, seat.team);
            assert_eq!(unit.pack_id, PackId(id.0), "unit {p} is its own pack");
            // Every unit stands inside its owner's deploy zone.
            let zone = seat.deploy_zone;
            assert!(
                unit.pos.x > zone.min.x
                    && unit.pos.x < zone.max.x
                    && unit.pos.y > zone.min.y
                    && unit.pos.y < zone.max.y,
                "slot {slot:?} unit {p} is outside the zone"
            );
        }
    }
    // By hand: slot 0's first unit, and its last, p = 749: place 49 of row
    // 7, at (630 + 18 + 784, 2,250 + 48 + 112).
    let first = state.unit(UnitId(1)).expect("unit 1");
    assert_eq!(
        (first.kind, first.pos),
        (UnitKind::Chaff, point(648, 2_298))
    );
    let last = state.unit(UnitId(750)).expect("unit 750");
    assert_eq!(
        (last.kind, last.pos),
        (UnitKind::Sniper, point(1_432, 2_410))
    );
    // Slot 2 faces slot 0: its first unit is slot 0's turned a half turn.
    let facing = state
        .unit(UnitId(0x0200_0000 | 1))
        .expect("unit 1 of slot 2");
    assert_eq!(facing.pos, point(2_880 - 648, 2_880 - 2_298));
}

/// Section 16.9, `rr8-4000`: "four boards of the duel layout with wall
/// layout 2, each holding two players of 500 units in the first 500 places
/// of the order of `duel-2000`, standing as in `duel-2000`".
///
/// The first 500 places of `duel-2000` are its 400 Chaff and the first 100
/// of its Skirmishers. Board b (1 to 4) holds slots 2b - 2 and 2b - 1, the
/// lower slot in board seat 0 (R16.4), which stands as slot 0 of
/// `duel-2000` and the other as its slot 1. What the section leaves out is
/// as in `duel-2000`: every tech of every kind, and round seed 1.
#[test]
fn section_16_9_rr8_4000() {
    assert!(
        scenario::build(RR8_4000).is_none(),
        "rr8-4000 is four states, not one"
    );
    let boards = scenario::build_boards(RR8_4000).expect("rr8-4000 is built by name");
    assert_eq!(boards.len(), 4);
    let duel = layout(LayoutId::Duel);
    let pillars = wall_layout(WallLayoutId(2)).expect("wall layout 2").walls;
    let mut units = 0;
    for (board, lower_slot) in boards.iter().zip([0u8, 2, 4, 6]) {
        let name = format!("rr8-4000 board {}", lower_slot / 2 + 1);
        assert_eq!(board.name, RR8_4000);
        assert_eq!(board.ticks, 900);
        let state = &board.state;
        assert_starts_as_a_battle(&name, state);
        assert_eq!(state.arena_width, duel.arena_width, "{name}");
        assert_eq!(state.arena_height, duel.arena_height, "{name}");
        assert_eq!(state.walls, pillars, "{name}");
        assert_eq!(state.rng, Rng::from_seed(1), "{name}");

        // The pair's two players only (R16.6), each a team of their own.
        assert_eq!(state.players.len(), 2, "{name}");
        for (player, slot) in state.players.iter().zip(lower_slot..) {
            assert_eq!(player.slot, Slot(slot), "{name}");
            assert_eq!(player.team, TeamId(slot), "{name}");
            for kind in UnitKind::ALL {
                let techs = techs_for(kind);
                assert_eq!(player.stats[kind as usize], effective_stats(kind, techs));
                assert_eq!(player.techs[kind as usize], tech_levels(techs));
            }
        }

        assert_eq!(state.units.len(), 1_000, "{name}");
        units += state.units.len();
        for board_seat in 0u8..2 {
            let slot = Slot(lower_slot + board_seat);
            for p in 0u32..500 {
                let id = UnitId::from_parts(slot, p + 1);
                let unit = state.unit(id).unwrap_or_else(|| panic!("no unit {id:?}"));
                let column = (p / 64) as i32;
                let row = (p % 64) as i32;
                let x = if board_seat == 0 {
                    36 + 24 * column
                } else {
                    1_404 - 24 * column
                };
                assert_eq!(unit.pos, point(x, 84 + 24 * row), "{name} unit {p}");
                let kind = if p < 400 {
                    UnitKind::Chaff
                } else {
                    UnitKind::Skirmisher
                };
                assert_eq!(unit.kind, kind, "{name} unit {p}");
                assert_eq!(unit.owner, slot, "{name}");
                assert_eq!(unit.team, TeamId(slot.0), "{name}");
                assert_eq!(unit.pack_id, PackId(id.0), "{name}");
            }
        }
    }
    assert_eq!(units, 4_000);

    // Board 1 is `duel-2000` cut to its first 500 places for each player.
    let whole = scenario::build("duel-2000").expect("duel-2000").state;
    for unit in &boards[0].state.units {
        let in_duel = whole.unit(unit.id).expect("the same unit in duel-2000");
        assert_eq!(unit, in_duel);
    }
}

/// Section 16.9: the two scenarios are built by name. `sim`'s list holds
/// the scenarios of one battle that run to their end; the harness lists
/// these two after it, with `rr8-1`, and the golden file follows that list.
#[test]
fn the_new_scenarios_are_built_by_name_and_only_their_own() {
    assert!(scenario::build_boards(FFA4_3000).is_none());
    assert!(scenario::build_boards("duel-2000").is_none());
    assert!(scenario::build_boards("").is_none());
    assert!(scenario::build("ffa4-3000 ").is_none());
    let names = scenario::names();
    assert!(!names.contains(&FFA4_3000) && !names.contains(&RR8_4000));
}

#[test]
fn building_them_twice_gives_the_same_states() {
    assert_eq!(scenario::build(FFA4_3000), scenario::build(FFA4_3000));
    assert_eq!(
        scenario::build_boards(RR8_4000),
        scenario::build_boards(RR8_4000)
    );
}

/// HR1: the same battle run twice gives the same state at every tick; the
/// four teams of `ffa4-3000` each rebuild their field (R16.2) and move.
#[test]
fn ffa4_3000_runs_the_same_twice() {
    let Scenario { state, .. } = scenario::build(FFA4_3000).expect("ffa4-3000");
    let first = run(state.clone(), 12);
    let second = run(state.clone(), 12);
    assert_eq!(first.states.len(), 13);
    assert!(first.states == second.states, "the states differ");
    assert_eq!(first.events, second.events);
    assert!(first.states[12] != first.states[0], "nothing moved");
}

/// R16.6: "The battles are independent states": every board steps on its
/// own, the same twice.
#[test]
fn rr8_4000_boards_run_the_same_twice() {
    let boards = scenario::build_boards(RR8_4000).expect("rr8-4000");
    for (index, board) in boards.into_iter().enumerate() {
        let first = run(board.state.clone(), 6);
        let second = run(board.state, 6);
        assert_eq!(first.states.len(), 7, "board {index}");
        assert!(first.states == second.states, "board {index}");
        assert_eq!(first.events, second.events, "board {index}");
    }
}

/// Section 16.9: "Golden scenarios (13.8) gain one battle of each mode:
/// `ffa4-1`, a free-for-all round 1 with one fixed plan per seat and no
/// walls". It is in the list after the first milestone's scenarios, and
/// every seat's three packs stand inside its own deploy zone.
#[test]
fn section_16_9_ffa4_1_is_a_free_for_all_with_a_plan_per_seat() {
    let names = scenario::names();
    assert_eq!(names.last(), Some(&"ffa4-1"));
    assert_eq!(names[names.len() - 2], "walls-5");
    assert!(scenario::build_boards("ffa4-1").is_none());

    let Scenario { name, ticks, state } = scenario::build("ffa4-1").expect("ffa4-1");
    assert_eq!(name, "ffa4-1");
    assert_eq!(ticks, 2_700, "it runs until its battle ends");
    assert_starts_as_a_battle(name, &state);
    assert_eq!(state.arena_width, Fx::from_int(2880));
    assert_eq!(state.arena_height, Fx::from_int(2880));
    assert!(state.walls.is_empty());
    let teams: Vec<TeamId> = state.players.iter().map(|player| player.team).collect();
    assert_eq!(teams, [TeamId(0), TeamId(1), TeamId(2), TeamId(3)]);

    let mut kinds_seen = Vec::new();
    for seat in layout(LayoutId::Ffa4).seats {
        let own: Vec<_> = state
            .units
            .iter()
            .filter(|unit| unit.owner == seat.slot)
            .collect();
        let mut kinds: Vec<UnitKind> = own.iter().map(|unit| unit.kind).collect();
        kinds.dedup();
        assert_eq!(kinds.len(), 3, "three packs for slot {:?}", seat.slot);
        kinds_seen.extend(kinds);
        let zone = seat.deploy_zone;
        for unit in own {
            assert!(
                unit.pos.x > zone.min.x
                    && unit.pos.x < zone.max.x
                    && unit.pos.y > zone.min.y
                    && unit.pos.y < zone.max.y,
                "unit {:?} stands outside the zone of its seat",
                unit.id
            );
        }
    }
    kinds_seen.sort();
    kinds_seen.dedup();
    assert_eq!(kinds_seen.len(), 12, "twelve kinds, each once");

    // HR1: the same battle run twice gives the same states.
    let first = run(state.clone(), 60);
    let second = run(state, 60);
    assert!(first.states == second.states);
    assert!(first.states[60] != first.states[0], "nothing moved");
}

//! The fixed scenarios (SPECS.md sections 9.3 and 13.8): `duel-2000` and
//! `ffa-5000` exactly as section 9.3 writes them, and the golden set's
//! coverage as section 13.8 asks for it.

use std::collections::BTreeSet;

use sim::data::{LayoutId, layout, techs_for, wall_layout};
use sim::field::{cell_of, field_size, is_blocked};
use sim::num::{Fx, PackId, Rng, Slot, TeamId, UnitId, Vec2};
use sim::scenario::{self, Scenario};
use sim::state::{effective_stats, tech_levels};
use sim::{BattleState, Tech, UnitKind, WallLayoutId};

const DUEL_2000: &str = "duel-2000";
const FFA_5000: &str = "ffa-5000";

fn build(name: &str) -> Scenario {
    scenario::build(name).unwrap_or_else(|| panic!("no scenario {name}"))
}

fn whole(n: i32) -> Fx {
    Fx::from_int(n)
}

fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: whole(x),
        y: whole(y),
    }
}

/// The golden scenarios other than the two of section 9.3.
fn small_scenarios() -> Vec<Scenario> {
    scenario::names()
        .into_iter()
        .filter(|name| *name != DUEL_2000 && *name != FFA_5000)
        .map(build)
        .collect()
}

/// The kinds of the units of `slot`, each once.
fn kinds_of(state: &BattleState, slot: u8) -> BTreeSet<UnitKind> {
    state
        .units
        .iter()
        .filter(|unit| unit.owner == Slot(slot))
        .map(|unit| unit.kind)
        .collect()
}

#[test]
fn every_name_builds_its_own_scenario_and_no_other_name_does() {
    let names = scenario::names();
    let unique: BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(unique.len(), names.len(), "a name is listed twice");
    assert!(names.contains(&DUEL_2000));
    assert!(names.contains(&FFA_5000));
    for name in &names {
        assert!(
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{name:?} is not a plain word for the command line"
        );
        let scenario = build(name);
        assert_eq!(scenario.name, *name);
        assert!(scenario.ticks > 0, "{name} runs no tick");
        assert!(
            scenario.ticks <= 2_700,
            "{name} runs past the longest battle"
        );
    }
    assert!(scenario::build("no-such-scenario").is_none());
    assert!(scenario::build("").is_none());
    assert!(scenario::build("DUEL-2000").is_none());
}

#[test]
fn building_a_scenario_twice_gives_the_same_state() {
    for name in scenario::names() {
        assert_eq!(build(name), build(name), "{name}");
    }
}

/// R8.14: what a state at tick 0 holds, for every scenario.
#[test]
fn every_scenario_starts_as_a_battle_is_created() {
    for name in scenario::names() {
        let Scenario { state, .. } = build(name);
        assert_eq!(state.tick, 0, "{name}");
        assert_eq!(state.next_projectile_id, 1, "{name}");
        assert_eq!(state.spawn_count, [0; Slot::COUNT], "{name}");
        assert!(state.projectiles.is_empty(), "{name}");
        assert!(!state.units.is_empty(), "{name} has no units");
        assert!(
            state.units.windows(2).all(|pair| pair[0].id < pair[1].id),
            "{name}: the units are not in ascending ID order, each once"
        );

        // One field per team that has a player, in ascending team order.
        let mut teams: Vec<TeamId> = state.players.iter().map(|p| p.team).collect();
        teams.sort_unstable();
        teams.dedup();
        let field_teams: Vec<TeamId> = state.fields.iter().map(|f| f.team).collect();
        assert_eq!(field_teams, teams, "{name}: the fields");
        let size = field_size(state.arena_width, state.arena_height);
        for field in &state.fields {
            assert_eq!(
                field.cells.len(),
                (size.cols * size.rows) as usize,
                "{name}: the cells of team {:?}",
                field.team
            );
        }

        assert!(
            state.players.windows(2).all(|p| p[0].slot < p[1].slot),
            "{name}: the players are not in slot order"
        );
        for unit in &state.units {
            let owner = state
                .player(unit.owner)
                .unwrap_or_else(|| panic!("{name}: unit {:?} has no owner", unit.id));
            let stats = owner.stats[unit.kind as usize];
            assert_eq!(unit.id.owner(), unit.owner, "{name}");
            assert!(!unit.id.is_spawned(), "{name}");
            assert_eq!(unit.team, owner.team, "{name}");
            assert!(unit.alive, "{name}");
            assert_eq!(unit.hp, stats.max_hp, "{name}");
            assert_eq!(unit.barrier_hp, stats.barrier_hp, "{name}");
            assert_eq!(unit.start_pos, unit.pos, "{name}");
            assert_eq!(unit.anchor, unit.pos, "{name}");
            assert_eq!(unit.target, UnitId::NONE, "{name}");
            assert_eq!(unit.cooldown, Fx::ZERO, "{name}");
            assert_eq!(
                (unit.slow_ticks, unit.still_ticks, unit.expendable_ticks),
                (0, 0, 0)
            );
            assert_eq!(unit.expendable_stacks, 0, "{name}");
            assert!(!unit.charge_used, "{name}");
            assert_eq!(
                (unit.damage_dealt, unit.damage_soaked, unit.kills),
                (0, 0, 0)
            );
        }
    }
}

/// Section 9.3: "no scenario puts a unit in a blocked cell (R8.2)". The
/// scenarios also keep every unit inside the arena.
#[test]
fn no_scenario_puts_a_unit_in_a_blocked_cell_or_outside_the_arena() {
    for name in scenario::names() {
        let Scenario { state, .. } = build(name);
        let size = field_size(state.arena_width, state.arena_height);
        for unit in &state.units {
            assert!(
                !is_blocked(&state.walls, cell_of(size, unit.pos)),
                "{name}: unit {:?} stands in a blocked cell at {:?}",
                unit.id,
                unit.pos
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
}

/// Section 9.3: the order of each player's 1,000 units in `duel-2000`.
const DUEL_2000_ARMY: [(UnitKind, u32); 13] = [
    (UnitKind::Chaff, 400),
    (UnitKind::Skirmisher, 150),
    (UnitKind::Scout, 100),
    (UnitKind::Striker, 60),
    (UnitKind::Ranger, 60),
    (UnitKind::Bruiser, 50),
    (UnitKind::Sentinel, 40),
    (UnitKind::Dragoon, 40),
    (UnitKind::Berserker, 40),
    (UnitKind::Interceptor, 20),
    (UnitKind::Artillery, 20),
    (UnitKind::Shield, 10),
    (UnitKind::Sniper, 10),
];

/// Section 9.3: the order of each player's 625 units in `ffa-5000`.
const FFA_5000_ARMY: [(UnitKind, u32); 13] = [
    (UnitKind::Chaff, 254),
    (UnitKind::Skirmisher, 93),
    (UnitKind::Scout, 62),
    (UnitKind::Striker, 37),
    (UnitKind::Ranger, 37),
    (UnitKind::Bruiser, 31),
    (UnitKind::Sentinel, 25),
    (UnitKind::Dragoon, 25),
    (UnitKind::Berserker, 25),
    (UnitKind::Interceptor, 12),
    (UnitKind::Artillery, 12),
    (UnitKind::Shield, 6),
    (UnitKind::Sniper, 6),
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

#[test]
fn section_9_3_the_armies_add_up() {
    assert_eq!(DUEL_2000_ARMY.iter().map(|(_, n)| n).sum::<u32>(), 1_000);
    assert_eq!(FFA_5000_ARMY.iter().map(|(_, n)| n).sum::<u32>(), 625);
    // Section 9.3 lists the 13 kinds of the first milestone: every kind but
    // the Echo and the Seeder, which the armies of the benchmark do not field (section
    // 17.11 keeps them as they are).
    let first_milestone: BTreeSet<UnitKind> = UnitKind::ALL
        .into_iter()
        .filter(|kind| *kind != UnitKind::Echo && *kind != UnitKind::Seeder)
        .collect();
    let kinds: BTreeSet<UnitKind> = DUEL_2000_ARMY.iter().map(|(k, _)| *k).collect();
    assert_eq!(kinds, first_milestone);
    let kinds: BTreeSet<UnitKind> = FFA_5000_ARMY.iter().map(|(k, _)| *k).collect();
    assert_eq!(kinds, first_milestone);
}

#[test]
fn section_9_3_duel_2000() {
    let scenario = build(DUEL_2000);
    assert_eq!(scenario.ticks, 900);
    let state = &scenario.state;

    // The `duel` layout with wall layout 2. Round seed 1.
    let duel = layout(LayoutId::Duel);
    assert_eq!(state.arena_width, duel.arena_width);
    assert_eq!(state.arena_height, duel.arena_height);
    assert_eq!(state.arena_width, whole(1_440));
    assert_eq!(state.arena_height, whole(2_520));
    assert_eq!(
        state.walls,
        wall_layout(WallLayoutId(2)).expect("wall layout 2").walls
    );
    assert_eq!(state.rng, Rng::from_seed(1));

    // Two players; both own every tech of every kind, applied in the order
    // of section 12.3.
    assert_eq!(state.players.len(), 2);
    for (player, slot) in state.players.iter().zip(0u8..) {
        assert_eq!(player.slot, Slot(slot));
        assert_eq!(player.team, TeamId(slot));
        for kind in UnitKind::ALL {
            let techs = techs_for(kind);
            assert_eq!(
                player.stats[kind as usize],
                effective_stats(kind, techs),
                "{kind:?}"
            );
            assert_eq!(player.techs[kind as usize], tech_levels(techs), "{kind:?}");
        }
    }

    // 1,000 units each, numbered p = 0 to 999, at the positions of 9.3.
    assert_eq!(state.units.len(), 2_000);
    for slot in 0u8..2 {
        for p in 0u32..1_000 {
            let id = UnitId::from_parts(Slot(slot), p + 1);
            let unit = state.unit(id).unwrap_or_else(|| panic!("no unit {id:?}"));
            let column = (p / 64) as i32;
            let row = (p % 64) as i32;
            let x = if slot == 0 {
                36 + 24 * column
            } else {
                1_404 - 24 * column
            };
            assert_eq!(unit.pos, point(x, 84 + 24 * row), "slot {slot} unit {p}");
            assert_eq!(unit.kind, kind_of_unit(&DUEL_2000_ARMY, p), "unit {p}");
            assert_eq!(unit.owner, Slot(slot));
            assert_eq!(unit.team, TeamId(slot));
            assert_eq!(unit.pack_id, PackId(id.0), "unit {p} is its own pack");
        }
    }
    // Spot checks against the formula, by hand.
    let first = state.unit(UnitId(1)).expect("unit 1");
    assert_eq!((first.kind, first.pos), (UnitKind::Chaff, point(36, 84)));
    let last = state.unit(UnitId(0x0100_0000 | 1_000)).expect("unit 1000");
    // p = 999: column 15, row 39: x = 1,404 - 360, y = 84 + 936.
    assert_eq!(
        (last.kind, last.pos),
        (UnitKind::Sniper, point(1_044, 1_020))
    );
}

#[test]
fn section_9_3_ffa_5000() {
    let scenario = build(FFA_5000);
    assert_eq!(scenario.ticks, 900);
    let state = &scenario.state;

    // The `test-8` layout without walls, no techs, round seed 1.
    let test_8 = layout(LayoutId::Test8);
    assert_eq!(state.arena_width, test_8.arena_width);
    assert_eq!(state.arena_height, test_8.arena_height);
    assert!(state.walls.is_empty());
    assert_eq!(state.rng, Rng::from_seed(1));
    assert_eq!(state.players.len(), 8);
    for (player, slot) in state.players.iter().zip(0u8..) {
        assert_eq!(player.slot, Slot(slot));
        assert_eq!(player.team, TeamId(slot));
        for kind in UnitKind::ALL {
            assert_eq!(player.stats[kind as usize], effective_stats(kind, &[]));
            assert_eq!(player.techs[kind as usize], tech_levels(&[]));
        }
    }

    assert_eq!(state.units.len(), 5_000);
    for seat in test_8.seats {
        let slot = seat.slot;
        let lowest = seat.deploy_zone.min;
        for p in 0u32..625 {
            let id = UnitId::from_parts(slot, p + 1);
            let unit = state.unit(id).unwrap_or_else(|| panic!("no unit {id:?}"));
            let expected = Vec2 {
                x: lowest.x + whole(18 + 16 * (p % 25) as i32),
                y: lowest.y + whole(48 + 16 * (p / 25) as i32),
            };
            assert_eq!(unit.pos, expected, "slot {slot:?} unit {p}");
            assert_eq!(unit.kind, kind_of_unit(&FFA_5000_ARMY, p), "unit {p}");
            assert_eq!(unit.team, seat.team);
            assert_eq!(unit.pack_id, PackId(id.0));
        }
    }
    // Slot 5's zone starts at (420, 480); its unit p = 624 stands at
    // (420 + 18 + 384, 480 + 48 + 384), by hand.
    let last = state.unit(UnitId(0x0500_0000 | 625)).expect("unit");
    assert_eq!((last.kind, last.pos), (UnitKind::Sniper, point(822, 912)));
}

/// Section 13.8: each kind against each of three others. A scenario counts
/// when each side has units of one kind only, the two kinds differing.
#[test]
fn section_13_8_each_kind_meets_at_least_three_others() {
    let mut opponents: Vec<BTreeSet<UnitKind>> = vec![BTreeSet::new(); UnitKind::COUNT];
    for scenario in small_scenarios() {
        let state = &scenario.state;
        if state.players.len() != 2 {
            continue;
        }
        let left = kinds_of(state, 0);
        let right = kinds_of(state, 1);
        if let ([a], [b]) = (
            left.iter().collect::<Vec<_>>().as_slice(),
            right.iter().collect::<Vec<_>>().as_slice(),
        ) && a != b
        {
            opponents[**a as usize].insert(**b);
            opponents[**b as usize].insert(**a);
        }
    }
    for kind in UnitKind::ALL {
        assert!(
            opponents[kind as usize].len() >= 3,
            "{kind:?} meets only {:?}",
            opponents[kind as usize]
        );
    }
}

/// Section 13.8: every tech in use at least once, outside the two benchmark
/// scenarios: some player owns it for a kind it applies to and has units of
/// that kind.
#[test]
fn section_13_8_every_tech_is_owned_by_a_player_with_units_of_its_kind() {
    let mut in_use: BTreeSet<Tech> = BTreeSet::new();
    for scenario in small_scenarios() {
        let state = &scenario.state;
        for player in &state.players {
            for kind in kinds_of(state, player.slot.0) {
                for &tech in techs_for(kind) {
                    if player.techs[kind as usize].has(tech) {
                        in_use.insert(tech);
                    }
                }
            }
        }
    }
    let missing: Vec<Tech> = Tech::ALL
        .into_iter()
        .filter(|tech| !in_use.contains(tech))
        .collect();
    assert!(missing.is_empty(), "techs not in use: {missing:?}");
}

/// Section 13.8: each wall layout, with armies on both sides of the walls;
/// and a battle of eight teams on `test-8` (TC4).
#[test]
fn section_13_8_each_wall_layout_and_eight_teams_are_covered() {
    let scenarios = small_scenarios();
    // The duel's wall layouts are 1 to 5 (section 12.5).
    for number in 1..=5 {
        let walls = wall_layout(WallLayoutId(number))
            .expect("a wall layout")
            .walls;
        let found = scenarios.iter().find(|s| s.state.walls == walls);
        let scenario = found.unwrap_or_else(|| panic!("no scenario with wall layout {number}"));
        assert_eq!(scenario.state.arena_width, whole(1_440));
        assert!(kinds_of(&scenario.state, 0).len() > 1, "{}", scenario.name);
        assert!(kinds_of(&scenario.state, 1).len() > 1, "{}", scenario.name);
    }
    let eight = scenarios
        .iter()
        .find(|s| s.state.players.len() == 8)
        .expect("a golden scenario with eight players");
    assert_eq!(eight.state.arena_width, whole(1_680));
    assert_eq!(eight.state.arena_height, whole(960));
    for slot in 0..8 {
        assert!(!kinds_of(&eight.state, slot).is_empty(), "slot {slot}");
    }
    assert_eq!(eight.ticks, 2_700, "it runs to the end");
}

//! Tests of beacons in battle (SPECS.md R20.25, "In battle", in section
//! 8.4; AC123 for Mobile Beacon and Command Beacon).

use super::{move_units, next_route_point};
use crate::data::{LayoutId, UnitKind, Wall, WallLayoutId, pack};
use crate::field::{blocked_rect, build_fields, follow_field, segment_touches_rect};
use crate::num::{Fx, Slot, UnitId, Vec2, step_towards};
use crate::rules::{PlacedPack, PlannedBeacon, new_match};
use crate::state::{BattleState, BattleStatus, TickFrame, create_battle, step};
use crate::testing::{RAW_1, SLOT_1, battle, frame_of, point, unit, wall};

const ENEMY: u32 = SLOT_1 | 1;

/// A Striker's move speed per tick: 70 / 30, raw 152,917 (section 12.13).
const STRIKER_SPEED: Fx = Fx::from_raw(152_917);

/// A battle in the test arena, 960 by 1,680, in which player 0 has a beacon
/// centred on (100, 100) with its bend at (100, 800) and its end at (500,
/// 800), and a Striker at `from` that follows it with `route_left` points
/// to go and the offset (30, 0).
fn following(walls: Vec<Wall>, from: Vec2, route_left: u8) -> BattleState {
    let mut state = battle(walls, vec![unit(1, UnitKind::Striker, from)]);
    state.players[0].beacon = Some(PlannedBeacon {
        centre: point(100, 100),
        bend: point(100, 800),
        end: point(500, 800),
    });
    state.units[0].route_left = route_left;
    state.units[0].route_offset = point(30, 0);
    state
}

/// `state` with a Chaff of the other player at `pos`, the target of unit 0.
fn aiming_at(mut state: BattleState, pos: Vec2) -> BattleState {
    state.units.push(unit(ENEMY, UnitKind::Chaff, pos));
    state.units[0].target = UnitId(ENEMY);
    state
}

/// Runs step 3 of the tick on `state` once.
fn run(state: &mut BattleState) {
    let mut frame = frame_of(state);
    move_units(state, &mut frame);
}

/// Where unit 0 of `state` stands after a step of its own towards `goal`.
fn one_step(state: &BattleState, goal: Vec2) -> Vec2 {
    let from = state.units[0].pos;
    from + step_towards(from, goal, STRIKER_SPEED)
}

// ---- R8.14: who follows ----

#[test]
fn r20_25_the_units_within_80_of_the_centre_at_the_start_follow_the_beacon() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let centre = point(300, 300);
    let drawn = PlannedBeacon {
        centre,
        bend: point(300, 600),
        end: point(600, 600),
    };
    state.players[0].beacon = Some(drawn);
    // Snipers are single units, so a pack's centre is its unit's place:
    // exactly 80 away along x, raw 1 further, and 48 by 64, which is 80.
    let mut beyond = point(220, 300);
    beyond.x -= RAW_1;
    let places = [
        (centre, true),
        (point(380, 300), true),
        (beyond, false),
        (point(348, 364), true),
        (point(349, 364), false),
    ];
    let packs = |slot: u8| {
        (1u32..)
            .zip(places)
            .map(|(counter, (at, _))| {
                let first = UnitId::from_parts(Slot(slot), counter);
                PlacedPack::new(UnitKind::Sniper, at, false, first, 1)
            })
            .collect::<Vec<_>>()
    };
    state.players[0].packs = packs(0);
    // The other player's units at the same places follow nothing.
    state.players[1].packs = packs(1);
    let battle = create_battle(&state, 1);
    assert_eq!(battle.players[0].beacon, Some(drawn));
    assert_eq!(battle.players[1].beacon, None);
    for (unit, (at, follows)) in battle.units.iter().zip(places.iter().chain(&places)) {
        let expected = if *follows && unit.owner == Slot(0) {
            (2, *at - centre)
        } else {
            (0, Vec2::ZERO)
        };
        assert_eq!((unit.route_left, unit.route_offset), expected, "{at:?}");
    }
}

// ---- Walking the path ----

#[test]
fn r20_25_a_follower_walks_to_the_bend_and_then_to_the_end_each_moved_by_its_offset() {
    // P71.7: every follower walks the same shape from its own start.
    for (left, goal) in [(2, point(130, 800)), (1, point(530, 800))] {
        let mut state = following(Vec::new(), point(130, 100), left);
        let expected = one_step(&state, goal);
        run(&mut state);
        assert_eq!(state.units[0].pos, expected);
        assert_eq!(state.units[0].route_left, left);
    }
    // With no point left the unit moves as any other: it has no target and
    // there is no field, so it stays.
    let mut done = following(Vec::new(), point(130, 100), 0);
    run(&mut done);
    assert_eq!(done.units[0].pos, point(130, 100));
}

#[test]
fn r20_25_a_target_out_of_range_does_not_draw_a_follower_off_its_path() {
    // The Chaff is 700 to the right, far beyond a Striker's range.
    let mut state = aiming_at(following(Vec::new(), point(130, 100), 2), point(830, 100));
    let expected = one_step(&state, point(130, 800));
    run(&mut state);
    assert_eq!(state.units[0].pos, expected);
}

#[test]
fn r20_25_a_follower_holds_for_a_target_in_range_and_steps_away_from_one_too_near() {
    let mut state = aiming_at(following(Vec::new(), point(130, 100), 2), point(180, 100));
    run(&mut state);
    assert_eq!(state.units[0].pos, point(130, 100), "it holds and fights");
    assert_eq!(state.units[0].route_left, 2);

    // An Artillery has a minimum range: with the Chaff 50 to its right it
    // walks straight left, away from it.
    let mut state = aiming_at(following(Vec::new(), point(400, 100), 2), point(450, 100));
    let artillery = unit(1, UnitKind::Artillery, point(400, 100));
    state.units[0] = crate::state::Unit {
        target: UnitId(ENEMY),
        route_left: 2,
        ..artillery
    };
    let speed = state.stats_of(&state.units[0]).move_speed_per_tick;
    run(&mut state);
    let mut expected = point(400, 100);
    expected.x -= speed;
    assert_eq!(state.units[0].pos, expected);
}

#[test]
fn r20_25_a_follower_does_not_go_after_a_target_in_range_that_a_wall_hides() {
    // The Chaff is 100 to the right, within a Striker's 160, behind a wall:
    // no line of sight, so the follower's wish is to walk, and it walks on.
    let hiding = wall(point(180, 100), 10, 40);
    let mut state = aiming_at(following(vec![hiding], point(130, 100), 2), point(230, 100));
    let expected = one_step(&state, point(130, 800));
    run(&mut state);
    // The blocked cells of the wall begin at 150 or more: the way down is
    // clear.
    assert_eq!(state.units[0].pos, expected);
}

#[test]
fn r20_25_a_frozen_follower_does_not_walk() {
    let mut state = following(Vec::new(), point(130, 100), 2);
    state.units[0].frozen_ticks = 5;
    run(&mut state);
    assert_eq!(state.units[0].pos, point(130, 100));
}

#[test]
fn r20_25_a_follower_whose_line_a_wall_crosses_follows_the_field_that_tick() {
    // The wall lies across the way from (130, 600) to (130, 800).
    let blocking = wall(point(130, 700), 60, 15);
    let mut state = aiming_at(
        following(vec![blocking], point(130, 600), 2),
        point(800, 1_500),
    );
    build_fields(&mut state);
    let cell = follow_field(&state, state.units[0].team, point(130, 600)).expect("a way");
    let expected = one_step(&state, cell);
    run(&mut state);
    assert_eq!(state.units[0].pos, expected);
}

// ---- The unit's own points ----

#[test]
fn r20_25_a_point_beyond_the_arena_is_brought_inside_by_the_units_radius() {
    // The end (950, 5) moved by (30, -10) is (980, -5), outside the 960 by
    // 1,680 arena: it becomes (960 - r, r).
    let mut state = following(Vec::new(), point(600, 300), 1);
    if let Some(beacon) = &mut state.players[0].beacon {
        beacon.end = point(950, 5);
    }
    state.units[0].route_offset = point(30, -10);
    let radius = state.stats_of(&state.units[0]).radius;
    let corner = Vec2 {
        x: Fx::from_int(960) - radius,
        y: radius,
    };
    let expected = one_step(&state, corner);
    run(&mut state);
    assert_eq!(state.units[0].pos, expected);
}

#[test]
fn r20_25_a_point_that_falls_in_a_walls_blocked_cells_is_the_beacons_own() {
    // The end is (500, 800); moved by (30, 0) it lies in the blocked cells
    // of a wall round (560, 800), which leave (500, 800) free.
    let pillar = wall(point(560, 800), 30, 30);
    let blocked = blocked_rect(&pillar);
    assert!(blocked.min.x > point(500, 0).x && blocked.min.x <= point(530, 0).x);
    let mut state = following(vec![pillar], point(300, 800), 1);
    let expected = one_step(&state, point(500, 800));
    run(&mut state);
    assert_eq!(state.units[0].pos, expected);
}

#[test]
fn r20_25_the_beacons_own_point_is_brought_inside_too() {
    // The unit's place (90, 0) lies in a wall round (90, 20); the beacon's
    // own end (0, 0) is a corner, and becomes (r, r).
    let mut state = following(vec![wall(point(90, 20), 20, 20)], point(20, 300), 1);
    if let Some(beacon) = &mut state.players[0].beacon {
        beacon.end = Vec2::ZERO;
    }
    state.units[0].route_offset = point(90, 0);
    let radius = state.stats_of(&state.units[0]).radius;
    let corner = Vec2 {
        x: radius,
        y: radius,
    };
    let expected = one_step(&state, corner);
    run(&mut state);
    assert_eq!(state.units[0].pos, expected);
}

// ---- Reaching a point ----

#[test]
fn r20_25_a_point_is_reached_by_the_position_after_the_step() {
    // 22 above its bend it steps 2.33 down, to within 20 of it.
    let mut state = following(Vec::new(), point(130, 778), 2);
    run(&mut state);
    assert_eq!(state.units[0].route_left, 1);
    // Pushed away by another unit from 20 above to further off it does not
    // reach it: the frozen follower stands on the edge of the reach, and a
    // unit just below it pushes it up.
    let mut state = following(Vec::new(), point(130, 780), 2);
    state.units[0].frozen_ticks = 5;
    state
        .units
        .push(unit(2, UnitKind::Striker, point(130, 785)));
    run(&mut state);
    assert!(state.units[0].pos.y < point(0, 780).y);
    assert_eq!(state.units[0].route_left, 2);
}

#[test]
fn r20_25_a_point_is_reached_within_20_and_one_at_most_a_tick() {
    // A frozen unit stays where it is put: 20 above its bend, and raw 1
    // further.
    let near = point(130, 780);
    let mut state = following(Vec::new(), near, 2);
    state.units[0].frozen_ticks = 5;
    run(&mut state);
    assert_eq!(state.units[0].route_left, 1);

    let mut beyond = near;
    beyond.y -= RAW_1;
    let mut state = following(Vec::new(), beyond, 2);
    state.units[0].frozen_ticks = 5;
    run(&mut state);
    assert_eq!(state.units[0].route_left, 2);

    // Both points within 20: one tick each, and never below 0.
    let mut state = following(Vec::new(), near, 2);
    if let Some(beacon) = &mut state.players[0].beacon {
        beacon.end = beacon.bend;
    }
    state.units[0].frozen_ticks = 9;
    let left: Vec<u8> = (0..3)
        .map(|_| {
            run(&mut state);
            state.units[0].route_left
        })
        .collect();
    assert_eq!(left, vec![1, 0, 0]);
}

#[test]
fn r20_25_a_follower_walks_the_whole_path_and_only_then_goes_its_own_way() {
    // 700 down to the bend and 400 right to the end at 70 a second, 472
    // ticks if each were walked to its point: each leg ends within 20 of it.
    let mut state = following(Vec::new(), point(130, 100), 2);
    let mut lefts = Vec::new();
    for _ in 0..800 {
        run(&mut state);
        let unit = &state.units[0];
        if lefts.last() != Some(&unit.route_left) {
            lefts.push(unit.route_left);
        }
        if unit.route_left == 1 {
            // On the second leg, never further up than the reach allows.
            assert!(unit.pos.y >= point(0, 780).y);
        }
    }
    assert_eq!(lefts, vec![2, 1, 0]);
    let end = state.units[0].pos;
    assert!(crate::num::within(end, point(530, 800), Fx::from_int(20)));
}

// ---- The golden scenario ----

#[test]
fn the_scenario_beacon_1_shows_every_part_of_a_followers_walk() {
    let scenario = crate::scenario::build("beacon-1").expect("beacon-1");
    let mut state = scenario.state;
    let blocked: Vec<_> = state.walls.iter().map(blocked_rect).collect();
    let followers: Vec<UnitId> = state
        .units
        .iter()
        .filter(|unit| unit.route_left > 0)
        .map(|unit| unit.id)
        .collect();
    // Three Strikers and the Rangers' two units, or as many as section 12.2
    // gives the two packs, for each player.
    let packs = pack(UnitKind::Striker).size + pack(UnitKind::Ranger).size;
    assert_eq!(followers.len(), 2 * packs as usize);

    let (mut fought, mut round_the_wall, mut ended) = (false, false, [false; 2]);
    let mut frame = TickFrame::default();
    for _ in 0..scenario.ticks {
        let before = state.clone();
        if step(&mut state, &mut frame) == BattleStatus::Over {
            break;
        }
        for &id in &followers {
            let (Some(was), Some(is)) = (before.living_unit(id), state.living_unit(id)) else {
                continue;
            };
            if let Some(goal) = next_route_point(&before, was, &blocked) {
                fought |= is.damage_dealt > was.damage_dealt;
                round_the_wall |= blocked
                    .iter()
                    .any(|rect| segment_touches_rect(was.pos, goal, rect));
                ended[usize::from(is.owner.0)] |= is.route_left == 0;
            }
        }
    }
    assert!(fought, "a follower fights on the way");
    assert!(round_the_wall, "a follower's line is crossed by the wall");
    assert_eq!(ended, [true, true], "a follower of each reaches the end");
}

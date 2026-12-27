//! Tick step 3: movement, separation, walls, bounds and holding position
//! (SPECS.md rules R8.4 to R8.6).

use crate::data::{Tech, UnitKind, rule_constants};
use crate::field::{
    blocked_rect, follow_field, has_line_of_sight, point_in_rect, segment_touches_rect,
    work_out_field,
};
use crate::num::{Fx, Rect, Vec2, closer_than, dist_sq, len, step_towards, within};
use crate::state::{BattleState, TickFrame, UniformGrid, Unit, confine_position, inside_arena};

/// Step 3, movement: every living unit's new position is computed from one
/// snapshot of all positions (its own move, the pushes of separation, then
/// blocked cells, walls and bounds), and then the holding counter is updated
/// (R8.4 to R8.6). `frame.grid` holds the snapshot's positions. Steps 4 to 6
/// of R8.4 are [`crate::state::confine_position`].
pub(crate) fn move_units(state: &mut BattleState, frame: &mut TickFrame) {
    let blocked_rects: Vec<Rect> = state.walls.iter().map(blocked_rect).collect();
    // No two units further apart than 21/20 of a unit's radius plus the
    // widest radius push each other.
    let widest_radius = state.widest_radius();

    // The positions in `state` are the snapshot: every new position is
    // computed before the first one is written.
    let mut nearby = Vec::new();
    let mut new_positions = Vec::with_capacity(state.units.len());
    for index in 0..state.units.len() {
        let unit = &state.units[index];
        if !unit.alive {
            continue;
        }
        let wish = match wish_of(state, unit, &blocked_rects) {
            Wish::Step(step) => step,
            Wish::AlongField => {
                let team = unit.team;
                work_out_field(state, team);
                step_along_field(state, &state.units[index])
            }
        };
        let unit = &state.units[index];
        let radius = state.stats_of(unit).radius;
        let pushes = pushes_on(state, &frame.grid, unit, widest_radius, &mut nearby);
        let new_pos = confine_position(state, unit.pos + wish + pushes, radius);
        // R20.25, "reaching a point": by the new position, one point a tick.
        let reached = next_route_point(state, unit, &blocked_rects)
            .is_some_and(|point| within(new_pos, point, rule_constants().beacon_reach));
        new_positions.push((index, new_pos, reached));
    }

    for (index, new_pos, reached) in new_positions {
        if let Some(unit) = state.units.get_mut(index) {
            settle(unit, new_pos);
            unit.route_left = unit.route_left.saturating_sub(u8::from(reached));
        }
    }
}

/// R20.25, "its own path": the next point of the path `unit` follows, or
/// `None` for a unit that follows no beacon: the beacon's bend while it has
/// 2 points left and its end while it has 1, moved by the unit's offset and
/// kept as far inside the arena as the unit itself is kept; "where that
/// place lies in a wall's blocked rectangle, it is the beacon's own bend or
/// end, clamped the same way".
fn next_route_point(state: &BattleState, unit: &Unit, blocked_rects: &[Rect]) -> Option<Vec2> {
    if unit.route_left == 0 {
        return None;
    }
    let beacon = state.player(unit.owner)?.beacon?;
    let own = if unit.route_left == 1 {
        beacon.end
    } else {
        beacon.bend
    };
    let radius = state.stats_of(unit).radius;
    let moved = inside_arena(state, own + unit.route_offset, radius);
    let blocked = blocked_rects.iter().any(|rect| point_in_rect(moved, rect));
    Some(if blocked {
        inside_arena(state, own, radius)
    } else {
        moved
    })
}

/// R8.4 step 1: the distance `unit` may walk this tick. The slow counter is
/// read here and counted down in [`settle`].
fn speed_of(state: &BattleState, unit: &Unit) -> Fx {
    // R17.20: a frozen unit does not move by itself, also with Unstoppable.
    if unit.is_frozen() {
        return Fx::ZERO;
    }
    let constants = rule_constants();
    let stats = state.stats_of(unit);
    let mut speed = stats.move_speed_per_tick;
    // R21.6: haste doubles it, before a slow halves it and on top of
    // Unstoppable.
    if unit.haste_ticks > 0 {
        speed = speed.scaled(constants.undying_haste_speed);
    }
    // `hp x 2 < maximum HP`, with the fraction 1/2 from the data.
    let below = constants.unstoppable_below;
    let unstoppable = unit.kind == UnitKind::Berserker
        && state.unit_has_tech(unit, Tech::Unstoppable)
        && i64::from(unit.hp.raw()) * below.d < i64::from(stats.max_hp.raw()) * below.n;
    if unstoppable {
        speed.scaled(constants.unstoppable_speed)
    } else if unit.slow_ticks > 0 {
        speed.scaled(constants.slow_speed)
    } else {
        speed
    }
}

/// What R8.4 step 2 has a unit wish for.
enum Wish {
    /// This step, which may be no step at all.
    Step(Vec2),
    /// To follow the field of its team ([`step_along_field`]).
    AlongField,
}

/// R8.4 steps 1 and 2: the step `unit` wishes to make, from the snapshot.
/// `blocked_rects` are the blocked rectangles of the walls (R8.2).
fn wish_of(state: &BattleState, unit: &Unit, blocked_rects: &[Rect]) -> Wish {
    let speed = speed_of(state, unit);
    // A unit with move speed 0 has no wish.
    if speed == Fx::ZERO {
        return Wish::Step(Vec2::ZERO);
    }
    let constants = rule_constants();
    let stats = state.stats_of(unit);
    let p = unit.pos;

    // R20.25: where a follower of a beacon walks to, in place of every
    // wish below but stepping away and holding.
    let route = next_route_point(state, unit, blocked_rects);

    // No target: follow the field. After step 2 of the tick a target is a
    // living unit or none; anything else counts as none.
    let Some(target) = state.living_unit(unit.target) else {
        return match route {
            Some(point) => step_to(unit, point, speed, blocked_rects),
            None => Wish::AlongField,
        };
    };
    let t = target.pos;

    // Too near for a unit with a minimum range: straight away from the
    // target. With equal positions the step of R6.14 is (0, 0).
    let retreat_below = stats.min_range.scaled(constants.retreat_below);
    if stats.min_range > Fx::ZERO && closer_than(p, t, retreat_below) {
        return Wish::Step(step_towards(t, p, speed));
    }

    // Too far, or out of sight: straight towards the target if the walking
    // line is clear, otherwise along the field.
    let advance_beyond = stats.attack_range.scaled(constants.advance_beyond);
    if further_than(p, t, advance_beyond) || !has_line_of_sight(&state.walls, p, t) {
        return step_to(unit, route.unwrap_or(t), speed, blocked_rects);
    }

    // Otherwise it holds its position.
    Wish::Step(Vec2::ZERO)
}

/// R8.4 step 2: the step of length `speed` straight towards `goal` if the
/// walking line is clear of `blocked_rects`, otherwise along the field.
fn step_to(unit: &Unit, goal: Vec2, speed: Fx, blocked_rects: &[Rect]) -> Wish {
    let walking_line_clear = blocked_rects
        .iter()
        .all(|rect| !segment_touches_rect(unit.pos, goal, rect));
    if walking_line_clear {
        Wish::Step(step_towards(unit.pos, goal, speed))
    } else {
        Wish::AlongField
    }
}

/// R6.12: "further than `r`": `dist_sq(p, q) > (raw r) x (raw r)`, which is
/// the opposite of "within `r`".
fn further_than(p: Vec2, q: Vec2, r: Fx) -> bool {
    !within(p, q, r)
}

/// R8.2, "following the field": the step of the length of R8.4 step 1 towards
/// the centre of the neighbouring cell the field of the unit's team leads to,
/// or no step when the field leads nowhere.
fn step_along_field(state: &BattleState, unit: &Unit) -> Vec2 {
    let speed = speed_of(state, unit);
    follow_field(state, unit.team, unit.pos).map_or(Vec2::ZERO, |cell_centre| {
        step_towards(unit.pos, cell_centre, speed)
    })
}

/// R8.4 step 3: the pushes of separation on `unit`, added together, from the
/// snapshot the grid and `state` hold. `nearby` is working memory.
fn pushes_on(
    state: &BattleState,
    grid: &UniformGrid,
    unit: &Unit,
    widest_radius: Fx,
    nearby: &mut Vec<usize>,
) -> Vec2 {
    let separation = rule_constants().separation;
    let radius = state.stats_of(unit).radius;
    let p = unit.pos;
    // No unit beyond this distance can be closer than its own m.
    let reach = (radius + widest_radius).scaled(separation);
    grid.units_within(state, p, reach, nearby);

    let mut pushes = Vec2::ZERO;
    // "For each unit" is ascending ID (R6.5), the order of `nearby`.
    for other in nearby.iter().filter_map(|&index| state.units.get(index)) {
        if other.id == unit.id || !other.alive {
            continue;
        }
        let m = (radius + state.stats_of(other).radius).scaled(separation);
        if !closer_than(p, other.pos, m) {
            continue;
        }
        let push = if dist_sq(p, other.pos) == 0 {
            // On the same spot: (m / 2, 0) for the lower ID, (-m / 2, 0) for
            // the other.
            let half = m.div_int(2);
            Vec2 {
                x: if unit.id < other.id { half } else { -half },
                y: Fx::ZERO,
            }
        } else {
            let apart = p - other.pos;
            let e = len(apart.x, apart.y);
            step_towards(other.pos, p, (m - e).div_int(2))
        };
        pushes = pushes + push;
    }
    pushes
}

/// The end of the movement step for one living unit: it takes its new
/// position, its slow counts down (R8.4 step 1) and its holding counter is
/// updated (R8.6).
fn settle(unit: &mut Unit, new_pos: Vec2) {
    let constants = rule_constants();
    unit.pos = new_pos;
    unit.slow_ticks = unit.slow_ticks.saturating_sub(1);

    if within(new_pos, unit.anchor, constants.hold_distance) {
        // The counter stops where the last Entrench stack is reached: 120.
        let cap = constants
            .entrench_ticks_per_stack
            .saturating_mul(constants.entrench_max_stacks);
        unit.still_ticks = unit.still_ticks.saturating_add(1).min(cap);
    } else {
        unit.still_ticks = 0;
        unit.anchor = new_pos;
    }
}

#[cfg(test)]
mod tests {
    use super::super::choose_targets;
    use super::move_units;
    use crate::data::{Tech, UnitKind, Wall};
    use crate::field::build_fields;
    use crate::num::{Fx, Rng, UnitId, Vec2, closer_than, len, step_towards};
    use crate::state::{BattleState, BattleStatus, TickFrame, confine_position, step};
    use crate::testing::{
        RAW_1, SLOT_1, at, battle, frame_of, give_techs, point, raw_point, test_arena_walls, unit,
        wall,
    };

    const ENEMY_1: u32 = SLOT_1 | 1;
    const ENEMY_2: u32 = SLOT_1 | 2;

    /// Raw 1 along x.
    const RAW_POINT_1: Vec2 = Vec2 {
        x: RAW_1,
        y: Fx::ZERO,
    };

    /// A Striker's move speed per tick: 70 / 30, raw 152,917 (section
    /// 12.13).
    const STRIKER_SPEED: Fx = Fx::from_raw(152_917);

    /// The point `raw_x` raw units east of (`x`, `y`).
    fn east_of(x: i32, y: i32, raw_x: i32) -> Vec2 {
        point(x, y) + raw_point(raw_x, 0)
    }

    /// Runs step 3 on `state` as the tick does.
    fn run(state: &mut BattleState) {
        let mut frame = frame_of(state);
        move_units(state, &mut frame);
        assert!(frame.events.is_empty(), "step 3 causes no event of R6.6");
    }

    fn pos_of(state: &BattleState, id: u32) -> Vec2 {
        state.units[at(state, id)].pos
    }

    /// A Striker of slot 0 at `from` whose target is an idle Chaff of slot 1
    /// at `to`. The Chaff has no target and there is no field, so it stays.
    fn striker_and_target(walls: Vec<Wall>, from: Vec2, to: Vec2) -> BattleState {
        let mut state = battle(
            walls,
            vec![
                unit(1, UnitKind::Striker, from),
                unit(ENEMY_1, UnitKind::Chaff, to),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        state
    }

    // ---- R8.4 step 2: the wish ----

    #[test]
    fn r8_4_a_unit_far_from_its_target_steps_towards_it_by_its_speed() {
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(900, 480));
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 152_917));
        assert_eq!(pos_of(&state, ENEMY_1), point(900, 480));
    }

    #[test]
    fn r6_14_the_step_towards_a_target_is_split_along_the_direction_and_truncated() {
        // Direction (300, 400), length 500, speed raw 152,917: the step is
        // raw 152,917 x 3/5 = 91,750.2 and 152,917 x 4/5 = 122,333.6,
        // truncated.
        let mut state = striker_and_target(Vec::new(), point(100, 100), point(400, 500));
        run(&mut state);
        assert_eq!(
            pos_of(&state, 1),
            point(100, 100) + raw_point(91_750, 122_333)
        );
    }

    #[test]
    fn r8_4_a_unit_holds_within_nine_tenths_of_its_range_and_advances_beyond() {
        // A Striker's range is 160, so it advances when further than 144.
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(244, 480));
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 480));

        state.units[1].pos.x += RAW_1;
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 152_917));
    }

    #[test]
    fn r8_4_the_advance_distance_uses_the_effective_range() {
        // With the Range tech the range is 200: it holds up to 180.
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(280, 480));
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 152_917));
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(280, 480));
        give_techs(&mut state, 0, UnitKind::Striker, &[Tech::RangeBoost]);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 480));
    }

    /// An Artillery of slot 0 at (500, 480) whose target is an idle Chaff of
    /// slot 1 at `to`.
    fn artillery_and_target(to: Vec2) -> BattleState {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Artillery, point(500, 480)),
                unit(ENEMY_1, UnitKind::Chaff, to),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        state
    }

    #[test]
    fn r8_4_a_unit_with_a_minimum_range_steps_away_from_a_target_that_is_too_near() {
        // An Artillery (minimum range 150) retreats when the target is closer
        // than 120. Its speed per tick is 25 / 30: raw 54,613.
        let mut state = artillery_and_target(point(400, 480));
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(500, 480) + raw_point(54_613, 0));

        // Just inside 120 it still retreats; at exactly 120 it does not, and
        // since 120 is not beyond nine tenths of its range (405) it holds.
        let mut state = artillery_and_target(point(380, 480));
        state.units[1].pos.x += RAW_1;
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(500, 480) + raw_point(54_613, 0));
        let mut state = artillery_and_target(point(380, 480));
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(500, 480));
    }

    #[test]
    fn r8_4_the_retreat_goes_straight_away_from_the_target() {
        // The target is at (-30, -40) from the unit, 50 away: the step of
        // 54,613 raw is split (3/5, 4/5) and truncated: 32,767.8 and
        // 43,690.4.
        let mut state = artillery_and_target(point(470, 440));
        run(&mut state);
        assert_eq!(
            pos_of(&state, 1),
            point(500, 480) + raw_point(32_767, 43_690)
        );
    }

    #[test]
    fn r8_4_a_unit_on_top_of_a_too_near_target_has_no_wish() {
        // Equal positions: no retreat. Only separation moves it: m = (15 + 5)
        // x 21/20 = 21, and the lower ID is pushed by (m / 2, 0).
        let mut state = artillery_and_target(point(500, 480));
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(500, 480) + raw_point(688_128, 0));
        assert_eq!(
            pos_of(&state, ENEMY_1),
            point(500, 480) - raw_point(688_128, 0)
        );
    }

    #[test]
    fn r8_4_the_retreat_comes_before_line_of_sight_and_the_walking_line() {
        // A thin wall, x 835 to 845, between an Artillery at (810, 480) and
        // its target 60 away at (870, 480): no line of sight and no clear
        // walking line, but the target is closer than 120, so the Artillery
        // steps straight away from it and does not follow the field.
        let wall = wall(point(840, 480), 5, 80);
        let mut state = battle(
            vec![wall],
            vec![
                unit(1, UnitKind::Artillery, point(810, 480)),
                unit(ENEMY_1, UnitKind::Chaff, point(870, 480)),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        build_fields(&mut state);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(810, 480) - raw_point(54_613, 0));
    }

    #[test]
    fn r8_4_the_retreat_distance_uses_the_effective_minimum_range() {
        // A Sniper (minimum range 150, speed 22.5 / 30 = 0.75 per tick, raw
        // 49,152) retreats from a target 60 away. With Stabilizer its minimum
        // range is 75: it retreats below 60, not at 60.
        let sniper_and_target = |stabilizer: bool, target: Vec2| {
            let mut state = battle(
                Vec::new(),
                vec![
                    unit(1, UnitKind::Sniper, point(500, 480)),
                    unit(ENEMY_1, UnitKind::Chaff, target),
                ],
            );
            if stabilizer {
                give_techs(&mut state, 0, UnitKind::Sniper, &[Tech::Stabilizer]);
            }
            state.units[0].target = UnitId(ENEMY_1);
            run(&mut state);
            pos_of(&state, 1)
        };
        let retreated = point(500, 480) + raw_point(49_152, 0);
        assert_eq!(sniper_and_target(false, point(440, 480)), retreated);
        assert_eq!(sniper_and_target(true, point(440, 480)), point(500, 480));
        assert_eq!(
            sniper_and_target(true, point(440, 480) + RAW_POINT_1),
            retreated
        );
    }

    #[test]
    fn r8_4_a_slowed_unit_follows_the_field_at_half_speed() {
        // As the test without a target below: towards (115, 485), direction
        // (15, 5), whose raw length is 1,036,215. At half speed (raw
        // 152,917 x 1/2 = 76,458, truncated) the step is raw 983,040 x
        // 76,458 / 1,036,215 = 72,534.4 and 327,680 x 76,458 / 1,036,215 =
        // 24,178.2, truncated.
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(900, 480));
        state.units[0].target = UnitId::NONE;
        state.units[0].slow_ticks = 3;
        build_fields(&mut state);
        run(&mut state);
        assert_eq!(
            pos_of(&state, 1),
            point(100, 480) + raw_point(72_534, 24_178)
        );
        assert_eq!(state.units[0].slow_ticks, 2);
    }

    #[test]
    fn r8_4_a_unit_without_a_minimum_range_does_not_retreat() {
        let mut state = striker_and_target(Vec::new(), point(500, 480), point(440, 480));
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(500, 480));
    }

    // ---- R8.4 step 2: walls, the walking line and the field ----

    #[test]
    fn r8_4_a_unit_whose_straight_way_crosses_the_blocked_cells_follows_the_field() {
        // Wall layout 1 blocks columns 42 to 53 and rows 74 to 93. From cell
        // (34, 84) the cheapest way to the enemy in cell (64, 84) passes
        // under the block through row 94: 3 south, 7 south-east, 13 east, 10
        // north-east, 398 in all. Its neighbours: south 388, south-east 384,
        // east 394. So it steps towards the centre of cell (35, 85).
        let mut state = striker_and_target(test_arena_walls(1), point(340, 840), point(640, 840));
        build_fields(&mut state);
        run(&mut state);
        let from = point(340, 840);
        let expected = from + step_towards(from, point(355, 855), STRIKER_SPEED);
        assert_eq!(pos_of(&state, 1), expected);
        assert!(expected.x > from.x && expected.y > from.y);
    }

    #[test]
    fn r8_4_a_unit_in_range_without_line_of_sight_walks_round_instead_of_holding() {
        // 140 apart, inside nine tenths of the range (144), with the wall
        // between.
        // From cell (41, 84) the way round to cell (55, 84) is 10 south, 13
        // east, 1 north-east and 9 north (334); the south neighbour has 324
        // and is the smallest.
        let mut state = striker_and_target(test_arena_walls(1), point(410, 840), point(550, 840));
        build_fields(&mut state);
        run(&mut state);
        let from = point(410, 840);
        let expected = from + step_towards(from, point(415, 855), STRIKER_SPEED);
        assert_eq!(pos_of(&state, 1), expected);
    }

    #[test]
    fn r8_4_a_unit_in_range_and_in_sight_holds_even_if_the_blocked_cells_lie_between() {
        // At y = 750 the segment passes through the blocked rows (from 740)
        // but not through the wall grown by 3 (from 757): the unit sees its
        // target, is within nine tenths of its range, and holds.
        let mut state = striker_and_target(test_arena_walls(1), point(410, 750), point(550, 750));
        build_fields(&mut state);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(410, 750));
    }

    #[test]
    fn r8_4_a_unit_out_of_range_with_a_clear_walking_line_walks_straight_past_a_wall() {
        // At y = 730 the segment misses the blocked rectangle (y from 740).
        let mut state = striker_and_target(test_arena_walls(1), point(340, 730), point(640, 730));
        build_fields(&mut state);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(340, 730, 152_917));
    }

    #[test]
    fn r8_4_a_unit_without_a_target_follows_the_field() {
        // From cell (10, 48) to the enemy in cell (90, 48): the east
        // neighbour has 790, the diagonal ones 794. It steps towards (115,
        // 485).
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(900, 480));
        state.units[0].target = UnitId::NONE;
        build_fields(&mut state);
        run(&mut state);
        let from = point(100, 480);
        let expected = from + step_towards(from, point(115, 485), STRIKER_SPEED);
        assert_eq!(pos_of(&state, 1), expected);
        // The Chaff has no target either and follows its own team's field.
        assert!(pos_of(&state, ENEMY_1).x < Fx::from_int(900));
    }

    #[test]
    fn r8_2_a_unit_without_a_target_in_a_source_cell_does_not_move() {
        // Two Chaff of different teams in one cell, further apart than their
        // separation distance of 10.5.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(
                    1,
                    UnitKind::Chaff,
                    raw_point(100 * 65_536 + 32_768, 100 * 65_536 + 32_768),
                ),
                unit(
                    ENEMY_1,
                    UnitKind::Chaff,
                    raw_point(109 * 65_536 + 32_768, 109 * 65_536 + 32_768),
                ),
            ],
        );
        build_fields(&mut state);
        let before = state.clone();
        run(&mut state);
        assert_eq!(pos_of(&state, 1), before.units[0].pos);
        assert_eq!(pos_of(&state, ENEMY_1), before.units[1].pos);
    }

    #[test]
    fn r8_4_a_target_that_is_not_a_living_unit_counts_as_no_target() {
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(900, 480));
        let mut bystander = unit(ENEMY_2, UnitKind::Chaff, point(900, 900));
        bystander.alive = false;
        state.units.push(bystander);
        build_fields(&mut state);
        let mut followed_field = state.clone();
        followed_field.units[0].target = UnitId::NONE;
        run(&mut followed_field);

        // A dead target: the unit does not walk towards it.
        let mut dead = state.clone();
        dead.units[0].target = UnitId(ENEMY_2);
        run(&mut dead);
        assert_eq!(pos_of(&dead, 1), pos_of(&followed_field, 1));

        // A target that no unit has.
        let mut missing = state.clone();
        missing.units[0].target = UnitId(4_242);
        run(&mut missing);
        assert_eq!(pos_of(&missing, 1), pos_of(&followed_field, 1));
    }

    // ---- R8.4 step 1: speed ----

    #[test]
    fn r8_4_a_slowed_unit_moves_at_half_speed_and_its_slow_counts_down() {
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(900, 480));
        // Half of raw 152,917 is 76,458, truncated.
        state.units[0].slow_ticks = 2;
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 76_458));
        assert_eq!(state.units[0].slow_ticks, 1);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 2 * 76_458));
        assert_eq!(state.units[0].slow_ticks, 0);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 2 * 76_458 + 152_917));
        assert_eq!(state.units[0].slow_ticks, 0);
    }

    #[test]
    fn r8_4_slow_counts_down_for_a_unit_that_holds_too() {
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(200, 480));
        state.units[0].slow_ticks = 60;
        state.units[1].slow_ticks = 7;
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 480));
        assert_eq!(state.units[0].slow_ticks, 59);
        assert_eq!(state.units[1].slow_ticks, 6);
    }

    /// A Berserker of slot 0 at (100, 480) with `hp` HP whose target is an
    /// idle Chaff far to the east; returns how far it moved in one tick, raw,
    /// and its slow counter afterwards.
    fn berserker_step(hp: i32, slow_ticks: u16, unstoppable: bool) -> (i32, u16) {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Berserker, point(100, 480)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 480)),
            ],
        );
        if unstoppable {
            give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Unstoppable]);
        }
        state.units[0].target = UnitId(ENEMY_1);
        state.units[0].hp = Fx::from_int(hp);
        state.units[0].slow_ticks = slow_ticks;
        run(&mut state);
        assert_eq!(state.units[0].pos.y, Fx::from_int(480));
        (
            (state.units[0].pos.x - Fx::from_int(100)).raw(),
            state.units[0].slow_ticks,
        )
    }

    #[test]
    fn r8_4_unstoppable_below_half_hp_is_six_fifths_speed_and_ignores_slow() {
        // A Berserker moves 65 / 30 per tick: raw 141,994. Six fifths of it
        // is raw 170,392 (170,392.8 truncated); half of it is raw 70,997.
        assert_eq!(berserker_step(1_000, 0, true), (141_994, 0));
        assert_eq!(berserker_step(499, 0, true), (170_392, 0));
        // Slow is ignored but still counts down.
        assert_eq!(berserker_step(499, 5, true), (170_392, 4));
        // At exactly half HP, `hp x 2 < maximum HP` is false.
        assert_eq!(berserker_step(500, 0, true), (141_994, 0));
        assert_eq!(berserker_step(500, 5, true), (70_997, 4));
        // Without the tech nothing changes at low HP.
        assert_eq!(berserker_step(499, 0, false), (141_994, 0));
        assert_eq!(berserker_step(499, 5, false), (70_997, 4));
    }

    #[test]
    fn r8_4_unstoppable_is_the_berserkers_tech_only() {
        // The tech of another kind does not make a Striker faster: the tech
        // is asked for the unit's own kind.
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(900, 480));
        give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Unstoppable]);
        state.units[0].hp = Fx::from_int(1);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 152_917));
    }

    #[test]
    fn worked_example_6_a_sentinel_with_overdrive_moves_85196_raw_per_tick() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Sentinel, point(100, 480)),
                unit(2, UnitKind::Sentinel, point(100, 600)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 480)),
                unit(ENEMY_2, UnitKind::Chaff, point(900, 600)),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 480) + raw_point(70_997, 0));

        give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::Overdrive]);
        state.units[1].target = UnitId(ENEMY_2);
        state.units[0].target = UnitId::NONE;
        run(&mut state);
        assert_eq!(pos_of(&state, 2), point(100, 600) + raw_point(85_196, 0));
    }

    #[test]
    fn r8_4_a_unit_with_move_speed_0_has_no_wish_but_is_still_pushed() {
        // Fortress Mode: a Shield's move speed becomes 0.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Shield, point(100, 480)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 480)),
            ],
        );
        give_techs(&mut state, 0, UnitKind::Shield, &[Tech::FortressMode]);
        state.units[0].target = UnitId(ENEMY_1);
        build_fields(&mut state);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 480));
        // Without a target it does not follow the field either.
        state.units[0].target = UnitId::NONE;
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 480));

        // A Chaff 10 away: m = (15 + 5) x 21/20 = 21, so each is pushed 5.5.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Shield, point(100, 480)),
                unit(2, UnitKind::Chaff, point(110, 480)),
            ],
        );
        give_techs(&mut state, 0, UnitKind::Shield, &[Tech::FortressMode]);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 480) - raw_point(360_448, 0));
        assert_eq!(pos_of(&state, 2), point(110, 480) + raw_point(360_448, 0));
    }

    // ---- R8.4 step 3: separation ----

    /// Two idle units with no targets and no field, so only separation moves
    /// them.
    fn idle_pair(first: (u32, UnitKind, Vec2), second: (u32, UnitKind, Vec2)) -> BattleState {
        battle(
            Vec::new(),
            vec![
                unit(first.0, first.1, first.2),
                unit(second.0, second.1, second.2),
            ],
        )
    }

    #[test]
    fn r8_4_two_units_closer_than_21_20_of_their_radii_push_each_other_half_the_overlap() {
        // Two Strikers (radius 10): m = 21. At 10 apart each moves 5.5.
        for second_id in [2, ENEMY_1] {
            let mut state = idle_pair(
                (1, UnitKind::Striker, point(100, 100)),
                (second_id, UnitKind::Striker, point(110, 100)),
            );
            run(&mut state);
            assert_eq!(
                pos_of(&state, 1),
                raw_point(94 * 65_536 + 32_768, 100 * 65_536)
            );
            assert_eq!(
                pos_of(&state, second_id),
                raw_point(115 * 65_536 + 32_768, 100 * 65_536),
                "units of any team separate"
            );
        }
    }

    #[test]
    fn r8_4_units_exactly_the_separation_distance_apart_are_not_pushed() {
        let mut state = idle_pair(
            (1, UnitKind::Striker, point(100, 100)),
            (2, UnitKind::Striker, point(121, 100)),
        );
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 100));
        assert_eq!(pos_of(&state, 2), point(121, 100));

        // One raw unit closer: m - e = raw 1, and half of it truncates to 0.
        state.units[1].pos.x = Fx::from_int(121) - RAW_1;
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 100));
        assert_eq!(pos_of(&state, 2), point(121, 100) - RAW_POINT_1);

        // Two raw units closer the push is raw 1.
        state.units[1].pos.x = Fx::from_int(121) - RAW_1 - RAW_1;
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 100) - raw_point(1, 0));
        assert_eq!(pos_of(&state, 2), point(121, 100) - raw_point(1, 0));
    }

    #[test]
    fn r8_4_the_separation_distance_uses_both_radii() {
        // A Sentinel (20) and a Chaff (5): m = 26.25. At 26 apart each moves
        // 0.125 (raw 8,192); two Chaff at that distance would not touch.
        let mut state = idle_pair(
            (1, UnitKind::Sentinel, point(100, 100)),
            (2, UnitKind::Chaff, point(126, 100)),
        );
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(100, 100) - raw_point(8_192, 0));
        assert_eq!(pos_of(&state, 2), point(126, 100) + raw_point(8_192, 0));
    }

    #[test]
    fn r8_4_the_push_follows_the_line_between_the_two_centres() {
        // 5 apart along (3, 4): m - e = 16, the push is 8, split (4.8, 6.4):
        // raw 314,572.8 and 419,430.4, truncated.
        let mut state = idle_pair(
            (1, UnitKind::Striker, point(100, 100)),
            (2, UnitKind::Striker, point(103, 104)),
        );
        run(&mut state);
        assert_eq!(
            pos_of(&state, 1),
            point(100, 100) - raw_point(314_572, 419_430)
        );
        assert_eq!(
            pos_of(&state, 2),
            point(103, 104) + raw_point(314_572, 419_430)
        );
    }

    #[test]
    fn r8_4_units_on_the_same_spot_part_along_x_the_lower_id_to_the_right() {
        // m = 21: the lower ID moves by (10.5, 0), the other by (-10.5, 0).
        let mut state = idle_pair(
            (3, UnitKind::Striker, point(500, 500)),
            (ENEMY_1, UnitKind::Striker, point(500, 500)),
        );
        run(&mut state);
        assert_eq!(
            pos_of(&state, 3),
            raw_point(510 * 65_536 + 32_768, 500 * 65_536)
        );
        assert_eq!(
            pos_of(&state, ENEMY_1),
            raw_point(489 * 65_536 + 32_768, 500 * 65_536)
        );
    }

    #[test]
    fn r8_4_the_pushes_of_all_neighbours_are_added_and_read_from_one_snapshot() {
        // Three Strikers in a row, 10 apart. The outer ones are 20 apart,
        // closer than 21, so each also pushes the other by 0.5. The middle
        // one's two pushes cancel. If a unit read positions already moved,
        // the result would not be symmetric.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(2, UnitKind::Striker, point(110, 100)),
                unit(3, UnitKind::Striker, point(120, 100)),
            ],
        );
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(94, 100));
        assert_eq!(pos_of(&state, 2), point(110, 100));
        assert_eq!(pos_of(&state, 3), point(126, 100));
    }

    #[test]
    fn r8_4_the_wish_and_the_pushes_are_added() {
        // The Striker walks raw 152,917 east towards its target and is
        // pushed 5.5 (raw 360,448) west by the ally 10 to its east.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 480)),
                unit(2, UnitKind::Striker, point(110, 480)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 480)),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        run(&mut state);
        assert_eq!(
            pos_of(&state, 1),
            raw_point(100 * 65_536 + 152_917 - 360_448, 480 * 65_536)
        );
    }

    #[test]
    fn r8_4_two_units_walking_towards_each_other_each_make_a_full_step() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 480)),
                unit(ENEMY_1, UnitKind::Striker, point(400, 480)),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        state.units[1].target = UnitId(1);
        run(&mut state);
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 152_917));
        assert_eq!(pos_of(&state, ENEMY_1), east_of(400, 480, -152_917));
    }

    #[test]
    fn r8_4_dead_units_do_not_move_push_or_count() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 480)),
                unit(2, UnitKind::Striker, point(105, 480)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 480)),
            ],
        );
        state.units[1].alive = false;
        state.units[1].target = UnitId(ENEMY_1);
        state.units[1].slow_ticks = 9;
        state.units[1].still_ticks = 50;
        let dead_before = state.units[1].clone();
        run(&mut state);
        assert_eq!(state.units[1], dead_before);
        assert_eq!(pos_of(&state, 1), point(100, 480));
    }

    // ---- R8.4 steps 4 to 6: blocked cells, walls, bounds ----

    #[test]
    fn r8_4_a_push_into_the_blocked_cells_stops_at_their_edge() {
        // Wall layout 1: the blocked rectangle starts at x = 420 and runs
        // from y = 740 to 940. Two Strikers 9.5 apart at y = 840: the push is
        // 5.75, which would carry the right one to x = 425.25. It ends raw 1
        // left of 420 and keeps its y; the left one ends at 410 - 5.75 =
        // 404.25.
        let mut state = battle(
            test_arena_walls(1),
            vec![
                unit(1, UnitKind::Striker, point(410, 840)),
                unit(
                    2,
                    UnitKind::Striker,
                    raw_point(419 * 65_536 + 32_768, 840 * 65_536),
                ),
            ],
        );
        run(&mut state);
        assert_eq!(pos_of(&state, 2), raw_point(420 * 65_536 - 1, 840 * 65_536));
        assert_eq!(
            pos_of(&state, 1),
            raw_point(404 * 65_536 + 16_384, 840 * 65_536)
        );
    }

    #[test]
    fn r8_4_a_unit_nearer_to_a_wall_than_its_radius_is_moved_clear_of_it() {
        // A wall from x = 803: its blocked rectangle starts at x = 790, 13
        // from the wall, less than a Sentinel's radius of 20. A Sentinel at x
        // = 789 is 14 from the wall and is moved to 20 from it: x = 783.
        let wall = wall(point(843, 480), 40, 80);
        let mut state = battle(
            vec![wall],
            vec![unit(1, UnitKind::Sentinel, point(789, 480))],
        );
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(783, 480));
    }

    #[test]
    fn r8_4_a_unit_pushed_past_the_edge_of_the_arena_is_clamped_to_its_radius() {
        // Strikers 5 apart near the left edge: the push is 8. The left one
        // would reach x = 2 and is clamped to its radius, 10.
        let mut state = idle_pair(
            (1, UnitKind::Striker, point(10, 100)),
            (2, UnitKind::Striker, point(15, 100)),
        );
        run(&mut state);
        assert_eq!(pos_of(&state, 1), point(10, 100));
        assert_eq!(pos_of(&state, 2), point(23, 100));

        // The bottom right corner: 960 - 10 and 1,680 - 10. The second
        // Striker is 5 away along (4, 3); the push of 8 would carry it to
        // (957.4, 1,674.8).
        let mut state = idle_pair(
            (1, UnitKind::Striker, point(947, 1_667)),
            (2, UnitKind::Striker, point(951, 1_670)),
        );
        run(&mut state);
        assert_eq!(pos_of(&state, 2), point(950, 1_670));
    }

    // ---- R8.6: holding position ----

    #[test]
    fn r8_6_a_unit_that_stays_gains_a_still_tick_up_to_120() {
        let mut state = battle(Vec::new(), vec![unit(1, UnitKind::Ranger, point(300, 300))]);
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 1);
        state.units[0].still_ticks = 119;
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 120);
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 120);
        assert_eq!(state.units[0].anchor, point(300, 300));
    }

    #[test]
    fn r8_6_a_walking_unit_loses_its_still_ticks_when_it_leaves_its_anchors_range() {
        // A Striker walks raw 152,917 (about 2.33) per tick: about 2.33,
        // 4.67, 7 and 9.33 from the anchor are within 10, about 11.67 is
        // not. Then the anchor moves to where it is.
        let mut state = striker_and_target(Vec::new(), point(100, 480), point(900, 480));
        state.units[0].still_ticks = 90;
        for still in 91..=94 {
            run(&mut state);
            assert_eq!(state.units[0].still_ticks, still);
        }
        assert_eq!(state.units[0].anchor, point(100, 480));
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 0);
        assert_eq!(state.units[0].anchor, east_of(100, 480, 5 * 152_917));
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 1);
        assert_eq!(state.units[0].anchor, east_of(100, 480, 5 * 152_917));
    }

    #[test]
    fn ac13_a_unit_nudged_by_less_than_10_keeps_its_stacks_and_its_anchor() {
        // A Ranger with 95 still ticks is pushed 5.5 by a neighbour.
        let mut state = idle_pair(
            (1, UnitKind::Ranger, point(300, 300)),
            (2, UnitKind::Ranger, point(310, 300)),
        );
        state.units[0].still_ticks = 95;
        run(&mut state);
        assert_eq!(
            pos_of(&state, 1),
            raw_point(294 * 65_536 + 32_768, 300 * 65_536)
        );
        assert_eq!(state.units[0].still_ticks, 96);
        assert_eq!(state.units[0].anchor, point(300, 300));
    }

    #[test]
    fn r8_6_exactly_10_from_the_anchor_still_counts_and_a_raw_unit_more_does_not() {
        let mut state = battle(Vec::new(), vec![unit(1, UnitKind::Ranger, point(300, 300))]);
        state.units[0].anchor = point(310, 300);
        state.units[0].still_ticks = 40;
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 41);
        assert_eq!(state.units[0].anchor, point(310, 300));

        state.units[0].anchor.x += RAW_1;
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 0);
        assert_eq!(state.units[0].anchor, point(300, 300));
    }

    #[test]
    fn r8_6_the_new_position_after_walls_and_bounds_is_the_one_compared() {
        // The clamped Striker of the bounds test does not move at all, so it
        // holds; its neighbour moves 8, within 10 of its anchor.
        let mut state = idle_pair(
            (1, UnitKind::Striker, point(10, 100)),
            (2, UnitKind::Striker, point(15, 100)),
        );
        run(&mut state);
        assert_eq!(state.units[0].still_ticks, 1);
        assert_eq!(state.units[1].still_ticks, 1);
        // Pushed again by (21 - 13) / 2 = 4 it is 12 from its anchor.
        run(&mut state);
        assert_eq!(pos_of(&state, 2), point(27, 100));
        assert_eq!(state.units[1].still_ticks, 0);
        assert_eq!(state.units[1].anchor, point(27, 100));
    }

    // ---- The grid against every pair (HR4), and whole ticks ----

    /// Steps 3 to 6 of R8.4 for idle units, written from the rule with a
    /// loop over every unit.
    fn separated_by_the_rule(state: &BattleState, index: usize) -> Vec2 {
        let u = &state.units[index];
        let radius = state.stats_of(u).radius;
        let mut new_pos = u.pos;
        for o in state.units.iter().filter(|o| o.alive && o.id != u.id) {
            let m = (radius + state.stats_of(o).radius).ratio(21, 20);
            if !closer_than(u.pos, o.pos, m) {
                continue;
            }
            let apart = u.pos - o.pos;
            let e = len(apart.x, apart.y);
            if e == Fx::ZERO {
                let half = m.div_int(2);
                new_pos.x += if u.id < o.id { half } else { -half };
            } else {
                new_pos = new_pos + step_towards(o.pos, u.pos, (m - e).div_int(2));
            }
        }
        confine_position(state, new_pos, radius)
    }

    #[test]
    fn r8_4_separation_through_the_grid_gives_what_a_loop_over_every_unit_gives() {
        let mut rng = Rng::from_seed(416);
        let kinds = [
            UnitKind::Striker,
            UnitKind::Sentinel,
            UnitKind::Chaff,
            UnitKind::Bruiser,
        ];
        let mut units = Vec::new();
        for n in 1..=300u32 {
            for slot_bits in [0, SLOT_1] {
                let kind = kinds[(rng.next_u64() % 4) as usize];
                // A crowd around the centre block of wall layout 1, on a
                // lattice of 3 so that some units share a spot, and cells of
                // the grid (side 50) are crossed by many pairs.
                let pos = Vec2 {
                    x: Fx::from_int(330 + 3 * (rng.next_u64() % 100) as i32),
                    y: Fx::from_int(690 + 3 * (rng.next_u64() % 100) as i32),
                };
                let mut unit = unit(slot_bits | n, kind, pos);
                unit.alive = !rng.next_u64().is_multiple_of(10);
                units.push(unit);
            }
        }
        units.sort_by_key(|unit| unit.id);
        let state = battle(test_arena_walls(1), units);
        let expected: Vec<Vec2> = (0..state.units.len())
            .map(|index| {
                if state.units[index].alive {
                    separated_by_the_rule(&state, index)
                } else {
                    state.units[index].pos
                }
            })
            .collect();
        let mut after = state.clone();
        run(&mut after);
        let got: Vec<Vec2> = after.units.iter().map(|unit| unit.pos).collect();
        assert_eq!(got, expected);
        assert!(got != state.units.iter().map(|unit| unit.pos).collect::<Vec<_>>());
    }

    #[test]
    fn section_6_6_in_whole_ticks_two_sides_find_each_other_and_close_in() {
        // Rangers (range 300, speed 40) 760 apart, as far as the test arena
        // (960 from back edge to back edge) lets two units stand 100 from
        // their own back edges, on the row between the two pillars of wall
        // layout 2, which are off their line. Tick 0 gives each the field's
        // label as target (760 is beyond the search reach of 350) and one
        // step; they stop once within nine tenths of their range, 270,
        // after 490 x 30 / 80 = 183.75, so 184 steps.
        // They also shoot: closing by 2 x 40 / 30 a tick, they come within
        // range (300) after 460 x 30 / 80 = 172.5, so 173 steps, and fire
        // once every 80 ticks (0.375 per second) from then on. By tick 241
        // each has fired at most twice for 185 each, less than a Ranger's
        // 850 HP, so both are still alive and nothing asserted here changes.
        let mut state = battle(
            test_arena_walls(2),
            vec![
                unit(1, UnitKind::Ranger, point(100, 840)),
                unit(ENEMY_1, UnitKind::Ranger, point(860, 840)),
            ],
        );
        build_fields(&mut state);
        let mut frame = TickFrame::default();
        assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
        assert_eq!(state.units[0].target, UnitId(ENEMY_1));
        assert_eq!(state.units[1].target, UnitId(1));
        // 40 / 30 per tick is raw 87,381.
        assert_eq!(pos_of(&state, 1), point(100, 840) + raw_point(87_381, 0));
        assert_eq!(
            pos_of(&state, ENEMY_1),
            point(860, 840) - raw_point(87_381, 0)
        );

        for _ in 0..240 {
            step(&mut state, &mut frame);
        }
        let gap = pos_of(&state, ENEMY_1).x - pos_of(&state, 1).x;
        assert!(gap <= Fx::from_int(270));
        // Each stopped on the first tick the gap was no more than 270: the
        // last step of both together was less than 2 x 40 / 30.
        assert!(gap > Fx::from_int(270) - Fx::from_raw(2 * 87_381));
        assert_eq!(pos_of(&state, 1).y, Fx::from_int(840));
        // Having stood still since, each holds its position.
        assert!(state.units[0].still_ticks > 30);
    }

    #[test]
    fn section_6_6_targets_are_chosen_before_the_move_of_the_same_tick() {
        // Steps 2 and 3 in the tick's order: the target found in step 2 is
        // walked towards in step 3 of the same tick.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 480)),
                unit(ENEMY_1, UnitKind::Chaff, point(300, 480)),
            ],
        );
        let mut frame = frame_of(&state);
        choose_targets(&mut state, &mut frame);
        move_units(&mut state, &mut frame);
        assert_eq!(state.units[0].target, UnitId(ENEMY_1));
        assert_eq!(pos_of(&state, 1), east_of(100, 480, 152_917));
    }
}

#[cfg(test)]
mod beacon_tests;

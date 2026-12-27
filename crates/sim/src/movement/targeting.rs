//! Tick step 2: choosing targets (SPECS.md rule R8.3).

use crate::data::{Tech, UnitKind, rule_constants};
use crate::field::{field_cell, has_line_of_sight, work_out_field};
use crate::num::{Fx, TeamId, UnitId, dist_sq};
use crate::state::{BattleState, TickFrame, UniformGrid, Unit};

/// Step 2, targets: every living unit chooses its target (R8.3), reading
/// positions as they are at the start of the step. The search uses
/// `frame.grid`, which holds those positions.
pub(crate) fn choose_targets(state: &mut BattleState, frame: &mut TickFrame) {
    // Step 1 of the rule is skipped for everyone when no player has the tech.
    let taunt_in_play = state
        .players
        .iter()
        .any(|player| player.techs[UnitKind::Sentinel as usize].has(Tech::TauntAura));
    // Step 1 only ever wants the Sentinels that taunt, so they get a grid of
    // their own: among a crowd, the lookup then reads a handful of units and
    // not everyone within the Taunt radius. Who is alive and where does not
    // change during step 2, so this grid answers for the whole step.
    let mut taunting = UniformGrid::default();
    if taunt_in_play {
        taunting.rebuild_with(state, |unit| taunts(state, unit));
    }
    // Where each team's units that can be found stand, so that a unit far
    // from every enemy does not search a crowd of its own side.
    let teams = TeamBounds::of(state);
    // The rule reads positions, who is alive and the unit's own old target,
    // and step 2 changes targets only, so writing each target as it is chosen
    // cannot change another unit's choice.
    for index in 0..state.units.len() {
        let unit = &state.units[index];
        if !unit.alive {
            continue;
        }
        let target = match choose_target(state, &frame.grid, &taunting, &teams, unit) {
            Some(target) => target,
            None => {
                let team = unit.team;
                work_out_field(state, team);
                target_of_the_field(state, &state.units[index])
            }
        };
        state.units[index].target = target;
    }
}

/// Whether `unit` is a Sentinel whose owner has Taunt Aura (R8.3 step 1).
fn taunts(state: &BattleState, unit: &Unit) -> bool {
    unit.kind == UnitKind::Sentinel && state.unit_has_tech(unit, Tech::TauntAura)
}

/// R8.3 steps 1 to 3 for the living unit `unit`: the target it has after
/// this tick's choice, or `None` when step 4 chooses it
/// ([`target_of_the_field`]). `grid` holds every living unit and `taunting` the living
/// Sentinels whose owner has Taunt Aura, both at the positions of the start
/// of the step.
fn choose_target(
    state: &BattleState,
    grid: &UniformGrid,
    taunting: &UniformGrid,
    teams: &TeamBounds,
    unit: &Unit,
) -> Option<UnitId> {
    let constants = rule_constants();

    // 1. Taunt. Without the tech in play the grid of Sentinels is empty.
    if let Some(sentinel) = nearest_taunting_sentinel(state, taunting, unit, constants.taunt_radius)
    {
        return Some(sentinel);
    }

    // 2. Keep. The sum is taken in `u64` so that it cannot wrap.
    let old_target_alive = is_living(state, unit.target);
    let ticks_and_id = u64::from(state.tick) + u64::from(unit.id.0);
    if old_target_alive && ticks_and_id % u64::from(constants.target_research_ticks) != 0 {
        return Some(unit.target);
    }

    // 3. Search.
    let reach = state.stats_of(unit).attack_range + constants.target_search_margin;
    if teams.an_enemy_may_be_within(unit, reach)
        && let Some(found) = nearest_candidate(state, grid, unit, reach)
    {
        return Some(found);
    }
    old_target_alive.then_some(unit.target)
}

/// R8.3 step 4 for `unit`, which no earlier step gave a target: it falls
/// back to the field of its team.
fn target_of_the_field(state: &BattleState, unit: &Unit) -> UnitId {
    let label = field_cell(state, unit.team, unit.pos).map_or(UnitId::NONE, |cell| cell.label);
    if is_living(state, label) {
        label
    } else {
        UnitId::NONE
    }
}

/// The smallest rectangle along the axes that holds every unit of a team
/// that a search can find (R21.1), for each team that has one, in raw
/// fixed-point numbers. It only saves work: a unit farther than its reach
/// from every other team's rectangle has no enemy within its reach, so its
/// search of R8.3 step 3 would find nothing, and is not made.
struct TeamBounds {
    /// A team and its rectangle: lowest x, highest x, lowest y, highest y.
    /// At most one for each player (R7.1), in the order the teams are met.
    teams: Vec<(TeamId, [i64; 4])>,
}

impl TeamBounds {
    /// The rectangles of `state` as it is now.
    fn of(state: &BattleState) -> TeamBounds {
        let mut teams: Vec<(TeamId, [i64; 4])> = Vec::new();
        for unit in state.units.iter().filter(|unit| unit.can_be_reached()) {
            let (x, y) = (i64::from(unit.pos.x.raw()), i64::from(unit.pos.y.raw()));
            match teams.iter_mut().find(|(team, _)| *team == unit.team) {
                Some((_, bounds)) => {
                    bounds[0] = bounds[0].min(x);
                    bounds[1] = bounds[1].max(x);
                    bounds[2] = bounds[2].min(y);
                    bounds[3] = bounds[3].max(y);
                }
                None => teams.push((unit.team, [x, x, y, y])),
            }
        }
        TeamBounds { teams }
    }

    /// Whether a unit of another team than `unit`'s that a search can find
    /// may stand within `reach` of it: `false` only when none does.
    fn an_enemy_may_be_within(&self, unit: &Unit, reach: Fx) -> bool {
        let reach = i64::from(reach.raw());
        let (x, y) = (i64::from(unit.pos.x.raw()), i64::from(unit.pos.y.raw()));
        self.teams
            .iter()
            .any(|&(team, [low_x, high_x, low_y, high_y])| {
                team != unit.team
                    && x >= low_x - reach
                    && x <= high_x + reach
                    && y >= low_y - reach
                    && y <= high_y + reach
            })
    }
}

/// Whether `id` names a living unit that is not intangible: one that
/// counts as not alive for every step of the rule (R21.1).
fn is_living(state: &BattleState, id: UnitId) -> bool {
    state.unit(id).is_some_and(Unit::can_be_reached)
}

/// How near a candidate is, for "the nearest": its squared distance, then its
/// ID, so that of two equally near the lower ID is the nearer (R6.5). The
/// smallest key of a set is the same in whatever order the set is read,
/// which is why the searches below need no sorted list from the grid.
type Nearness = (i64, UnitId);

/// Whether a candidate with `key` is nearer than `best`, the nearest met so
/// far (any candidate is, when none was met).
fn is_nearer(key: Nearness, best: Option<Nearness>) -> bool {
    best.is_none_or(|best| key < best)
}

/// Calls `visit` with every living enemy of `unit` that `grid` holds within
/// `radius` of it and that is not intangible (R21.1), and how near it is, in no order of the rules. Both
/// searches of R8.3 walk their candidates with it.
fn for_each_enemy_within(
    state: &BattleState,
    grid: &UniformGrid,
    unit: &Unit,
    radius: Fx,
    mut visit: impl FnMut(&Unit, Nearness),
) {
    grid.for_each_within(state, unit.pos, radius, |index| {
        let Some(other) = state.units.get(index) else {
            return;
        };
        if !other.can_be_reached() || other.team == unit.team {
            return;
        }
        visit(other, (dist_sq(unit.pos, other.pos), other.id));
    });
}

/// R8.3 step 1: the nearest living enemy Sentinel whose owner has Taunt Aura
/// within `radius` of `unit`. `taunting` is a grid that holds every such
/// Sentinel; whatever else it holds is passed over.
fn nearest_taunting_sentinel(
    state: &BattleState,
    taunting: &UniformGrid,
    unit: &Unit,
    radius: Fx,
) -> Option<UnitId> {
    let mut nearest: Option<Nearness> = None;
    for_each_enemy_within(state, taunting, unit, radius, |other, key| {
        if taunts(state, other) && is_nearer(key, nearest) {
            nearest = Some(key);
        }
    });
    nearest.map(|(_, id)| id)
}

/// R8.3 step 3: among the living enemies within `reach` of `unit`, the
/// nearest one in line of sight, or, if none is in sight, the nearest one.
fn nearest_candidate(
    state: &BattleState,
    grid: &UniformGrid,
    unit: &Unit,
    reach: Fx,
) -> Option<UnitId> {
    let mut nearest: Option<Nearness> = None;
    let mut nearest_in_sight: Option<Nearness> = None;
    for_each_enemy_within(state, grid, unit, reach, |other, key| {
        if is_nearer(key, nearest) {
            nearest = Some(key);
        }
        // Line of sight is tested only for a unit that would become the
        // nearest one in sight: whether a unit is in sight does not depend
        // on the others, so skipping the test for one that is no nearer
        // changes nothing.
        if is_nearer(key, nearest_in_sight) && has_line_of_sight(&state.walls, unit.pos, other.pos)
        {
            nearest_in_sight = Some(key);
        }
    });
    nearest_in_sight.or(nearest).map(|(_, id)| id)
}

#[cfg(test)]
mod tests {
    use super::choose_targets;
    use crate::data::{Tech, UnitKind};
    use crate::field::{build_fields, has_line_of_sight};
    use crate::num::{Fx, Rng, UnitId, Vec2, dist_sq, within};
    use crate::state::BattleState;
    use crate::testing::{
        RAW_1, SLOT_1, at, battle, frame_of, give_techs, point, test_arena_walls, unit,
    };

    /// Runs step 2 on `state` as the tick does.
    fn run(state: &mut BattleState) {
        let mut frame = frame_of(state);
        choose_targets(state, &mut frame);
        assert!(frame.events.is_empty(), "step 2 causes no event of R6.6");
    }

    fn target_of(state: &BattleState, id: u32) -> UnitId {
        state.units[at(state, id)].target
    }

    const ENEMY_1: u32 = SLOT_1 | 1;
    const ENEMY_2: u32 = SLOT_1 | 2;
    const ENEMY_3: u32 = SLOT_1 | 3;

    // ---- Step 3 of R8.3: the search ----

    /// The rectangles of the teams only save work: with them every unit
    /// chooses the target a search of everyone within its reach gives, for
    /// units at many places, one of them at the very edge of its reach.
    #[test]
    fn r8_3_the_teams_rectangles_change_no_choice() {
        let mut rng = Rng::from_seed(79);
        for round in 0..40 {
            let mut units = vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                // Exactly 160 + 50 away along x, and along y.
                unit(ENEMY_1, UnitKind::Chaff, point(310, 100)),
                unit(2, UnitKind::Striker, point(900, 100)),
                unit(ENEMY_2, UnitKind::Chaff, point(900, 310)),
            ];
            for n in 3..40u32 {
                let x = 20 + (rng.next_u64() % 1_400) as i32;
                let y = 20 + (rng.next_u64() % 300) as i32 * (1 + round % 3);
                let id = if n % 2 == 0 { n } else { SLOT_1 | n };
                let kind = if n % 3 == 0 {
                    UnitKind::Sniper
                } else {
                    UnitKind::Chaff
                };
                units.push(unit(id, kind, point(x, y)));
            }
            units.sort_by_key(|unit| unit.id);
            let mut state = battle(Vec::new(), units);
            run(&mut state);
            for chooser in &state.units {
                let reach = state.stats_of(chooser).attack_range + Fx::from_int(50);
                let nearest = state
                    .units
                    .iter()
                    .filter(|other| other.team != chooser.team)
                    .filter(|other| within(chooser.pos, other.pos, reach))
                    .map(|other| (dist_sq(chooser.pos, other.pos), other.id))
                    .min();
                let expected = nearest.map_or(UnitId::NONE, |(_, id)| id);
                assert_eq!(chooser.target, expected, "round {round}, {:?}", chooser.id);
            }
        }
    }

    #[test]
    fn r8_3_a_unit_without_a_target_takes_the_nearest_enemy_in_search_range() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(2, UnitKind::Striker, point(150, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(300, 100)),
                unit(ENEMY_2, UnitKind::Chaff, point(250, 100)),
                unit(ENEMY_3, UnitKind::Chaff, point(280, 100)),
            ],
        );
        run(&mut state);
        // Allies are never candidates, however near.
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
        assert_eq!(target_of(&state, 2), UnitId(ENEMY_2));
        // A Chaff searches within 30 + 50 = 80: nothing is that near, and
        // there is no field to fall back to.
        assert_eq!(target_of(&state, ENEMY_1), UnitId::NONE);
        assert_eq!(target_of(&state, ENEMY_3), UnitId::NONE);
    }

    #[test]
    fn r8_3_the_search_reaches_attack_range_plus_50_and_no_further() {
        // A Striker's range is 160: an enemy at exactly 210 is a candidate.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(310, 100)),
            ],
        );
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));

        // One raw unit further it is not.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(310, 100)),
            ],
        );
        state.units[1].pos.x += RAW_1;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId::NONE);

        // With the Range tech the range is 200 and the search reaches 250.
        give_techs(&mut state, 0, UnitKind::Striker, &[Tech::RangeBoost]);
        state.units[1].pos = point(350, 100);
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));
        state.units[0].target = UnitId::NONE;
        state.units[1].pos.x += RAW_1;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId::NONE);
    }

    #[test]
    fn r6_5_of_two_equally_near_enemies_the_lower_id_wins() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(500, 500)),
                unit(ENEMY_1, UnitKind::Chaff, point(600, 500)),
                unit(ENEMY_2, UnitKind::Chaff, point(400, 500)),
                unit(ENEMY_3, UnitKind::Chaff, point(500, 400)),
            ],
        );
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));
        // Without the lowest ID the next one wins.
        state.units[1].alive = false;
        state.units[0].target = UnitId::NONE;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
    }

    #[test]
    fn r8_3_dead_units_are_not_candidates_and_choose_nothing() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Striker, point(150, 100)),
                unit(ENEMY_2, UnitKind::Striker, point(200, 100)),
            ],
        );
        state.units[1].alive = false;
        state.units[1].target = UnitId(77);
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
        assert_eq!(target_of(&state, ENEMY_1), UnitId(77));
        assert_eq!(target_of(&state, ENEMY_2), UnitId(1));
    }

    #[test]
    fn r8_3_a_candidate_in_line_of_sight_is_preferred_to_a_nearer_one_behind_a_wall() {
        // Wall layout 1 of the test arena is the block x 440 to 520, y 760 to
        // 920. The enemy at
        // (540, 840) is 140 away behind it; the one at (400, 660) is 180 away
        // in the open.
        let units = vec![
            unit(1, UnitKind::Striker, point(400, 840)),
            unit(ENEMY_1, UnitKind::Chaff, point(540, 840)),
            unit(ENEMY_2, UnitKind::Chaff, point(400, 660)),
        ];
        let mut state = battle(test_arena_walls(1), units.clone());
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));

        // With walls off every unit sees every other: the nearer one wins.
        let mut state = battle(Vec::new(), units.clone());
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));

        // If no candidate is in sight, the nearest candidate is taken: the
        // second enemy is now 180 away behind the block too.
        let mut state = battle(test_arena_walls(1), units);
        state.units[2].pos = point(580, 840);
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));
    }

    // ---- Step 2 of R8.3: keeping a target ----

    #[test]
    fn r8_3_a_living_target_is_kept_except_on_the_units_search_tick() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(300, 100)),
                unit(ENEMY_2, UnitKind::Chaff, point(150, 100)),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        // Unit 1 searches when (T + 1) % 6 = 0: at T = 5, 11, ...
        for tick in [0, 1, 2, 3, 4, 6, 10] {
            state.tick = tick;
            run(&mut state);
            assert_eq!(target_of(&state, 1), UnitId(ENEMY_1), "tick {tick}");
        }
        state.tick = 5;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));

        state.units[0].target = UnitId(ENEMY_1);
        state.tick = 11;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
    }

    #[test]
    fn r8_3_the_search_tick_depends_on_the_whole_unit_id() {
        // The ID SLOT_1 | 3 leaves 1 when divided by 6, so that unit searches
        // at T = 5 and keeps its target at T = 3.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Chaff, point(300, 100)),
                unit(2, UnitKind::Chaff, point(150, 100)),
                unit(ENEMY_3, UnitKind::Striker, point(100, 100)),
            ],
        );
        state.units[2].target = UnitId(1);
        state.tick = 3;
        run(&mut state);
        assert_eq!(target_of(&state, ENEMY_3), UnitId(1));
        state.tick = 5;
        run(&mut state);
        assert_eq!(target_of(&state, ENEMY_3), UnitId(2));
    }

    #[test]
    fn r8_3_a_unit_whose_target_died_searches_at_once() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(150, 100)),
                unit(ENEMY_2, UnitKind::Chaff, point(300, 100)),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        state.units[1].alive = false;
        state.tick = 0; // not unit 1's search tick
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
    }

    #[test]
    fn r8_3_with_no_candidates_a_living_old_target_is_kept_on_the_search_tick() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 1_500)),
            ],
        );
        state.units[0].target = UnitId(ENEMY_1);
        state.tick = 5;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));
    }

    // ---- Step 4 of R8.3: the field ----

    #[test]
    fn r8_3_with_nothing_in_reach_the_target_is_the_fields_label() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 1_500)),
                unit(ENEMY_2, UnitKind::Chaff, point(900, 100)),
            ],
        );
        build_fields(&mut state);
        run(&mut state);
        // The nearest source of team 0's field from the cell of (100, 100),
        // cell (10, 10): ENEMY_2 in cell (90, 10) is 80 straight steps away,
        // 800; ENEMY_1 in cell (90, 150) is 80 diagonal steps and 60
        // straight, 1,720.
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
        // Each Chaff is led to the only unit of team 0.
        assert_eq!(target_of(&state, ENEMY_1), UnitId(1));
        assert_eq!(target_of(&state, ENEMY_2), UnitId(1));
    }

    #[test]
    fn r8_3_a_dead_old_target_gives_way_to_the_fields_label() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 1_500)),
                unit(ENEMY_2, UnitKind::Chaff, point(900, 100)),
            ],
        );
        build_fields(&mut state);
        state.units[0].target = UnitId(ENEMY_1);
        state.units[1].alive = false;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
    }

    #[test]
    fn r8_3_a_label_that_has_died_since_the_field_was_built_gives_no_target() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(900, 1_500)),
                unit(ENEMY_2, UnitKind::Chaff, point(900, 100)),
            ],
        );
        build_fields(&mut state);
        // The field still names ENEMY_2 until its next rebuild.
        state.units[2].alive = false;
        state.units[0].target = UnitId(ENEMY_2);
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId::NONE);
    }

    // ---- Step 1 of R8.3: Taunt Aura ----

    #[test]
    fn r8_3_taunt_forces_the_target_whatever_else_is_near_or_kept() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(100, 100)),
                unit(ENEMY_1, UnitKind::Chaff, point(110, 100)),
                unit(ENEMY_2, UnitKind::Sentinel, point(220, 100)),
            ],
        );
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::TauntAura]);
        // The Sentinel is exactly 120 away, which is within 120. Unit 1 has a
        // living target and it is not its search tick: Taunt still wins.
        state.units[0].target = UnitId(ENEMY_1);
        state.tick = 0;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));

        // One raw unit further the Sentinel no longer taunts, and the search
        // of tick 5 takes the nearest enemy.
        state.units[2].pos.x += RAW_1;
        state.tick = 5;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));
    }

    #[test]
    fn r8_3_taunt_takes_the_nearest_taunting_sentinel_lower_id_on_a_tie() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(500, 500)),
                unit(ENEMY_1, UnitKind::Sentinel, point(600, 500)),
                unit(ENEMY_2, UnitKind::Sentinel, point(500, 590)),
                unit(ENEMY_3, UnitKind::Sentinel, point(410, 500)),
            ],
        );
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::TauntAura]);
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
        state.units[2].alive = false;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_3));
    }

    #[test]
    fn r8_3_only_a_living_enemy_sentinel_whose_owner_has_the_tech_taunts() {
        let units = vec![
            unit(1, UnitKind::Striker, point(500, 500)),
            unit(2, UnitKind::Sentinel, point(520, 500)),
            unit(ENEMY_1, UnitKind::Chaff, point(700, 500)),
            unit(ENEMY_2, UnitKind::Sentinel, point(560, 500)),
            unit(ENEMY_3, UnitKind::Bruiser, point(540, 500)),
        ];
        // Unit 1 keeps ENEMY_1 at tick 0 unless something taunts it.
        let kept = |state: &mut BattleState| {
            state.units[0].target = UnitId(ENEMY_1);
            state.tick = 0;
            run(state);
            target_of(state, 1)
        };

        // The enemy Sentinel's owner does not have the tech.
        let mut state = battle(Vec::new(), units.clone());
        assert_eq!(kept(&mut state), UnitId(ENEMY_1));

        // An allied Sentinel with the tech does not taunt its own side.
        give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::TauntAura]);
        assert_eq!(kept(&mut state), UnitId(ENEMY_1));
        // It does taunt the other side: the Chaff is 180 from it, the Bruiser
        // 20.
        assert_eq!(target_of(&state, ENEMY_3), UnitId(2));
        assert_ne!(target_of(&state, ENEMY_1), UnitId(2));

        // With the tech the enemy Sentinel taunts; the nearer Bruiser of the
        // same owner never does.
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::TauntAura]);
        assert_eq!(kept(&mut state), UnitId(ENEMY_2));

        // A dead Sentinel taunts nobody.
        state.units[3].alive = false;
        assert_eq!(kept(&mut state), UnitId(ENEMY_1));
    }

    // ---- The grid against every pair (HR4) ----

    /// R8.3 for one unit, written from the rule with a search over every
    /// unit.
    fn target_by_the_rule(state: &BattleState, index: usize) -> UnitId {
        let u = &state.units[index];
        let nearest = |candidates: &mut dyn Iterator<Item = &crate::state::Unit>| {
            candidates
                .min_by_key(|v| (dist_sq(u.pos, v.pos), v.id))
                .map(|v| v.id)
        };
        let enemies = || state.units.iter().filter(|v| v.alive && v.team != u.team);
        let mut taunting = enemies().filter(|v| {
            v.kind == UnitKind::Sentinel
                && state.has_tech(v.owner, v.kind, Tech::TauntAura)
                && within(u.pos, v.pos, Fx::from_int(120))
        });
        if let Some(target) = nearest(&mut taunting) {
            return target;
        }
        let old_alive = state.unit(u.target).is_some_and(|t| t.alive);
        if old_alive && (u64::from(state.tick) + u64::from(u.id.0)) % 6 != 0 {
            return u.target;
        }
        let reach = state.stats_of(u).attack_range + Fx::from_int(50);
        let candidates = || enemies().filter(|v| within(u.pos, v.pos, reach));
        let mut in_sight = candidates().filter(|v| has_line_of_sight(&state.walls, u.pos, v.pos));
        if let Some(target) = nearest(&mut in_sight) {
            return target;
        }
        if let Some(target) = nearest(&mut candidates()) {
            return target;
        }
        if old_alive {
            return u.target;
        }
        let label =
            crate::field::field_cell(state, u.team, u.pos).map_or(UnitId::NONE, |c| c.label);
        if state.unit(label).is_some_and(|t| t.alive) {
            label
        } else {
            UnitId::NONE
        }
    }

    #[test]
    fn r8_3_the_grid_search_gives_what_a_search_over_every_unit_gives() {
        let mut rng = Rng::from_seed(16);
        let kinds = [
            UnitKind::Striker,
            UnitKind::Sentinel,
            UnitKind::Chaff,
            UnitKind::Sniper,
            UnitKind::Artillery,
            UnitKind::Scout,
        ];
        for walls in [Vec::new(), test_arena_walls(3)] {
            let mut units = Vec::new();
            for n in 1..=200u32 {
                for slot_bits in [0, SLOT_1] {
                    let kind = kinds[(rng.next_u64() % 6) as usize];
                    // On a lattice of 7 so that ties in distance are common.
                    let pos = Vec2 {
                        x: Fx::from_int(21 + 7 * (rng.next_u64() % 132) as i32),
                        y: Fx::from_int(21 + 7 * (rng.next_u64() % 234) as i32),
                    };
                    let mut unit = unit(slot_bits | n, kind, pos);
                    unit.alive = !rng.next_u64().is_multiple_of(10);
                    units.push(unit);
                }
            }
            units.sort_by_key(|unit| unit.id);
            // Some targets to keep: living, dead and missing ones.
            for index in 0..units.len() {
                let other = units[(rng.next_u64() % 400) as usize].id;
                units[index].target = match rng.next_u64() % 4 {
                    0 => UnitId::NONE,
                    1 => UnitId(9_999),
                    _ => other,
                };
            }
            let mut state = battle(walls, units);
            give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::TauntAura]);
            build_fields(&mut state);
            for tick in 0..6 {
                state.tick = tick;
                let expected: Vec<UnitId> = (0..state.units.len())
                    .map(|index| {
                        if state.units[index].alive {
                            target_by_the_rule(&state, index)
                        } else {
                            state.units[index].target
                        }
                    })
                    .collect();
                let mut after = state.clone();
                run(&mut after);
                let got: Vec<UnitId> = after.units.iter().map(|unit| unit.target).collect();
                assert_eq!(got, expected, "tick {tick}");
                // Step 2 changes targets and nothing else.
                for unit in &mut after.units {
                    unit.target = UnitId::NONE;
                }
                let mut before = state.clone();
                for unit in &mut before.units {
                    unit.target = UnitId::NONE;
                }
                assert_eq!(after, before);
            }
        }
    }

    // ---- The order the grid holds the units in never decides (R6.5) ----

    #[test]
    fn r6_5_a_tie_goes_to_the_lower_id_wherever_the_candidates_stand() {
        const ENEMY_4: u32 = SLOT_1 | 4;
        const ENEMY_5: u32 = SLOT_1 | 5;
        // Wall layout 1 of the test arena is the block x 440 to 520, y 760 to
        // 920. From
        // (400, 840) the enemies 1 and 5 are behind it, both at the same
        // distance (about 145.6); the enemies 2, 3 and 4 are in the open, all
        // 180 away. In each group the lowest ID stands furthest down the
        // arena, the higher ones above it or to its left.
        let mut state = battle(
            test_arena_walls(1),
            vec![
                unit(1, UnitKind::Striker, point(400, 840)),
                unit(ENEMY_1, UnitKind::Chaff, point(540, 880)),
                unit(ENEMY_2, UnitKind::Chaff, point(400, 1_020)),
                unit(ENEMY_3, UnitKind::Chaff, point(220, 840)),
                unit(ENEMY_4, UnitKind::Chaff, point(400, 660)),
                unit(ENEMY_5, UnitKind::Chaff, point(540, 800)),
            ],
        );
        let walls = state.walls.clone();
        let from = point(400, 840);
        for hidden in [1, 5] {
            assert!(!has_line_of_sight(&walls, from, state.units[hidden].pos));
        }
        assert_eq!(
            dist_sq(from, state.units[1].pos),
            dist_sq(from, state.units[5].pos)
        );
        for seen in [2, 3, 4] {
            assert!(has_line_of_sight(&walls, from, state.units[seen].pos));
            assert_eq!(
                dist_sq(from, state.units[seen].pos),
                180 * 180 * 65_536 * 65_536
            );
        }

        // In sight, three equally near: the lowest ID, then the next.
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_2));
        state.units[2].alive = false;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_3));
        state.units[3].alive = false;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_4));
        // None in sight, two equally near: the lowest ID, then the other.
        state.units[4].alive = false;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_1));
        state.units[1].alive = false;
        run(&mut state);
        assert_eq!(target_of(&state, 1), UnitId(ENEMY_5));
    }

    #[test]
    fn r6_5_taunt_ties_go_to_the_lower_id_wherever_the_sentinels_stand() {
        // Four Sentinels 100 from the unit; the lower the ID, the further
        // down or right it stands.
        let mut state = battle(
            Vec::new(),
            vec![
                unit(1, UnitKind::Striker, point(500, 500)),
                unit(ENEMY_1, UnitKind::Sentinel, point(500, 600)),
                unit(ENEMY_2, UnitKind::Sentinel, point(600, 500)),
                unit(ENEMY_3, UnitKind::Sentinel, point(400, 500)),
                unit(SLOT_1 | 4, UnitKind::Sentinel, point(500, 400)),
            ],
        );
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::TauntAura]);
        for expected in [ENEMY_1, ENEMY_2, ENEMY_3, SLOT_1 | 4] {
            run(&mut state);
            assert_eq!(target_of(&state, 1), UnitId(expected));
            let index = at(&state, expected);
            state.units[index].alive = false;
        }
    }

    #[test]
    fn r8_3_a_crowd_on_a_lattice_chooses_what_the_rule_written_out_chooses() {
        // Crowded like the benchmark's armies, on a lattice of 12 so that
        // most searches meet several equally near candidates, around the
        // walls of layouts 1 and 2, with Taunt on both sides.
        let mut rng = Rng::from_seed(33);
        let kinds = [
            UnitKind::Chaff,
            UnitKind::Sentinel,
            UnitKind::Striker,
            UnitKind::Chaff,
            UnitKind::Ranger,
            UnitKind::Skirmisher,
            UnitKind::Chaff,
            UnitKind::Sniper,
        ];
        let mut ties = 0;
        for layout in [1, 2] {
            let mut units = Vec::new();
            for n in 1..=350u32 {
                for slot_bits in [0, SLOT_1] {
                    let kind = kinds[(rng.next_u64() % 8) as usize];
                    let pos = Vec2 {
                        x: Fx::from_int(24 + 12 * (rng.next_u64() % 77) as i32),
                        y: Fx::from_int(300 + 12 * (rng.next_u64() % 90) as i32),
                    };
                    // The IDs run against the positions as often as with them.
                    let mut unit = unit(slot_bits | n, kind, pos);
                    unit.alive = !rng.next_u64().is_multiple_of(12);
                    units.push(unit);
                }
            }
            units.sort_by_key(|unit| unit.id);
            let mut state = battle(test_arena_walls(layout), units);
            give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::TauntAura]);
            give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::TauntAura]);
            build_fields(&mut state);

            let expected: Vec<UnitId> = (0..state.units.len())
                .map(|index| {
                    if state.units[index].alive {
                        target_by_the_rule(&state, index)
                    } else {
                        UnitId::NONE
                    }
                })
                .collect();
            let mut after = state.clone();
            run(&mut after);
            let got: Vec<UnitId> = after.units.iter().map(|unit| unit.target).collect();
            assert_eq!(got, expected, "wall layout {layout}");

            // How many choices were between equally near enemies.
            for u in after.units.iter().filter(|u| u.alive) {
                let Some(target) = state.unit(u.target).or(after.unit(u.target)) else {
                    continue;
                };
                let distance = dist_sq(u.pos, target.pos);
                ties += usize::from(state.units.iter().any(|v| {
                    v.alive
                        && v.team != u.team
                        && v.id != target.id
                        && dist_sq(u.pos, v.pos) == distance
                }));
            }
        }
        assert!(ties > 200, "only {ties} choices met a tie in distance");
    }
}

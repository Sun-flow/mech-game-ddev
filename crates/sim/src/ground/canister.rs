//! The launch of a Seeder and its canisters (SPECS.md rules R17.17 and
//! R17.18).

use crate::data::{Card, Tech, rule_constants};
use crate::field::has_line_of_sight;
use crate::num::{Fx, Vec2, closer_than, len};
use crate::state::{BattleEvent, BattleState, Ground, TickFrame, UniformGrid, Unit};

/// R17.17: the list C of the Seeder `seeder`: every living enemy that is
/// not intangible (R21.1), at a
/// distance from it of at least its minimum range and at most its attack
/// range, to which it has line of sight, in ID order. Their places in
/// `state.units` are appended to `out`; `nearby` is working memory.
pub(crate) fn units_to_pick_from(
    state: &BattleState,
    grid: &UniformGrid,
    seeder: &Unit,
    nearby: &mut Vec<usize>,
    out: &mut Vec<usize>,
) {
    let min_range = state.min_range_of(seeder);
    // The grid lists living units within the range, in ID order.
    grid.units_within(state, seeder.pos, state.attack_range_of(seeder), nearby);
    for &place in nearby.iter() {
        let other = &state.units[place];
        if other.team != seeder.team
            && !other.is_intangible()
            && !closer_than(seeder.pos, other.pos, min_range)
            && has_line_of_sight(&state.walls, seeder.pos, other.pos)
        {
            out.push(place);
        }
    }
}

/// R17.17: the launch of the Seeder at `index`, whose cooldown sub-step 1
/// has spent. `picks` is its list C, as places in `state.units`, made when
/// the list of attackers was made, and is not empty. One unit of it is
/// picked by the battle's generator and a canister created for it; with
/// Twin Launch, if C holds another unit, a second is picked the same way
/// from C without the first.
pub(crate) fn launch_canisters(
    state: &mut BattleState,
    frame: &mut TickFrame,
    index: usize,
    picks: &[usize],
) {
    let Some(first) = pick(state, picks.len()) else {
        return;
    };
    create_canister(state, frame, index, picks[first]);

    let seeder = &state.units[index];
    if picks.len() > 1
        && state.unit_has_tech(seeder, Tech::TwinLaunch)
        && let Some(second) = pick(state, picks.len() - 1)
    {
        // C without the first: the places from the first on move up one.
        let second = if second >= first { second + 1 } else { second };
        create_canister(state, frame, index, picks[second]);
    }
}

/// R17.17: an index into a list of `count` units: (next value of the
/// battle's generator, R6.24) % `count`. No value is drawn for an empty
/// list.
fn pick(state: &mut BattleState, count: usize) -> Option<usize> {
    let count = u64::try_from(count).ok().filter(|&count| count > 0)?;
    usize::try_from(state.rng.next_u64() % count).ok()
}

/// R17.18: the canister of the Seeder at `index` for the unit at `picked`,
/// added to the end of the state's grounds, with an `Attacked` event.
fn create_canister(state: &mut BattleState, frame: &mut TickFrame, index: usize, picked: usize) {
    let seeder = &state.units[index];
    let target = &state.units[picked];
    let level = state.player(seeder.owner).map_or(0, |owner| {
        owner.techs[seeder.kind as usize].level(Tech::LingeringGround)
    });
    let ground = Ground {
        team: seeder.team,
        attacker: seeder.id,
        pos: target.pos,
        radius: state.splash_radius_of(seeder),
        delay: flight_ticks(
            seeder.pos,
            target.pos,
            state.projectile_speed_per_tick_of(seeder),
        ),
        ticks_left: ground_ticks(level),
        burns: state.unit_has_tech(seeder, Tech::IncendiaryCanisters),
        freezes: state.unit_has_tech(seeder, Tech::CryoCanisters),
        toxic: state.holds_card(seeder.owner, Card::ToxicCanisters),
        slows: true,
        acid: false,
    };
    frame.events.push(BattleEvent::Attacked {
        attacker: seeder.id,
        target: target.id,
    });
    state.grounds.push(ground);
}

/// R17.18, `delay`: the distance from `from` to `to` divided by `speed`, the
/// projectile speed per tick, rounded up, at least 1: on raw values, the
/// length of R6.13 divided by the raw speed in `i64`.
fn flight_ticks(from: Vec2, to: Vec2, speed: Fx) -> u16 {
    let way = to - from;
    let distance = i64::from(len(way.x, way.y).raw());
    let speed = i64::from(speed.raw());
    if speed <= 0 {
        return 1;
    }
    let ticks = (distance + speed - 1) / speed;
    u16::try_from(ticks.max(1)).unwrap_or(u16::MAX)
}

/// R17.18, `ticks_left`: 60, plus 60 for the first level of Lingering Ground
/// and 30 for each further level.
fn ground_ticks(lingering_level: u8) -> u16 {
    let constants = rule_constants();
    let longer = match lingering_level {
        0 => 0,
        level => constants.lingering_ground_first.saturating_add(
            constants
                .lingering_ground_later
                .saturating_mul(u16::from(level - 1)),
        ),
    };
    constants.ground_ticks.saturating_add(longer)
}

/// The end of step 7, after the delayed blasts (R17.18): for each ground in
/// list order: if its `delay` is above 0 it decreases by 1, and the ground
/// lies from the tick after it reaches 0; otherwise its `ticks_left`
/// decreases by 1 and at 0 the ground is removed.
pub(crate) fn count_down_grounds(state: &mut BattleState) {
    state.grounds.retain_mut(|ground| {
        if ground.delay > 0 {
            ground.delay -= 1;
            true
        } else {
            ground.ticks_left = ground.ticks_left.saturating_sub(1);
            ground.ticks_left > 0
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attack::make_attacks;
    use crate::data::UnitKind;
    use crate::num::{TeamId, UnitId};
    use crate::state::Unit;
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, of, point, unit, wall, whole};

    /// The Seeder of player 0.
    const SEEDER: u32 = 5;
    /// The first unit of player 1.
    const FOE: u32 = SLOT_1 | 1;

    /// The first three values of the generator seeded with 1, from the test
    /// vectors of section 6.4, worked by hand from R6.23 and R6.24. They
    /// leave 2, 2 and 1 when divided by 3, and 1, 1 and 0 when divided by 2.
    const SEED_1: [u64; 3] = [
        0xCFC5_D07F_6F03_C29B,
        0xBF42_4132_963F_E08D,
        0x19A3_7D57_57AA_F520,
    ];

    /// A Seeder of player 0 at (500, 500) with `bought`, and `more` units.
    /// The round seed is 1.
    fn scene(bought: &[Tech], more: Vec<Unit>) -> BattleState {
        let mut units = vec![unit(SEEDER, UnitKind::Seeder, point(500, 500))];
        units.extend(more);
        units.sort_by_key(|unit| unit.id);
        let mut state = battle(Vec::new(), units);
        give_techs(&mut state, 0, UnitKind::Seeder, bought);
        state
    }

    /// Three Sentinels of player 1 to the right of the Seeder, 60, 100 and
    /// 200 away: all in its range of 220, the first the nearest.
    fn three_in_range() -> Vec<Unit> {
        vec![
            unit(FOE, UnitKind::Sentinel, point(560, 500)),
            unit(FOE + 1, UnitKind::Sentinel, point(600, 500)),
            unit(FOE + 2, UnitKind::Sentinel, point(700, 500)),
        ]
    }

    /// Step 6 on its own, with the grid of the positions as they are.
    fn run(state: &mut BattleState) -> TickFrame {
        let mut frame = frame_of(state);
        make_attacks(state, &mut frame);
        frame
    }

    fn list_c(state: &BattleState) -> Vec<u32> {
        let frame = frame_of(state);
        let seeder = state.unit(UnitId(SEEDER)).unwrap();
        let (mut nearby, mut out) = (Vec::new(), Vec::new());
        units_to_pick_from(state, &frame.grid, seeder, &mut nearby, &mut out);
        out.into_iter()
            .map(|place| state.units[place].id.0)
            .collect()
    }

    fn landing_points(state: &BattleState) -> Vec<Vec2> {
        state.grounds.iter().map(|ground| ground.pos).collect()
    }

    fn attacked(target: u32) -> BattleEvent {
        BattleEvent::Attacked {
            attacker: UnitId(SEEDER),
            target: UnitId(target),
        }
    }

    // ---- The list C ----

    #[test]
    fn r17_17_c_is_every_living_enemy_in_range_and_in_sight_in_id_order() {
        let mut state = scene(
            &[],
            vec![
                // An ally in range is not an enemy.
                unit(6, UnitKind::Striker, point(500, 560)),
                // Exactly at the attack range of 220, and one beyond it.
                unit(FOE, UnitKind::Sentinel, point(720, 500)),
                unit(FOE + 1, UnitKind::Sentinel, point(721, 500)),
                unit(FOE + 2, UnitKind::Sentinel, point(500, 400)),
                // Dead.
                unit(FOE + 3, UnitKind::Sentinel, point(440, 500)),
                // On top of the Seeder: its minimum range is 0.
                unit(FOE + 4, UnitKind::Chaff, point(500, 500)),
            ],
        );
        state.unit_mut(UnitId(FOE + 3)).unwrap().alive = false;
        assert_eq!(list_c(&state), [FOE, FOE + 2, FOE + 4]);
    }

    #[test]
    fn r17_17_an_enemy_behind_a_wall_is_not_in_c() {
        let mut state = scene(
            &[],
            vec![
                unit(FOE, UnitKind::Sentinel, point(500, 350)),
                unit(FOE + 1, UnitKind::Sentinel, point(650, 500)),
            ],
        );
        state.walls = vec![wall(point(500, 430), 40, 10)];
        assert_eq!(list_c(&state), [FOE + 1]);
    }

    // ---- The launch ----

    #[test]
    fn ac98_a_seeder_with_three_enemies_in_range_fires_at_the_one_the_draw_names() {
        let mut state = scene(&[], three_in_range());
        // Its target is the nearest; the draw names another.
        state.unit_mut(UnitId(SEEDER)).unwrap().target = UnitId(FOE);
        assert_eq!(list_c(&state), [FOE, FOE + 1, FOE + 2]);
        assert_eq!(SEED_1[0] % 3, 2);

        let frame = run(&mut state);

        // Index 2 of C: the farthest of the three, not the nearest.
        assert_eq!(landing_points(&state), [point(700, 500)]);
        assert_eq!(frame.events, [attacked(FOE + 2)]);
        // One value was drawn, and no more.
        assert_eq!(state.rng.next_u64(), SEED_1[1]);
    }

    #[test]
    fn ac98_each_launch_draws_again() {
        let mut state = scene(&[], three_in_range());
        let mut landed = Vec::new();
        for _ in 0..3 {
            state.unit_mut(UnitId(SEEDER)).unwrap().cooldown = Fx::ZERO;
            state.grounds.clear();
            run(&mut state);
            landed.extend(landing_points(&state));
        }
        // The values leave 2, 2 and 1 when divided by 3.
        assert_eq!(landed, [point(700, 500), point(700, 500), point(600, 500)]);
    }

    #[test]
    fn ac98_with_twin_launch_it_fires_a_second_canister_at_another_of_them() {
        let mut state = scene(&[Tech::TwinLaunch], three_in_range());
        assert_eq!((SEED_1[0] % 3, SEED_1[1] % 2), (2, 1));

        let frame = run(&mut state);

        // The first is index 2 of C; the second index 1 of C without it.
        assert_eq!(landing_points(&state), [point(700, 500), point(600, 500)]);
        assert_eq!(frame.events, [attacked(FOE + 2), attacked(FOE + 1)]);
        assert_eq!(state.rng.next_u64(), SEED_1[2]);
        // One launch spends one cooldown.
        assert_eq!(of(&state, SEEDER).cooldown, whole(240));
    }

    #[test]
    fn r17_17_the_second_pick_skips_the_first_wherever_it_stood_in_c() {
        // After one value, the next two leave 2 when divided by 3 and 0 when
        // divided by 2: index 2, then index 0 of the two that are left.
        let mut state = scene(&[Tech::TwinLaunch], three_in_range());
        state.rng.next_u64();
        run(&mut state);
        assert_eq!(landing_points(&state), [point(700, 500), point(560, 500)]);

        // With two in C and the values 2 and 2: index 0, then the only one
        // left, which stood after the first.
        let mut two = three_in_range();
        two.pop();
        let mut state = scene(&[Tech::TwinLaunch], two);
        state.rng.s = [0, 0, 0, 0];
        // A generator whose words are all zero gives zero for ever.
        assert_eq!(state.rng.clone().next_u64(), 0);
        run(&mut state);
        assert_eq!(landing_points(&state), [point(560, 500), point(600, 500)]);
    }

    #[test]
    fn ac98_with_twin_launch_and_one_enemy_in_range_it_fires_one_canister() {
        let mut state = scene(
            &[Tech::TwinLaunch],
            vec![
                unit(FOE, UnitKind::Sentinel, point(560, 500)),
                // Out of range.
                unit(FOE + 1, UnitKind::Sentinel, point(900, 500)),
            ],
        );

        let frame = run(&mut state);

        assert_eq!(landing_points(&state), [point(560, 500)]);
        assert_eq!(frame.events, [attacked(FOE)]);
        // One value was drawn for the one canister.
        assert_eq!(state.rng.next_u64(), SEED_1[1]);
    }

    #[test]
    fn r17_17_a_launch_damages_nothing_and_creates_no_projectile() {
        let mut state = scene(&[], three_in_range());
        let before = state.clone();

        let frame = run(&mut state);

        assert!(state.projectiles.is_empty());
        assert_eq!(state.next_projectile_id, 1);
        for id in [FOE, FOE + 1, FOE + 2] {
            assert_eq!(of(&state, id), of(&before, id));
        }
        assert_eq!(of(&state, SEEDER).damage_dealt, 0);
        assert_eq!(frame.events.len(), 1);
        assert!(frame.deaths.is_empty());
        // Sub-step 1: 0.125 attacks per second is one launch every 240 ticks.
        assert_eq!(of(&state, SEEDER).cooldown, whole(240));
    }

    #[test]
    fn r17_17_its_own_target_need_not_be_in_c() {
        // No target at all, and a target far out of range: it launches at
        // the enemy in range all the same.
        for target in [UnitId::NONE, UnitId(FOE + 1)] {
            let mut state = scene(
                &[],
                vec![
                    unit(FOE, UnitKind::Sentinel, point(560, 500)),
                    unit(FOE + 1, UnitKind::Sentinel, point(900, 500)),
                ],
            );
            state.unit_mut(UnitId(SEEDER)).unwrap().target = target;
            run(&mut state);
            assert_eq!(landing_points(&state), [point(560, 500)]);
        }
    }

    #[test]
    fn r17_17_it_does_not_launch_with_a_cooldown_above_zero_or_an_empty_c() {
        let mut state = scene(&[], three_in_range());
        state.unit_mut(UnitId(SEEDER)).unwrap().cooldown = Fx::from_raw(1);
        let before = state.clone();
        let frame = run(&mut state);
        assert_eq!(state, before);
        assert!(frame.events.is_empty());

        // A living target, out of range: C is empty, and the cooldown stays.
        let mut state = scene(&[], vec![unit(FOE, UnitKind::Sentinel, point(721, 500))]);
        state.unit_mut(UnitId(SEEDER)).unwrap().target = UnitId(FOE);
        let before = state.clone();
        let frame = run(&mut state);
        assert_eq!(state, before);
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r17_20_a_frozen_seeder_launches_no_canister() {
        let mut state = scene(&[], three_in_range());
        state.unit_mut(UnitId(SEEDER)).unwrap().frozen_ticks = 1;
        let before = state.clone();
        run(&mut state);
        assert_eq!(state, before);
    }

    #[test]
    fn r17_17_a_unit_of_c_that_died_earlier_in_the_step_can_still_be_picked() {
        // A Bruiser of player 0 with a lower ID than the Seeder kills the
        // farthest Sentinel first; the draw still names it, and the canister
        // lands where it lies.
        let mut more = three_in_range();
        more[2].hp = whole(1);
        more.push(Unit {
            target: UnitId(FOE + 2),
            ..unit(1, UnitKind::Bruiser, point(700, 540))
        });
        let mut state = scene(&[], more);

        run(&mut state);

        assert!(!of(&state, FOE + 2).alive);
        assert_eq!(landing_points(&state), [point(700, 500)]);
    }

    #[test]
    fn r17_17_a_seeder_that_died_earlier_in_the_step_still_launches() {
        // The Seeder is player 1's here, so that player 0's Bruiser, whose ID
        // is lower, kills it before its turn in the list.
        let mut state = battle(
            Vec::new(),
            vec![
                Unit {
                    target: UnitId(FOE),
                    ..unit(1, UnitKind::Bruiser, point(560, 500))
                },
                Unit {
                    hp: whole(1),
                    ..unit(FOE, UnitKind::Seeder, point(500, 500))
                },
            ],
        );
        run(&mut state);
        assert!(!of(&state, FOE).alive);
        assert_eq!(landing_points(&state), [point(560, 500)]);
        assert_eq!(state.grounds[0].team, TeamId(1));
    }

    // ---- The canister ----

    #[test]
    fn r17_18_a_canister_is_a_ground_at_the_place_of_the_unit_picked() {
        let mut state = scene(&[], vec![unit(FOE, UnitKind::Sentinel, point(560, 500))]);
        run(&mut state);
        assert_eq!(
            state.grounds,
            [Ground {
                team: TeamId(0),
                attacker: UnitId(SEEDER),
                pos: point(560, 500),
                radius: whole(40),
                // 60 at 125 / 30 a tick: 14.4 ticks, rounded up.
                delay: 15,
                ticks_left: 60,
                burns: false,
                freezes: false,
                toxic: false,
                slows: true,
                acid: false,
            }]
        );
        assert!(!state.grounds[0].lies());
    }

    #[test]
    fn r17_18_the_delay_is_the_distance_over_the_speed_per_tick_rounded_up_and_at_least_1() {
        let from = point(0, 0);
        assert_eq!(flight_ticks(from, point(30, 40), whole(10)), 5);
        assert_eq!(flight_ticks(from, point(30, 40), Fx::from_raw(655_359)), 6);
        assert_eq!(flight_ticks(from, point(30, 40), whole(49)), 2);
        assert_eq!(flight_ticks(from, point(30, 40), whole(50)), 1);
        assert_eq!(flight_ticks(from, point(30, 40), whole(500)), 1);
        // On top of the Seeder, and a speed of 0, which no kind has.
        assert_eq!(flight_ticks(from, from, whole(10)), 1);
        assert_eq!(flight_ticks(from, point(30, 40), Fx::ZERO), 1);
        // The Seeder's 125 a second is raw 273,066 a tick, a little under
        // 4 1/6: 200 away takes a 49th tick, and 220, its range, 53.
        let speed = Fx::from_raw(273_066);
        assert_eq!(flight_ticks(from, point(200, 0), speed), 49);
        assert_eq!(flight_ticks(from, point(220, 0), speed), 53);
        assert_eq!(flight_ticks(from, point(4, 0), speed), 1);
    }

    #[test]
    fn ac97_a_ground_lasts_60_ticks_and_120_150_and_180_with_lingering_ground() {
        assert_eq!(ground_ticks(0), 60);
        assert_eq!(ground_ticks(1), 120);
        assert_eq!(ground_ticks(2), 150);
        assert_eq!(ground_ticks(3), 180);

        let lingering = Tech::LingeringGround;
        let cases: [(&[Tech], u16); 4] = [
            (&[], 60),
            (&[lingering], 120),
            (&[lingering, lingering], 150),
            (&[lingering, lingering, lingering], 180),
        ];
        for (bought, ticks) in cases {
            let foe = unit(FOE, UnitKind::Sentinel, point(560, 500));
            let mut state = scene(bought, vec![foe]);
            run(&mut state);
            assert_eq!(state.grounds[0].ticks_left, ticks, "{bought:?}");
        }
    }

    #[test]
    fn ac97_a_ground_is_40_wide_and_50_55_and_60_with_wide_canisters() {
        let wide = Tech::WideCanisters;
        let cases: [(&[Tech], i32); 4] = [
            (&[], 40),
            (&[wide], 50),
            (&[wide, wide], 55),
            (&[wide, wide, wide], 60),
        ];
        for (bought, radius) in cases {
            let foe = unit(FOE, UnitKind::Sentinel, point(560, 500));
            let mut state = scene(bought, vec![foe]);
            run(&mut state);
            assert_eq!(state.grounds[0].radius, whole(radius), "{bought:?}");
        }
    }

    #[test]
    fn r17_18_the_two_ground_techs_mark_the_canister() {
        let cases: [(&[Tech], bool, bool); 4] = [
            (&[], false, false),
            (&[Tech::IncendiaryCanisters], true, false),
            (&[Tech::CryoCanisters], false, true),
            (
                &[Tech::CryoCanisters, Tech::IncendiaryCanisters],
                true,
                true,
            ),
        ];
        for (bought, burns, freezes) in cases {
            let foe = unit(FOE, UnitKind::Sentinel, point(560, 500));
            let mut state = scene(bought, vec![foe]);
            run(&mut state);
            let ground = state.grounds[0];
            assert_eq!((ground.burns, ground.freezes), (burns, freezes));
        }
        // The other player's techs do not count.
        let mut state = scene(&[], vec![unit(FOE, UnitKind::Sentinel, point(560, 500))]);
        give_techs(
            &mut state,
            1,
            UnitKind::Seeder,
            &[Tech::IncendiaryCanisters],
        );
        run(&mut state);
        assert!(!state.grounds[0].burns);
    }

    // ---- The count-down ----

    fn ground(delay: u16, ticks_left: u16, x: i32) -> Ground {
        Ground {
            team: TeamId(0),
            attacker: UnitId(SEEDER),
            pos: point(x, 500),
            radius: whole(40),
            delay,
            ticks_left,
            burns: false,
            freezes: false,
            toxic: false,
            slows: true,
            acid: false,
        }
    }

    #[test]
    fn r17_18_a_canister_flies_for_its_delay_and_then_the_ground_lies_for_its_time() {
        let mut state = scene(&[], Vec::new());
        state.grounds.push(ground(2, 3, 600));

        count_down_grounds(&mut state);
        assert_eq!(state.grounds, [ground(1, 3, 600)]);
        assert!(!state.grounds[0].lies());
        count_down_grounds(&mut state);
        // It lies from the tick after its delay reached 0.
        assert_eq!(state.grounds, [ground(0, 3, 600)]);
        assert!(state.grounds[0].lies());
        count_down_grounds(&mut state);
        assert_eq!(state.grounds, [ground(0, 2, 600)]);
        count_down_grounds(&mut state);
        assert_eq!(state.grounds, [ground(0, 1, 600)]);
        // At 0 it is removed.
        count_down_grounds(&mut state);
        assert!(state.grounds.is_empty());
        count_down_grounds(&mut state);
        assert!(state.grounds.is_empty());
    }

    #[test]
    fn r17_18_grounds_count_down_in_list_order_and_the_others_keep_their_places() {
        let mut state = scene(&[], Vec::new());
        state.grounds = vec![ground(0, 2, 100), ground(0, 1, 200), ground(1, 9, 300)];
        count_down_grounds(&mut state);
        assert_eq!(state.grounds, [ground(0, 1, 100), ground(0, 9, 300)]);
    }
}

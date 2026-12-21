//! Creating a projectile (SPECS.md rule R8.8, "Creation").

use crate::data::{ProjectileKind, Tech, UnitKind, rule_constants, unit_stats};
use crate::num::{Fx, ProjectileId, UnitId, Vec2, len, step_towards};
use crate::state::{BattleEvent, BattleState, Projectile, TickFrame};

/// R8.8, "creation": creates the projectile of `attacker`, aimed at the
/// position `target_pos`, with the damage `damage` (x of R8.11), appends it
/// to the state's projectile list, adds a `ProjectileCreated` event and
/// returns its ID.
pub(crate) fn create_projectile(
    state: &mut BattleState,
    frame: &mut TickFrame,
    attacker: UnitId,
    target_pos: Vec2,
    damage: Fx,
) -> ProjectileId {
    // Step 6 creates projectiles only for units of its attacker list, which
    // are in the unit list, dead or alive.
    let unit = state
        .unit(attacker)
        .expect("the attacker of a projectile is a unit of the battle")
        .clone();
    let stats = *state.stats_of(&unit);

    let speed = stats.projectile_speed_per_tick;
    let step = if target_pos == unit.pos {
        Vec2 {
            x: speed,
            y: Fx::ZERO,
        }
    } else {
        step_towards(unit.pos, target_pos, speed)
    };
    let to_target = target_pos - unit.pos;
    let distance = len(to_target.x, to_target.y);

    let id = ProjectileId(state.next_projectile_id);
    // Only ranged kinds attack with a projectile; a melee kind's would be a
    // bullet.
    let kind = unit_stats(unit.kind)
        .projectile
        .unwrap_or(ProjectileKind::Bullet);
    let projectile = Projectile {
        id,
        team: unit.team,
        attacker,
        kind,
        pos: unit.pos,
        step,
        travel_left: distance.scaled(rule_constants().projectile_travel_limit),
        damage,
        splash_radius: stats.splash_radius,
        armour_pierce: state.unit_has_tech(&unit, Tech::ArmourPierce),
        slows: state.unit_has_tech(&unit, Tech::SlowShells),
        pierce_left: pass_through(unit.kind, state.unit_has_tech(&unit, Tech::Pierce)),
        tested: Vec::new(),
        poisons: state.unit_has_tech(&unit, Tech::Toxin),
        burns: state.unit_has_tech(&unit, Tech::IncendiaryRounds),
        missed: false,
    };

    state.next_projectile_id = state.next_projectile_id.saturating_add(1);
    // The new ID is above every earlier one, so the list stays in ID order.
    state.projectiles.push(projectile);
    frame.events.push(BattleEvent::ProjectileCreated {
        projectile: id,
        attacker,
        kind,
        pos: unit.pos,
    });
    id
}

/// R8.8, "creation": how many units a projectile of `kind` can pass
/// through: 1 for a Ranger's, 3 when its owner has Pierce (A147), else 0.
fn pass_through(kind: UnitKind, has_pierce: bool) -> u8 {
    let constants = rule_constants();
    match (kind, has_pierce) {
        (UnitKind::Ranger, false) => constants.ranger_pass_through,
        (UnitKind::Ranger, true) => constants.ranger_pass_through_with_pierce,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{ProjectileKind, Tech, UnitKind};
    use crate::num::TeamId;
    use crate::state::{BattleEvent, Projectile};
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, point, raw_point, unit};

    /// One unit of `kind` of player 1 at (100, 100) whose owner has `bought`.
    fn shooter(kind: UnitKind, bought: &[Tech]) -> BattleState {
        let mut state = battle(Vec::new(), vec![unit(SLOT_1 | 4, kind, point(100, 100))]);
        give_techs(&mut state, 1, kind, bought);
        state
    }

    fn fire(state: &mut BattleState, target_pos: Vec2, damage: i32) -> Projectile {
        let mut frame = frame_of(state);
        let attacker = UnitId(SLOT_1 | 4);
        let id = create_projectile(
            state,
            &mut frame,
            attacker,
            target_pos,
            Fx::from_int(damage),
        );
        let projectile = state.projectiles.last().unwrap().clone();
        assert_eq!(projectile.id, id);
        projectile
    }

    #[test]
    fn example_9_a_striker_fires_at_a_target_150_away() {
        let mut state = shooter(UnitKind::Striker, &[]);

        let bullet = fire(&mut state, point(250, 100), 210);

        // 400 per second is 873,813 raw per tick; it may travel 165.
        assert_eq!(
            bullet,
            Projectile {
                id: ProjectileId(1),
                team: TeamId(1),
                attacker: UnitId(SLOT_1 | 4),
                kind: ProjectileKind::Bullet,
                pos: point(100, 100),
                step: raw_point(873_813, 0),
                travel_left: Fx::from_int(165),
                damage: Fx::from_int(210),
                splash_radius: Fx::ZERO,
                armour_pierce: false,
                slows: false,
                pierce_left: 0,
                tested: Vec::new(),
                poisons: false,
                burns: false,
                missed: false,
            }
        );
        assert_eq!(state.next_projectile_id, 2);
        assert_eq!(state.projectiles.len(), 1);
    }

    #[test]
    fn r8_8_the_step_points_at_the_target_and_each_part_is_cut_towards_zero() {
        let mut state = shooter(UnitKind::Striker, &[]);

        // (30, 40) away: 50. The step is 873,813 x 3/5 = 524,287.8 and
        // 873,813 x 4/5 = 699,050.4.
        let down_right = fire(&mut state, point(130, 140), 220);
        assert_eq!(down_right.step, raw_point(524_287, 699_050));
        assert_eq!(down_right.travel_left, Fx::from_int(55));

        let up_left = fire(&mut state, point(70, 60), 220);
        assert_eq!(up_left.step, raw_point(-524_287, -699_050));
        assert_eq!(up_left.travel_left, Fx::from_int(55));
    }

    #[test]
    fn r6_13_the_distance_is_rounded_down_before_the_travel_limit_and_the_step() {
        let mut state = shooter(UnitKind::Striker, &[]);

        // (1, 1) away: the length is the root of 2 x 65,536 x 65,536, cut to
        // 92,681; x 11/10 = 101,949.1; each part of the step is 65,536 x
        // 873,813 / 92,681 = 617,885.2.
        let near = fire(&mut state, point(101, 101), 220);
        assert_eq!(near.travel_left, Fx::from_raw(101_949));
        assert_eq!(near.step, raw_point(617_885, 617_885));

        // (7, -3) away: length 499,107 raw; x 11/10 = 549,017.7; the step
        // is 458,752 x 873,813 / 499,107 = 803,161.3 and 196,608 x 873,813 /
        // 499,107 = 344,212.0 (cut from 344,212.01), pointing up.
        let far = fire(&mut state, point(107, 97), 220);
        assert_eq!(far.travel_left, Fx::from_raw(549_017));
        assert_eq!(far.step, raw_point(803_161, -344_212));
    }

    #[test]
    fn r8_8_the_team_is_the_attackers_team_not_its_slot() {
        let mut state = shooter(UnitKind::Striker, &[]);
        state.units[0].team = TeamId(5);

        assert_eq!(fire(&mut state, point(300, 100), 220).team, TeamId(5));
    }

    #[test]
    fn a_melee_kind_asked_for_a_projectile_gets_a_bullet_that_does_not_move() {
        // No rule asks for this; the reading is pinned so it cannot change
        // unnoticed.
        let mut state = shooter(UnitKind::Sentinel, &[]);

        let blow = fire(&mut state, point(300, 100), 100);

        assert_eq!(blow.kind, ProjectileKind::Bullet);
        assert_eq!(blow.step, Vec2::ZERO);
    }

    #[test]
    fn r8_8_a_shot_at_the_attackers_own_position_flies_along_x_and_may_travel_nothing() {
        let mut state = shooter(UnitKind::Striker, &[]);

        let bullet = fire(&mut state, point(100, 100), 220);

        assert_eq!(bullet.step, raw_point(873_813, 0));
        assert_eq!(bullet.travel_left, Fx::ZERO);
    }

    #[test]
    fn r8_8_the_damage_is_the_one_handed_in_not_the_stat() {
        let mut state = shooter(UnitKind::Striker, &[]);
        assert_eq!(
            fire(&mut state, point(300, 100), 37).damage,
            Fx::from_int(37)
        );
    }

    #[test]
    fn r8_8_kind_speed_and_splash_come_from_the_attackers_kind() {
        let shell = fire(&mut shooter(UnitKind::Artillery, &[]), point(400, 100), 450);
        assert_eq!(shell.kind, ProjectileKind::Rocket);
        // 300 per second.
        assert_eq!(shell.step, raw_point(655_360, 0));
        assert_eq!(shell.splash_radius, Fx::from_int(45));
        assert_eq!(shell.travel_left, Fx::from_int(330));
        assert!(!shell.slows && !shell.armour_pierce);
        assert_eq!(shell.pierce_left, 0);

        let beam = fire(&mut shooter(UnitKind::Ranger, &[]), point(400, 100), 185);
        assert_eq!(beam.kind, ProjectileKind::Laser);
        // 500 per second.
        assert_eq!(beam.step, raw_point(1_092_266, 0));
        assert_eq!(beam.splash_radius, Fx::ZERO);
    }

    #[test]
    fn r8_8_the_splash_radius_is_the_effective_one() {
        let bought = [Tech::BlastRadius, Tech::SplashBoost];
        let shell = fire(
            &mut shooter(UnitKind::Artillery, &bought),
            point(400, 100),
            450,
        );
        assert_eq!(shell.splash_radius, Fx::from_int(85));
    }

    #[test]
    fn r8_8_the_owners_techs_for_the_attackers_kind_mark_the_projectile() {
        let piercing = fire(
            &mut shooter(UnitKind::Striker, &[Tech::ArmourPierce]),
            point(400, 100),
            210,
        );
        assert!(piercing.armour_pierce);
        assert!(!piercing.slows);
        assert_eq!(piercing.pierce_left, 0);

        let slowing = fire(
            &mut shooter(UnitKind::Artillery, &[Tech::SlowShells]),
            point(400, 100),
            450,
        );
        assert!(slowing.slows);
        assert!(!slowing.armour_pierce);
        assert_eq!(slowing.pierce_left, 0);

        let through = fire(
            &mut shooter(UnitKind::Ranger, &[Tech::Pierce]),
            point(400, 100),
            185,
        );
        assert_eq!(through.pierce_left, 3);
        assert!(!through.slows && !through.armour_pierce);
    }

    #[test]
    fn r8_8_every_rangers_shot_passes_through_one_unit_and_three_with_pierce() {
        let plain = fire(&mut shooter(UnitKind::Ranger, &[]), point(400, 100), 185);
        assert_eq!(plain.pierce_left, 1);
        let with_others = fire(
            &mut shooter(UnitKind::Ranger, &[Tech::RangeBoost, Tech::Entrench]),
            point(400, 100),
            185,
        );
        assert_eq!(with_others.pierce_left, 1);
        let piercing = fire(
            &mut shooter(UnitKind::Ranger, &[Tech::Entrench, Tech::Pierce]),
            point(400, 100),
            185,
        );
        assert_eq!(piercing.pierce_left, 3);
        // No other kind's shot passes through anything.
        for kind in [
            UnitKind::Striker,
            UnitKind::Scout,
            UnitKind::Artillery,
            UnitKind::Skirmisher,
            UnitKind::Dragoon,
            UnitKind::Interceptor,
        ] {
            assert_eq!(
                fire(&mut shooter(kind, &[]), point(400, 100), 100).pierce_left,
                0,
                "{kind:?}"
            );
        }
    }

    #[test]
    fn r8_8_pierce_owned_by_another_player_leaves_one() {
        let mut state = shooter(UnitKind::Ranger, &[]);
        give_techs(&mut state, 0, UnitKind::Ranger, &[Tech::Pierce]);
        assert_eq!(fire(&mut state, point(400, 100), 185).pierce_left, 1);
    }

    #[test]
    fn r8_8_a_tech_owned_for_another_kind_or_by_another_player_marks_nothing() {
        let mut state = shooter(UnitKind::Striker, &[]);
        give_techs(&mut state, 1, UnitKind::Sniper, &[Tech::ArmourPierce]);
        give_techs(&mut state, 0, UnitKind::Striker, &[Tech::ArmourPierce]);

        assert!(!fire(&mut state, point(400, 100), 210).armour_pierce);
    }

    #[test]
    fn r6_21_projectiles_get_rising_ids_and_stay_in_id_order() {
        let mut state = shooter(UnitKind::Striker, &[]);
        state.next_projectile_id = 41;

        fire(&mut state, point(300, 100), 220);
        fire(&mut state, point(300, 200), 220);
        fire(&mut state, point(300, 300), 220);

        let ids: Vec<u32> = state.projectiles.iter().map(|p| p.id.0).collect();
        assert_eq!(ids, vec![41, 42, 43]);
        assert_eq!(state.next_projectile_id, 44);
    }

    #[test]
    fn r8_8_a_dead_attacker_still_fires_from_where_it_stood() {
        let mut state = shooter(UnitKind::Striker, &[]);
        state.units[0].alive = false;

        let bullet = fire(&mut state, point(300, 100), 220);

        assert_eq!(bullet.pos, point(100, 100));
        assert_eq!(bullet.attacker, UnitId(SLOT_1 | 4));
    }

    #[test]
    fn r6_6_creating_a_projectile_is_an_event_and_changes_nothing_else() {
        let mut state = shooter(UnitKind::Ranger, &[]);
        let mut frame = frame_of(&state);
        let before = state.clone();

        let id = create_projectile(
            &mut state,
            &mut frame,
            UnitId(SLOT_1 | 4),
            point(300, 100),
            Fx::from_int(170),
        );

        assert_eq!(
            frame.events,
            vec![BattleEvent::ProjectileCreated {
                projectile: id,
                attacker: UnitId(SLOT_1 | 4),
                kind: ProjectileKind::Laser,
                pos: point(100, 100),
            }]
        );
        assert_eq!(state.units, before.units);
        assert_eq!(state.rng, before.rng);
        assert!(frame.deaths.is_empty());
    }
}

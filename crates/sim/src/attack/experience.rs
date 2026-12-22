//! Experience from a kill (SPECS.md rule R17.8).

use crate::data::rule_constants;
use crate::num::UnitId;
use crate::rules::kill_experience;
use crate::state::{BattleState, Unit};

/// R17.8: `attacker` has damaged `victim`: its ID joins the victim's
/// `damagers`, at its place in ascending order, if it is not there.
pub(super) fn note_damager(victim: &mut Unit, attacker: UnitId) {
    if let Err(place) = victim.damagers.binary_search(&attacker) {
        victim.damagers.insert(place, attacker);
    }
}

/// R17.8: the unit `victim` has died, killed by `killer`: w, the experience
/// its death gives, is shared out. With A the victim's `damagers` without
/// the killer and n its length: if n is 0 the killer earns w; otherwise each
/// unit of A earns s = (w / 2) / n, both divisions rounded down, and the
/// killer w - n x s. Dead units earn as living ones do. An ID that names no
/// unit of the battle earns nothing.
pub(super) fn share_kill_experience(state: &mut BattleState, victim: UnitId, killer: UnitId) {
    let Some(dead) = state.unit(victim) else {
        return;
    };
    let whole = kill_experience(dead.kind, dead.level);
    let assists: Vec<UnitId> = dead
        .damagers
        .iter()
        .copied()
        .filter(|&id| id != killer)
        .collect();
    let count = u32::try_from(assists.len()).unwrap_or(u32::MAX);
    let share = if count == 0 {
        0
    } else {
        let assist_share = rule_constants().xp_assist_share;
        let divided =
            u64::from(whole) * assist_share.n.unsigned_abs() / assist_share.d.unsigned_abs().max(1);
        u32::try_from(divided / u64::from(count)).unwrap_or(u32::MAX)
    };
    for assist in assists {
        earn(state, assist, share);
    }
    earn(
        state,
        killer,
        whole.saturating_sub(count.saturating_mul(share)),
    );
}

/// Adds `amount` to the `xp_earned` of the unit with `id`, dead or alive.
fn earn(state: &mut BattleState, id: UnitId, amount: u32) {
    if let Some(unit) = state.unit_mut(id) {
        unit.xp_earned = unit.xp_earned.saturating_add(amount);
    }
}

#[cfg(test)]
mod tests {
    use crate::attack::{Blow, deal_damage};
    use crate::data::UnitKind;
    use crate::num::{Fx, UnitId};
    use crate::state::{BattleState, Unit};
    use crate::testing::{SLOT_1, battle, battle_of, frame_of, of, point, unit, unit_on_team};

    const STRIKER: u32 = 1;
    const HELPERS: [u32; 4] = [11, 12, 13, 14];
    const SENTINEL: u32 = SLOT_1 | 1;

    fn blow(victim: u32, attacker: u32, amount: i32) -> Blow {
        Blow {
            victim: UnitId(victim),
            attacker: UnitId(attacker),
            amount: Fx::from_int(amount),
            ignores_armour: true,
            death_throes: false,
            strikes: false,
            credited: true,
        }
    }

    fn hit(state: &mut BattleState, victim: u32, attacker: u32, amount: i32) -> Fx {
        let mut frame = frame_of(state);
        deal_damage(state, &mut frame, blow(victim, attacker, amount))
    }

    fn xp(state: &BattleState, id: u32) -> u32 {
        of(state, id).xp_earned
    }

    fn damagers(state: &BattleState, id: u32) -> Vec<u32> {
        of(state, id).damagers.iter().map(|unit| unit.0).collect()
    }

    /// A Striker and four Scouts of player 0, and one `victim` kind of
    /// player 1 at `level`.
    fn one_against(victim: UnitKind, level: u8) -> BattleState {
        let mut units = vec![unit(STRIKER, UnitKind::Striker, point(100, 100))];
        for (helper, y) in HELPERS.into_iter().zip([120, 140, 160, 180]) {
            units.push(unit(helper, UnitKind::Scout, point(100, y)));
        }
        units.push(Unit {
            level,
            ..unit(SENTINEL, victim, point(300, 100))
        });
        battle(Vec::new(), units)
    }

    #[test]
    fn r17_8_a_unit_that_removes_hp_joins_the_damagers_once_in_ascending_order() {
        let mut state = one_against(UnitKind::Sentinel, 1);
        assert_eq!(damagers(&state, SENTINEL), Vec::<u32>::new());

        hit(&mut state, SENTINEL, 13, 10);
        hit(&mut state, SENTINEL, STRIKER, 10);
        hit(&mut state, SENTINEL, 13, 10);
        hit(&mut state, SENTINEL, 11, 10);
        assert_eq!(damagers(&state, SENTINEL), vec![STRIKER, 11, 13]);
        // Nobody else's list changes, and nothing is earned before a death.
        assert_eq!(damagers(&state, STRIKER), Vec::<u32>::new());
        for id in [STRIKER, 11, 12, 13, 14, SENTINEL] {
            assert_eq!(xp(&state, id), 0);
        }
    }

    #[test]
    fn r17_8_a_blow_that_removes_nothing_adds_no_damager() {
        let mut state = one_against(UnitKind::Sentinel, 1);
        // A blow of zero removes nothing.
        assert_eq!(hit(&mut state, SENTINEL, STRIKER, 0), Fx::ZERO);
        assert_eq!(damagers(&state, SENTINEL), Vec::<u32>::new());
        // A blow on a dead unit removes nothing either (R8.12).
        hit(&mut state, SENTINEL, 11, 5_000);
        assert_eq!(damagers(&state, SENTINEL), vec![11]);
        assert_eq!(hit(&mut state, SENTINEL, STRIKER, 50), Fx::ZERO);
        assert_eq!(damagers(&state, SENTINEL), vec![11]);
    }

    #[test]
    fn section_12_4_a_kill_with_no_assist_gives_the_killer_all_of_it() {
        // The experience one unit gives at level 1 (section 12.4).
        let cases = [
            (UnitKind::Chaff, 20),
            (UnitKind::Skirmisher, 30),
            (UnitKind::Scout, 60),
            (UnitKind::Sniper, 360),
            (UnitKind::Dragoon, 180),
            (UnitKind::Striker, 240),
            (UnitKind::Ranger, 240),
            (UnitKind::Berserker, 240),
            (UnitKind::Interceptor, 240),
            (UnitKind::Bruiser, 360),
            (UnitKind::Sentinel, 360),
            (UnitKind::Artillery, 540),
            (UnitKind::Shield, 540),
        ];
        for (victim, given) in cases {
            let mut state = one_against(victim, 1);
            hit(&mut state, SENTINEL, STRIKER, 10_000);
            assert!(!of(&state, SENTINEL).alive);
            assert_eq!(xp(&state, STRIKER), given, "{victim:?}");
            assert_eq!(of(&state, STRIKER).kills, 1);
            for helper in HELPERS {
                assert_eq!(xp(&state, helper), 0);
            }
            assert_eq!(xp(&state, SENTINEL), 0);
        }
    }

    #[test]
    fn example_24_the_killer_gets_half_and_four_assists_share_the_other_half() {
        // A level 2 Sentinel: w = 720 x 2 / 2 = 720.
        let mut state = one_against(UnitKind::Sentinel, 2);
        for helper in HELPERS {
            hit(&mut state, SENTINEL, helper, 100);
        }
        hit(&mut state, SENTINEL, STRIKER, 10_000);
        assert!(!of(&state, SENTINEL).alive);
        // Each of the four earns (720 / 2) / 4 = 90, the Striker 720 - 360.
        for helper in HELPERS {
            assert_eq!(xp(&state, helper), 90);
        }
        assert_eq!(xp(&state, STRIKER), 360);
    }

    #[test]
    fn r17_8_the_killer_keeps_what_the_two_divisions_leave() {
        // A Chaff gives 20: three assists earn (20 / 2) / 3 = 3 each and
        // the killer 20 - 9 = 11.
        let mut state = one_against(UnitKind::Chaff, 1);
        for helper in [11, 12, 13] {
            hit(&mut state, SENTINEL, helper, 10);
        }
        hit(&mut state, SENTINEL, STRIKER, 10_000);
        assert_eq!(
            [11, 12, 13, 14, STRIKER].map(|id| xp(&state, id)),
            [3, 3, 3, 0, 11]
        );

        // A level 3 Chaff gives 20 x 3 = 60; a level 3 Striker 720 x 3 / 3.
        let mut state = one_against(UnitKind::Chaff, 3);
        hit(&mut state, SENTINEL, STRIKER, 10_000);
        assert_eq!(xp(&state, STRIKER), 60);
        let mut state = one_against(UnitKind::Striker, 3);
        hit(&mut state, SENTINEL, STRIKER, 10_000);
        assert_eq!(xp(&state, STRIKER), 720);
    }

    #[test]
    fn r17_8_a_killer_that_had_damaged_the_victim_before_is_not_an_assist() {
        let mut state = one_against(UnitKind::Sentinel, 1);
        hit(&mut state, SENTINEL, STRIKER, 100);
        hit(&mut state, SENTINEL, 11, 100);
        hit(&mut state, SENTINEL, STRIKER, 10_000);
        assert_eq!(damagers(&state, SENTINEL), vec![STRIKER, 11]);
        // w = 360: the one assist earns 180, the killer 180.
        assert_eq!(xp(&state, 11), 180);
        assert_eq!(xp(&state, STRIKER), 180);
    }

    #[test]
    fn r17_8_dead_units_earn_as_living_ones_do() {
        let mut state = one_against(UnitKind::Sentinel, 1);
        hit(&mut state, SENTINEL, 11, 100);
        // The assist dies, and so does the unit that will be credited with
        // the kill (a projectile outlives the unit that fired it).
        hit(&mut state, 11, SENTINEL, 10_000);
        hit(&mut state, STRIKER, SENTINEL, 10_000);
        assert!(!of(&state, 11).alive && !of(&state, STRIKER).alive);
        // The Sentinel killed a Scout (60) and a Striker (240) alone.
        assert_eq!(xp(&state, SENTINEL), 300);

        hit(&mut state, SENTINEL, STRIKER, 10_000);
        assert_eq!(xp(&state, 11), 180);
        assert_eq!(xp(&state, STRIKER), 180);
    }

    #[test]
    fn r17_8_in_a_free_for_all_two_players_share_one_kill() {
        const THIRD: u32 = 0x0200_0001;
        let mut state = battle_of(
            &[0, 1, 2],
            Vec::new(),
            vec![
                unit_on_team(STRIKER, 0, UnitKind::Striker, point(100, 100)),
                unit_on_team(SENTINEL, 1, UnitKind::Sentinel, point(300, 100)),
                unit_on_team(THIRD, 2, UnitKind::Ranger, point(300, 300)),
            ],
        );
        hit(&mut state, SENTINEL, THIRD, 100);
        hit(&mut state, SENTINEL, STRIKER, 10_000);
        assert_eq!(xp(&state, THIRD), 180);
        assert_eq!(xp(&state, STRIKER), 180);
    }

    #[test]
    fn r17_8_a_killer_that_is_no_unit_of_the_battle_earns_nothing() {
        let mut state = one_against(UnitKind::Sentinel, 1);
        hit(&mut state, SENTINEL, 11, 100);
        hit(&mut state, SENTINEL, 999, 10_000);
        assert!(!of(&state, SENTINEL).alive);
        assert_eq!(xp(&state, 11), 180);
        assert_eq!(damagers(&state, SENTINEL), vec![11, 999]);
    }
}

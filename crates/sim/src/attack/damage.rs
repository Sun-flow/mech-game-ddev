//! Damage (SPECS.md rule R8.12).

use super::experience::{note_damager, share_kill_experience};
use crate::data::rule_constants;
use crate::num::{Fx, UnitId, Vec2};
use crate::state::{BattleEvent, BattleState, Death, TickFrame};
use crate::summon::spawn_died;

/// One application of R8.12: "unit v takes x damage from unit k".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Blow {
    /// v: the unit that takes the damage.
    pub victim: UnitId,
    /// k: the unit credited with the damage and, if v dies, with the kill.
    /// It may be dead.
    pub attacker: UnitId,
    /// x: the damage before armour.
    pub amount: Fx,
    /// Whether armour is ignored.
    pub ignores_armour: bool,
    /// Whether this is the damage of Death Throes; a death it causes is
    /// marked so in the death list (R8.10).
    pub death_throes: bool,
}

impl Blow {
    /// A blow that is not the damage of Death Throes: every other source of
    /// damage makes its blows here.
    pub(crate) fn new(victim: UnitId, attacker: UnitId, amount: Fx, ignores_armour: bool) -> Blow {
        Blow {
            victim,
            attacker,
            amount,
            ignores_armour,
            death_throes: false,
        }
    }
}

/// R8.12: applies one blow and returns `removed`, the HP taken. If the victim
/// is not alive nothing happens and the result is zero. Otherwise the HP and
/// both units' statistics change, a `Hit` event is added, and if the victim's
/// HP reaches 0 it dies at once: the killer's `kills` goes up, a `Died` event
/// is added and the death is appended to `frame.deaths`. A blow that removes
/// HP names its attacker among the victim's `damagers`, and a kill's
/// experience is shared out (R17.8).
///
/// Every package that deals damage calls this one function.
pub(crate) fn deal_damage(state: &mut BattleState, frame: &mut TickFrame, blow: Blow) -> Fx {
    let Some(victim) = state.living_unit(blow.victim) else {
        return Fx::ZERO;
    };
    let victim_hp = victim.hp;
    let victim_pos = victim.pos;

    // R8.12: armour reduces a hit, but never below the least damage of a
    // hit (1), nor above the hit itself: max(x - armour, min(1, x)).
    let amount = if blow.ignores_armour {
        blow.amount
    } else {
        let armour = state.stats_of(victim).armour;
        (blow.amount - armour).max(rule_constants().least_damage.min(blow.amount))
    }
    .max(Fx::ZERO);
    let removed = amount.min(victim_hp);
    let hp_left = victim_hp - removed;
    let died = hp_left <= Fx::ZERO;
    let removed_raw = i64::from(removed.raw());

    if let Some(unit) = state.unit_mut(blow.victim) {
        unit.hp = hp_left;
        unit.damage_soaked = unit.damage_soaked.saturating_add(removed_raw);
        unit.alive = !died;
        if removed > Fx::ZERO {
            note_damager(unit, blow.attacker);
        }
    }
    // Dead units stay in the list, so a dead attacker is still credited.
    if let Some(unit) = state.unit_mut(blow.attacker) {
        unit.damage_dealt = unit.damage_dealt.saturating_add(removed_raw);
        if died {
            unit.kills = unit.kills.saturating_add(1);
        }
    }

    if died {
        share_kill_experience(state, blow.victim, blow.attacker);
        spawn_died(state, blow.victim);
    }
    report_hit(frame, blow, removed, victim_pos, died);
    removed
}

/// R6.6 and R8.12: what a tick reports of a blow that took `removed` from
/// its living victim at `pos`: a `Hit` event, also when nothing was removed,
/// and, if the victim `died`, a `Died` event and its entry at the end of
/// `frame.deaths`. [`deal_damage`] and the fire of a ground on its own side
/// (R17.21) report through it.
pub(crate) fn report_hit(frame: &mut TickFrame, blow: Blow, removed: Fx, pos: Vec2, died: bool) {
    frame.events.push(BattleEvent::Hit {
        victim: blow.victim,
        attacker: blow.attacker,
        removed,
        pos,
    });
    if died {
        frame.events.push(BattleEvent::Died {
            victim: blow.victim,
            killer: blow.attacker,
            pos,
        });
        frame.deaths.push(Death {
            victim: blow.victim,
            killer: blow.attacker,
            by_death_throes: blow.death_throes,
        });
    }
}

/// Builders only the tests of this folder need; the rest are in
/// [`crate::testing`].
#[cfg(test)]
pub(super) mod testing {
    use crate::data::{ProjectileKind, UnitKind};
    use crate::num::{Fx, ProjectileId, TeamId, UnitId, Vec2};
    use crate::state::{Projectile, Unit};
    use crate::testing::unit;

    /// A [`unit`] with `target` as its target.
    pub(crate) fn unit_aiming(id: u32, kind: UnitKind, pos: Vec2, target: u32) -> Unit {
        Unit {
            target: UnitId(target),
            ..unit(id, kind, pos)
        }
    }

    /// An Artillery shell without techs (damage 450, splash 45) of the unit
    /// `attacker`, standing still at `pos`.
    pub(crate) fn rocket(id: u32, attacker: u32, pos: Vec2) -> Projectile {
        let attacker = UnitId(attacker);
        Projectile {
            id: ProjectileId(id),
            team: TeamId(attacker.owner().0),
            attacker,
            kind: ProjectileKind::Rocket,
            pos,
            step: Vec2::ZERO,
            travel_left: Fx::from_int(100),
            damage: Fx::from_int(450),
            splash_radius: Fx::from_int(45),
            armour_pierce: false,
            slows: false,
            pierce_left: 0,
            tested: Vec::new(),
            poisons: false,
            burns: false,
            missed: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Tech, UnitKind};
    use crate::state::{BattleEvent, Death};
    use crate::testing::{SLOT_1, battle, frame_of, give_techs, point, unit};

    const STRIKER: u32 = 1;
    const CHAFF: u32 = 2;
    const SNIPER: u32 = 3;
    const SENTINEL: u32 = SLOT_1 | 1;
    const ENEMY_CHAFF: u32 = SLOT_1 | 2;

    fn two_sides() -> BattleState {
        battle(
            Vec::new(),
            vec![
                unit(STRIKER, UnitKind::Striker, point(100, 100)),
                unit(CHAFF, UnitKind::Chaff, point(100, 120)),
                unit(SNIPER, UnitKind::Sniper, point(100, 140)),
                unit(SENTINEL, UnitKind::Sentinel, point(300, 100)),
                unit(ENEMY_CHAFF, UnitKind::Chaff, point(300, 140)),
            ],
        )
    }

    fn blow(victim: u32, attacker: u32, amount: i32) -> Blow {
        Blow {
            victim: UnitId(victim),
            attacker: UnitId(attacker),
            amount: Fx::from_int(amount),
            ignores_armour: false,
            death_throes: false,
        }
    }

    fn hp(state: &BattleState, id: u32) -> Fx {
        state.unit(UnitId(id)).unwrap().hp
    }

    #[test]
    fn example_1_armour_is_taken_off_each_blow_and_never_below_one() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);

        // A Striker (220) hits a Sentinel (armour 60): 160 removed.
        let removed = deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 220));
        assert_eq!(removed, Fx::from_int(160));
        assert_eq!(hp(&state, SENTINEL), Fx::from_int(2_040));

        // A Chaff (30) hits the same Sentinel: 1, the least a hit removes
        // after armour (A127).
        let removed = deal_damage(&mut state, &mut frame, blow(SENTINEL, CHAFF, 30));
        assert_eq!(removed, Fx::from_int(1));
        assert_eq!(hp(&state, SENTINEL), Fx::from_int(2_039));

        // A Sniper with Armour Pierce hits it: 800.
        let piercing = Blow {
            ignores_armour: true,
            ..blow(SENTINEL, SNIPER, 800)
        };
        let removed = deal_damage(&mut state, &mut frame, piercing);
        assert_eq!(removed, Fx::from_int(800));
        assert_eq!(hp(&state, SENTINEL), Fx::from_int(1_239));
    }

    #[test]
    fn r17_7_a_levelled_units_armour_is_its_levels() {
        // A level 2 Sentinel has armour 120: a Striker's 210 removes 90.
        let mut state = two_sides();
        state.unit_mut(UnitId(SENTINEL)).unwrap().level = 2;
        state.players[1].levelled = vec![crate::state::LevelledStats {
            kind: UnitKind::Sentinel,
            level: 2,
            stats: crate::state::effective_stats_at_level(UnitKind::Sentinel, &[], 2),
        }];
        let mut frame = frame_of(&state);
        let removed = deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 210));
        assert_eq!(removed, Fx::from_int(90));
    }

    #[test]
    fn r8_12_armour_above_the_hit_leaves_the_least_damage_of_1() {
        // treemom's example (A127): armour 30 against a hit of 20 removes 1.
        let mut state = two_sides();
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::ArmourBoost]);
        let mut frame = frame_of(&state);

        // Armour 90 against 20, 60 and exactly 90: 1 each time.
        for x in [20, 60, 90] {
            let removed = deal_damage(&mut state, &mut frame, blow(SENTINEL, CHAFF, x));
            assert_eq!(removed, Fx::from_int(1), "hit of {x}");
        }
        // 91 against 90: 1, by subtraction; 92: 2.
        let removed = deal_damage(&mut state, &mut frame, blow(SENTINEL, CHAFF, 92));
        assert_eq!(removed, Fx::from_int(2));
    }

    #[test]
    fn r8_12_a_hit_below_1_is_never_raised_by_the_least_damage() {
        // max(x - armour, min(1, x)): a hit of half an HP removes half an HP.
        let mut state = two_sides();
        let mut frame = frame_of(&state);
        let half = Blow {
            amount: Fx::from_raw(Fx::ONE.raw() / 2),
            ..blow(SENTINEL, CHAFF, 0)
        };

        let removed = deal_damage(&mut state, &mut frame, half);

        assert_eq!(removed, Fx::from_raw(Fx::ONE.raw() / 2));
    }

    #[test]
    fn r8_12_armour_is_the_victims_effective_armour() {
        let mut state = two_sides();
        give_techs(&mut state, 1, UnitKind::Sentinel, &[Tech::ArmourBoost]);
        let mut frame = frame_of(&state);

        let removed = deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 220));
        assert_eq!(removed, Fx::from_int(130));
    }

    #[test]
    fn r8_12_the_hp_removed_is_added_to_both_units_statistics() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);

        deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 220));
        deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 220));
        deal_damage(&mut state, &mut frame, blow(SENTINEL, CHAFF, 30));

        let raw_160 = i64::from(Fx::from_int(160).raw());
        let raw_1 = i64::from(Fx::from_int(1).raw());
        let sentinel = state.unit(UnitId(SENTINEL)).unwrap();
        assert_eq!(sentinel.damage_soaked, 2 * raw_160 + raw_1);
        assert_eq!(sentinel.damage_dealt, 0);
        assert_eq!(sentinel.kills, 0);
        assert!(sentinel.alive);
        let striker = state.unit(UnitId(STRIKER)).unwrap();
        assert_eq!(striker.damage_dealt, 2 * raw_160);
        assert_eq!(striker.damage_soaked, 0);
        assert_eq!(striker.kills, 0);
        assert_eq!(state.unit(UnitId(CHAFF)).unwrap().damage_dealt, raw_1);
        assert!(frame.deaths.is_empty());
    }

    #[test]
    fn r8_12_a_blow_removes_no_more_than_the_hp_left_and_the_victim_dies_at_once() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);

        // A Chaff has 110 HP and no armour.
        let removed = deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 220));

        assert_eq!(removed, Fx::from_int(110));
        let raw_110 = i64::from(Fx::from_int(110).raw());
        let chaff = state.unit(UnitId(ENEMY_CHAFF)).unwrap();
        assert_eq!(chaff.hp, Fx::ZERO);
        assert!(!chaff.alive);
        assert_eq!(chaff.damage_soaked, raw_110);
        let striker = state.unit(UnitId(STRIKER)).unwrap();
        assert_eq!(striker.damage_dealt, raw_110);
        assert_eq!(striker.kills, 1);
        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(ENEMY_CHAFF),
                killer: UnitId(STRIKER),
                by_death_throes: false,
            }]
        );
        // Dead units stay in the list.
        assert_eq!(state.units.len(), 5);
    }

    #[test]
    fn r8_12_a_blow_of_exactly_the_hp_left_kills() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);

        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 109));
        assert!(state.unit(UnitId(ENEMY_CHAFF)).unwrap().alive);
        assert_eq!(hp(&state, ENEMY_CHAFF), Fx::ONE);

        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 1));
        assert!(!state.unit(UnitId(ENEMY_CHAFF)).unwrap().alive);
        assert_eq!(frame.deaths.len(), 1);
    }

    #[test]
    fn r8_10_a_death_by_death_throes_is_marked_in_the_death_list() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);
        let throes = Blow {
            death_throes: true,
            ..blow(ENEMY_CHAFF, STRIKER, 150)
        };

        deal_damage(&mut state, &mut frame, throes);

        assert_eq!(
            frame.deaths,
            vec![Death {
                victim: UnitId(ENEMY_CHAFF),
                killer: UnitId(STRIKER),
                by_death_throes: true,
            }]
        );
    }

    #[test]
    fn r8_12_a_dead_victim_takes_nothing() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);
        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 220));
        let before = state.clone();
        frame.events.clear();

        let removed = deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, SNIPER, 800));

        assert_eq!(removed, Fx::ZERO);
        assert_eq!(state, before);
        assert!(frame.events.is_empty());
        assert_eq!(frame.deaths.len(), 1);
    }

    #[test]
    fn r8_12_a_dead_attacker_still_receives_the_credit() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);
        state.unit_mut(UnitId(STRIKER)).unwrap().alive = false;

        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 220));

        let striker = state.unit(UnitId(STRIKER)).unwrap();
        assert_eq!(striker.damage_dealt, i64::from(Fx::from_int(110).raw()));
        assert_eq!(striker.kills, 1);
        assert_eq!(frame.deaths[0].killer, UnitId(STRIKER));
    }

    #[test]
    fn a_victim_that_does_not_exist_takes_nothing() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);
        let before = state.clone();

        let removed = deal_damage(&mut state, &mut frame, blow(77, STRIKER, 220));

        assert_eq!(removed, Fx::ZERO);
        assert_eq!(state, before);
        assert!(frame.events.is_empty());
    }

    #[test]
    fn r6_6_a_blow_on_a_living_unit_is_a_hit_event_also_when_armour_leaves_only_1() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);

        deal_damage(&mut state, &mut frame, blow(SENTINEL, CHAFF, 30));
        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 220));

        assert_eq!(
            frame.events,
            vec![
                BattleEvent::Hit {
                    victim: UnitId(SENTINEL),
                    attacker: UnitId(CHAFF),
                    removed: Fx::from_int(1),
                    pos: point(300, 100),
                },
                BattleEvent::Hit {
                    victim: UnitId(ENEMY_CHAFF),
                    attacker: UnitId(STRIKER),
                    removed: Fx::from_int(110),
                    pos: point(300, 140),
                },
                BattleEvent::Died {
                    victim: UnitId(ENEMY_CHAFF),
                    killer: UnitId(STRIKER),
                    pos: point(300, 140),
                },
            ]
        );
    }
}

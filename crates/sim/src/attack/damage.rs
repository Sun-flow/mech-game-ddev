//! Damage (SPECS.md rule R8.12).

use crate::data::rule_constants;
use crate::num::{Fx, UnitId};
use crate::state::{BattleEvent, BattleState, Death, TickFrame};

/// One application of R8.12: "unit v takes x damage from unit k".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Blow {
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

/// R8.12: applies one blow and returns `removed`, the HP taken. If the victim
/// is not alive nothing happens and the result is zero. Otherwise the HP and
/// both units' statistics change, a `Hit` event is added, and if the victim's
/// HP reaches 0 it dies at once: the killer's `kills` goes up, a `Died` event
/// is added and the death is appended to `frame.deaths`.
///
/// Every package that deals damage calls this one function.
pub fn deal_damage(state: &mut BattleState, frame: &mut TickFrame, blow: Blow) -> Fx {
    let Some(victim) = state.unit(blow.victim).copied() else {
        return Fx::ZERO;
    };
    if !victim.alive {
        return Fx::ZERO;
    }

    // R8.12: armour reduces a hit, but never below the least damage of a
    // hit (1), nor above the hit itself: max(x - armour, min(1, x)).
    let amount = if blow.ignores_armour {
        blow.amount
    } else {
        let armour = state.stats_of(&victim).armour;
        (blow.amount - armour).max(rule_constants().least_damage.min(blow.amount))
    }
    .max(Fx::ZERO);
    let removed = amount.min(victim.hp);
    let hp_left = victim.hp - removed;
    let died = hp_left <= Fx::ZERO;
    let removed_raw = i64::from(removed.raw());

    if let Some(unit) = state.unit_mut(blow.victim) {
        unit.hp = hp_left;
        unit.damage_soaked = unit.damage_soaked.saturating_add(removed_raw);
        unit.alive = !died;
    }
    // Dead units stay in the list, so a dead attacker is still credited.
    if let Some(unit) = state.unit_mut(blow.attacker) {
        unit.damage_dealt = unit.damage_dealt.saturating_add(removed_raw);
        if died {
            unit.kills = unit.kills.saturating_add(1);
        }
    }

    frame.events.push(BattleEvent::Hit {
        victim: blow.victim,
        attacker: blow.attacker,
        removed,
        pos: victim.pos,
    });
    if died {
        frame.events.push(BattleEvent::Died {
            victim: blow.victim,
            killer: blow.attacker,
            pos: victim.pos,
        });
        frame.deaths.push(Death {
            victim: blow.victim,
            killer: blow.attacker,
            by_death_throes: blow.death_throes,
        });
    }
    removed
}

/// Builders the tests of this folder share.
#[cfg(test)]
pub(super) mod testing {
    use crate::data::{ProjectileKind, Tech, UnitKind, Wall};
    use crate::num::{Fx, PackId, ProjectileId, Rng, Slot, TeamId, UnitId, Vec2};
    use crate::state::{
        BattlePlayer, BattleState, Projectile, TickFrame, Unit, effective_stats, tech_mask,
    };

    /// The first unit ID of slot 1.
    pub const SLOT_1: u32 = 0x0100_0000;

    /// The point (`x`, `y`) in whole arena units.
    pub fn point(x: i32, y: i32) -> Vec2 {
        Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        }
    }

    /// A living unit with the given ID, owned by the slot in the ID's top
    /// bits and on the team of that number, at full HP of its kind without
    /// techs, with no target and a cooldown of zero.
    pub fn unit(id: u32, kind: UnitKind, pos: Vec2) -> Unit {
        let id = UnitId(id);
        Unit {
            id,
            owner: id.owner(),
            team: TeamId(id.owner().0),
            kind,
            pack_id: PackId(id.0),
            alive: true,
            pos,
            start_pos: pos,
            hp: effective_stats(kind, &[]).max_hp,
            barrier_hp: Fx::ZERO,
            target: UnitId::NONE,
            cooldown: Fx::ZERO,
            slow_ticks: 0,
            still_ticks: 0,
            anchor: pos,
            expendable_stacks: 0,
            expendable_ticks: 0,
            charge_used: false,
            damage_dealt: 0,
            damage_soaked: 0,
            kills: 0,
        }
    }

    /// The same unit with `target` as its target.
    pub fn unit_aiming(id: u32, kind: UnitKind, pos: Vec2, target: u32) -> Unit {
        Unit {
            target: UnitId(target),
            ..unit(id, kind, pos)
        }
    }

    /// A duel in an arena of 960 along x by 1,680 along y: player 0 on team
    /// 0 and player 1 on team 1, neither with techs, no projectiles and no
    /// fields.
    pub fn battle(walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
        assert!(units.is_sorted_by_key(|unit| unit.id));
        let player = |slot: u8| BattlePlayer {
            slot: Slot(slot),
            team: TeamId(slot),
            stats: UnitKind::ALL.map(|kind| effective_stats(kind, &[])),
            techs: UnitKind::ALL.map(|_| tech_mask(&[])),
        };
        BattleState {
            tick: 0,
            rng: Rng::from_seed(1),
            next_projectile_id: 1,
            spawn_count: [0; Slot::COUNT],
            arena_width: Fx::from_int(960),
            arena_height: Fx::from_int(1_680),
            walls,
            players: vec![player(0), player(1)],
            units,
            projectiles: Vec::new(),
            fields: Vec::new(),
        }
    }

    /// Gives the player in `slot` the techs `bought` for `kind`: the stats
    /// and the mask, as creating a battle would (R8.1). Units already in the
    /// state keep their HP.
    pub fn give_techs(state: &mut BattleState, slot: u8, kind: UnitKind, bought: &[Tech]) {
        let player = &mut state.players[usize::from(slot)];
        player.stats[kind as usize] = effective_stats(kind, bought);
        player.techs[kind as usize] = tech_mask(bought);
    }

    /// A frame whose grid holds the units of `state` where they stand now,
    /// as it does after step 3 of a tick.
    pub fn frame_of(state: &BattleState) -> TickFrame {
        let mut frame = TickFrame::default();
        frame.grid.rebuild(state);
        frame
    }

    /// A wall with the given centre and half extents, in whole arena units.
    pub fn wall(centre: Vec2, half_width: i32, half_height: i32) -> Wall {
        Wall {
            centre,
            half_width: Fx::from_int(half_width),
            half_height: Fx::from_int(half_height),
        }
    }

    /// An Artillery shell without techs (damage 450, splash 45) of the unit
    /// `attacker`, standing still at `pos`.
    pub fn rocket(id: u32, attacker: u32, pos: Vec2) -> Projectile {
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
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{SLOT_1, battle, frame_of, give_techs, point, unit};
    use super::*;
    use crate::data::{Tech, UnitKind};
    use crate::state::{BattleEvent, Death};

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

        // A Chaff has 100 HP and no armour.
        let removed = deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 220));

        assert_eq!(removed, Fx::from_int(100));
        let raw_100 = i64::from(Fx::from_int(100).raw());
        let chaff = state.unit(UnitId(ENEMY_CHAFF)).unwrap();
        assert_eq!(chaff.hp, Fx::ZERO);
        assert!(!chaff.alive);
        assert_eq!(chaff.damage_soaked, raw_100);
        let striker = state.unit(UnitId(STRIKER)).unwrap();
        assert_eq!(striker.damage_dealt, raw_100);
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

        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 99));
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
        assert_eq!(striker.damage_dealt, i64::from(Fx::from_int(100).raw()));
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
                    removed: Fx::from_int(100),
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

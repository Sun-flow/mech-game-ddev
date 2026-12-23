//! Damage (SPECS.md rule R8.12), with what a blow can set off: the fall of
//! Undying, Final Stand and Bulk Up, and being struck (rules R21.2 to R21.6,
//! R21.9 and R21.10), and what the cards Last Stand and Deployment Shields
//! change (R20.21).

use super::experience::{note_damager, share_kill_experience};
use crate::data::{Card, Tech, UnitKind, rule_constants};
use crate::num::{Fx, Ratio, UnitId};
use crate::rules::unit_value;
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
    /// Whether it strikes (R21.2): a melee blow and its splash, a
    /// projectile's hit, splash and burst, an instant shot, a delayed blast
    /// and a Flak Burst do; poison, burn, a ground, a kill effect,
    /// Reflective Barrier and a counterattack do not.
    pub strikes: bool,
    /// Whether k has the credit. It has not for the fire of a ground on its
    /// own side, nor for the poison of a toxic one (R17.21): nothing for k's `damage_dealt` and `kills`, no
    /// entry in v's `damagers`, and no experience for anyone.
    pub credited: bool,
}

impl Blow {
    /// A blow that does not strike and is not the damage of Death Throes:
    /// poison, burn, a ground, Acidic Retort, Reflective Barrier and a
    /// counterattack make their blows here.
    pub(crate) fn new(victim: UnitId, attacker: UnitId, amount: Fx, ignores_armour: bool) -> Blow {
        Blow {
            victim,
            attacker,
            amount,
            ignores_armour,
            death_throes: false,
            strikes: false,
            credited: true,
        }
    }

    /// A blow that strikes (R21.2): the sources of damage that Retribution
    /// and Toxic Skin answer make their blows here.
    pub(crate) fn strike(
        victim: UnitId,
        attacker: UnitId,
        amount: Fx,
        ignores_armour: bool,
    ) -> Blow {
        Blow {
            strikes: true,
            ..Blow::new(victim, attacker, amount, ignores_armour)
        }
    }
}

/// What a blow did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Dealt {
    /// `removed` of R8.12: the HP taken, without what a shield took.
    pub removed: Fx,
    /// Whether the victim was struck by the attacker (R21.2).
    pub struck: bool,
}

impl Dealt {
    /// The blow found no living unit, or an intangible one.
    const NOTHING: Dealt = Dealt {
        removed: Fx::ZERO,
        struck: false,
    };
}

/// R8.12: applies one blow and returns `removed`, the HP taken; then, if the
/// blow struck a Bruiser whose owner has Toxic Skin, makes that roll
/// (R21.9). It is [`deal_blow`] for every source of damage whose hit makes
/// no roll of its own after the damage.
///
/// Every package that deals damage calls this function or [`deal_blow`].
pub(crate) fn deal_damage(state: &mut BattleState, frame: &mut TickFrame, blow: Blow) -> Fx {
    let dealt = deal_blow(state, frame, blow);
    if dealt.struck {
        roll_toxic_skin(state, blow.victim, blow.attacker);
    }
    dealt.removed
}

/// R8.12: applies one blow. If the victim is not alive, or is intangible
/// (R21.1), nothing happens. Otherwise the HP and both units' statistics
/// change, a `Hit` event is added, and if the victim's HP reaches 0 it dies
/// at once: the killer's `kills` goes up, a `Died` event is added and the
/// death is appended to `frame.deaths`. A blow that removes HP names its
/// attacker among the victim's `damagers`, and a kill's experience is
/// shared out (R17.8).
///
/// Section 20: below 3/10 of its maximum HP a victim whose owner holds Last
/// Stand takes 3/4 of the amount, and its shield, if it has one left, takes
/// what it can before the HP does; that part counts for the victim's
/// `damage_soaked` and for nothing else (R20.21).
///
/// Section 21: a bulked-up victim takes 7/10 of the amount (R21.10); a
/// Berserker with Undying whose HP reaches 0 for the first time falls and
/// does not die (R21.6); a blow that leaves the victim alive at or below a
/// share of its HP fires Final Stand or Bulk Up, once a battle (R21.3); and
/// a Berserker with Retribution that is struck and still alive adds its pair
/// to the pending counters (R21.5). Toxic Skin's roll is the caller's to
/// make, with [`roll_toxic_skin`], when the result says the victim was
/// struck: it comes after the hit's own rolls (R21.9).
pub(crate) fn deal_blow(state: &mut BattleState, frame: &mut TickFrame, blow: Blow) -> Dealt {
    let Some(victim) = state.living_unit(blow.victim) else {
        return Dealt::NOTHING;
    };
    if victim.is_intangible() {
        return Dealt::NOTHING;
    }
    let constants = rule_constants();
    let stats = state.stats_of(victim);
    let max_hp = stats.max_hp;
    let armour = state.armour_of(victim);
    let (victim_hp, victim_pos, kind) = (victim.hp, victim.pos, victim.kind);

    // R20.27: a mark raises every amount, before armour and also when armour
    // is ignored.
    let mut raised = if victim.is_marked() {
        blow.amount.ratio(100 + i64::from(victim.mark_pct), 100)
    } else {
        blow.amount
    };
    // R21.17: then acid does the same; `armour_of` has halved the armour.
    if victim.is_on_acid() {
        raised = raised.scaled(constants.acid_taken);
    }
    // R8.12: armour reduces a hit, but never below the least damage of a
    // hit (1), nor above the hit itself: max(x - armour, min(1, x)).
    let mut amount = if blow.ignores_armour {
        raised
    } else {
        (raised - armour).max(constants.least_damage.min(raised))
    }
    .max(Fx::ZERO);
    // R21.2, the order of the amount: after armour, also when armour is
    // ignored, Last Stand, Bulk Up's resistance (R21.10), each with armour's
    // floor, and then the shield.
    let lowered_to =
        |amount: Fx, taken: Ratio| amount.scaled(taken).max(constants.least_damage.min(amount));
    if below(victim_hp, max_hp, constants.last_stand_below)
        && state.holds_card(victim.owner, Card::LastStand)
    {
        amount = lowered_to(amount, constants.last_stand_taken);
    }
    if victim.is_bulked_up() {
        amount = lowered_to(amount, constants.bulk_up_taken);
    }
    // R20.21: any damage ends the quiet time of Field Repairs.
    let reached = amount > Fx::ZERO;
    let shielded = amount.min(victim.shield_hp);
    amount -= shielded;
    let removed = amount.min(victim_hp);
    let hp_left = victim_hp - removed;
    let emptied = hp_left <= Fx::ZERO;

    // R21.6: the first time its HP reaches 0, a Berserker with Undying
    // falls and stays alive.
    let falls = emptied
        && kind == UnitKind::Berserker
        && !victim.undying_used
        && state.unit_has_tech(victim, Tech::Undying);
    let died = emptied && !falls;
    // R21.3: the first time damage leaves it alive at or below the share.
    let lowered = removed > Fx::ZERO && !emptied;
    let makes_final_stand = lowered
        && kind == UnitKind::Berserker
        && !victim.final_stand_used
        && at_or_below(hp_left, max_hp, constants.final_stand_below)
        && state.unit_has_tech(victim, Tech::FinalStand);
    let bulks_up = lowered
        && kind == UnitKind::Bruiser
        && !victim.bulk_used
        && at_or_below(hp_left, max_hp, constants.bulk_up_below)
        && state.unit_has_tech(victim, Tech::BulkUp);
    // R21.2: struck by an enemy, by a source that strikes.
    let struck = blow.strikes
        && state
            .unit(blow.attacker)
            .is_some_and(|attacker| attacker.team != victim.team);
    let counters = struck
        && !died
        && kind == UnitKind::Berserker
        && state.unit_has_tech(victim, Tech::Retribution);
    let removed_raw = i64::from(removed.raw());
    let soaked_raw = removed_raw + i64::from(shielded.raw());

    if let Some(unit) = state.unit_mut(blow.victim) {
        unit.hp = hp_left;
        unit.shield_hp -= shielded;
        unit.damage_soaked = unit.damage_soaked.saturating_add(soaked_raw);
        unit.alive = !died;
        if reached {
            unit.unhit_ticks = 0;
        }
        if removed > Fx::ZERO && blow.credited {
            note_damager(unit, blow.attacker);
        }
        if falls {
            unit.undying_used = true;
            unit.revive_ticks = constants.undying_revive_ticks;
            // Or a poisoned Berserker would die again as it returns.
            unit.poison_stacks = 0;
            unit.poison_ticks = 0;
            unit.burn_ticks = 0;
        }
        if makes_final_stand {
            unit.final_stand_used = true;
            unit.intangible_ticks = constants.final_stand_ticks;
        }
        if bulks_up {
            unit.bulk_used = true;
            unit.bulk_ticks = constants.bulk_up_ticks;
        }
    }
    if blow.credited {
        // Dead units stay in the list, so a dead attacker is still
        // credited. A fall is a kill for the statistics (R21.6).
        if let Some(unit) = state.unit_mut(blow.attacker) {
            unit.damage_dealt = unit.damage_dealt.saturating_add(removed_raw);
            if emptied {
                unit.kills = unit.kills.saturating_add(1);
            }
        }
        // A fall gives no experience: its death will.
        if died {
            share_kill_experience(state, blow.victim, blow.attacker);
        }
    }
    if died {
        add_salvage(state, blow.victim, blow.attacker);
        // A fall under Undying is no death: the unit stays a living spawn
        // (R21.19).
        spawn_died(state, blow.victim);
    }
    if counters {
        frame.counters.push((blow.victim, blow.attacker));
    }

    // R6.6: a `Hit` event, also when nothing was removed; a death has its
    // `Died` event too, and a fall has none, the unit being alive.
    frame.events.push(BattleEvent::Hit {
        victim: blow.victim,
        attacker: blow.attacker,
        removed,
        pos: victim_pos,
    });
    if died {
        frame.events.push(BattleEvent::Died {
            victim: blow.victim,
            killer: blow.attacker,
            pos: victim_pos,
        });
    }
    if emptied {
        frame.deaths.push(Death {
            victim: blow.victim,
            killer: blow.attacker,
            by_death_throes: blow.death_throes,
            fall: falls,
            max_hp,
        });
    }
    Dealt { removed, struck }
}

/// R8.12, R20.11: `victim` has died and `killer` is credited with it. When
/// the two are of different teams, the `salvage` of the killer's owner
/// increases by the victim's unit value (section 12.2), "whether or not
/// they hold a card".
fn add_salvage(state: &mut BattleState, victim: UnitId, killer: UnitId) {
    let (Some(dead), Some(killer)) = (state.unit(victim), state.unit(killer)) else {
        return;
    };
    if killer.team == dead.team {
        return;
    }
    let (value, owner) = (unit_value(dead), killer.owner);
    if let Some(player) = state.players.iter_mut().find(|player| player.slot == owner) {
        player.salvage = player.salvage.saturating_add(value);
    }
}

/// R21.3: whether `hp` is at or below the `share` of `max_hp`, on raw
/// values in `i64`: hp x d <= maximum HP x n.
fn at_or_below(hp: Fx, max_hp: Fx, share: Ratio) -> bool {
    i64::from(hp.raw()) * share.d <= i64::from(max_hp.raw()) * share.n
}

/// R20.21: whether `hp` is below the `share` of `max_hp`, on raw values in
/// `i64`: hp x d < maximum HP x n.
fn below(hp: Fx, max_hp: Fx, share: Ratio) -> bool {
    i64::from(hp.raw()) * share.d < i64::from(max_hp.raw()) * share.n
}

/// R21.9, Toxic Skin: `victim` has been struck by `attacker`. If the victim
/// is a Bruiser whose owner has the tech, dead or alive, and the attacker
/// is alive and not intangible, the roll is made, and on success the
/// attacker gains a stack of poison as Toxin gives one, credited to the
/// Bruiser. No value of the generator is used otherwise.
pub(crate) fn roll_toxic_skin(state: &mut BattleState, victim: UnitId, attacker: UnitId) {
    let Some(bruiser) = state.unit(victim) else {
        return;
    };
    if bruiser.kind != UnitKind::Bruiser || !state.unit_has_tech(bruiser, Tech::ToxicSkin) {
        return;
    }
    if !state
        .unit(attacker)
        .is_some_and(|attacker| attacker.can_be_reached())
    {
        return;
    }
    if state.rng.chance(rule_constants().toxic_skin_chance)
        && let Some(unit) = state.unit_mut(attacker)
    {
        unit.gain_poison_stack(victim);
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
            strikes: false,
            credited: true,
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
    fn r20_11_a_kill_adds_the_victims_unit_value_to_the_salvage_of_the_killers_owner() {
        let mut state = two_sides();
        let mut frame = frame_of(&state);
        let salvage = |state: &BattleState| [state.players[0].salvage, state.players[1].salvage];
        // A blow that does not kill gives nothing.
        deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 220));
        assert_eq!(salvage(&state), [0, 0]);
        // Section 12.2: a Sentinel is worth 100 and a Chaff 5, whatever
        // their level.
        state.unit_mut(UnitId(ENEMY_CHAFF)).unwrap().level = 3;
        deal_damage(&mut state, &mut frame, blow(SENTINEL, SNIPER, 9_000));
        assert_eq!(salvage(&state), [100, 0]);
        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 9_000));
        assert_eq!(salvage(&state), [105, 0]);
        // The dead are not killed again, and a dead unit's late hit counts
        // for its owner: a Striker is worth 66.
        deal_damage(&mut state, &mut frame, blow(ENEMY_CHAFF, STRIKER, 9_000));
        deal_damage(&mut state, &mut frame, blow(STRIKER, SENTINEL, 9_000));
        assert_eq!(salvage(&state), [105, 66]);
        // A kill on its own side gives nothing.
        deal_damage(&mut state, &mut frame, blow(CHAFF, SNIPER, 9_000));
        assert!(!state.unit(UnitId(CHAFF)).unwrap().alive);
        assert_eq!(salvage(&state), [105, 66]);
    }

    #[test]
    fn r20_11_a_fall_under_undying_is_no_death_for_salvage_and_the_next_death_is() {
        let mut state = battle(
            Vec::new(),
            vec![
                unit(STRIKER, UnitKind::Striker, point(100, 100)),
                unit(SENTINEL, UnitKind::Berserker, point(300, 100)),
            ],
        );
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::Undying]);
        let mut frame = frame_of(&state);
        deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 9_000));
        assert!(state.unit(UnitId(SENTINEL)).unwrap().alive, "it fell");
        assert_eq!(state.players[0].salvage, 0);
        let risen = state.unit_mut(UnitId(SENTINEL)).unwrap();
        risen.revive_ticks = 0;
        risen.hp = Fx::from_int(10);
        deal_damage(&mut state, &mut frame, blow(SENTINEL, STRIKER, 9_000));
        // Section 12.2: a Berserker is worth 66.
        assert_eq!(state.players[0].salvage, 66);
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
                fall: false,
                max_hp: Fx::from_int(110),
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
                fall: false,
                max_hp: Fx::from_int(110),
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

//! Tests of package 73: intangible, struck, the order of a hit's amount and
//! reaching a share of HP; Final Stand, Undying and haste, Retribution; Toxic
//! Skin and Bulk Up (SPECS.md rules R21.1 to R21.6, R21.9 and R21.10; AC130
//! to AC132, AC134, AC135 and AC147).

use super::*;
use crate::data::{Tech, UnitKind, rule_constants};
use crate::movement::{choose_targets, move_units};
use crate::num::{Fx, Rng, TeamId, UnitId, Vec2};
use crate::projectile::{absorb, fly_projectiles, process_kill_effects};
use crate::state::{
    BattleEvent, BattleState, BattleStatus, Death, DelayedBlast, Ground, TeamsLeft, TickFrame,
    Unit, step,
};
use crate::testing::{SLOT_1, at, battle, frame_of, give_techs, of, point, unit, wall, whole};

/// The unit of player 0 the tests are about: a Berserker or a Bruiser.
const OURS: u32 = 1;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;
/// The second unit of player 1.
const FOE_2: u32 = SLOT_1 | 2;

/// A Berserker of player 0 at (500, 500), whose owner has `techs`, and
/// `foes`, units of player 1.
fn berserker_with(techs: &[Tech], foes: Vec<Unit>) -> BattleState {
    with(UnitKind::Berserker, techs, foes)
}

/// A Bruiser of player 0 at (500, 500), whose owner has `techs`, and `foes`.
fn bruiser_with(techs: &[Tech], foes: Vec<Unit>) -> BattleState {
    with(UnitKind::Bruiser, techs, foes)
}

fn with(kind: UnitKind, techs: &[Tech], foes: Vec<Unit>) -> BattleState {
    let mut units = vec![unit(OURS, kind, point(500, 500))];
    units.extend(foes);
    let mut state = battle(Vec::new(), units);
    give_techs(&mut state, 0, kind, techs);
    state
}

/// A Striker of player 1 at `pos`.
fn striker(id: u32, pos: Vec2) -> Unit {
    unit(id, UnitKind::Striker, pos)
}

/// A blow that ignores armour, from `attacker`, that strikes.
fn hit(victim: u32, attacker: u32, amount: i32) -> Blow {
    Blow::strike(UnitId(victim), UnitId(attacker), whole(amount), true)
}

/// Sets the HP of the unit with `id`.
fn set_hp(state: &mut BattleState, id: u32, hp: i32) {
    let index = at(state, id);
    state.units[index].hp = whole(hp);
}

/// Step 4 of `ticks` ticks, with nothing else of the tick.
fn timers(state: &mut BattleState, ticks: u32) {
    for _ in 0..ticks {
        let mut frame = frame_of(state);
        count_down_timers(state, &mut frame);
    }
}

/// A generator seeded with 2 that has given `drawn` values: by R6.25's
/// test vectors its first five values fail, fail, fail, pass and pass a 50%
/// roll, and fail, fail, fail, pass and fail a 30% roll.
fn seed_2_after(drawn: u32) -> Rng {
    let mut rng = Rng::from_seed(2);
    for _ in 0..drawn {
        rng.next_u64();
    }
    rng
}

fn attacked(frame: &TickFrame) -> Vec<(u32, u32)> {
    frame
        .events
        .iter()
        .filter_map(|event| match event {
            BattleEvent::Attacked { attacker, target } => Some((attacker.0, target.0)),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------
// R21.3 and R21.4: Final Stand.
// ---------------------------------------------------------------------

#[test]
fn r21_4_final_stand_fires_when_damage_leaves_it_at_three_tenths_of_its_hp() {
    let foe = striker(FOE, point(500, 900));
    let mut state = berserker_with(&[Tech::FinalStand], vec![foe]);
    let mut frame = frame_of(&state);

    // 1,000 HP: 699 leaves 301, above the share.
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 699));
    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(301));
    assert!(!berserker.final_stand_used);
    assert!(!berserker.is_intangible());

    // One more leaves exactly 300: at the share counts.
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 1));
    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(300));
    assert!(berserker.final_stand_used);
    assert_eq!(berserker.intangible_ticks, 60);
    assert!(berserker.is_intangible());
    assert!(!berserker.is_frozen());
}

#[test]
fn r21_4_final_stand_needs_the_tech_and_a_berserker() {
    let foe = striker(FOE, point(500, 900));
    let mut state = berserker_with(&[], vec![foe.clone()]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 900));
    assert_eq!(of(&state, OURS).intangible_ticks, 0);
    assert!(!of(&state, OURS).final_stand_used);

    // The owner has it for the Berserker; its Bruiser gains nothing.
    let mut state = bruiser_with(&[], vec![foe]);
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::FinalStand]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 1_400));
    assert_eq!(of(&state, OURS).intangible_ticks, 0);
}

#[test]
fn r21_3_a_blow_from_above_the_share_to_0_fires_nothing_and_a_second_time_does_not_fire() {
    let foe = striker(FOE, point(500, 900));
    let mut state = berserker_with(&[Tech::FinalStand], vec![foe]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 1_000));
    let berserker = of(&state, OURS);
    assert!(!berserker.alive);
    assert!(!berserker.final_stand_used);
    assert_eq!(berserker.intangible_ticks, 0);

    // Once a battle: healed above the share and brought below it again.
    let mut state = berserker_with(&[Tech::FinalStand], vec![striker(FOE, point(500, 900))]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 800));
    assert_eq!(of(&state, OURS).intangible_ticks, 60);
    timers(&mut state, 60);
    assert_eq!(of(&state, OURS).intangible_ticks, 0);
    set_hp(&mut state, OURS, 900);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 800));
    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(100));
    assert_eq!(berserker.intangible_ticks, 0);
}

#[test]
fn r21_1_a_timer_set_in_tick_t_is_above_0_until_step_4_of_tick_t_plus_60() {
    let foe = striker(FOE, point(500, 900));
    let mut state = berserker_with(&[Tech::FinalStand], vec![foe]);
    let mut frame = frame_of(&state);
    // Set in steps 5 to 7 of tick T.
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 700));
    // Step 4 of the 59 ticks after it.
    timers(&mut state, 59);
    assert_eq!(of(&state, OURS).intangible_ticks, 1);
    assert!(of(&state, OURS).is_intangible());
    // Step 4 of tick T + 60.
    timers(&mut state, 1);
    assert!(!of(&state, OURS).is_intangible());
}

#[test]
fn r21_1_a_timer_that_step_4_itself_set_is_first_lowered_in_the_next_tick() {
    let foe = striker(FOE, point(500, 900));
    let mut state = berserker_with(&[Tech::FinalStand], vec![foe]);
    let index = at(&state, OURS);
    // One stack of poison takes 10 of its 1,000 when its time is a
    // multiple of 15: from 305 to 295, under the share.
    state.units[index].hp = whole(305);
    state.units[index].poison_stacks = 1;
    state.units[index].poison_ticks = 16;
    state.units[index].poison_by = UnitId(FOE);

    timers(&mut state, 1);
    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(295));
    assert_eq!(berserker.intangible_ticks, 60);
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).intangible_ticks, 59);
}

// ---------------------------------------------------------------------
// R21.1: what intangible means.
// ---------------------------------------------------------------------

/// A Berserker that is intangible for 30 more ticks, at 300 HP.
fn intangible(foes: Vec<Unit>) -> BattleState {
    let mut state = berserker_with(&[Tech::FinalStand], foes);
    let index = at(&state, OURS);
    state.units[index].hp = whole(300);
    state.units[index].final_stand_used = true;
    state.units[index].intangible_ticks = 30;
    state
}

#[test]
fn r21_1_nothing_damages_an_intangible_unit_and_no_hit_event_is_produced() {
    let mut state = intangible(vec![striker(FOE, point(500, 900))]);
    let mut frame = frame_of(&state);
    let before = state.clone();

    assert_eq!(
        deal_damage(&mut state, &mut frame, hit(OURS, FOE, 200)),
        Fx::ZERO
    );
    let poison = Blow::new(UnitId(OURS), UnitId(FOE), whole(50), true);
    assert_eq!(deal_damage(&mut state, &mut frame, poison), Fx::ZERO);
    assert_eq!(state, before);
    assert!(frame.events.is_empty());
    assert!(frame.deaths.is_empty());
}

#[test]
fn r21_1_poison_and_burn_run_on_and_do_nothing_and_no_ground_holds_it() {
    let mut state = intangible(vec![striker(FOE, point(500, 900))]);
    let index = at(&state, OURS);
    state.units[index].poison_stacks = 5;
    state.units[index].poison_ticks = 30;
    state.units[index].poison_by = UnitId(FOE);
    state.units[index].burn_ticks = 30;
    state.units[index].burn_by = UnitId(FOE);
    state.units[index].fire_ticks = 14;
    state.units[index].frost_ticks = 44;
    state.units[index].frozen_ticks = 5;
    // A ground of the foe that burns and freezes lies under it.
    state.grounds.push(Ground {
        team: TeamId(1),
        attacker: UnitId(FOE),
        pos: point(500, 500),
        radius: whole(50),
        delay: 0,
        ticks_left: 100,
        burns: true,
        freezes: true,
        toxic: false,
        slows: true,
        acid: false,
    });

    timers(&mut state, 15);
    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(300));
    assert_eq!(berserker.poison_ticks, 15);
    assert_eq!(berserker.burn_ticks, 15);
    assert_eq!(berserker.slow_ticks, 0);
    assert_eq!(berserker.fire_ticks, 0);
    assert_eq!(berserker.frost_ticks, 0);
    // The freeze it already had runs on.
    assert_eq!(berserker.frozen_ticks, 0);
    assert_eq!(berserker.intangible_ticks, 15);
    assert_eq!(of(&state, FOE).damage_dealt, 0);
}

#[test]
fn r21_1_an_intangible_unit_is_no_units_target() {
    // The Striker holds it as its target, and a second unit of ours stands
    // further off.
    let mut foe = striker(FOE, point(500, 600));
    foe.target = UnitId(OURS);
    let mut state = intangible(vec![foe]);
    let far = unit(2, UnitKind::Chaff, point(500, 450));
    state.units.insert(1, far);
    let mut frame = frame_of(&state);

    choose_targets(&mut state, &mut frame);
    // It has lost its target and found the only unit that can be one.
    assert_eq!(of(&state, FOE).target, UnitId(2));
    // The intangible unit chooses as any other.
    assert_eq!(of(&state, OURS).target, UnitId(FOE));

    // Alone, it is nobody's target, by the search or by the field's label.
    let mut foe = striker(FOE, point(500, 600));
    foe.target = UnitId(OURS);
    let mut state = intangible(vec![foe]);
    crate::field::build_fields(&mut state);
    let mut frame = frame_of(&state);
    choose_targets(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).target, UnitId::NONE);
}

#[test]
fn r21_1_a_unit_whose_target_is_intangible_is_not_in_the_list_of_attackers() {
    let mut foe = unit(FOE, UnitKind::Bruiser, point(500, 560));
    foe.target = UnitId(OURS);
    let mut state = intangible(vec![foe]);
    let index = at(&state, OURS);
    state.units[index].target = UnitId(FOE);
    let mut frame = frame_of(&state);

    make_attacks(&mut state, &mut frame);
    // The intangible Berserker attacks; the Bruiser does not, and keeps
    // its cooldown.
    assert_eq!(attacked(&frame), vec![(OURS, FOE)]);
    assert_eq!(of(&state, FOE).cooldown, Fx::ZERO);
    assert_eq!(of(&state, OURS).hp, whole(300));
    assert!(of(&state, FOE).hp < whole(1_500));
}

#[test]
fn r21_1_a_target_that_became_intangible_earlier_in_the_step_takes_no_melee_blow() {
    // Two Bruisers of player 1 attack a Berserker at 400 HP: the first
    // blow, 160 less its armour of 15, leaves 255 and fires Final Stand; the
    // second finds it intangible, spends its cooldown and does nothing more.
    let mut first = unit(FOE, UnitKind::Bruiser, point(500, 560));
    first.target = UnitId(OURS);
    let mut second = unit(FOE_2, UnitKind::Bruiser, point(500, 440));
    second.target = UnitId(OURS);
    let mut state = berserker_with(&[Tech::FinalStand], vec![first, second]);
    set_hp(&mut state, OURS, 400);
    let mut frame = frame_of(&state);

    make_attacks(&mut state, &mut frame);
    assert_eq!(attacked(&frame), vec![(FOE, OURS), (FOE_2, OURS)]);
    assert_eq!(of(&state, OURS).hp, whole(255));
    assert_eq!(of(&state, OURS).intangible_ticks, 60);
    assert!(of(&state, FOE_2).cooldown > Fx::ZERO);
    assert_eq!(of(&state, FOE_2).damage_dealt, 0);
}

#[test]
fn r21_1_a_projectile_passes_through_it_and_a_splash_does_not_reach_it() {
    // A Striker's bullet flies along x through the intangible Berserker and
    // hits the Chaff behind it.
    let foe = striker(FOE, point(400, 500));
    let mut state = intangible(vec![foe]);
    state
        .units
        .insert(1, unit(2, UnitKind::Chaff, point(520, 500)));
    let mut frame = frame_of(&state);
    create_projectile(
        &mut state,
        &mut frame,
        UnitId(FOE),
        point(520, 500),
        whole(210),
    );
    for _ in 0..20 {
        fly_projectiles(&mut state, &mut frame);
    }
    assert_eq!(of(&state, OURS).hp, whole(300));
    assert!(!of(&state, 2).alive);
    assert!(state.projectiles.is_empty());

    // An area around it leaves it out.
    let mut state = intangible(vec![striker(FOE, point(400, 500))]);
    let mut frame = frame_of(&state);
    let area = Area {
        team: TeamId(1),
        centre: point(500, 500),
        radius: whole(40),
    };
    let mut reached = Vec::new();
    let mut found = Vec::new();
    hit_enemies_around(
        &mut state,
        &mut frame,
        area,
        None,
        &mut found,
        |_, _, id| {
            reached.push(id);
        },
    );
    assert!(reached.is_empty());
}

#[test]
fn r21_1_a_seeder_does_not_pick_an_intangible_unit() {
    let mut seeder = unit(FOE, UnitKind::Seeder, point(500, 700));
    seeder.target = UnitId(OURS);
    let mut state = intangible(vec![seeder]);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert!(state.grounds.is_empty());
    assert_eq!(of(&state, FOE).cooldown, Fx::ZERO);
}

// ---------------------------------------------------------------------
// R21.6: Undying and haste.
// ---------------------------------------------------------------------

/// A Berserker with Undying at `hp`, and a Striker of player 1 far away.
fn undying(hp: i32, more: &[Tech]) -> BattleState {
    let mut techs = vec![Tech::Undying];
    techs.extend_from_slice(more);
    let mut state = berserker_with(&techs, vec![striker(FOE, point(500, 900))]);
    set_hp(&mut state, OURS, hp);
    state
}

#[test]
fn r21_6_the_first_time_its_hp_reaches_0_it_falls_and_does_not_die() {
    let mut state = undying(100, &[]);
    let index = at(&state, OURS);
    state.units[index].poison_stacks = 3;
    state.units[index].poison_ticks = 50;
    state.units[index].burn_ticks = 40;
    let mut frame = frame_of(&state);

    let removed = deal_damage(&mut state, &mut frame, hit(OURS, FOE, 400));
    assert_eq!(removed, whole(100));
    let berserker = of(&state, OURS);
    assert!(berserker.alive);
    assert_eq!(berserker.hp, Fx::ZERO);
    assert!(berserker.undying_used);
    assert_eq!(berserker.revive_ticks, 60);
    assert!(berserker.is_reviving() && berserker.is_frozen() && berserker.is_intangible());
    assert_eq!(
        (
            berserker.poison_stacks,
            berserker.poison_ticks,
            berserker.burn_ticks
        ),
        (0, 0, 0)
    );
    assert_eq!(berserker.damagers, vec![UnitId(FOE)]);
    // The killer has a kill and no experience from it.
    let killer = of(&state, FOE);
    assert_eq!(killer.kills, 1);
    assert_eq!(killer.xp_earned, 0);
    // The fall is in the death list, marked; the unit has not died.
    assert_eq!(
        frame.deaths,
        vec![Death {
            victim: UnitId(OURS),
            killer: UnitId(FOE),
            fall: true,
            max_hp: Fx::from_int(1000),
        }]
    );
    assert!(
        !frame
            .events
            .iter()
            .any(|event| matches!(event, BattleEvent::Died { .. }))
    );
    assert_eq!(
        frame
            .events
            .iter()
            .filter(|event| matches!(event, BattleEvent::Hit { .. }))
            .count(),
        1
    );
}

#[test]
fn r21_6_its_hp_rises_in_a_straight_line_to_three_tenths_and_haste_follows() {
    let mut state = undying(100, &[]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 400));

    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).revive_ticks, 59);
    assert_eq!(of(&state, OURS).hp, whole(5));
    timers(&mut state, 29);
    assert_eq!(of(&state, OURS).hp, whole(150));
    timers(&mut state, 29);
    let berserker = of(&state, OURS);
    assert_eq!(berserker.revive_ticks, 1);
    assert_eq!(berserker.hp, whole(295));
    assert!(berserker.is_intangible());
    assert_eq!(berserker.haste_ticks, 0);

    // Step 4 of tick T + 60: exactly 3/10, tangible, and hasted.
    timers(&mut state, 1);
    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(300));
    assert!(!berserker.is_reviving() && !berserker.is_frozen() && !berserker.is_intangible());
    assert_eq!(berserker.haste_ticks, 180);
    // Haste falls from the tick after: above 0 in step 3 of 180 ticks.
    timers(&mut state, 179);
    assert_eq!(of(&state, OURS).haste_ticks, 1);
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).haste_ticks, 0);
    assert_eq!(of(&state, OURS).hp, whole(300));
}

#[test]
fn r21_6_nothing_harms_or_targets_a_reviving_unit_and_it_does_not_attack() {
    let mut foe = unit(FOE, UnitKind::Bruiser, point(500, 560));
    foe.target = UnitId(OURS);
    let mut state = berserker_with(&[Tech::Undying], vec![foe]);
    set_hp(&mut state, OURS, 50);
    let index = at(&state, OURS);
    state.units[index].target = UnitId(FOE);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 50));
    timers(&mut state, 10);
    let hp = of(&state, OURS).hp;

    let mut frame = frame_of(&state);
    assert_eq!(
        deal_damage(&mut state, &mut frame, hit(OURS, FOE, 500)),
        Fx::ZERO
    );
    make_attacks(&mut state, &mut frame);
    assert!(attacked(&frame).is_empty());
    choose_targets(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).target, UnitId::NONE);
    assert_eq!(of(&state, OURS).hp, hp);
}

#[test]
fn r21_6_a_berserker_that_falls_in_the_list_of_attackers_makes_no_attack() {
    // The Bruiser of player 0 has the lower ID and strikes first: 160 less
    // 15 fells the Berserker of player 1 at 100 HP, which was in the list.
    let mut bruiser = unit(OURS, UnitKind::Bruiser, point(500, 500));
    bruiser.target = UnitId(FOE);
    let mut berserker = unit(FOE, UnitKind::Berserker, point(500, 550));
    berserker.target = UnitId(OURS);
    berserker.hp = whole(100);
    let mut state = battle(Vec::new(), vec![bruiser, berserker]);
    give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::Undying]);
    let mut frame = frame_of(&state);

    make_attacks(&mut state, &mut frame);
    assert_eq!(attacked(&frame), vec![(OURS, FOE)]);
    let berserker = of(&state, FOE);
    assert!(berserker.is_reviving());
    // Its cooldown is not spent.
    assert_eq!(berserker.cooldown, Fx::ZERO);
    assert_eq!(of(&state, OURS).hp, whole(1_500));

    // Without the tech it dies and still lands its blow, as R8.11 has it.
    let mut state = battle(
        Vec::new(),
        vec![of(&state, OURS), {
            let mut berserker = unit(FOE, UnitKind::Berserker, point(500, 550));
            berserker.target = UnitId(OURS);
            berserker.hp = whole(100);
            berserker
        }],
    );
    let index = at(&state, OURS);
    state.units[index].cooldown = Fx::ZERO;
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert_eq!(attacked(&frame), vec![(OURS, FOE), (FOE, OURS)]);
}

#[test]
fn r21_6_the_fall_fires_death_throes_and_scavenge_and_the_death_fires_them_again() {
    // A Chaff of player 1 with Scavenge fells the Berserker, whose Death
    // Throes takes 250 from the Striker beside it.
    let chaff = unit(FOE, UnitKind::Chaff, point(500, 520));
    let near = striker(FOE_2, point(540, 500));
    let mut state = berserker_with(&[Tech::Undying, Tech::DeathThroes], vec![chaff, near]);
    give_techs(&mut state, 1, UnitKind::Chaff, &[Tech::Scavenge]);
    set_hp(&mut state, OURS, 20);
    let mut frame = frame_of(&state);

    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 30));
    process_kill_effects(&mut state, &mut frame);
    assert!(of(&state, OURS).is_reviving());
    assert_eq!(of(&state, FOE_2).hp, whole(350));
    // The Chaff, 110 HP, died of the 250; the Berserker's pack is tier 3,
    // so three Chaff were left for player 1.
    assert!(!of(&state, FOE).alive);
    let spawned = |state: &BattleState| {
        state
            .units
            .iter()
            .filter(|unit| unit.id.0 & 0x0080_0000 != 0)
            .count()
    };
    let after_fall = spawned(&state);
    assert_eq!(
        after_fall,
        crate::data::pack(UnitKind::Berserker).tier as usize
    );
    assert_eq!(of(&state, FOE).kills, 1);
    assert_eq!(of(&state, FOE).xp_earned, 0);

    // It returns, and dies: the effects happen a second time, and the
    // experience is given once.
    timers(&mut state, 60);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 300));
    assert!(!of(&state, OURS).alive);
    process_kill_effects(&mut state, &mut frame);
    assert_eq!(of(&state, FOE_2).hp, whole(100));
    assert_eq!(spawned(&state), 2 * after_fall);
    assert_eq!(of(&state, FOE).kills, 2);
    assert_eq!(
        of(&state, FOE).xp_earned,
        crate::rules::kill_experience(UnitKind::Berserker, 1)
    );
    assert!(!frame.deaths[0].fall);
}

#[test]
fn r21_6_a_fall_by_death_throes_fires_its_own_and_the_death_does_again() {
    // Two Berserkers with both techs, 30 apart, and the enemy's Striker 40
    // from ours, out of nobody's way. The enemy's is felled: its explosion
    // fells ours, which explodes in its turn (A242). The enemy's reviving
    // Berserker is intangible, so the chain ends there.
    let units = vec![
        unit(FOE, UnitKind::Berserker, point(500, 530)),
        striker(FOE_2, point(540, 500)),
    ];
    let mut state = berserker_with(&[Tech::Undying, Tech::DeathThroes], units);
    let techs = [Tech::Undying, Tech::DeathThroes];
    give_techs(&mut state, 1, UnitKind::Berserker, &techs);
    set_hp(&mut state, OURS, 100);
    set_hp(&mut state, FOE, 10);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(FOE, OURS, 300));
    process_kill_effects(&mut state, &mut frame);
    let deaths: Vec<_> = frame
        .deaths
        .iter()
        .map(|death| (death.victim.0, death.killer.0, death.fall))
        .collect();
    assert_eq!(deaths, [(FOE, OURS, true), (OURS, FOE, true)]);
    assert!(of(&state, OURS).is_reviving() && of(&state, FOE).is_reviving());
    assert_eq!(of(&state, FOE_2).hp, whole(350));

    // Both return at 300 HP. Ours dies: its explosion takes 235 from the
    // enemy's, which lives on, and 250 from the Striker.
    timers(&mut state, 60);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 400));
    process_kill_effects(&mut state, &mut frame);
    assert!(!of(&state, OURS).alive);
    assert_eq!(of(&state, FOE).hp, whole(300 - 235));
    assert_eq!(of(&state, FOE_2).hp, whole(100));
}

#[test]
fn r21_6_it_falls_to_poison_in_step_4_and_the_second_time_it_dies() {
    let mut state = undying(5, &[]);
    let index = at(&state, OURS);
    state.units[index].poison_stacks = 1;
    state.units[index].poison_ticks = 31;
    state.units[index].poison_by = UnitId(FOE);

    timers(&mut state, 1);
    let berserker = of(&state, OURS);
    assert!(berserker.alive && berserker.is_reviving());
    // Set in this step 4, so not lowered in it; the poison is gone.
    assert_eq!(berserker.revive_ticks, 60);
    assert_eq!(berserker.hp, Fx::ZERO);
    assert_eq!(berserker.poison_ticks, 0);
    assert_eq!(of(&state, FOE).kills, 1);

    timers(&mut state, 60);
    assert_eq!(of(&state, OURS).hp, whole(300));
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 300));
    let berserker = of(&state, OURS);
    assert!(!berserker.alive);
    assert_eq!(berserker.revive_ticks, 0);
    assert_eq!(of(&state, FOE).kills, 2);
    assert!(
        frame
            .events
            .iter()
            .any(|event| matches!(event, BattleEvent::Died { .. }))
    );
}

#[test]
fn r21_6_with_final_stand_unused_the_next_damage_after_its_return_makes_it_intangible() {
    let mut state = undying(1_000, &[Tech::FinalStand]);
    let mut frame = frame_of(&state);
    // From full HP to 0: Final Stand has not fired.
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 1_000));
    assert!(!of(&state, OURS).final_stand_used);
    timers(&mut state, 60);
    assert!(!of(&state, OURS).is_intangible());

    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(290));
    assert!(berserker.final_stand_used);
    assert_eq!(berserker.intangible_ticks, 60);
}

#[test]
fn r21_6_a_team_whose_last_unit_is_reviving_has_not_lost() {
    let mut state = undying(10, &[]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    assert_eq!(state.living_teams(), TeamsLeft::Several);
    crate::field::build_fields(&mut state);
    assert_eq!(step(&mut state, &mut frame), BattleStatus::Running);
}

#[test]
fn r21_6_haste_doubles_the_move_speed_before_a_slow_and_on_top_of_unstoppable() {
    // The distance one tick of walking covers towards a target far along y.
    let walked = |change: fn(&mut Unit), techs: &[Tech]| {
        let mut state = berserker_with(techs, vec![striker(FOE, point(500, 1_400))]);
        let index = at(&state, OURS);
        state.units[index].target = UnitId(FOE);
        change(&mut state.units[index]);
        let mut frame = frame_of(&state);
        move_units(&mut state, &mut frame);
        of(&state, OURS).pos.y - whole(500)
    };
    let plain = walked(|_| {}, &[]);
    assert!(plain > Fx::ZERO);
    let hasted = walked(|unit| unit.haste_ticks = 5, &[]);
    assert_eq!(hasted, plain + plain);
    // A slow halves the doubled speed.
    let slowed = walked(
        |unit| {
            unit.haste_ticks = 5;
            unit.slow_ticks = 5;
        },
        &[],
    );
    assert_eq!(slowed, plain);
    // Unstoppable, below half HP: x 6/5 on the doubled speed.
    let unstoppable = walked(
        |unit| {
            unit.haste_ticks = 5;
            unit.hp = Fx::from_int(300);
        },
        &[Tech::Unstoppable],
    );
    let constants = rule_constants();
    let per_tick = crate::state::effective_stats(UnitKind::Berserker, &[]).move_speed_per_tick;
    assert_eq!(
        unstoppable,
        per_tick
            .scaled(constants.undying_haste_speed)
            .scaled(constants.unstoppable_speed)
    );
    // A reviving unit does not move by itself.
    let reviving = walked(|unit| unit.revive_ticks = 5, &[]);
    assert_eq!(reviving, Fx::ZERO);
}

// ---------------------------------------------------------------------
// R21.2 and R21.5: struck, and Retribution.
// ---------------------------------------------------------------------

/// A Berserker with Retribution at (500, 500) and a Bruiser of player 1 at
/// `distance` along y from it, with the generator of seed 1: its first three
/// values fail, fail and pass a 30% roll (R6.25's test vectors).
fn retribution(distance: i32) -> BattleState {
    let foe = unit(FOE, UnitKind::Bruiser, point(500, 500 + distance));
    berserker_with(&[Tech::Retribution], vec![foe])
}

#[test]
fn r21_5_a_struck_berserker_counters_on_the_rolls_and_on_no_other() {
    let mut state = retribution(60);
    let index = at(&state, OURS);
    state.units[index].cooldown = whole(7);
    state.units[index].target = UnitId(FOE_2);
    let mut frame = frame_of(&state);
    for _ in 0..3 {
        deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    }
    assert_eq!(frame.counters, vec![(UnitId(OURS), UnitId(FOE)); 3]);
    let mut expected = state.rng;
    for _ in 0..3 {
        expected.next_u64();
    }

    make_counters(&mut state, &mut frame);
    // Fail, fail, pass: one counter, 135 less the Bruiser's armour of 25.
    assert_eq!(attacked(&frame), vec![(OURS, FOE)]);
    assert_eq!(of(&state, FOE).hp, whole(1_500 - 110));
    assert_eq!(state.rng, expected);
    assert!(frame.counters.is_empty());
    // Its cooldown and target are as they were.
    let berserker = of(&state, OURS);
    assert_eq!(berserker.cooldown, whole(7));
    assert_eq!(berserker.target, UnitId(FOE_2));
    assert_eq!(berserker.damage_dealt, i64::from(whole(110).raw()));
}

/// Strikes the Berserker three times, makes the counters and says whether
/// any value of the generator was drawn.
fn draws_after_three_strikes(state: &mut BattleState) -> bool {
    let mut frame = frame_of(state);
    for _ in 0..3 {
        deal_damage(state, &mut frame, hit(OURS, FOE, 10));
    }
    let before = state.rng;
    make_counters(state, &mut frame);
    assert!(frame.counters.is_empty());
    state.rng != before
}

#[test]
fn r21_5_no_roll_from_61_away_from_behind_a_wall_or_for_a_frozen_berserker() {
    assert!(draws_after_three_strikes(&mut retribution(60)));
    // One further than its attack range of 60.
    let mut far = retribution(61);
    assert!(!draws_after_three_strikes(&mut far));
    assert_eq!(of(&far, FOE).hp, whole(1_500));

    // In reach, with a wall between them.
    let mut walled = retribution(60);
    walled.walls.push(wall(point(500, 530), 40, 2));
    assert!(!draws_after_three_strikes(&mut walled));

    // Frozen, or reviving.
    let mut frozen = retribution(60);
    let index = at(&frozen, OURS);
    frozen.units[index].frozen_ticks = 3;
    assert!(!draws_after_three_strikes(&mut frozen));

    // The attacker dead, or intangible.
    let mut dead = retribution(60);
    let index = at(&dead, FOE);
    dead.units[index].alive = false;
    assert!(!draws_after_three_strikes(&mut dead));
    let mut gone = retribution(60);
    let index = at(&gone, FOE);
    gone.units[index].intangible_ticks = 3;
    assert!(!draws_after_three_strikes(&mut gone));
}

#[test]
fn r21_2_only_a_source_that_strikes_from_an_enemy_adds_a_pair() {
    let mut state = retribution(60);
    state
        .units
        .insert(1, unit(2, UnitKind::Chaff, point(480, 500)));
    let mut frame = frame_of(&state);
    // Poison, a burn, a ground, Reflective Barrier: blows that do not
    // strike.
    let poison = Blow::new(UnitId(OURS), UnitId(FOE), whole(10), true);
    deal_damage(&mut state, &mut frame, poison);
    // A strike credited to a unit of its own team.
    deal_damage(&mut state, &mut frame, hit(OURS, 2, 10));
    assert!(frame.counters.is_empty());
    // A hit that armour brings down to 1 counts.
    let weak = Blow::strike(UnitId(OURS), UnitId(FOE), whole(5), false);
    assert_eq!(deal_damage(&mut state, &mut frame, weak), Fx::ONE);
    assert_eq!(frame.counters.len(), 1);
    // The blow that kills it adds none.
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 2_000));
    assert_eq!(frame.counters.len(), 1);

    // Without the tech, none.
    let mut state = berserker_with(&[], vec![striker(FOE, point(500, 560))]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    assert!(frame.counters.is_empty());
}

#[test]
fn r21_5_a_counter_does_not_strike_and_lands_lifesteal() {
    // Two Berserkers whose owners both have Retribution.
    let foe = unit(FOE, UnitKind::Berserker, point(500, 560));
    let mut state = berserker_with(&[Tech::Retribution, Tech::Lifesteal], vec![foe]);
    give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::Retribution]);
    set_hp(&mut state, OURS, 500);
    // The fourth value of seed 2 passes a 30% roll.
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 100));
    let mut expected = state.rng;
    expected.next_u64();

    make_counters(&mut state, &mut frame);
    assert_eq!(attacked(&frame), vec![(OURS, FOE)]);
    // One value drawn: the counter caused no roll and no pair.
    assert_eq!(state.rng, expected);
    assert!(frame.counters.is_empty());
    // 135 less 15 removed; Lifesteal: 120 x 3/10 x (1,000 - 400) / 1,000.
    assert_eq!(of(&state, FOE).hp, whole(880));
    let healed = whole(120).ratio(3, 10).ratio(600, 1_000);
    assert_eq!(of(&state, OURS).hp, whole(400) + healed);
}

#[test]
fn r21_5_the_counters_are_made_at_the_end_of_step_6() {
    // The Bruiser attacks the Berserker in step 6; the counter follows in
    // the same step, on the fourth value of seed 2.
    let mut state = retribution(60);
    let index = at(&state, FOE);
    state.units[index].target = UnitId(OURS);
    let index = at(&state, OURS);
    state.units[index].cooldown = whole(3);
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);

    make_attacks(&mut state, &mut frame);
    assert_eq!(attacked(&frame), vec![(FOE, OURS), (OURS, FOE)]);
    assert_eq!(of(&state, OURS).hp, whole(1_000 - 145));
    assert_eq!(of(&state, FOE).hp, whole(1_500 - 110));
    assert_eq!(of(&state, OURS).cooldown, whole(3));
    assert!(frame.counters.is_empty());
}

#[test]
fn r21_5_a_splash_that_reaches_the_berserker_strikes_it() {
    // A Bruiser's swing at the Chaff beside the Berserker: its splash of
    // radius 15 reaches the Berserker.
    let mut foe = unit(FOE, UnitKind::Bruiser, point(505, 558));
    foe.target = UnitId(2);
    let mut state = berserker_with(&[Tech::Retribution], vec![foe]);
    state
        .units
        .insert(1, unit(2, UnitKind::Chaff, point(510, 500)));
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert_eq!(attacked(&frame), vec![(FOE, 2), (OURS, FOE)]);
}

// ---------------------------------------------------------------------
// R21.9: Toxic Skin.
// ---------------------------------------------------------------------

#[test]
fn r21_9_each_enemy_that_strikes_it_gains_poison_on_the_rolls_from_any_distance() {
    // A Striker 400 away strikes three times: seed 1 fails, fails and
    // passes a 50% roll.
    let mut state = bruiser_with(&[Tech::ToxicSkin], vec![striker(FOE, point(500, 900))]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    assert_eq!(of(&state, FOE).poison_stacks, 0);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    let foe = of(&state, FOE);
    assert_eq!(foe.poison_stacks, 1);
    assert_eq!(foe.poison_ticks, 120);
    assert_eq!(foe.poison_by, UnitId(OURS));
    let mut expected = Rng::from_seed(1);
    for _ in 0..3 {
        expected.next_u64();
    }
    assert_eq!(state.rng, expected);
}

#[test]
fn r21_9_up_to_five_stacks_and_the_blow_that_kills_the_bruiser_still_rolls() {
    let mut state = bruiser_with(&[Tech::ToxicSkin], vec![striker(FOE, point(500, 900))]);
    let index = at(&state, FOE);
    state.units[index].poison_stacks = 5;
    state.units[index].poison_ticks = 3;
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    assert_eq!(of(&state, FOE).poison_stacks, 5);
    assert_eq!(of(&state, FOE).poison_ticks, 120);

    // The fifth value passes too: the blow that kills it.
    let index = at(&state, FOE);
    state.units[index].poison_stacks = 0;
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 5_000));
    assert!(!of(&state, OURS).alive);
    assert_eq!(of(&state, FOE).poison_stacks, 1);
}

#[test]
fn r21_9_poison_a_ground_and_a_counterattack_cause_no_roll() {
    let mut state = bruiser_with(&[Tech::ToxicSkin], vec![striker(FOE, point(500, 900))]);
    state
        .units
        .insert(1, unit(2, UnitKind::Chaff, point(480, 500)));
    let before = state.rng;
    let mut frame = frame_of(&state);
    // Blows that do not strike.
    let unstruck = Blow::new(UnitId(OURS), UnitId(FOE), whole(10), true);
    deal_damage(&mut state, &mut frame, unstruck);
    // A strike from its own team.
    deal_damage(&mut state, &mut frame, hit(OURS, 2, 10));
    // An attacker that is dead, or intangible.
    let index = at(&state, FOE);
    state.units[index].intangible_ticks = 2;
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    state.units[index].intangible_ticks = 0;
    state.units[index].alive = false;
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    assert_eq!(state.rng, before);
    assert_eq!(of(&state, OURS).hp, whole(1_500 - 40));

    // Another kind with the owner's tech for the Bruiser: no roll.
    let mut state = berserker_with(&[], vec![striker(FOE, point(500, 900))]);
    give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::ToxicSkin]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    assert_eq!(state.rng, before);
}

#[test]
fn r21_9_its_roll_comes_after_the_hits_own_rolls() {
    // A Ranger with Toxin shoots the Bruiser. After two values of seed 2,
    // the next fails a 50% roll and the one after passes: Toxin's roll
    // fails on the Bruiser, then Toxic Skin's passes on the Ranger.
    let ranger = unit(FOE, UnitKind::Ranger, point(500, 700));
    let mut state = bruiser_with(&[Tech::ToxicSkin], vec![ranger]);
    give_techs(&mut state, 1, UnitKind::Ranger, &[Tech::Toxin]);
    state.rng = seed_2_after(2);
    let mut frame = frame_of(&state);
    create_projectile(
        &mut state,
        &mut frame,
        UnitId(FOE),
        point(500, 500),
        whole(185),
    );
    for _ in 0..30 {
        fly_projectiles(&mut state, &mut frame);
    }
    assert_eq!(of(&state, OURS).hp, whole(1_500 - 160));
    assert_eq!(of(&state, OURS).poison_stacks, 0);
    assert_eq!(of(&state, FOE).poison_stacks, 1);
    assert_eq!(of(&state, FOE).poison_by, UnitId(OURS));
    assert_eq!(state.rng, seed_2_after(4));
}

#[test]
fn r21_9_a_melee_blow_and_an_instant_shot_strike_it() {
    // A Sniper's instant shot from 400 away, on the fourth value of seed 2.
    let mut sniper = unit(FOE, UnitKind::Sniper, point(500, 900));
    sniper.target = UnitId(OURS);
    let mut state = bruiser_with(&[Tech::ToxicSkin], vec![sniper]);
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert_eq!(of(&state, OURS).hp, whole(1_500 - 775));
    assert_eq!(of(&state, FOE).poison_stacks, 1);

    // A Chaff's blow.
    let mut chaff = unit(FOE, UnitKind::Chaff, point(500, 525));
    chaff.target = UnitId(OURS);
    let mut state = bruiser_with(&[Tech::ToxicSkin], vec![chaff]);
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).poison_stacks, 1);
}

// ---------------------------------------------------------------------
// R21.10: Bulk Up, and the order of a hit's amount (R21.2).
// ---------------------------------------------------------------------

#[test]
fn r21_10_bulk_up_fires_once_when_damage_leaves_it_at_half_its_hp() {
    let mut state = bruiser_with(&[Tech::BulkUp], vec![striker(FOE, point(500, 900))]);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 749));
    assert!(!of(&state, OURS).is_bulked_up());
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 1));
    let bruiser = of(&state, OURS);
    assert_eq!(bruiser.hp, whole(750));
    assert!(bruiser.bulk_used);
    assert_eq!(bruiser.bulk_ticks, 300);

    // Once a battle.
    timers(&mut state, 300);
    assert!(!of(&state, OURS).is_bulked_up());
    set_hp(&mut state, OURS, 1_000);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 600));
    assert_eq!(of(&state, OURS).hp, whole(400));
    assert_eq!(of(&state, OURS).bulk_ticks, 0);

    // Not without the tech, and not from above half to 0.
    let mut state = bruiser_with(&[], vec![striker(FOE, point(500, 900))]);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 800));
    assert_eq!(of(&state, OURS).bulk_ticks, 0);
    let mut state = bruiser_with(&[Tech::BulkUp], vec![striker(FOE, point(500, 900))]);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 1_500));
    assert!(!of(&state, OURS).bulk_used);
}

/// A bulked-up Bruiser at 700 HP.
fn bulked_up(foes: Vec<Unit>) -> BattleState {
    let mut state = bruiser_with(&[Tech::BulkUp], foes);
    let index = at(&state, OURS);
    state.units[index].hp = whole(700);
    state.units[index].bulk_used = true;
    state.units[index].bulk_ticks = 300;
    state
}

#[test]
fn ac147_r21_2_the_amount_is_armour_first_then_seven_tenths_at_least_1() {
    let mut state = bulked_up(vec![striker(FOE, point(500, 900))]);
    let mut frame = frame_of(&state);
    let mut take = |amount: i32, ignores_armour: bool| {
        let blow = Blow::strike(UnitId(OURS), UnitId(FOE), whole(amount), ignores_armour);
        deal_damage(&mut state, &mut frame, blow)
    };
    // 200 less the armour of 25 is 175; x 7/10 is 122.5, worked by hand.
    assert_eq!(take(200, false), whole(245).ratio(1, 2));
    // With armour ignored: 100 x 7/10.
    assert_eq!(take(100, true), whole(70));
    // Armour brings 26 down to 1, and the resistance leaves the 1.
    assert_eq!(take(26, false), Fx::ONE);
    assert_eq!(take(10, false), Fx::ONE);
    // An amount under 1 is not raised.
    let half = Blow::new(UnitId(OURS), UnitId(FOE), whole(1).ratio(1, 2), true);
    assert_eq!(
        deal_damage(&mut state, &mut frame, half),
        whole(1).ratio(1, 2)
    );
}

#[test]
fn r21_10_it_heals_10_twenty_times_15_ticks_apart() {
    let mut state = bulked_up(vec![striker(FOE, point(500, 900))]);
    timers(&mut state, 14);
    assert_eq!(of(&state, OURS).hp, whole(700));
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(710));
    timers(&mut state, 284);
    assert_eq!(of(&state, OURS).hp, whole(890));
    assert_eq!(of(&state, OURS).bulk_ticks, 1);
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(900));
    assert!(!of(&state, OURS).is_bulked_up());
    timers(&mut state, 30);
    assert_eq!(of(&state, OURS).hp, whole(900));

    // Never above its maximum.
    let mut state = bulked_up(vec![striker(FOE, point(500, 900))]);
    set_hp(&mut state, OURS, 1_495);
    timers(&mut state, 15);
    assert_eq!(of(&state, OURS).hp, whole(1_500));
}

#[test]
fn r21_10_it_deals_30_more_damage_and_60_more_on_a_charge() {
    // Against a Sentinel, armour 60: 160 + 30 - 60.
    let mut sentinel = unit(FOE, UnitKind::Sentinel, point(500, 590));
    sentinel.target = UnitId(OURS);
    sentinel.cooldown = whole(5);
    let mut state = bulked_up(vec![sentinel.clone()]);
    let index = at(&state, OURS);
    state.units[index].target = UnitId(FOE);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 130));

    // With Charge, 100 from where it started: (160 + 30) x 2 - 60.
    let mut state = bulked_up(vec![sentinel]);
    give_techs(
        &mut state,
        0,
        UnitKind::Bruiser,
        &[Tech::BulkUp, Tech::Charge],
    );
    let index = at(&state, OURS);
    state.units[index].target = UnitId(FOE);
    state.units[index].start_pos = point(500, 400);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 320));
    assert!(of(&state, OURS).charge_used);
}

// ---------------------------------------------------------------------
// R17.21 with section 21: the fire of a ground on its own side.
// ---------------------------------------------------------------------

#[test]
fn r17_21_the_fire_of_its_own_sides_ground_fells_it_with_nothing_for_the_seeder() {
    // A Seeder of player 0, and its burning ground under its own
    // Berserker at 15 HP, due to burn now.
    let mut state = undying(15, &[]);
    state
        .units
        .insert(1, unit(2, UnitKind::Seeder, point(500, 300)));
    let index = at(&state, OURS);
    state.units[index].fire_ticks = 14;
    state.grounds.push(Ground {
        team: TeamId(0),
        attacker: UnitId(2),
        pos: point(500, 500),
        radius: whole(50),
        delay: 0,
        ticks_left: 100,
        burns: true,
        freezes: true,
        toxic: true,
        slows: true,
        acid: false,
    });
    let mut frame = frame_of(&state);
    count_down_timers(&mut state, &mut frame);

    let berserker = of(&state, OURS);
    assert!(berserker.alive && berserker.is_reviving());
    assert_eq!(berserker.revive_ticks, 60);
    assert!(berserker.damagers.is_empty());
    // Felled by the fire, it is no longer held: neither frost nor time on
    // toxic ground is counted.
    assert_eq!((berserker.frost_ticks, berserker.toxic_stand), (0, 0));
    let seeder = of(&state, 2);
    assert_eq!(
        (seeder.kills, seeder.damage_dealt, seeder.xp_earned),
        (0, 0, 0)
    );
    assert_eq!(frame.deaths.len(), 1);
    assert!(frame.deaths[0].fall);
}

// ---------------------------------------------------------------------
// R21.2: each source of damage, driven by its own step, strikes or not.
// ---------------------------------------------------------------------

/// Runs `source` on a Bruiser with Toxic Skin at (500, 500), a unit of
/// player 1 of `kind` at `pos`, and `more`; checks that the Bruiser lost HP,
/// and says how many values of the generator were drawn: one for a source
/// that strikes, none for one that does not.
fn draws_on_toxic_skin(
    kind: UnitKind,
    pos: Vec2,
    techs: &[Tech],
    more: Vec<Unit>,
    source: impl FnOnce(&mut BattleState, &mut TickFrame),
) -> u32 {
    let mut state = bruiser_with(&[Tech::ToxicSkin], vec![unit(FOE, kind, pos)]);
    state.units.extend(more);
    state.units.sort_by_key(|unit| unit.id);
    give_techs(&mut state, 1, kind, techs);
    let mut frame = frame_of(&state);
    let mut rng = state.rng;
    source(&mut state, &mut frame);
    assert!(of(&state, OURS).hp < whole(1_500), "{kind:?} did no damage");
    (0..10)
        .find(|_| {
            let found = rng == state.rng;
            rng.next_u64();
            found
        })
        .expect("at most nine values were drawn")
}

fn fly(state: &mut BattleState, frame: &mut TickFrame) {
    for _ in 0..40 {
        fly_projectiles(state, frame);
    }
}

#[test]
fn r21_2_splash_burst_delayed_blast_and_flak_burst_strike() {
    // The splash of a shell that hits the Chaff in front of the Bruiser.
    let chaff = unit(2, UnitKind::Chaff, point(500, 530));
    let shell_at = |from: Vec2, to: Vec2, more: Vec<Unit>| {
        draws_on_toxic_skin(UnitKind::Artillery, from, &[], more, |state, frame| {
            create_projectile(state, frame, UnitId(FOE), to, whole(450));
            fly(state, frame);
        })
    };
    let splash = shell_at(point(500, 700), point(500, 530), vec![chaff]);
    assert_eq!(splash, 1);

    // A burst at the end of a flight that passes 35 from the Bruiser.
    let burst = shell_at(point(400, 535), point(500, 535), Vec::new());
    assert_eq!(burst, 1);

    // A delayed blast that goes off now.
    let blast = draws_on_toxic_skin(
        UnitKind::Echo,
        point(500, 700),
        &[],
        Vec::new(),
        |state, frame| {
            state.delayed_blasts.push(DelayedBlast {
                team: TeamId(1),
                attacker: UnitId(FOE),
                pos: point(500, 510),
                ticks_left: 1,
                damage: whole(140),
                splash_radius: whole(25),
                slows: false,
            });
            fly_projectiles(state, frame);
        },
    );
    assert_eq!(blast, 1);

    // An Interceptor bursts the Bruiser's own side's rocket above it. Its
    // first interception draws no value.
    let gun = unit(2, UnitKind::Artillery, point(500, 510));
    let flak = draws_on_toxic_skin(
        UnitKind::Interceptor,
        point(500, 600),
        &[Tech::FlakBurst],
        vec![gun],
        |state, frame| {
            create_projectile(state, frame, UnitId(2), point(500, 900), whole(450));
            intercept_rockets(state, frame);
            assert!(state.projectiles.is_empty());
        },
    );
    assert_eq!(flak, 1);
}

#[test]
fn r21_2_poison_burn_ground_death_throes_reflection_and_a_counter_do_not_strike() {
    let far = point(500, 900);
    let striker_does = |source: fn(&mut BattleState, &mut TickFrame)| {
        draws_on_toxic_skin(UnitKind::Striker, far, &[], Vec::new(), source)
    };
    let poison = striker_does(|state, frame| {
        let index = at(state, OURS);
        state.units[index].poison_stacks = 1;
        state.units[index].poison_ticks = 1;
        state.units[index].poison_by = UnitId(FOE);
        count_down_timers(state, frame);
    });
    assert_eq!(poison, 0);
    let burn = striker_does(|state, frame| {
        let index = at(state, OURS);
        state.units[index].burn_ticks = 1;
        state.units[index].burn_by = UnitId(FOE);
        count_down_timers(state, frame);
    });
    assert_eq!(burn, 0);
    let ground = striker_does(|state, frame| {
        let index = at(state, OURS);
        state.units[index].fire_ticks = 14;
        state.grounds.push(Ground {
            team: TeamId(1),
            attacker: UnitId(FOE),
            pos: point(500, 500),
            radius: whole(50),
            delay: 0,
            ticks_left: 100,
            burns: true,
            freezes: false,
            toxic: false,
            slows: true,
            acid: false,
        });
        count_down_timers(state, frame);
    });
    assert_eq!(ground, 0);

    let throes = draws_on_toxic_skin(
        UnitKind::Berserker,
        point(500, 550),
        &[Tech::DeathThroes],
        Vec::new(),
        |state, frame| {
            deal_damage(state, frame, hit(FOE, OURS, 1_000));
            process_kill_effects(state, frame);
        },
    );
    assert_eq!(throes, 0);

    let reflection = draws_on_toxic_skin(
        UnitKind::Shield,
        point(500, 550),
        &[Tech::ReflectiveBarrier],
        Vec::new(),
        |state, frame| {
            let shield = at(state, FOE);
            state.units[shield].barrier_hp = whole(3_500);
            absorb(
                state,
                frame,
                UnitId(OURS),
                whole(200),
                shield,
                point(500, 530),
            );
        },
    );
    assert_eq!(reflection, 0);

    // The one value a counter draws is Retribution's own: Toxic Skin makes
    // no roll for it, and the Berserker is not poisoned.
    let counter = draws_on_toxic_skin(
        UnitKind::Berserker,
        point(500, 550),
        &[Tech::Retribution],
        Vec::new(),
        |state, frame| {
            // The fourth value of seed 2 passes. The generator is checked
            // here and put back, so that the count outside is 0.
            state.rng = seed_2_after(3);
            deal_damage(state, frame, hit(FOE, OURS, 10));
            make_counters(state, frame);
            assert_eq!(attacked(frame), vec![(FOE, OURS)]);
            assert_eq!(state.rng, seed_2_after(4));
            assert_eq!(of(state, FOE).poison_stacks, 0);
            state.rng = Rng::from_seed(1);
        },
    );
    assert_eq!(counter, 0);
}

#[test]
fn r21_5_the_counters_are_made_at_the_end_of_step_7_and_of_step_5() {
    // A Striker 50 away shoots the Berserker: its bullet lands in step 7,
    // and the counter follows in the same step.
    let mut state = berserker_with(&[Tech::Retribution], vec![striker(FOE, point(500, 550))]);
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    create_projectile(
        &mut state,
        &mut frame,
        UnitId(FOE),
        point(500, 500),
        whole(210),
    );
    while of(&state, OURS).hp == whole(1_000) {
        assert!(attacked(&frame).is_empty());
        fly_projectiles(&mut state, &mut frame);
    }
    assert_eq!(attacked(&frame), vec![(OURS, FOE)]);
    assert_eq!(of(&state, FOE).hp, whole(600 - 135));

    // An Interceptor 50 away bursts a rocket of the Berserker's own side:
    // the counter is made in step 5.
    let guard = unit(FOE, UnitKind::Interceptor, point(500, 550));
    let mut state = berserker_with(&[Tech::Retribution], vec![guard]);
    state
        .units
        .insert(1, unit(2, UnitKind::Artillery, point(500, 510)));
    give_techs(&mut state, 1, UnitKind::Interceptor, &[Tech::FlakBurst]);
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    create_projectile(
        &mut state,
        &mut frame,
        UnitId(2),
        point(500, 900),
        whole(450),
    );
    intercept_rockets(&mut state, &mut frame);
    assert_eq!(attacked(&frame), vec![(OURS, FOE)]);
    assert!(frame.counters.is_empty());
}

#[test]
fn r21_5_a_counter_lands_its_splash() {
    // With Splash Boost a Berserker's blow splashes: the second Bruiser, 5
    // from the first, takes 7/10 of 135 less its armour of 25.
    let near = unit(FOE_2, UnitKind::Bruiser, point(505, 560));
    let first = unit(FOE, UnitKind::Bruiser, point(500, 560));
    let techs = [Tech::Retribution, Tech::SplashBoost];
    let mut state = berserker_with(&techs, vec![first, near]);
    state.rng = seed_2_after(3);
    let mut frame = frame_of(&state);
    deal_damage(&mut state, &mut frame, hit(OURS, FOE, 10));
    make_counters(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).hp, whole(1_500 - 110));
    let splash = whole(135).ratio(7, 10) - whole(25);
    assert_eq!(of(&state, FOE_2).hp, whole(1_500) - splash);
}

#[test]
fn r21_1_after_it_became_intangible_in_step_6_an_instant_shot_does_nothing_and_a_bullet_flies() {
    // The first blow, from a Bruiser, fires Final Stand; then a Sniper and a
    // Striker of the list have their turn.
    let mut foes = vec![
        unit(FOE, UnitKind::Bruiser, point(500, 560)),
        unit(FOE_2, UnitKind::Sniper, point(500, 900)),
        striker(SLOT_1 | 3, point(600, 500)),
    ];
    for foe in &mut foes {
        foe.target = UnitId(OURS);
    }
    let mut state = berserker_with(&[Tech::FinalStand], foes);
    set_hp(&mut state, OURS, 400);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert_eq!(attacked(&frame).len(), 3);
    assert_eq!(of(&state, OURS).hp, whole(255));
    assert!(of(&state, FOE_2).cooldown > Fx::ZERO);
    assert!(
        !frame
            .events
            .iter()
            .any(|event| matches!(event, BattleEvent::Shot { .. }))
    );
    assert_eq!(state.projectiles.len(), 1);
}

#[test]
fn r21_1_a_hit_that_fires_final_stand_slows_nothing_and_a_shot_passes_a_unit_made_intangible() {
    // A slowing, splashing shot with one pass left crosses a Chaff and,
    // behind it on the same segment, a Berserker at 350 HP. The splash of
    // the first hit, 110 less 15, leaves the Berserker 255 and intangible.
    let mut state = berserker_with(&[Tech::FinalStand], vec![striker(FOE, point(500, 600))]);
    state
        .units
        .insert(1, unit(2, UnitKind::Chaff, point(500, 540)));
    set_hp(&mut state, OURS, 350);
    let mut frame = frame_of(&state);
    create_projectile(
        &mut state,
        &mut frame,
        UnitId(FOE),
        point(500, 300),
        whole(110),
    );
    let shot = &mut state.projectiles[0];
    shot.step = Vec2 {
        x: Fx::ZERO,
        y: whole(-120),
    };
    shot.splash_radius = whole(45);
    shot.pierce_left = 1;
    shot.slows = true;
    fly_projectiles(&mut state, &mut frame);

    let berserker = of(&state, OURS);
    assert_eq!(berserker.hp, whole(255));
    assert_eq!(berserker.intangible_ticks, 60);
    assert_eq!(berserker.slow_ticks, 0);
    // The shot flies on, with only the Chaff in its list.
    assert_eq!(state.projectiles.len(), 1);
    assert_eq!(state.projectiles[0].tested, vec![UnitId(2)]);
}

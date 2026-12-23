//! Tests of the army-wide cards that act in battle (SPECS.md rule R20.21 in
//! sections 8.5 and 8.8, worked example 25; AC123 and the cards' part of
//! AC147): Opening Volley, Attrition Doctrine, Deployment Shields, Last Stand
//! and Field Repairs. Adrenaline is tested with the attack rate, in
//! `rate.rs`.

use super::*;
use crate::data::{Card, LayoutId, Tech, UnitKind, WallLayoutId, pack};
use crate::num::{Fx, Rng, Slot, TeamId, UnitId};
use crate::projectile::process_kill_effects;
use crate::rules::{HeldCard, PlacedPack, new_match};
use crate::state::{BattleEvent, BattleState, Death, Ground, TickFrame, Unit, create_battle};
use crate::testing::{
    SLOT_1, at, battle, frame_of, give_cards, give_techs, of, point, unit, whole,
};

/// The unit of player 0 the tests are about.
const OURS: u32 = 1;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;
/// The second unit of player 1.
const FOE_2: u32 = SLOT_1 | 2;

/// A unit of `kind` of player 0, who holds `cards`, at (500, 500), and a
/// Striker of player 1 far away.
fn holder(kind: UnitKind, cards: &[Card]) -> BattleState {
    let units = vec![
        unit(OURS, kind, point(500, 500)),
        unit(FOE, UnitKind::Striker, point(500, 1_500)),
    ];
    let mut state = battle(Vec::new(), units);
    give_cards(&mut state, 0, cards);
    state
}

/// A unit of `kind` of player 0, who holds `cards`, at (500, 500), whose
/// target is a Sentinel of player 1 at (500, 530).
fn attacker(kind: UnitKind, cards: &[Card]) -> BattleState {
    let mut ours = unit(OURS, kind, point(500, 500));
    ours.target = UnitId(FOE);
    let mut state = battle(
        Vec::new(),
        vec![ours, unit(FOE, UnitKind::Sentinel, point(500, 530))],
    );
    give_cards(&mut state, 0, cards);
    state
}

/// Step 6, with the unit of player 0 ready to attack.
fn attack_now(state: &mut BattleState) -> TickFrame {
    let index = at(state, OURS);
    state.units[index].cooldown = Fx::ZERO;
    let mut frame = frame_of(state);
    make_attacks(state, &mut frame);
    frame
}

/// The damage of the projectile the unit of player 0 fires now, which is
/// then taken away.
fn shot(state: &mut BattleState) -> Fx {
    attack_now(state);
    let [projectile] = &state.projectiles[..] else {
        panic!("one projectile, not {}", state.projectiles.len());
    };
    let damage = projectile.damage;
    state.projectiles.clear();
    damage
}

/// Step 4 of `ticks` ticks, with nothing else of the tick.
fn timers(state: &mut BattleState, ticks: u32) {
    for _ in 0..ticks {
        let mut frame = frame_of(state);
        count_down_timers(state, &mut frame);
    }
}

/// A blow on the unit of player 0 that strikes, with armour applying.
fn take(state: &mut BattleState, amount: Fx) -> Fx {
    let mut frame = frame_of(state);
    let blow = Blow::strike(UnitId(OURS), UnitId(FOE), amount, false);
    deal_damage(state, &mut frame, blow)
}

fn set(state: &mut BattleState, change: impl Fn(&mut Unit)) {
    let index = at(state, OURS);
    change(&mut state.units[index]);
}

/// The fraction `n`/`d` as a value.
fn part(n: i32, d: i64) -> Fx {
    whole(n).ratio(1, d)
}

// ---------------------------------------------------------------------
// Opening Volley.
// ---------------------------------------------------------------------

#[test]
fn r20_21_opening_volley_makes_the_first_attack_three_halves() {
    let mut state = attacker(UnitKind::Striker, &[Card::OpeningVolley]);
    assert!(!of(&state, OURS).attacked);
    assert_eq!(shot(&mut state), whole(315));
    assert!(of(&state, OURS).attacked);
    assert_eq!(shot(&mut state), whole(210));

    // Without the card the first attack is noted and is one like any other.
    let mut state = attacker(UnitKind::Striker, &[]);
    assert_eq!(shot(&mut state), whole(210));
    assert!(of(&state, OURS).attacked);
}

#[test]
fn r20_21_opening_volley_reaches_the_splash_and_comes_after_overwhelm_and_bulk_up() {
    // A Bruiser's charge: 160 x 2 x 3/2 = 480, less the Sentinel's armour of
    // 60; the Shield beside it takes 480 x 7/10 = 336.
    let mut state = attacker(UnitKind::Bruiser, &[Card::OpeningVolley]);
    give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::Charge]);
    set(&mut state, |bruiser| bruiser.start_pos = point(300, 500));
    state
        .units
        .push(unit(FOE_2, UnitKind::Shield, point(500, 540)));
    attack_now(&mut state);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 420));
    // 336 less the Shield's armour of 40.
    assert_eq!(of(&state, FOE_2).hp, whole(1_300 - 296));

    // Two other Chaff beside a Chaff: (30 + 2 x 3) x 3/2 = 54, which the
    // Bruiser's armour of 25 makes 29. Overwhelm last would give 51.
    let mut chaff = unit(OURS, UnitKind::Chaff, point(500, 500));
    chaff.target = UnitId(FOE);
    let mut state = battle(
        Vec::new(),
        vec![
            chaff,
            unit(2, UnitKind::Chaff, point(480, 500)),
            unit(3, UnitKind::Chaff, point(520, 500)),
            unit(FOE, UnitKind::Bruiser, point(500, 520)),
        ],
    );
    give_techs(&mut state, 0, UnitKind::Chaff, &[Tech::Overwhelm]);
    give_cards(&mut state, 0, &[Card::OpeningVolley]);
    attack_now(&mut state);
    assert_eq!(of(&state, FOE).hp, whole(1_500 - 29));

    // A bulked-up Bruiser: (160 + 30) x 3/2 = 285, less 60. Bulk Up last
    // would give 270.
    let mut state = attacker(UnitKind::Bruiser, &[Card::OpeningVolley]);
    set(&mut state, |bruiser| bruiser.bulk_ticks = 100);
    attack_now(&mut state);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 225));
}

#[test]
fn p67_3_the_first_attack_is_spent_on_a_barrier_that_absorbs_it() {
    let mut state = attacker(UnitKind::Sniper, &[Card::OpeningVolley]);
    let foe = at(&state, FOE);
    state.units[foe].pos = point(500, 800);
    let mut shield = unit(FOE_2, UnitKind::Shield, point(500, 700));
    shield.barrier_hp = whole(3_500);
    state.units.push(shield);
    attack_now(&mut state);
    // 800 x 3/2 = 1,200 from the barrier, and nothing for the Sentinel.
    assert_eq!(of(&state, FOE_2).barrier_hp, whole(2_300));
    assert_eq!(of(&state, FOE).hp, whole(2_200));
    assert!(of(&state, OURS).attacked);
}

#[test]
fn p67_3_the_first_attack_is_spent_on_a_target_that_died_earlier_in_the_step() {
    // Unit 1 kills the Striker; unit 2, a Bruiser too, finds it dead.
    let mut first = unit(OURS, UnitKind::Bruiser, point(500, 500));
    first.target = UnitId(FOE);
    let mut second = unit(2, UnitKind::Bruiser, point(500, 560));
    second.target = UnitId(FOE);
    let mut foe = unit(FOE, UnitKind::Striker, point(500, 530));
    foe.hp = whole(100);
    let mut state = battle(Vec::new(), vec![first, second, foe]);
    give_cards(&mut state, 0, &[Card::OpeningVolley]);
    let mut frame = frame_of(&state);
    make_attacks(&mut state, &mut frame);
    assert!(!of(&state, FOE).alive);
    assert_eq!(of(&state, 2).damage_dealt, 0);
    assert!(of(&state, 2).attacked);
}

#[test]
fn r20_21_a_launch_and_an_interception_are_not_a_first_attack() {
    let mut state = attacker(UnitKind::Seeder, &[Card::OpeningVolley]);
    attack_now(&mut state);
    assert_eq!(state.grounds.len(), 1);
    assert!(!of(&state, OURS).attacked);

    let mut state = holder(UnitKind::Interceptor, &[Card::OpeningVolley]);
    state
        .projectiles
        .push(damage::testing::rocket(1, FOE, point(500, 600)));
    let mut frame = frame_of(&state);
    intercept_rockets(&mut state, &mut frame);
    assert!(state.projectiles.is_empty());
    assert!(of(&state, OURS).cooldown > Fx::ZERO);
    assert!(!of(&state, OURS).attacked);
}

// ---------------------------------------------------------------------
// Attrition Doctrine.
// ---------------------------------------------------------------------

#[test]
fn example_25_attrition_doctrine_acts_from_tick_900_on_after_opening_volley() {
    let cards = [Card::OpeningVolley, Card::AttritionDoctrine];
    let mut state = attacker(UnitKind::Striker, &cards);
    // As with Munitions: 210 x 11/10.
    state.players[0].stats[UnitKind::Striker as usize].damage = whole(231);
    let fresh = state.clone();

    state.tick = 899;
    assert_eq!(shot(&mut state), part(693, 2));
    assert_eq!(shot(&mut state), whole(231));
    state.tick = 900;
    // 288.75.
    assert_eq!(shot(&mut state), part(1_155, 4));

    // A first attack at tick 900: 346.5 x 5/4 = 433.125.
    let mut state = fresh.clone();
    state.tick = 900;
    assert_eq!(shot(&mut state), part(3_465, 8));

    // The order shows in the last digits: 5 raw x 3/2 = 7, x 5/4 = 8; the
    // other way 6, then 9.
    let mut state = fresh;
    state.tick = 900;
    state.players[0].stats[UnitKind::Striker as usize].damage = Fx::from_raw(5);
    assert_eq!(shot(&mut state), Fx::from_raw(8));
}

#[test]
fn r20_21_a_counterattack_gains_from_neither_card_and_is_not_a_first_attack() {
    let cards = [Card::OpeningVolley, Card::AttritionDoctrine];
    let mut state = attacker(UnitKind::Berserker, &cards);
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Retribution]);
    state.tick = 900;
    // The fourth value of this generator passes a 30% roll.
    state.rng = Rng::from_seed(2);
    for _ in 0..3 {
        state.rng.next_u64();
    }
    let mut frame = frame_of(&state);
    frame.counters.push((UnitId(OURS), UnitId(FOE)));
    make_counters(&mut state, &mut frame);
    // 135 less the Sentinel's 60.
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 75));
    assert!(!of(&state, OURS).attacked);
}

#[test]
fn r20_21_damage_that_is_no_attack_of_step_6_gains_from_neither_card() {
    // Both players hold both cards, at tick 900. Poison takes 2,200 x 1/100,
    // a burn 10 and a burning ground 20, all in one step 4.
    let cards = [Card::OpeningVolley, Card::AttritionDoctrine];
    let mut state = attacker(UnitKind::Striker, &cards);
    give_cards(&mut state, 1, &cards);
    state.tick = 900;
    let foe = at(&state, FOE);
    state.units[foe] = Unit {
        poison_stacks: 1,
        poison_ticks: 16,
        poison_by: UnitId(OURS),
        burn_ticks: 16,
        burn_by: UnitId(OURS),
        fire_ticks: 14,
        ..of(&state, FOE)
    };
    state.grounds.push(Ground {
        team: TeamId(0),
        attacker: UnitId(OURS),
        pos: point(500, 530),
        radius: whole(20),
        delay: 0,
        ticks_left: 60,
        burns: true,
        freezes: false,
        toxic: false,
        slows: true,
        acid: false,
    });
    timers(&mut state, 1);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 22 - 10 - 20));

    // Death Throes: 250 less the Sentinel's 60.
    let mut state = attacker(UnitKind::Berserker, &cards);
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::DeathThroes]);
    state.tick = 900;
    set(&mut state, |berserker| {
        berserker.alive = false;
        berserker.hp = Fx::ZERO;
    });
    let mut frame = frame_of(&state);
    frame.deaths.push(Death {
        victim: UnitId(OURS),
        killer: UnitId(FOE),
        by_death_throes: false,
        fall: false,
        max_hp: Fx::from_int(1000),
    });
    process_kill_effects(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 190));
}

#[test]
fn p67_6_flak_burst_deals_the_damage_the_rocket_was_fired_with() {
    // The Interceptor's owner holds both cards; the shell carries 562.5, as
    // Attrition Doctrine makes 450 for the Artillery that fired it.
    let cards = [Card::OpeningVolley, Card::AttritionDoctrine];
    let mut state = holder(UnitKind::Interceptor, &cards);
    give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);
    state.tick = 900;
    let foe = at(&state, FOE);
    state.units[foe].pos = point(500, 610);
    let mut shell = damage::testing::rocket(1, FOE, point(500, 600));
    shell.damage = part(1_125, 2);
    state.projectiles.push(shell);
    let mut frame = frame_of(&state);
    intercept_rockets(&mut state, &mut frame);
    assert_eq!(of(&state, FOE).hp, part(75, 2));
}

// ---------------------------------------------------------------------
// Deployment Shields.
// ---------------------------------------------------------------------

#[test]
fn r8_14_deployment_shields_gives_each_unit_a_tenth_of_its_maximum_hp() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    let held = |card, kind| HeldCard {
        card,
        kind,
        tech: None,
        round: 2,
        used: false,
    };
    // Improved is taken after the shields, and counts all the same.
    state.players[0].cards = vec![
        held(Card::DeploymentShields, None),
        held(Card::Improved, Some(UnitKind::Striker)),
    ];
    for (slot, x) in [(0u8, 300), (1, 1_100)] {
        state.players[usize::from(slot)].packs = [
            (UnitKind::Striker, 1, 1, 300),
            (UnitKind::Sentinel, 2, 10, 600),
        ]
        .map(|(kind, level, first, y)| PlacedPack {
            kind,
            centre: point(x, y),
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(slot), first),
            round: 1,
            level,
            xp: 0,
            paid: pack(kind).cost,
        })
        .to_vec();
    }

    let battle = create_battle(&state, 1);
    for unit in &battle.units {
        let shield = match (unit.owner, unit.kind) {
            (Slot(0), UnitKind::Striker) => whole(72),
            (Slot(0), _) => whole(440),
            _ => Fx::ZERO,
        };
        assert_eq!(unit.shield_hp, shield, "{:?}", unit.id);
        assert_eq!(unit.hp, battle.stats_of(unit).max_hp);
    }
    // 600 x 6/5 = 720, and a level 2 Sentinel has 4,400.
    assert_eq!(battle.units.len(), 10);
}

#[test]
fn r8_10_a_unit_spawned_in_battle_has_no_shield() {
    let mut state = holder(UnitKind::Sentinel, &[Card::DeploymentShields]);
    give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::ChaffBay]);
    set(&mut state, |sentinel| {
        sentinel.alive = false;
        sentinel.hp = Fx::ZERO;
    });
    let mut frame = frame_of(&state);
    frame.deaths.push(Death {
        victim: UnitId(OURS),
        killer: UnitId(FOE),
        by_death_throes: false,
        fall: false,
        max_hp: Fx::from_int(2200),
    });
    process_kill_effects(&mut state, &mut frame);
    let spawned: Vec<&Unit> = state
        .units
        .iter()
        .filter(|unit| unit.kind == UnitKind::Chaff)
        .collect();
    assert_eq!(spawned.len(), 5);
    assert!(spawned.iter().all(|chaff| chaff.shield_hp == Fx::ZERO));
}

#[test]
fn r8_12_the_shield_takes_what_it_can_and_counts_as_soaked_only() {
    let mut state = holder(UnitKind::Striker, &[Card::DeploymentShields]);
    set(&mut state, |striker| striker.shield_hp = whole(60));

    // The shield takes the whole blow: a hit with nothing removed.
    let mut frame = frame_of(&state);
    let blow = Blow::strike(UnitId(OURS), UnitId(FOE), whole(40), false);
    let dealt = deal_blow(&mut state, &mut frame, blow);
    assert_eq!((dealt.removed, dealt.struck), (Fx::ZERO, true));
    let striker = of(&state, OURS);
    assert_eq!((striker.shield_hp, striker.hp), (whole(20), whole(600)));
    assert_eq!(striker.damage_soaked, i64::from(whole(40).raw()));
    assert!(striker.damagers.is_empty());
    assert_eq!(of(&state, FOE).damage_dealt, 0);
    assert_eq!(
        frame.events,
        [BattleEvent::Hit {
            victim: UnitId(OURS),
            attacker: UnitId(FOE),
            removed: Fx::ZERO,
            pos: point(500, 500),
        }]
    );

    // The next breaks it: 20 to the shield, 30 to the HP.
    assert_eq!(take(&mut state, whole(50)), whole(30));
    let striker = of(&state, OURS);
    assert_eq!((striker.shield_hp, striker.hp), (Fx::ZERO, whole(570)));
    assert_eq!(striker.damage_soaked, i64::from(whole(90).raw()));
    assert_eq!(striker.damagers, [UnitId(FOE)]);
    assert_eq!(of(&state, FOE).damage_dealt, i64::from(whole(30).raw()));

    // It never comes back.
    timers(&mut state, 200);
    assert_eq!(of(&state, OURS).shield_hp, Fx::ZERO);
}

#[test]
fn example_25_a_shield_of_220_takes_its_part_of_the_first_hit() {
    let cards = [Card::DeploymentShields, Card::LastStand];
    let mut state = holder(UnitKind::Sentinel, &cards);
    set(&mut state, |sentinel| sentinel.shield_hp = whole(220));
    // 346.5 less 60 is 286.5: 66.5 from its HP; then 231 less 60.
    assert_eq!(take(&mut state, part(693, 2)), part(133, 2));
    assert_eq!(take(&mut state, whole(231)), whole(171));
}

#[test]
fn r8_12_a_shield_takes_poison_too_and_a_kill_goes_through_it() {
    let mut state = holder(UnitKind::Striker, &[Card::DeploymentShields]);
    set(&mut state, |striker| {
        striker.shield_hp = whole(60);
        striker.poison_stacks = 5;
        striker.poison_ticks = 16;
        striker.poison_by = UnitId(FOE);
    });
    // 600 x 5 / 100 = 30.
    timers(&mut state, 1);
    let striker = of(&state, OURS);
    assert_eq!((striker.shield_hp, striker.hp), (whole(30), whole(600)));

    assert_eq!(take(&mut state, whole(1_000)), whole(600));
    let striker = of(&state, OURS);
    assert!(!striker.alive);
    assert_eq!((striker.shield_hp, striker.hp), (Fx::ZERO, Fx::ZERO));
    // What is beyond the HP is soaked by nobody: 30 + 30 + 600.
    assert_eq!(striker.damage_soaked, i64::from(whole(660).raw()));
}

#[test]
fn r21_3_a_blow_the_shield_takes_whole_fires_no_share_of_hp_and_heals_no_lifesteal() {
    // A Bruiser with Bulk Up, put below half its HP by hand: the share is
    // tested only when HP is removed.
    let mut state = holder(UnitKind::Bruiser, &[Card::DeploymentShields]);
    give_techs(&mut state, 0, UnitKind::Bruiser, &[Tech::BulkUp]);
    set(&mut state, |bruiser| {
        bruiser.hp = whole(700);
        bruiser.shield_hp = whole(150);
    });
    take(&mut state, whole(100));
    assert!(!of(&state, OURS).bulk_used);
    // 175 - 25 = 150: 75 to the shield, 75 to the HP.
    assert_eq!(take(&mut state, whole(175)), whole(75));
    assert!(of(&state, OURS).bulk_used);

    // A Berserker with Lifesteal at 200 HP strikes a shielded Sentinel: 135
    // less 60 is 75, all of it to the shield.
    let mut state = attacker(UnitKind::Berserker, &[]);
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Lifesteal]);
    set(&mut state, |berserker| berserker.hp = whole(200));
    let foe = at(&state, FOE);
    state.units[foe].shield_hp = whole(220);
    attack_now(&mut state);
    assert_eq!(of(&state, FOE).shield_hp, whole(145));
    assert_eq!(of(&state, OURS).hp, whole(200));
}

#[test]
fn r8_12_undying_and_retribution_with_a_shield() {
    let techs = [Tech::Undying, Tech::Retribution];
    let mut state = holder(UnitKind::Berserker, &[Card::DeploymentShields]);
    give_techs(&mut state, 0, UnitKind::Berserker, &techs);
    set(&mut state, |berserker| berserker.shield_hp = whole(100));
    let mut frame = frame_of(&state);
    let hit = |amount| Blow::strike(UnitId(OURS), UnitId(FOE), whole(amount), true);

    // The shield takes the hit whole, and the hit strikes.
    deal_damage(&mut state, &mut frame, hit(60));
    assert_eq!(frame.counters, [(UnitId(OURS), UnitId(FOE))]);
    assert_eq!(of(&state, OURS).hp, whole(1_000));

    // 40 to the shield, 1,000 to the HP: it falls, and is alive.
    deal_damage(&mut state, &mut frame, hit(5_000));
    let berserker = of(&state, OURS);
    assert!(berserker.alive && berserker.is_reviving());
    assert_eq!((berserker.shield_hp, berserker.hp), (Fx::ZERO, Fx::ZERO));
}

// ---------------------------------------------------------------------
// Last Stand, and the order of the amount.
// ---------------------------------------------------------------------

#[test]
fn example_25_last_stand_holds_below_three_tenths_of_maximum_hp() {
    let mut state = holder(UnitKind::Sentinel, &[Card::LastStand]);
    let mut taken_at = |hp: i32| {
        set(&mut state, |sentinel| sentinel.hp = whole(hp));
        take(&mut state, whole(231))
    };
    assert_eq!(taken_at(2_200), whole(171));
    assert_eq!(taken_at(660), whole(171));
    // 171 x 3/4 = 128.25.
    assert_eq!(taken_at(659), part(513, 4));

    // The HP when the damage arrives counts, not what it leaves.
    assert_eq!(taken_at(700), whole(171));

    let mut state = holder(UnitKind::Sentinel, &[]);
    set(&mut state, |sentinel| sentinel.hp = whole(100));
    assert_eq!(take(&mut state, whole(100)), whole(40));
}

#[test]
fn r8_12_last_stand_leaves_at_least_1_and_never_raises_an_amount() {
    let mut state = holder(UnitKind::Sentinel, &[Card::LastStand]);
    set(&mut state, |sentinel| sentinel.hp = whole(500));
    // Armour brings 61 down to 1.
    assert_eq!(take(&mut state, whole(61)), Fx::ONE);
    let mut frame = frame_of(&state);
    let mut ignoring = |amount: Fx| {
        let blow = Blow::new(UnitId(OURS), UnitId(FOE), amount, true);
        deal_damage(&mut state, &mut frame, blow)
    };
    assert_eq!(ignoring(whole(100)), whole(75));
    assert_eq!(ignoring(part(1, 2)), part(1, 2));
}

#[test]
fn ac147_the_amount_is_armour_then_last_stand_then_bulk_up_then_the_shield() {
    let cards = [Card::LastStand, Card::DeploymentShields];
    let mut state = holder(UnitKind::Bruiser, &cards);
    set(&mut state, |bruiser| {
        bruiser.hp = whole(449);
        bruiser.shield_hp = whole(50);
        bruiser.bulk_used = true;
        bruiser.bulk_ticks = 100;
    });
    // 225 less 25 is 200; x 3/4 = 150; x 7/10 = 105; the shield takes 50.
    assert_eq!(take(&mut state, whole(225)), whole(55));
    let bruiser = of(&state, OURS);
    assert_eq!((bruiser.shield_hp, bruiser.hp), (Fx::ZERO, whole(394)));

    // Last Stand before Bulk Up shows in the last digit: 131,073 raw x 3/4 =
    // 98,304, x 7/10 = 68,812; the other way 91,751, then 68,813.
    let mut frame = frame_of(&state);
    let blow = Blow::new(UnitId(OURS), UnitId(FOE), Fx::from_raw(131_073), true);
    assert_eq!(
        deal_damage(&mut state, &mut frame, blow),
        Fx::from_raw(68_812)
    );
}

#[test]
fn ac147_one_hit_through_the_whole_order_of_r21_2() {
    let cards = [Card::LastStand, Card::DeploymentShields];
    let mut state = holder(UnitKind::Bruiser, &cards);
    set(&mut state, |bruiser| {
        bruiser.hp = whole(449);
        bruiser.shield_hp = whole(50);
        bruiser.bulk_used = true;
        bruiser.bulk_ticks = 100;
        bruiser.mark_ticks = 100;
        bruiser.mark_pct = 25;
        bruiser.acid_ticks = 2;
        bruiser.armour_lost = whole(5);
    });
    // 200 marked is x 5/4 = 250; on acid x 6/5 = 300; the armour of 25 less
    // 5 is 20, halved 10: 290; Last Stand x 3/4 = 217.5; Bulk Up x 7/10 =
    // 152.25; the shield takes 50, and 102.25 is removed.
    let removed = whole(102) + part(1, 4);
    assert_eq!(take(&mut state, whole(200)), removed);
    let bruiser = of(&state, OURS);
    assert_eq!(bruiser.shield_hp, Fx::ZERO);
    assert_eq!(bruiser.hp, whole(449) - removed);
}

// ---------------------------------------------------------------------
// Field Repairs.
// ---------------------------------------------------------------------

/// A Sentinel at 1,000 of 2,200 HP whose owner holds Field Repairs, damaged
/// by a blow that has left it there.
fn damaged_sentinel() -> BattleState {
    let mut state = holder(UnitKind::Sentinel, &[Card::FieldRepairs]);
    set(&mut state, |sentinel| {
        sentinel.hp = whole(1_100);
        sentinel.unhit_ticks = 500;
    });
    assert_eq!(take(&mut state, whole(160)), whole(100));
    assert_eq!(of(&state, OURS).unhit_ticks, 0);
    state
}

#[test]
fn p67_1_field_repairs_heals_90_ticks_after_the_last_damage_then_each_15() {
    let mut state = damaged_sentinel();
    timers(&mut state, 89);
    assert_eq!(of(&state, OURS).hp, whole(1_000));
    // 2,200 / 100 = 22.
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(1_022));
    timers(&mut state, 14);
    assert_eq!(of(&state, OURS).hp, whole(1_022));
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(1_044));

    // Damage ends it: 90 ticks more.
    take(&mut state, whole(104));
    timers(&mut state, 89);
    assert_eq!(of(&state, OURS).hp, whole(1_000));
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(1_022));

    // Without the card the ticks are counted and nothing heals.
    state.players[0].cards.clear();
    timers(&mut state, 60);
    assert_eq!(of(&state, OURS).unhit_ticks, 150);
    assert_eq!(of(&state, OURS).hp, whole(1_022));
}

#[test]
fn p67_1_damage_of_step_4_itself_counts_from_its_own_tick() {
    let mut state = damaged_sentinel();
    set(&mut state, |sentinel| {
        sentinel.burn_ticks = 1;
        sentinel.burn_by = UnitId(FOE);
        sentinel.unhit_ticks = 89;
    });
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).unhit_ticks, 0);
    assert_eq!(of(&state, OURS).hp, whole(990));
    timers(&mut state, 89);
    assert_eq!(of(&state, OURS).hp, whole(990));
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(1_012));

    // The fire of a ground, the unit's own side's included.
    state.grounds.push(Ground {
        team: TeamId(0),
        attacker: UnitId(OURS),
        pos: point(500, 500),
        radius: whole(50),
        delay: 0,
        ticks_left: 60,
        burns: true,
        freezes: false,
        toxic: false,
        slows: true,
        acid: false,
    });
    timers(&mut state, 15);
    assert_eq!(of(&state, OURS).unhit_ticks, 0);
    assert_eq!(of(&state, OURS).hp, whole(992));
}

#[test]
fn r20_21_field_repairs_stops_at_maximum_hp_and_a_shield_hit_ends_the_quiet_time() {
    let mut state = damaged_sentinel();
    set(&mut state, |sentinel| {
        sentinel.hp = whole(2_190);
        sentinel.unhit_ticks = 104;
        sentinel.shield_hp = whole(100);
    });
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(2_200));
    // The shield is not healed, and what it takes is damage all the same.
    assert_eq!(of(&state, OURS).shield_hp, whole(100));
    assert_eq!(take(&mut state, whole(70)), Fx::ZERO);
    assert_eq!(of(&state, OURS).shield_hp, whole(90));
    assert_eq!(of(&state, OURS).unhit_ticks, 0);
}

#[test]
fn p67_2_a_shot_a_barrier_absorbs_does_not_reach_the_unit() {
    let mut state = holder(UnitKind::Shield, &[Card::FieldRepairs]);
    set(&mut state, |shield| {
        shield.barrier_hp = whole(3_500);
        shield.unhit_ticks = 50;
    });
    let index = at(&state, OURS);
    let mut frame = frame_of(&state);
    crate::projectile::absorb(
        &mut state,
        &mut frame,
        UnitId(FOE),
        whole(200),
        index,
        point(500, 580),
    );
    assert_eq!(of(&state, OURS).barrier_hp, whole(3_300));
    assert_eq!(of(&state, OURS).unhit_ticks, 50);
}

#[test]
fn r20_21_a_dodged_blow_spends_the_first_attack_and_keeps_the_scouts_quiet_time() {
    // A shrouded Scout dodges a Bruiser's blow (R21.8): no damage reaches its
    // shield or its HP, and the Bruiser's first attack is spent (P67.3).
    let mut bruiser = unit(OURS, UnitKind::Bruiser, point(500, 500));
    bruiser.target = UnitId(FOE);
    let mut scout = unit(FOE, UnitKind::Scout, point(500, 530));
    scout.shrouded = true;
    scout.shield_hp = whole(10);
    scout.unhit_ticks = 50;
    let mut state = battle(Vec::new(), vec![bruiser, scout]);
    give_cards(&mut state, 0, &[Card::OpeningVolley]);
    give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Elusive]);
    let hp = of(&state, FOE).hp;
    attack_now(&mut state);
    assert!(of(&state, OURS).attacked);
    let scout = of(&state, FOE);
    assert!(!scout.shrouded);
    assert_eq!(scout.shield_hp, whole(10));
    assert_eq!(scout.unhit_ticks, 50);
    assert_eq!(scout.hp, hp);
}

#[test]
fn r8_11_field_repairs_and_regeneration_both_heal_in_one_tick() {
    // A Sentinel of 2,200 maximum HP: 22 from the card and 22 from the tech
    // (A234).
    let mut state = holder(UnitKind::Sentinel, &[Card::FieldRepairs]);
    give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::Regeneration]);
    set(&mut state, |sentinel| {
        sentinel.hp = whole(100);
        sentinel.unhit_ticks = 89;
    });
    state.tick = 15;
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(144));
}

#[test]
fn r20_21_a_dead_unit_and_an_intangible_one_and_the_ticks_without_damage() {
    let mut state = damaged_sentinel();
    set(&mut state, |sentinel| {
        sentinel.unhit_ticks = 89;
        sentinel.alive = false;
    });
    timers(&mut state, 5);
    assert_eq!(of(&state, OURS).unhit_ticks, 89);
    assert_eq!(of(&state, OURS).hp, whole(1_000));

    // Nothing reaches an intangible unit, and it can be healed (R21.1).
    let mut state = damaged_sentinel();
    set(&mut state, |sentinel| {
        sentinel.unhit_ticks = 89;
        sentinel.intangible_ticks = 30;
    });
    assert_eq!(take(&mut state, whole(500)), Fx::ZERO);
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).hp, whole(1_022));

    // The count stops at the most its field holds, and does not wrap.
    set(&mut state, |sentinel| sentinel.unhit_ticks = u16::MAX);
    timers(&mut state, 1);
    assert_eq!(of(&state, OURS).unhit_ticks, u16::MAX);
}

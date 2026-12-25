//! The variant cards that act on a unit (AC123): each against values worked
//! by hand from sections 8.5 and 12.

use super::super::damage::testing::rocket;
use super::super::{
    count_down_timers, create_projectile, intercept_rockets, make_attacks, make_counters,
    shoot_instantly,
};
use super::*;
use crate::data::Tech;
use crate::num::{Fx, Rng, Vec2};
use crate::projectile::fly_projectiles;
use crate::state::effective_stats;
use crate::testing::{
    SLOT_1, battle, frame_of, give_cards, give_techs, of, point, raw_of, unit, whole,
};

/// The unit of player 0 that attacks, at (500, 500).
const GUN: u32 = 1;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;
/// The second.
const FOE_2: u32 = SLOT_1 | 2;

/// A `kind` of player 0, who holds `cards`, 50 to the left of a Sentinel of
/// player 1 (2,200 HP, armour 60), and `more` units.
fn duel(kind: UnitKind, cards: &[Card], more: Vec<Unit>) -> BattleState {
    let mut units = vec![
        Unit {
            target: UnitId(FOE),
            ..unit(GUN, kind, point(500, 500))
        },
        unit(FOE, UnitKind::Sentinel, point(550, 500)),
    ];
    units.extend(more);
    units.sort_by_key(|unit| unit.id);
    let mut state = battle(Vec::new(), units);
    give_cards(&mut state, 0, cards);
    state
}

/// The gun shoots once at `at` with its damage stat, and the shot flies
/// until it is gone.
fn shoot_at(state: &mut BattleState, at: Vec2) {
    let gun = of(state, GUN);
    let damage = state.stats_of(&gun).damage;
    let mut frame = frame_of(state);
    create_projectile(state, &mut frame, UnitId(GUN), at, damage);
    while !state.projectiles.is_empty() {
        fly_projectiles(state, &mut frame);
    }
}

/// The gun shoots once at the first enemy.
fn shoot(state: &mut BattleState) {
    let at = of(state, FOE).pos;
    shoot_at(state, at);
}

/// Step 6 once, the gun's cooldown over.
fn strike(state: &mut BattleState) {
    state.units[0].cooldown = Fx::ZERO;
    let mut frame = frame_of(state);
    make_attacks(state, &mut frame);
}

/// Step 4, `ticks` times.
fn pass(state: &mut BattleState, ticks: u32) {
    for _ in 0..ticks {
        let mut frame = frame_of(state);
        count_down_timers(state, &mut frame);
    }
}

/// The HP the first enemy has lost.
fn lost(state: &BattleState) -> Fx {
    whole(2_200) - of(state, FOE).hp
}

/// (`chill`, `chill_ticks`, `chill_immune`, `frozen_ticks`).
fn chilled(state: &BattleState, id: u32) -> (u8, u16, u16, u16) {
    let unit = of(state, id);
    (
        unit.chill,
        unit.chill_ticks,
        unit.chill_immune,
        unit.frozen_ticks,
    )
}

// ---- Armour loss (R20.26) ----

/// The generator of `seed` after `draws` values.
fn rng_after(seed: u64, draws: u32) -> Rng {
    let mut rng = Rng::from_seed(seed);
    for _ in 0..draws {
        rng.next_u64();
    }
    rng
}

#[test]
fn a249_a_skirmishers_hit_with_corrosive_darts_takes_2_armour_on_a_passed_roll() {
    // A Bruiser (1,500 HP, armour 25) beside the scene: a Skirmisher's 30
    // removes 5 from it while it has all its armour.
    let mut state = duel(
        UnitKind::Skirmisher,
        &[Card::CorrosiveDarts],
        vec![unit(FOE_2, UnitKind::Bruiser, point(500, 560))],
    );
    // The first ten values of seed 1 by R6.23 to R6.25, worked apart from
    // the game's code: 13,616,592, 12,534,337, 1,680,253, 12,519,441,
    // 3,098,392, 9,906,591, 16,556,999, 8,781,477, 1,620,709 and 2,253,075.
    // The 3rd, 5th, 9th and 10th are below 3,355,443.
    let passes = [
        false, false, true, false, true, false, false, false, true, true,
    ];
    // The hit itself meets the armour as it was: 30 - 25, twice more, then
    // 30 - 23 twice, 30 - 21 four times and 30 - 19.
    let removed = [5, 5, 5, 7, 7, 9, 9, 9, 9, 11];
    let (mut armour_lost, mut hp) = (0, 1_500);
    for (draws, (pass, removed)) in (1..).zip(passes.into_iter().zip(removed)) {
        shoot_at(&mut state, point(500, 560));
        armour_lost += if pass { 2 } else { 0 };
        hp -= removed;
        let foe = of(&state, FOE_2);
        assert_eq!(foe.armour_lost, whole(armour_lost), "hit {draws}");
        assert_eq!(foe.hp, whole(hp), "hit {draws}");
        // One roll for each hit, and nothing else draws.
        assert_eq!(state.rng, rng_after(1, draws), "hit {draws}");
    }
    assert_eq!((armour_lost, hp), (8, 1_424));
    // It lasts for the battle.
    pass(&mut state, 1_000);
    assert_eq!(of(&state, FOE_2).armour_lost, whole(8));
}

#[test]
fn a249_corrosive_darts_rolls_only_when_its_status_would_be_given() {
    let foe = || unit(FOE, UnitKind::Sentinel, point(550, 500));
    // The generator after the hit of a `kind` of player 0 on `victim`, when
    // player `holder` holds the card.
    let after = |kind: UnitKind, holder: u8, victim: Unit, reached: Reached| {
        let mut state = duel(kind, &[], Vec::new());
        give_cards(&mut state, holder, &[Card::CorrosiveDarts]);
        state.units[1] = victim;
        give_variant_status(&mut state, UnitId(GUN), UnitId(FOE), reached);
        // A failed roll leaves the unit as it was: seed 1's first value is
        // 13,616,592.
        assert_eq!(of(&state, FOE).armour_lost, Fx::ZERO);
        state.rng
    };
    let skirmisher = UnitKind::Skirmisher;
    assert_eq!(after(skirmisher, 0, foe(), Reached::ByHit), rng_after(1, 1));
    // Not for the other player's card, another kind's hit or a splash.
    let unrolled = Rng::from_seed(1);
    assert_eq!(after(skirmisher, 1, foe(), Reached::ByHit), unrolled);
    assert_eq!(after(UnitKind::Striker, 0, foe(), Reached::ByHit), unrolled);
    assert_eq!(after(skirmisher, 0, foe(), Reached::BySplash), unrolled);
    // "Only for a unit that is then alive and not intangible."
    let dead = Unit {
        alive: false,
        hp: Fx::ZERO,
        ..foe()
    };
    assert_eq!(after(skirmisher, 0, dead, Reached::ByHit), unrolled);
    let shrouded = Unit {
        intangible_ticks: 10,
        ..foe()
    };
    assert_eq!(after(skirmisher, 0, shrouded, Reached::ByHit), unrolled);
    // A player who holds no card at all draws nothing either.
    let mut state = duel(skirmisher, &[], Vec::new());
    shoot(&mut state);
    assert_eq!(state.rng, unrolled);
}

#[test]
fn ac123_a_berserkers_blow_with_rending_blades_takes_5_armour_from_its_target_only() {
    let mut state = duel(
        UnitKind::Berserker,
        &[Card::RendingBlades],
        vec![unit(FOE_2, UnitKind::Sentinel, point(555, 500))],
    );
    // Splash gives a Berserker a splash radius of 12.
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::SplashBoost]);
    strike(&mut state);
    // 135 - 60, then 135 - 55.
    assert_eq!(lost(&state), whole(75));
    assert_eq!(of(&state, FOE).armour_lost, whole(5));
    strike(&mut state);
    assert_eq!(lost(&state), whole(155));
    // The splash reached the other and took no armour.
    let beside = of(&state, FOE_2);
    assert!(beside.hp < whole(2_200));
    assert_eq!(beside.armour_lost, Fx::ZERO);
}

#[test]
fn r20_26_armour_never_goes_below_0() {
    // A Striker has none to lose: a Skirmisher's 30 stays 30.
    let mut state = duel(
        UnitKind::Skirmisher,
        &[Card::CorrosiveDarts],
        vec![unit(FOE_2, UnitKind::Striker, point(500, 560))],
    );
    // Of the first seven values of seed 3, the 1st, 6th and 7th pass the
    // roll: 863,211, 1,865,541 and 3,023,020 are below 3,355,443, and
    // 10,870,252, 14,546,082, 14,173,767 and 10,515,894 are not.
    state.rng = Rng::from_seed(3);
    for (hits, armour_lost) in (1..).zip([2, 2, 2, 2, 2, 4, 6]) {
        shoot_at(&mut state, point(500, 560));
        assert_eq!(of(&state, FOE_2).hp, whole(600 - 30 * hits));
        assert_eq!(of(&state, FOE_2).armour_lost, whole(armour_lost));
    }
}

// ---- The mark (R20.27) ----

#[test]
fn ac123_a_scouts_hit_with_tracer_rounds_marks_for_90_ticks_at_15() {
    let mut state = duel(UnitKind::Scout, &[Card::TracerRounds], Vec::new());
    shoot(&mut state);
    // The hit is not made stronger by its own mark: 80 - 60.
    assert_eq!(lost(&state), whole(20));
    let foe = of(&state, FOE);
    assert_eq!((foe.mark_ticks, foe.mark_pct), (90, 15));
    // 80 x 115/100 = 92; 92 - 60 = 32.
    shoot(&mut state);
    assert_eq!(lost(&state), whole(52));
    pass(&mut state, 89);
    assert!(of(&state, FOE).is_marked());
    pass(&mut state, 1);
    assert!(!of(&state, FOE).is_marked());
    shoot(&mut state);
    assert_eq!(lost(&state), whole(72));
}

#[test]
fn ac123_a_snipers_shot_with_hunters_mark_marks_for_150_ticks_at_100() {
    let mut state = duel(UnitKind::Sniper, &[Card::HuntersMark], Vec::new());
    let shot = |state: &mut BattleState, damage: i32| {
        let (sniper, foe) = (of(state, GUN), of(state, FOE));
        let mut frame = frame_of(state);
        shoot_instantly(state, &mut frame, &sniper, &foe, whole(damage));
    };
    // The shot is not made stronger by its own mark: 800 - 60.
    shot(&mut state, 800);
    assert_eq!(lost(&state), whole(740));
    let foe = of(&state, FOE);
    assert_eq!((foe.mark_ticks, foe.mark_pct), (150, 100));
    // A shot of 500 on the marked unit: 500 x 200/100 - 60 = 940, and
    // 740 + 940 = 1,680.
    shot(&mut state, 500);
    assert_eq!(lost(&state), whole(1_680));
    // The mark is over after its 150 ticks: 100 - 60 = 40.
    pass(&mut state, 149);
    assert!(of(&state, FOE).is_marked());
    pass(&mut state, 1);
    assert!(!of(&state, FOE).is_marked());
    shot(&mut state, 100);
    assert_eq!(lost(&state), whole(1_720));
}

#[test]
fn r20_27_a_mark_is_not_replaced_by_a_weaker_one_while_it_lasts() {
    let mut state = duel(
        UnitKind::Scout,
        &[Card::TracerRounds, Card::HuntersMark],
        Vec::new(),
    );
    let mark_of = |state: &BattleState| {
        let foe = of(state, FOE);
        (foe.mark_ticks, foe.mark_pct)
    };
    // A Sniper's mark with 40 ticks left stands against a Scout's.
    state.units[1].mark_ticks = 40;
    state.units[1].mark_pct = 100;
    shoot(&mut state);
    assert_eq!(mark_of(&state), (40, 100));
    // Once it is over, the Scout's takes its place.
    pass(&mut state, 40);
    shoot(&mut state);
    assert_eq!(mark_of(&state), (90, 15));
    // One as strong starts its time again.
    pass(&mut state, 50);
    shoot(&mut state);
    assert_eq!(mark_of(&state), (90, 15));
    // A stronger one replaces it.
    state.units[0].kind = UnitKind::Sniper;
    give_variant_status(&mut state, UnitId(GUN), UnitId(FOE), Reached::ByHit);
    assert_eq!(mark_of(&state), (150, 100));
}

#[test]
fn r20_27_a_mark_raises_damage_that_ignores_armour_too() {
    let mut state = duel(UnitKind::Striker, &[], Vec::new());
    let foe = &mut state.units[1];
    foe.mark_ticks = 100;
    foe.mark_pct = 15;
    foe.poison_stacks = 1;
    foe.poison_ticks = 120;
    foe.poison_by = UnitId(GUN);
    pass(&mut state, 15);
    // 1/100 of 2,200 is 22, x 115/100 = 25.3: 1,658,060.8 raw, cut.
    assert_eq!(lost(&state), Fx::from_raw(1_658_060));
}

#[test]
fn r20_22_the_mark_counts_down_after_the_poison_of_the_same_step() {
    let mut state = duel(UnitKind::Striker, &[], Vec::new());
    let foe = &mut state.units[1];
    // The first part of the poison is due on the mark's last tick.
    foe.mark_ticks = 15;
    foe.mark_pct = 25;
    foe.poison_stacks = 1;
    foe.poison_ticks = 120;
    foe.poison_by = UnitId(GUN);
    pass(&mut state, 15);
    assert!(!of(&state, FOE).is_marked());
    // 22 x 125/100 = 27.5; without the mark it would be 22.
    assert_eq!(lost(&state), whole(55).ratio(1, 2));
    pass(&mut state, 15);
    assert_eq!(lost(&state), whole(55).ratio(1, 2) + whole(22));
}

// ---- The chill (R20.28) ----

#[test]
fn ac123_two_hits_of_a_striker_with_cryo_rounds_freeze() {
    let mut state = duel(UnitKind::Striker, &[Card::CryoRounds], Vec::new());
    // 8 points, below the 15 that freeze.
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (8, 90, 0, 0));
    assert!(!of(&state, FOE).is_frozen());
    // 16 points: frozen for 60 ticks, the points gone.
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (0, 90, 90, 60));
    assert!(of(&state, FOE).is_frozen());
    // No chill for 90 ticks.
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (0, 90, 90, 60));
    pass(&mut state, 59);
    assert!(of(&state, FOE).is_frozen());
    pass(&mut state, 1);
    assert_eq!(chilled(&state, FOE), (0, 30, 30, 0));
    pass(&mut state, 29);
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (0, 1, 1, 0));
    pass(&mut state, 1);
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (8, 90, 0, 0));
    // Nothing of it slows.
    assert_eq!(of(&state, FOE).slow_ticks, 0);
}

#[test]
fn ac123_three_hits_of_a_ranger_with_frost_bolts_freeze_and_each_slows() {
    let mut state = duel(
        UnitKind::Ranger,
        &[Card::FrostBolts],
        // Behind the first, and reached by the shot that passes through it.
        vec![unit(FOE_2, UnitKind::Sentinel, point(600, 500))],
    );
    for hits in 1..=2 {
        shoot_at(&mut state, point(600, 500));
        for foe in [FOE, FOE_2] {
            assert_eq!(chilled(&state, foe), (5 * hits, 120, 0, 0));
            assert_eq!(of(&state, foe).slow_ticks, 60);
        }
    }
    shoot_at(&mut state, point(600, 500));
    for foe in [FOE, FOE_2] {
        assert_eq!(chilled(&state, foe), (0, 120, 90, 60));
    }
    // A unit that cannot be chilled is still slowed.
    state.units[1].slow_ticks = 0;
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (0, 120, 90, 60));
    assert_eq!(of(&state, FOE).slow_ticks, 60);
}

#[test]
fn r20_28_the_points_go_when_their_time_is_over() {
    let mut state = duel(UnitKind::Striker, &[Card::CryoRounds], Vec::new());
    shoot(&mut state);
    pass(&mut state, 89);
    assert_eq!(chilled(&state, FOE), (8, 1, 0, 0));
    pass(&mut state, 1);
    assert_eq!(chilled(&state, FOE), (0, 0, 0, 0));
}

#[test]
fn r20_28_a_longer_time_left_and_a_longer_freeze_stay() {
    let mut state = duel(UnitKind::Striker, &[Card::CryoRounds], Vec::new());
    // 12 + 8 points freeze for 60 ticks; the 110 and the 80 are longer.
    state.units[1].chill = 12;
    state.units[1].chill_ticks = 110;
    state.units[1].frozen_ticks = 80;
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (0, 110, 90, 80));
    // A shorter freeze is raised to the 60.
    state.units[1].chill = 12;
    state.units[1].chill_immune = 0;
    state.units[1].frozen_ticks = 30;
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (0, 110, 90, 60));
}

// ---- The other variants (R20.30) ----

#[test]
fn ac123_scorch_flak_and_flame_lance_set_burning_without_a_roll() {
    for (kind, card, dealt) in [
        (UnitKind::Interceptor, Card::ScorchFlak, 60),
        (UnitKind::Dragoon, Card::FlameLance, 120),
    ] {
        let mut state = duel(kind, &[card], Vec::new());
        let rng: Rng = state.rng;
        shoot(&mut state);
        let foe = of(&state, FOE);
        assert_eq!((foe.burn_ticks, foe.burn_by), (90, UnitId(GUN)));
        assert_eq!(state.rng, rng);
        assert_eq!(lost(&state), whole(dealt));
        // Six times 30, credited to the gun.
        pass(&mut state, 90);
        assert_eq!(lost(&state), whole(dealt + 180));
        assert_eq!(of(&state, GUN).damage_dealt, raw_of(dealt + 180));
    }
}

#[test]
fn ac123_concussive_blows_slow_the_target_and_the_units_of_the_splash() {
    let mut state = duel(
        UnitKind::Sentinel,
        &[Card::ConcussiveBlows],
        vec![
            // 12 from the target, the Sentinel's splash radius; and 13.
            unit(FOE_2, UnitKind::Sentinel, point(562, 500)),
            unit(SLOT_1 | 3, UnitKind::Sentinel, point(563, 500)),
        ],
    );
    strike(&mut state);
    assert_eq!(of(&state, FOE).slow_ticks, 60);
    assert_eq!(of(&state, FOE_2).slow_ticks, 60);
    assert_eq!(of(&state, SLOT_1 | 3).slow_ticks, 0);
}

#[test]
fn r20_30_three_blows_with_concussive_blows_freeze_the_target_and_the_units_of_the_splash() {
    let mut state = duel(
        UnitKind::Sentinel,
        &[Card::ConcussiveBlows],
        vec![
            // 12 from the target, the Sentinel's splash radius; and 13.
            unit(FOE_2, UnitKind::Sentinel, point(562, 500)),
            unit(SLOT_1 | 3, UnitKind::Sentinel, point(563, 500)),
        ],
    );
    // 5 points and 120 ticks a blow: 5, 10, and at 15 frozen for 60 ticks
    // with no chill for 90.
    for blows in 1..=2 {
        strike(&mut state);
        for foe in [FOE, FOE_2] {
            assert_eq!(chilled(&state, foe), (5 * blows, 120, 0, 0), "{blows}");
            assert_eq!(of(&state, foe).slow_ticks, 60);
        }
    }
    strike(&mut state);
    for foe in [FOE, FOE_2] {
        assert_eq!(chilled(&state, foe), (0, 120, 90, 60));
        assert!(of(&state, foe).is_frozen());
    }
    // The splash did not damage the third, and gave it nothing.
    let outside = of(&state, SLOT_1 | 3);
    assert_eq!(outside.hp, whole(2_200));
    assert_eq!(chilled(&state, SLOT_1 | 3), (0, 0, 0, 0));
    assert_eq!(outside.slow_ticks, 0);
    // A unit that cannot be chilled is still slowed.
    for index in [1, 2] {
        state.units[index].slow_ticks = 0;
    }
    strike(&mut state);
    for foe in [FOE, FOE_2] {
        assert_eq!(chilled(&state, foe), (0, 120, 90, 60));
        assert_eq!(of(&state, foe).slow_ticks, 60);
    }
    // Without the card a blow chills and slows nothing.
    let mut state = duel(UnitKind::Sentinel, &[], Vec::new());
    strike(&mut state);
    assert!(of(&state, FOE).hp < whole(2_200));
    assert_eq!(chilled(&state, FOE), (0, 0, 0, 0));
    assert_eq!(of(&state, FOE).slow_ticks, 0);
}

#[test]
fn r20_30_every_second_attack_with_shock_hammer_freezes_the_target_and_its_splash_for_30_ticks() {
    let mut state = duel(
        UnitKind::Bruiser,
        &[Card::ShockHammer],
        vec![
            // 10 from the target, inside the Bruiser's splash radius of 15;
            // and 16 from it, outside.
            unit(FOE_2, UnitKind::Sentinel, point(560, 500)),
            unit(SLOT_1 | 3, UnitKind::Sentinel, point(566, 500)),
        ],
    );
    let frozen =
        |state: &BattleState| [FOE, FOE_2, SLOT_1 | 3].map(|id| of(state, id).frozen_ticks);
    assert_eq!(of(&state, GUN).blows, 0);
    // The first attack freezes nothing.
    strike(&mut state);
    assert_eq!(of(&state, GUN).blows, 1);
    assert_eq!(frozen(&state), [0, 0, 0]);
    // The second freezes the target and the unit its splash damages.
    strike(&mut state);
    assert_eq!(of(&state, GUN).blows, 2);
    assert_eq!(frozen(&state), [30, 30, 0]);
    assert!(of(&state, FOE_2).hp < whole(2_200));
    assert_eq!(of(&state, SLOT_1 | 3).hp, whole(2_200));
    // The freeze is over after its 30 ticks.
    pass(&mut state, 29);
    assert_eq!(frozen(&state), [1, 1, 0]);
    pass(&mut state, 1);
    assert_eq!(frozen(&state), [0, 0, 0]);
    // The count goes 1, 2, 1: the third attack freezes nothing, the fourth
    // freezes again.
    strike(&mut state);
    assert_eq!(of(&state, GUN).blows, 1);
    assert_eq!(frozen(&state), [0, 0, 0]);
    strike(&mut state);
    assert_eq!(of(&state, GUN).blows, 2);
    assert_eq!(frozen(&state), [30, 30, 0]);
    // It is a freeze of its own, not a chill.
    assert_eq!(chilled(&state, FOE), (0, 0, 0, 30));
}

#[test]
fn r20_30_shock_hammer_leaves_a_longer_freeze_and_freezes_nothing_without_the_card() {
    let mut state = duel(UnitKind::Bruiser, &[Card::ShockHammer], Vec::new());
    state.units[0].blows = 1;
    state.units[1].frozen_ticks = 50;
    strike(&mut state);
    assert_eq!(of(&state, FOE).frozen_ticks, 50);
    // Without the card the blows are not counted and nothing is frozen.
    let mut state = duel(UnitKind::Bruiser, &[], Vec::new());
    for _ in 0..2 {
        strike(&mut state);
        assert_eq!(of(&state, GUN).blows, 0);
        assert_eq!(of(&state, FOE).frozen_ticks, 0);
    }
}

#[test]
fn p68_2_an_attack_whose_target_has_just_died_counts_for_shock_hammer() {
    // Two Bruisers strike one Chaff: the first kills it, and the second's
    // blow finds nothing.
    let bruiser = |id, y| Unit {
        target: UnitId(FOE),
        ..unit(id, UnitKind::Bruiser, point(500, y))
    };
    let mut state = battle(
        Vec::new(),
        vec![
            bruiser(1, 480),
            bruiser(2, 520),
            unit(FOE, UnitKind::Chaff, point(530, 500)),
        ],
    );
    give_cards(&mut state, 0, &[Card::ShockHammer]);
    strike(&mut state);
    assert!(!of(&state, FOE).alive);
    assert_eq!((of(&state, 1).blows, of(&state, 2).blows), (1, 1));
}

#[test]
fn ac123_static_barrier_slows_the_enemies_inside_a_standing_barrier() {
    let shield = Unit {
        barrier_hp: effective_stats(UnitKind::Shield, &[]).barrier_hp,
        ..unit(GUN, UnitKind::Shield, point(500, 500))
    };
    let scene = |cards: &[Card], shield: Unit| {
        let mut state = battle(
            Vec::new(),
            vec![
                shield,
                unit(2, UnitKind::Striker, point(520, 500)),
                // The barrier's radius is 80.
                unit(FOE, UnitKind::Striker, point(580, 500)),
                unit(FOE_2, UnitKind::Striker, point(581, 500)),
                Unit {
                    intangible_ticks: 60,
                    ..unit(SLOT_1 | 3, UnitKind::Berserker, point(500, 540))
                },
                Unit {
                    slow_ticks: 40,
                    ..unit(SLOT_1 | 4, UnitKind::Striker, point(500, 460))
                },
            ],
        );
        give_cards(&mut state, 0, cards);
        pass(&mut state, 1);
        [2, FOE, FOE_2, SLOT_1 | 3, SLOT_1 | 4].map(|id| of(&state, id).slow_ticks)
    };
    assert_eq!(
        scene(&[Card::StaticBarrier], shield.clone()),
        [0, 2, 0, 0, 40]
    );
    assert_eq!(scene(&[], shield.clone()), [0, 0, 0, 0, 40]);
    let broken = Unit {
        barrier_hp: Fx::ZERO,
        ..shield
    };
    assert_eq!(
        scene(&[Card::StaticBarrier], broken.clone()),
        [0, 0, 0, 0, 40]
    );
    // Dead with its barrier unbroken, as poison can leave it.
    let dead = Unit {
        alive: false,
        barrier_hp: whole(3_500),
        ..broken
    };
    assert_eq!(scene(&[Card::StaticBarrier], dead), [0, 0, 0, 0, 40]);
}

#[test]
fn r20_30_static_barrier_chills_an_enemy_inside_in_ticks_that_are_multiples_of_3() {
    let shield = Unit {
        barrier_hp: effective_stats(UnitKind::Shield, &[]).barrier_hp,
        ..unit(GUN, UnitKind::Shield, point(500, 500))
    };
    let scene = |cards: &[Card]| {
        let mut state = battle(
            Vec::new(),
            vec![
                shield.clone(),
                // Of the Shield's own team, inside.
                unit(2, UnitKind::Striker, point(520, 500)),
                // The barrier's radius is 80: inside, and outside.
                unit(FOE, UnitKind::Striker, point(580, 500)),
                unit(FOE_2, UnitKind::Striker, point(581, 500)),
            ],
        );
        give_cards(&mut state, 0, cards);
        state
    };
    // Step 4 of the tick numbered `tick`.
    let step = |state: &mut BattleState, tick: u32| {
        state.tick = tick;
        pass(state, 1);
    };
    let mut state = scene(&[Card::StaticBarrier]);
    // Inside from tick 1 on: a point in ticks 3, 6 and so on, each lasting
    // at least 60 ticks, of which the same step 4 takes 1, and the two
    // ticks after one more each.
    for tick in 1..=44 {
        step(&mut state, tick);
        let points = (tick / 3) as u8;
        let left = if tick < 3 { 0 } else { 59 - (tick % 3) as u16 };
        assert_eq!(chilled(&state, FOE), (points, left, 0, 0), "tick {tick}");
        assert_eq!(of(&state, FOE).slow_ticks, 2, "tick {tick}");
    }
    assert_eq!(of(&state, FOE).chill, 14);
    // The 15th point comes in tick 45, the 45th tick inside: frozen for 60
    // ticks, the points gone and no chill for 90, of which this step 4
    // counts the first.
    step(&mut state, 45);
    assert_eq!(chilled(&state, FOE), (0, 59, 89, 60));
    assert!(of(&state, FOE).is_frozen());
    // No point in ticks 46 to 134, 29 of them multiples of 3; the freeze
    // ends in tick 105.
    for tick in 46..=134 {
        step(&mut state, tick);
        let foe = of(&state, FOE);
        assert_eq!((foe.chill, foe.chill_immune), (0, 134 - tick as u16));
        assert_eq!(foe.frozen_ticks, 105_u16.saturating_sub(tick as u16));
        // Still slowed all the while.
        assert_eq!(foe.slow_ticks, 2);
    }
    // Then the chill starts again: tick 135 is a multiple of 3.
    step(&mut state, 135);
    assert_eq!(chilled(&state, FOE), (1, 59, 0, 0));
    // The unit of the Shield's own team and the unit outside gained none
    // in all those ticks.
    for id in [2, FOE_2] {
        assert_eq!(chilled(&state, id), (0, 0, 0, 0));
        assert_eq!(of(&state, id).slow_ticks, 0);
    }

    // Without the card, no chill; with it, none in a tick that is no
    // multiple of 3, however long the unit stays.
    let mut state = scene(&[]);
    for tick in 1..=45 {
        step(&mut state, tick);
    }
    assert_eq!(chilled(&state, FOE), (0, 0, 0, 0));
    let mut state = scene(&[Card::StaticBarrier]);
    for tick in [1, 2, 4, 5, 7, 100, 301] {
        step(&mut state, tick);
        assert_eq!(chilled(&state, FOE), (0, 0, 0, 0), "tick {tick}");
        assert_eq!(of(&state, FOE).slow_ticks, 2);
    }
    step(&mut state, 300);
    assert_eq!(chilled(&state, FOE), (1, 59, 0, 0));
}

#[test]
fn r20_30_static_barrier_chills_no_intangible_unit_and_none_that_cannot_be_chilled() {
    let shield = Unit {
        barrier_hp: effective_stats(UnitKind::Shield, &[]).barrier_hp,
        ..unit(GUN, UnitKind::Shield, point(500, 500))
    };
    let mut state = battle(
        Vec::new(),
        vec![
            shield,
            Unit {
                intangible_ticks: 60,
                ..unit(FOE, UnitKind::Berserker, point(500, 540))
            },
            // Its 14 points become 15 at once if a chill reaches it.
            Unit {
                chill: 14,
                chill_ticks: 100,
                chill_immune: 10,
                ..unit(FOE_2, UnitKind::Striker, point(500, 460))
            },
        ],
    );
    give_cards(&mut state, 0, &[Card::StaticBarrier]);
    state.tick = 3;
    pass(&mut state, 1);
    assert_eq!(chilled(&state, FOE), (0, 0, 0, 0));
    // Slowed all the same (R20.30), and its own times count down.
    assert_eq!(chilled(&state, FOE_2), (14, 99, 9, 0));
    assert_eq!(of(&state, FOE_2).slow_ticks, 2);
}

// ---- What holds for all of them ----

/// The attacking kinds whose variant gives a status, with their cards.
const GIVERS: [(UnitKind, Card); 12] = [
    (UnitKind::Skirmisher, Card::CorrosiveDarts),
    (UnitKind::Berserker, Card::RendingBlades),
    (UnitKind::Scout, Card::TracerRounds),
    (UnitKind::Sniper, Card::HuntersMark),
    (UnitKind::Striker, Card::CryoRounds),
    (UnitKind::Ranger, Card::FrostBolts),
    (UnitKind::Interceptor, Card::ScorchFlak),
    (UnitKind::Dragoon, Card::FlameLance),
    (UnitKind::Sentinel, Card::ConcussiveBlows),
    (UnitKind::Bruiser, Card::ShockHammer),
    (UnitKind::Echo, Card::ToxicPulse),
    (UnitKind::Artillery, Card::IncendiaryShells),
];

/// Whether a hit of a `kind` changes `victim` when player `holder` holds
/// `card`.
fn gives(kind: UnitKind, card: Card, holder: u8, victim: Unit) -> bool {
    let mut state = duel(kind, &[], Vec::new());
    give_cards(&mut state, holder, &[card]);
    // The blow of a Bruiser's second attack (R20.30).
    state.units[0].blows = 2;
    state.units[1] = victim;
    // The first value of seed 3, 863,211, passes the roll of Corrosive Darts
    // (R20.26).
    state.rng = Rng::from_seed(3);
    let before = state.clone();
    give_variant_status(&mut state, UnitId(GUN), UnitId(FOE), Reached::ByHit);
    state != before
}

#[test]
fn section_8_5_a_variant_is_the_holders_and_its_own_kinds() {
    let foe = || unit(FOE, UnitKind::Sentinel, point(550, 500));
    for (kind, card) in GIVERS {
        assert!(gives(kind, card, 0, foe()), "{card:?}");
        // Held by the other player it does nothing for this one's units.
        assert!(!gives(kind, card, 1, foe()), "{card:?}");
        for (other, _) in GIVERS.iter().filter(|(other, _)| *other != kind) {
            assert!(!gives(*other, card, 0, foe()), "{other:?} {card:?}");
        }
    }
}

#[test]
fn r21_1_a_variant_gives_nothing_to_a_dead_or_an_intangible_unit() {
    let foe = || unit(FOE, UnitKind::Berserker, point(550, 500));
    for (kind, card) in GIVERS {
        let dead = Unit {
            alive: false,
            hp: Fx::ZERO,
            ..foe()
        };
        assert!(!gives(kind, card, 0, dead), "{card:?}");
        let shrouded = Unit {
            intangible_ticks: 10,
            ..foe()
        };
        assert!(!gives(kind, card, 0, shrouded), "{card:?}");
    }
}

#[test]
fn section_8_5_a_splash_gives_only_what_its_rule_names() {
    let mut given = Vec::new();
    for (kind, card) in GIVERS {
        let mut state = duel(kind, &[card], Vec::new());
        state.units[0].blows = 2;
        let before = state.clone();
        give_variant_status(&mut state, UnitId(GUN), UnitId(FOE), Reached::BySplash);
        if state != before {
            given.push(card);
        }
    }
    assert_eq!(
        given,
        [
            Card::ConcussiveBlows,
            Card::ShockHammer,
            Card::ToxicPulse,
            Card::IncendiaryShells
        ]
    );
}

#[test]
fn section_8_5_a_shot_whose_unit_has_died_still_gives_its_status() {
    let mut state = duel(UnitKind::Striker, &[Card::CryoRounds], Vec::new());
    let mut frame = frame_of(&state);
    create_projectile(
        &mut state,
        &mut frame,
        UnitId(GUN),
        point(550, 500),
        whole(210),
    );
    state.units[0].alive = false;
    while !state.projectiles.is_empty() {
        fly_projectiles(&mut state, &mut frame);
    }
    assert_eq!(chilled(&state, FOE), (8, 90, 0, 0));
}

#[test]
fn section_8_5_an_absorbed_shot_gives_nothing() {
    let mut state = duel(UnitKind::Striker, &[Card::CryoRounds], Vec::new());
    state.units[1] = Unit {
        barrier_hp: whole(3_500),
        ..unit(FOE, UnitKind::Shield, point(550, 500))
    };
    // A marked barrier unit's barrier takes the shot's own 210.
    state.units[1].mark_ticks = 50;
    state.units[1].mark_pct = 25;
    shoot(&mut state);
    assert_eq!(chilled(&state, FOE), (0, 0, 0, 0));
    assert_eq!(of(&state, FOE).barrier_hp, whole(3_290));
}

#[test]
fn r21_5_a_counterattack_gives_the_berserkers_variant() {
    let mut state = battle(
        Vec::new(),
        vec![
            unit(GUN, UnitKind::Berserker, point(500, 500)),
            unit(FOE, UnitKind::Bruiser, point(500, 560)),
        ],
    );
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Retribution]);
    give_cards(&mut state, 0, &[Card::RendingBlades]);
    let mut frame = frame_of(&state);
    // Seed 1's first three values fail, fail and pass a 30% roll.
    frame.counters = vec![(UnitId(GUN), UnitId(FOE)); 3];
    make_counters(&mut state, &mut frame);
    let foe = of(&state, FOE);
    assert_eq!(foe.hp, whole(1_500 - 110));
    assert_eq!(foe.armour_lost, whole(5));
}

/// A Scout of player 1, who has Evasion, and a gun of `kind` of player 0,
/// who holds `card`; the next value of the generator is a dodge.
fn dodging(kind: UnitKind, card: Card) -> BattleState {
    let mut state = duel(kind, &[card], Vec::new());
    state.units[1] = unit(FOE, UnitKind::Scout, point(550, 500));
    give_techs(&mut state, 1, UnitKind::Scout, &[Tech::Evasion]);
    // The third value of seed 1 is one (example 12).
    state.rng = Rng::from_seed(1);
    state.rng.next_u64();
    state.rng.next_u64();
    state
}

/// The gun's instant shot at the first enemy.
fn snipe(state: &mut BattleState) {
    let (sniper, foe) = (of(state, GUN), of(state, FOE));
    let mut frame = frame_of(state);
    shoot_instantly(state, &mut frame, &sniper, &foe, whole(100));
}

#[test]
fn section_8_5_a_dodged_shot_gives_nothing() {
    let mut state = dodging(UnitKind::Striker, Card::CryoRounds);
    let before = of(&state, FOE);
    shoot(&mut state);
    assert_eq!(of(&state, FOE), before);

    let mut state = dodging(UnitKind::Sniper, Card::HuntersMark);
    snipe(&mut state);
    assert_eq!(of(&state, FOE), before);
    // The next value is no dodge, and the shot marks.
    snipe(&mut state);
    assert_eq!(of(&state, FOE).mark_ticks, 150);
}

#[test]
fn section_8_5_an_absorbed_instant_shot_gives_nothing() {
    let mut state = duel(UnitKind::Sniper, &[Card::HuntersMark], Vec::new());
    state.units[1] = Unit {
        barrier_hp: whole(3_500),
        ..unit(FOE, UnitKind::Shield, point(700, 500))
    };
    snipe(&mut state);
    assert_eq!(of(&state, FOE).barrier_hp, whole(3_400));
    assert!(!of(&state, FOE).is_marked());
}

#[test]
fn p68_1_a_flak_burst_sets_nothing_burning() {
    let mut state = duel(UnitKind::Interceptor, &[Card::ScorchFlak], Vec::new());
    give_techs(&mut state, 0, UnitKind::Interceptor, &[Tech::FlakBurst]);
    state.projectiles.push(rocket(1, FOE, point(550, 510)));
    let mut frame = frame_of(&state);
    intercept_rockets(&mut state, &mut frame);
    // The rocket's 450 less 60, and no burn.
    assert_eq!(lost(&state), whole(390));
    assert_eq!(of(&state, FOE).burn_ticks, 0);
}

#[test]
fn section_8_5_a_dodged_blow_gives_nothing_and_counts_for_shock_hammer() {
    let mut state = duel(UnitKind::Bruiser, &[Card::ShockHammer], Vec::new());
    // A shrouded Scout dodges what is aimed at it next (R21.8).
    state.units[1] = Unit {
        shrouded: true,
        ..unit(FOE, UnitKind::Scout, point(550, 500))
    };
    // The attack that makes the count 2 is the one that would freeze.
    state.units[0].blows = 1;
    let hp = of(&state, FOE).hp;
    strike(&mut state);
    let scout = of(&state, FOE);
    assert_eq!((scout.hp, scout.frozen_ticks), (hp, 0));
    assert_eq!(of(&state, GUN).blows, 2);
}

#[test]
fn r21_2_the_mark_and_the_armour_lost_come_before_last_stand_and_the_shield() {
    let mut state = duel(UnitKind::Striker, &[], Vec::new());
    give_cards(&mut state, 1, &[Card::LastStand]);
    let foe = &mut state.units[1];
    // Under 2/5 of 2,200, which is 880.
    foe.hp = whole(600);
    foe.shield_hp = whole(100);
    foe.armour_lost = whole(20);
    foe.mark_ticks = 50;
    foe.mark_pct = 20;
    shoot(&mut state);
    // 210 x 120/100 = 252, less 60 - 20 = 212, x 13/20 = 137.8; the shield
    // takes 100 of it and the HP 37.8. In raw values 212 is 13,893,632,
    // x 13/20 = 9,030,860.8, cut to 9,030,860 (R6.10); less the shield's
    // 6,553,600 that is 2,477,260, and 600 is 39,321,600.
    let foe = of(&state, FOE);
    assert_eq!(
        (foe.shield_hp, foe.hp),
        (Fx::ZERO, Fx::from_raw(39_321_600 - 2_477_260))
    );
}

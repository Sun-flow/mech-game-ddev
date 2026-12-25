//! The grounds of cards (AC123): Toxic Swarm, Toxic Pulse, Toxic Canisters
//! and Incendiary Shells, against values worked by hand from R20.29 and
//! R20.30.

use super::*;
use crate::attack::{count_down_timers, create_projectile, intercept_rockets, make_attacks};
use crate::data::Tech;
use crate::num::{Fx, Slot, TeamId, UnitId};
use crate::projectile::{fly_projectiles, process_kill_effects};
use crate::state::{Death, TickFrame, step};
use crate::testing::{
    SLOT_1, battle, frame_of, give_cards, give_techs, of, point, raw_of, unit, wall, whole,
};

/// The unit of player 0 that shoots, dies or stands on its own ground.
const GUN: u32 = 1;
/// The first unit of player 1.
const FOE: u32 = SLOT_1 | 1;
const FOE_2: u32 = SLOT_1 | 2;

/// A gun of `kind` of player 0, who holds `cards`, at (300, 500), with
/// `more` units.
fn scene(kind: UnitKind, cards: &[Card], more: Vec<Unit>) -> BattleState {
    let mut units = vec![unit(GUN, kind, point(300, 500))];
    units.extend(more);
    let mut state = battle(Vec::new(), units);
    give_cards(&mut state, 0, cards);
    state
}

/// A toxic ground of the gun of player 0 at (600, 500) that lies.
fn toxic(radius: i32, ticks_left: u16) -> Ground {
    Ground {
        team: TeamId(0),
        attacker: UnitId(GUN),
        pos: point(600, 500),
        radius: whole(radius),
        delay: 0,
        ticks_left,
        burns: false,
        freezes: false,
        toxic: true,
        slows: false,
        acid: false,
    }
}

/// The gun shoots at `at`, and the shot flies until it is gone. Returns
/// after the step 7 that ended it.
fn shoot_at(state: &mut BattleState, at: Vec2) {
    let gun = of(state, GUN);
    let damage = state.stats_of(&gun).damage;
    let mut frame = frame_of(state);
    create_projectile(state, &mut frame, UnitId(GUN), at, damage);
    while !state.projectiles.is_empty() {
        fly_projectiles(state, &mut frame);
    }
}

/// Step 4, `ticks` times.
fn stand(state: &mut BattleState, ticks: u32) {
    for _ in 0..ticks {
        let mut frame = frame_of(state);
        count_down_timers(state, &mut frame);
    }
}

/// (`poison_stacks`, `poison_ticks`, `poison_by`).
fn poison(state: &BattleState, id: u32) -> (u8, u16, u32) {
    let unit = of(state, id);
    (unit.poison_stacks, unit.poison_ticks, unit.poison_by.0)
}

// ---- Standing on toxic ground (R20.29) ----

#[test]
fn r20_29_a_stack_comes_with_every_30th_tick_on_toxic_ground() {
    let mut state = scene(
        UnitKind::Echo,
        &[],
        vec![unit(FOE, UnitKind::Sentinel, point(600, 500))],
    );
    state.grounds.push(toxic(25, 300));
    stand(&mut state, 29);
    assert_eq!(of(&state, FOE).toxic_stand, 29);
    assert_eq!(poison(&state, FOE), (0, 0, 0));
    stand(&mut state, 1);
    assert_eq!(of(&state, FOE).toxic_stand, 0);
    // Its time first falls in the next tick.
    assert_eq!(poison(&state, FOE), (1, 120, GUN));
    stand(&mut state, 30);
    // Two parts of one stack: 2 x 22.
    assert_eq!(poison(&state, FOE), (2, 120, GUN));
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 44));
    // It does not slow.
    assert_eq!(of(&state, FOE).slow_ticks, 0);
    // Off the ground the count starts again.
    stand(&mut state, 10);
    assert_eq!(of(&state, FOE).toxic_stand, 10);
    state.units[1].pos = point(626, 500);
    stand(&mut state, 1);
    assert_eq!(of(&state, FOE).toxic_stand, 0);
}

#[test]
fn r20_29_two_toxic_grounds_are_one_and_the_first_has_the_credit() {
    let mut state = scene(
        UnitKind::Echo,
        &[],
        vec![
            unit(2, UnitKind::Echo, point(300, 700)),
            unit(FOE, UnitKind::Sentinel, point(600, 500)),
        ],
    );
    state.grounds.push(Ground {
        attacker: UnitId(2),
        ..toxic(25, 300)
    });
    state.grounds.push(toxic(25, 300));
    stand(&mut state, 30);
    assert_eq!(poison(&state, FOE), (1, 120, 2));
}

#[test]
fn r20_29_no_toxic_ground_holds_an_intangible_unit() {
    let mut state = scene(
        UnitKind::Echo,
        &[],
        vec![Unit {
            intangible_ticks: 5,
            toxic_stand: 20,
            ..unit(FOE, UnitKind::Berserker, point(600, 500))
        }],
    );
    state.grounds.push(toxic(25, 300));
    stand(&mut state, 1);
    assert_eq!(of(&state, FOE).toxic_stand, 0);
}

#[test]
fn r20_29_a_toxic_ground_poisons_its_own_side_without_credit() {
    let mut state = scene(
        UnitKind::Echo,
        &[],
        vec![
            unit(2, UnitKind::Striker, point(600, 500)),
            unit(FOE, UnitKind::Striker, point(610, 500)),
        ],
    );
    state.grounds.push(toxic(25, 300));
    stand(&mut state, 30);
    assert_eq!(poison(&state, 2), (1, 120, GUN));
    assert_eq!(poison(&state, FOE), (1, 120, GUN));
    stand(&mut state, 15);
    // 1/100 of 600 each; only the enemy's counts for the gun.
    assert_eq!(of(&state, 2).hp, whole(594));
    assert_eq!(of(&state, FOE).hp, whole(594));
    assert!(of(&state, 2).damagers.is_empty());
    assert_eq!(of(&state, FOE).damagers, [UnitId(GUN)]);
    assert_eq!(of(&state, GUN).damage_dealt, raw_of(6));
}

#[test]
fn r17_21_the_poison_of_ones_own_side_gives_no_credit() {
    // A Striker of the gun's own side, poisoned to death by a stack of the
    // gun's: 600 HP, five stacks remove 30 each 15 ticks.
    let friend = Unit {
        hp: whole(30),
        poison_stacks: 5,
        poison_ticks: 16,
        poison_by: UnitId(GUN),
        ..unit(2, UnitKind::Striker, point(600, 500))
    };
    let mut state = scene(UnitKind::Echo, &[], vec![friend.clone()]);
    stand(&mut state, 1);
    let struck = of(&state, 2);
    assert!(!struck.alive);
    assert_eq!(struck.damage_soaked, raw_of(30));
    assert!(struck.damagers.is_empty());
    let gun = of(&state, GUN);
    assert_eq!((gun.damage_dealt, gun.kills, gun.xp_earned), (0, 0, 0));

    // The same unit on the other side gives all of it: 1/2 of 720 XP for
    // one of a pack of two Strikers.
    let foe = Unit {
        id: UnitId(FOE),
        owner: Slot(1),
        team: TeamId(1),
        ..friend
    };
    let mut state = scene(UnitKind::Echo, &[], vec![foe]);
    stand(&mut state, 1);
    let gun = of(&state, GUN);
    assert_eq!((gun.damage_dealt, gun.kills), (raw_of(30), 1));
    assert!(gun.xp_earned > 0);
}

// ---- Toxic Swarm ----

#[test]
fn ac123_a_dead_chaff_of_toxic_swarm_leaves_a_pool_for_300_ticks() {
    let dead = Unit {
        alive: false,
        hp: Fx::ZERO,
        ..unit(GUN, UnitKind::Chaff, point(600, 500))
    };
    let death = Death {
        victim: UnitId(GUN),
        killer: UnitId(FOE),
        fall: false,
        max_hp: Fx::from_int(110),
    };
    let left = |cards: &[Card], dead: Unit| {
        let mut state = battle(
            Vec::new(),
            vec![dead, unit(FOE, UnitKind::Sentinel, point(610, 500))],
        );
        give_cards(&mut state, 0, cards);
        let mut frame = frame_of(&state);
        frame.deaths.push(death);
        process_kill_effects(&mut state, &mut frame);
        state
    };
    let mut state = left(&[Card::ToxicSwarm], dead.clone());
    assert_eq!(state.grounds, [toxic(10, 300)]);
    // It is seen by step 4 of exactly 300 ticks: ten stacks' worth of
    // standing for a Sentinel at its very edge.
    let mut stacks = 0;
    let mut seen = 0;
    for _ in 0..400 {
        let before = of(&state, FOE).poison_ticks;
        let mut frame: TickFrame = frame_of(&state);
        count_down_timers(&mut state, &mut frame);
        seen += u32::from(!state.grounds.is_empty());
        stacks += u32::from(of(&state, FOE).poison_ticks > before);
        fly_projectiles(&mut state, &mut frame);
    }
    assert_eq!((seen, stacks), (300, 10));
    // Without the card, and for a unit that is no Chaff, nothing is left.
    assert!(left(&[], dead.clone()).grounds.is_empty());
    let striker = Unit {
        kind: UnitKind::Striker,
        ..dead
    };
    assert!(left(&[Card::ToxicSwarm], striker).grounds.is_empty());
}

#[test]
fn r20_29_a_spawned_chaff_leaves_a_pool_too() {
    let spawned = UnitId::spawned(Slot(0), 1);
    let mut state = battle(
        Vec::new(),
        vec![
            Unit {
                alive: false,
                hp: Fx::ZERO,
                ..unit(spawned.0, UnitKind::Chaff, point(600, 500))
            },
            unit(FOE, UnitKind::Sentinel, point(610, 500)),
        ],
    );
    give_cards(&mut state, 0, &[Card::ToxicSwarm]);
    let mut frame = frame_of(&state);
    frame.deaths.push(Death {
        victim: spawned,
        killer: UnitId(FOE),
        fall: false,
        max_hp: Fx::from_int(110),
    });
    process_kill_effects(&mut state, &mut frame);
    let pool = Ground {
        attacker: spawned,
        ..toxic(10, 300)
    };
    assert_eq!(state.grounds, [pool]);
}

#[test]
fn r20_29_a_whole_tick_with_a_dying_chaff_leaves_the_pool_where_it_died() {
    // Poison takes the Chaff's last HP in step 4 of the tick.
    let mut state = battle(
        Vec::new(),
        vec![
            Unit {
                hp: whole(1),
                poison_stacks: 1,
                poison_ticks: 1,
                poison_by: UnitId(FOE),
                ..unit(GUN, UnitKind::Chaff, point(600, 500))
            },
            unit(FOE, UnitKind::Sentinel, point(900, 500)),
        ],
    );
    give_cards(&mut state, 0, &[Card::ToxicSwarm]);
    crate::field::build_fields(&mut state);
    step(&mut state, &mut TickFrame::default());
    let chaff = of(&state, GUN);
    assert!(!chaff.alive);
    assert_eq!(state.grounds.len(), 1);
    assert_eq!(state.grounds[0].pos, chaff.pos);
    assert_eq!(state.grounds[0].ticks_left, 300);
}

// ---- Toxic Pulse ----

#[test]
fn ac123_a_pulse_of_toxic_pulse_poisons_its_splash_and_leaves_a_pool_for_90_ticks() {
    let foes = vec![
        unit(FOE, UnitKind::Sentinel, point(400, 500)),
        // Within 25 of where the pulse meets the first.
        unit(FOE_2, UnitKind::Sentinel, point(390, 518)),
        unit(SLOT_1 | 3, UnitKind::Sentinel, point(400, 560)),
    ];
    let mut state = scene(UnitKind::Echo, &[Card::ToxicPulse], foes);
    // Aftershock's blast is to give neither poison nor ground.
    give_techs(&mut state, 0, UnitKind::Echo, &[Tech::Aftershock]);
    shoot_at(&mut state, point(400, 500));
    assert_eq!(poison(&state, FOE), (1, 120, GUN));
    assert_eq!(poison(&state, FOE_2), (1, 120, GUN));
    assert_eq!(poison(&state, SLOT_1 | 3), (0, 0, 0));
    assert_eq!(state.grounds.len(), 1);
    let ground = state.grounds[0];
    // The end of step 7 has lowered its delay: it lies from the next tick,
    // for its full time.
    assert_eq!((ground.delay, ground.ticks_left), (0, 90));
    assert_eq!(ground.radius, whole(25));
    assert!(ground.toxic && !ground.burns && !ground.freezes && !ground.slows);
    assert_eq!((ground.team, ground.attacker), (TeamId(0), UnitId(GUN)));

    // The blast 30 ticks on damages and gives nothing more.
    let hp = of(&state, FOE).hp;
    let mut frame = frame_of(&state);
    for _ in 0..30 {
        fly_projectiles(&mut state, &mut frame);
    }
    assert!(of(&state, FOE).hp < hp);
    assert_eq!(poison(&state, FOE), (1, 120, GUN));
    assert_eq!(state.grounds.len(), 1);
}

#[test]
fn r20_29_a_pulse_that_ends_without_a_hit_leaves_a_pool_too() {
    let mut state = scene(
        UnitKind::Echo,
        &[Card::ToxicPulse],
        // Beside the end of the flight, 110 from the Echo, and not on its
        // way.
        vec![unit(FOE, UnitKind::Sentinel, point(410, 524))],
    );
    shoot_at(&mut state, point(400, 500));
    assert_eq!(poison(&state, FOE), (1, 120, GUN));
    assert_eq!(state.grounds.len(), 1);
    // 100 x 11/10 from the Echo, a raw step or two short of it.
    let short = point(410, 500).x - state.grounds[0].pos.x;
    assert!(short >= Fx::ZERO && short < Fx::from_raw(100));
}

// ---- Toxic Canisters ----

#[test]
fn ac123_the_ground_of_toxic_canisters_is_toxic_beside_its_techs() {
    for (cards, toxic) in [(vec![Card::ToxicCanisters], true), (Vec::new(), false)] {
        let mut state = scene(
            UnitKind::Seeder,
            &cards,
            vec![unit(FOE, UnitKind::Sentinel, point(400, 500))],
        );
        give_techs(&mut state, 0, UnitKind::Seeder, &[Tech::CryoCanisters]);
        let mut frame = frame_of(&state);
        make_attacks(&mut state, &mut frame);
        let ground = state.grounds[0];
        assert_eq!(ground.toxic, toxic);
        assert!(ground.slows && ground.freezes && !ground.burns);
    }
}

// ---- Incendiary Shells ----

/// (`burn_ticks`, `burn_by`).
fn burn(state: &BattleState, id: u32) -> (u16, u32) {
    let unit = of(state, id);
    (unit.burn_ticks, unit.burn_by.0)
}

#[test]
fn ac123_a_shell_of_incendiary_shells_leaves_burning_ground_for_120_ticks() {
    let mut state = scene(
        UnitKind::Artillery,
        &[Card::IncendiaryShells],
        vec![unit(FOE, UnitKind::Sentinel, point(500, 500))],
    );
    shoot_at(&mut state, point(500, 500));
    let ground = state.grounds[0];
    assert_eq!((ground.delay, ground.ticks_left), (0, 120));
    assert_eq!(ground.radius, whole(45));
    assert!(ground.burns && !ground.toxic && !ground.freezes && !ground.slows);
    // 450 - 60 from the shell, which sets it burning too.
    let hp = of(&state, FOE).hp;
    assert_eq!(hp, whole(2_200 - 390));
    assert_eq!(burn(&state, FOE), (90, GUN));
    // The ground lies for 120 ticks and is gone after them.
    let mut tick = || {
        let mut frame = frame_of(&state);
        count_down_timers(&mut state, &mut frame);
        fly_projectiles(&mut state, &mut frame);
        (state.grounds.len(), of(&state, FOE).hp)
    };
    for _ in 0..119 {
        assert_eq!(tick().0, 1);
    }
    assert_eq!(tick().0, 0);
    for _ in 0..30 {
        tick();
    }
    // The fire eight times 20 in its 120 ticks, and the burn six times 30:
    // 160 + 180.
    assert_eq!(of(&state, FOE).hp, hp - whole(340));
    assert_eq!(of(&state, GUN).damage_dealt, raw_of(390 + 340));
    assert_eq!(of(&state, FOE).slow_ticks, 0);
    assert!(state.grounds.is_empty());
}

/// An Artillery of player 0, who holds `cards`, whose shell hits a Sentinel
/// at (500, 500); beside it a Sentinel and a Chaff in the splash of 45, and
/// a Sentinel out of it.
fn shelled(cards: &[Card]) -> BattleState {
    let mut state = scene(
        UnitKind::Artillery,
        cards,
        vec![
            unit(FOE, UnitKind::Sentinel, point(500, 500)),
            // 30 beside the shell's way, and within 45 of any point of the
            // first's disc on that way: at most the root of 25 x 25 + 30 x
            // 30, 39.1.
            unit(FOE_2, UnitKind::Sentinel, point(490, 530)),
            unit(SLOT_1 | 3, UnitKind::Sentinel, point(500, 600)),
            unit(SLOT_1 | 4, UnitKind::Chaff, point(490, 470)),
        ],
    );
    shoot_at(&mut state, point(500, 500));
    state
}

#[test]
fn r20_30_incendiary_shells_set_burning_what_the_hit_and_the_splash_damage_without_a_roll() {
    let unrolled = battle(Vec::new(), Vec::new()).rng;
    let state = shelled(&[Card::IncendiaryShells]);
    // The hit and the splash: 450 - 60 each, and burning for 90 ticks by the
    // Artillery.
    for foe in [FOE, FOE_2] {
        assert_eq!(of(&state, foe).hp, whole(2_200 - 390), "{foe}");
        assert_eq!(burn(&state, foe), (90, GUN), "{foe}");
    }
    // A unit the splash did not damage does not burn.
    assert_eq!(of(&state, SLOT_1 | 3).hp, whole(2_200));
    assert_eq!(burn(&state, SLOT_1 | 3), (0, UnitId::NONE.0));
    // Nor one it killed (R21.1): a Chaff has 110 HP.
    assert!(!of(&state, SLOT_1 | 4).alive);
    assert_eq!(burn(&state, SLOT_1 | 4), (0, UnitId::NONE.0));
    // No roll was drawn.
    assert_eq!(state.rng, unrolled);
    assert_eq!(state.grounds.len(), 1);
    assert_eq!(state.grounds[0].ticks_left, 120);

    // Without the card the same shell does the same damage, and nothing
    // burns and no ground lies.
    let state = shelled(&[]);
    for foe in [FOE, FOE_2] {
        assert_eq!(of(&state, foe).hp, whole(2_200 - 390), "{foe}");
        assert_eq!(burn(&state, foe), (0, UnitId::NONE.0), "{foe}");
    }
    assert!(state.grounds.is_empty());
    assert_eq!(state.rng, unrolled);
}

#[test]
fn r20_30_the_burst_of_a_shell_that_ends_without_a_hit_sets_burning_what_it_damages() {
    let unrolled = battle(Vec::new(), Vec::new()).rng;
    let burst = |cards: &[Card]| {
        let mut state = scene(
            UnitKind::Artillery,
            cards,
            vec![
                // The shell flies 200 x 11/10 = 220, to (520, 500). 24 beside
                // its way, which a Sentinel's radius of 20 does not reach,
                // and the root of 10 x 10 + 24 x 24 = 26 from its end.
                unit(FOE, UnitKind::Sentinel, point(530, 524)),
                // 100 from its end, outside the splash radius of 45.
                unit(FOE_2, UnitKind::Sentinel, point(520, 600)),
            ],
        );
        shoot_at(&mut state, point(500, 500));
        state
    };
    let state = burst(&[Card::IncendiaryShells]);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 390));
    assert_eq!(burn(&state, FOE), (90, GUN));
    assert_eq!(of(&state, FOE_2).hp, whole(2_200));
    assert_eq!(burn(&state, FOE_2), (0, UnitId::NONE.0));
    assert_eq!(state.rng, unrolled);
    // The ground lies where the flight ended, a raw step or two short of
    // (520, 500).
    assert_eq!(state.grounds.len(), 1);
    let ground = state.grounds[0];
    assert!(ground.burns);
    assert_eq!((ground.delay, ground.ticks_left), (0, 120));
    let short = point(520, 500).x - ground.pos.x;
    assert!(short >= Fx::ZERO && short < Fx::from_raw(100));
    assert_eq!(ground.pos.y, whole(500));

    // Without the card the burst damages and neither happens.
    let state = burst(&[]);
    assert_eq!(of(&state, FOE).hp, whole(2_200 - 390));
    assert_eq!(burn(&state, FOE), (0, UnitId::NONE.0));
    assert!(state.grounds.is_empty());
}

#[test]
fn r20_30_a_shell_that_is_absorbed_leaves_no_ground() {
    let shield = Unit {
        barrier_hp: whole(3_500),
        ..unit(FOE, UnitKind::Shield, point(500, 500))
    };
    let mut state = scene(UnitKind::Artillery, &[Card::IncendiaryShells], vec![shield]);
    shoot_at(&mut state, point(500, 500));
    assert!(state.grounds.is_empty());
}

#[test]
fn r20_30_a_shell_that_is_shot_down_or_meets_a_wall_leaves_no_ground() {
    let sentinel = unit(FOE, UnitKind::Sentinel, point(500, 500));
    let mut walled = scene(
        UnitKind::Artillery,
        &[Card::IncendiaryShells],
        vec![sentinel.clone()],
    );
    walled.walls.push(wall(point(400, 500), 10, 40));
    shoot_at(&mut walled, point(500, 500));
    assert_eq!(of(&walled, FOE).hp, whole(2_200));
    assert!(walled.grounds.is_empty());

    let mut guarded = scene(
        UnitKind::Artillery,
        &[Card::IncendiaryShells],
        vec![
            sentinel,
            unit(FOE_2, UnitKind::Interceptor, point(310, 500)),
        ],
    );
    let mut frame = frame_of(&guarded);
    create_projectile(
        &mut guarded,
        &mut frame,
        UnitId(GUN),
        point(500, 500),
        whole(450),
    );
    intercept_rockets(&mut guarded, &mut frame);
    assert!(guarded.projectiles.is_empty());
    fly_projectiles(&mut guarded, &mut frame);
    assert!(guarded.grounds.is_empty());
}

#[test]
fn r20_30_a_shell_that_ends_without_a_hit_leaves_burning_ground() {
    let mut state = scene(UnitKind::Artillery, &[Card::IncendiaryShells], Vec::new());
    shoot_at(&mut state, point(500, 500));
    assert_eq!(state.grounds.len(), 1);
    assert!(state.grounds[0].burns);
}

#[test]
fn a_pulse_and_a_shell_leave_no_ground_without_their_own_card() {
    for (kind, card) in [
        (UnitKind::Echo, Card::IncendiaryShells),
        (UnitKind::Artillery, Card::ToxicPulse),
    ] {
        let mut state = scene(
            kind,
            &[card],
            vec![unit(FOE, UnitKind::Sentinel, point(500, 500))],
        );
        shoot_at(&mut state, point(500, 500));
        assert!(state.grounds.is_empty(), "{kind:?}");
        assert_eq!(poison(&state, FOE), (0, 0, 0));
    }
}

//! AC142: what a dead spawn does (SPECS.md rule R8.10, effects 6 and 7):
//! the explosion and the acid of Acidic Retort (R21.17), and the healing of
//! Healing Spawns (R21.18).

use crate::attack::{Blow, count_down_timers, deal_damage};
use crate::data::{Card, Tech, UnitKind};
use crate::field::build_fields;
use crate::ground::mark_units_on_grounds;
use crate::num::{Fx, PackId, TeamId, UnitId, Vec2};
use crate::projectile::process_kill_effects;
use crate::state::{
    BattleEvent, BattleState, Death, Ground, LevelledStats, TickFrame, Unit,
    effective_stats_at_level, step,
};
use crate::testing::{
    SLOT_1, at, battle, battle_of, count_spawns, frame_of, give_cards, give_techs, of, point,
    raw_of, unit, unit_on_team, whole,
};

/// The Summoner of player 0, far from everything; its pack is 7.
const SUMMONER: u32 = 1;
const PACK: u32 = 7;
/// Another unit of player 0.
const ALLY: u32 = 2;
/// The spawns of player 0; the first is the one that dies, at [`PLACE`].
const SPAWN: u32 = 0x0080_0001;
const PLACE: (i32, i32) = (500, 500);
/// The first units of player 1.
const FOE: u32 = SLOT_1 | 1;
const FOE_2: u32 = SLOT_1 | 2;
/// The first unit spawned for player 1.
const FOE_SPAWN: u32 = SLOT_1 | SPAWN;

/// `x` to the right of [`PLACE`].
fn beside(x: i32) -> Vec2 {
    point(PLACE.0 + x, PLACE.1)
}

/// A Thrall of the pack 7 with the spawn ID `id`.
fn thrall(id: u32, pos: Vec2) -> Unit {
    Unit {
        pack_id: PackId(PACK),
        ..unit(id, UnitKind::Thrall, pos)
    }
}

/// A Necromancy copy of `kind` with the spawn ID `id`, of the pack 7.
fn copy(id: u32, kind: UnitKind, pos: Vec2) -> Unit {
    Unit {
        kind,
        copied: true,
        pack_id: PackId(PACK),
        ..unit(id, kind, pos)
    }
}

/// Player 0 with a Summoner far away, whose techs are `techs`, and `units`.
fn scene(techs: &[Tech], units: Vec<Unit>) -> BattleState {
    let mut all = vec![Unit {
        pack_id: PackId(PACK),
        ..unit(SUMMONER, UnitKind::Summoner, point(100, 2_300))
    }];
    all.extend(units);
    all.sort_by_key(|unit| unit.id);
    let mut state = battle(Vec::new(), all);
    give_techs(&mut state, 0, UnitKind::Summoner, techs);
    count_spawns(&mut state);
    state.spawn_count = [40, 40, 0, 0, 0, 0, 0, 0];
    state
}

/// Kills `victim` with a blow of `killer`'s, then runs step 8's effects.
fn kill_by(state: &mut BattleState, victim: u32, killer: u32) -> TickFrame {
    let mut frame = frame_of(state);
    let blow = Blow::new(UnitId(victim), UnitId(killer), whole(100_000), true);
    deal_damage(state, &mut frame, blow);
    process_kill_effects(state, &mut frame);
    frame
}

fn hp_of(state: &BattleState, id: u32) -> Fx {
    of(state, id).hp
}

/// The acid that a dead spawn of player 0 leaves at `pos`.
fn acid_at(pos: Vec2) -> Ground {
    Ground {
        team: TeamId(0),
        attacker: UnitId(SPAWN),
        pos,
        radius: whole(60),
        delay: 0,
        ticks_left: 180,
        burns: false,
        freezes: false,
        toxic: false,
        slows: false,
        acid: true,
    }
}

/// Step 4 of one tick with the grounds that lie.
fn timers(state: &mut BattleState) {
    let mut frame = frame_of(state);
    mark_units_on_grounds(state, &mut frame);
    count_down_timers(state, &mut frame);
}

// ---- The explosion ----

/// AC142: a Thrall, and a copied Sentinel, that dies with Acidic Retort
/// deals 100 less armour to each enemy within 60, in ID order, and leaves
/// acid of radius 60 for 180 ticks. An enemy at 61 and an ally take nothing.
#[test]
fn ac142_a_dead_spawn_explodes_for_100_within_60_and_leaves_acid() {
    for dying in [
        thrall(SPAWN, beside(0)),
        copy(SPAWN, UnitKind::Sentinel, beside(0)),
    ] {
        let kind = dying.kind;
        let units = vec![
            unit(ALLY, UnitKind::Striker, beside(20)),
            dying,
            unit(FOE, UnitKind::Striker, beside(60)),
            unit(FOE_2, UnitKind::Sentinel, beside(-40)),
            unit(SLOT_1 | 3, UnitKind::Striker, beside(61)),
        ];
        let mut state = scene(&[Tech::AcidicRetort], units);
        let frame = kill_by(&mut state, SPAWN, FOE);

        assert_eq!(hp_of(&state, FOE), whole(500), "{kind:?}");
        // 100 less the Sentinel's armour of 60.
        assert_eq!(hp_of(&state, FOE_2), whole(2_200 - 40));
        assert_eq!(hp_of(&state, SLOT_1 | 3), whole(600));
        assert_eq!(hp_of(&state, ALLY), whole(600));
        // The damage is the dead spawn's, so its pack's (R21.13).
        assert_eq!(of(&state, SPAWN).damage_dealt, raw_of(140));
        let splash = BattleEvent::Splash {
            pos: beside(0),
            radius: whole(60),
        };
        let hits = [(FOE, 100), (FOE_2, 40)].map(|(victim, removed)| BattleEvent::Hit {
            victim: UnitId(victim),
            attacker: UnitId(SPAWN),
            removed: whole(removed),
            pos: of(&state, victim).pos,
        });
        assert_eq!(frame.events[2..], [splash, hits[0], hits[1]]);
        assert_eq!(state.grounds, [acid_at(beside(0))]);
        // The acid takes nothing by itself and is first seen by step 4 of
        // the next tick.
        assert!(state.units.iter().all(|unit| unit.acid_ticks == 0));
    }
}

/// R8.10: neither a placed unit, nor a Chaff of Scavenge or Chaff Bay, nor a
/// spawn of another player's explodes, and the tech is the Summoner's.
#[test]
fn r8_10_only_a_spawn_of_the_techs_owner_explodes() {
    let both = [Tech::AcidicRetort, Tech::HealingSpawns];
    let others = || {
        vec![
            unit(ALLY, UnitKind::Striker, beside(10)),
            unit(SPAWN, UnitKind::Chaff, beside(0)),
            unit(FOE, UnitKind::Striker, beside(30)),
            unit(FOE_SPAWN, UnitKind::Thrall, beside(0)),
        ]
    };
    for (victim, killer) in [(ALLY, FOE), (SPAWN, FOE), (FOE_SPAWN, SUMMONER)] {
        let mut state = scene(&both, others());
        kill_by(&mut state, victim, killer);
        assert!(state.grounds.is_empty(), "{victim:#x}");
        assert_eq!(hp_of(&state, FOE), whole(600));
        if victim != ALLY {
            assert_eq!(hp_of(&state, ALLY), whole(600));
        }
    }

    // Without the techs a Thrall leaves nothing.
    let units = vec![
        thrall(SPAWN, beside(0)),
        unit(FOE, UnitKind::Striker, beside(30)),
    ];
    let mut state = scene(&[Tech::SoulLink], units);
    kill_by(&mut state, SPAWN, FOE);
    assert!(state.grounds.is_empty());
    assert_eq!(hp_of(&state, FOE), whole(600));
}

/// R17.7: the 100 is a flat amount: a level 3 Thrall explodes for 100.
#[test]
fn r17_7_the_100_does_not_change_with_the_level() {
    let mut level_3 = thrall(SPAWN, beside(0));
    level_3.level = 3;
    let foe = unit(FOE, UnitKind::Striker, beside(30));
    let mut state = scene(&[Tech::AcidicRetort], vec![level_3, foe]);
    kill_by(&mut state, SPAWN, FOE);
    assert_eq!(hp_of(&state, FOE), whole(500));
}

/// R21.2: the explosion does not strike: a Berserker with Retribution makes
/// no counterattack to it.
#[test]
fn r21_2_the_explosion_does_not_strike() {
    let units = vec![
        thrall(SPAWN, beside(0)),
        unit(FOE, UnitKind::Berserker, beside(30)),
    ];
    let mut state = scene(&[Tech::AcidicRetort], units);
    give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::Retribution]);
    let frame = kill_by(&mut state, SPAWN, FOE);
    // The Berserker's own armour is 0.
    let armour = state.stats_of(&of(&state, FOE)).armour;
    assert_eq!(hp_of(&state, FOE), whole(900) + armour);
    assert!(frame.counters.is_empty());
}

/// R8.10: an explosion is not Death Throes: the unit it kills is killed as
/// by any attack, so a Berserker's own Death Throes and an enemy spawn's
/// explosion follow in the same step, and the kill is the dead spawn's.
#[test]
fn r8_10_what_an_explosion_kills_has_its_own_kill_effects() {
    // Player 0's Thrall dies; its explosion kills player 1's Thrall, whose
    // own explosion hurts player 0's Striker and leaves a second acid; and
    // it kills player 1's Berserker, whose Death Throes takes 250.
    let weak = |unit: Unit| Unit {
        hp: whole(50),
        ..unit
    };
    let units = vec![
        unit(ALLY, UnitKind::Striker, beside(70)),
        thrall(SPAWN, beside(0)),
        weak(unit(FOE, UnitKind::Berserker, beside(40))),
        weak(unit(FOE_SPAWN, UnitKind::Thrall, beside(50))),
    ];
    let mut state = scene(&[Tech::AcidicRetort], units);
    give_techs(&mut state, 1, UnitKind::Summoner, &[Tech::AcidicRetort]);
    give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
    let frame = kill_by(&mut state, SPAWN, FOE);

    let deaths: Vec<_> = frame
        .deaths
        .iter()
        .map(|death| (death.victim.0, death.killer.0, death.by_death_throes))
        .collect();
    assert_eq!(
        deaths,
        [
            (SPAWN, FOE, false),
            (FOE, SPAWN, false),
            (FOE_SPAWN, SPAWN, false)
        ]
    );
    assert_eq!(of(&state, SPAWN).kills, 2);
    assert_eq!(hp_of(&state, ALLY), whole(600 - 250 - 100));
    let acids: Vec<_> = state
        .grounds
        .iter()
        .map(|ground| (ground.team, ground.attacker, ground.pos, ground.acid))
        .collect();
    assert_eq!(
        acids,
        [
            (TeamId(0), UnitId(SPAWN), beside(0), true),
            (TeamId(1), UnitId(FOE_SPAWN), beside(50), true)
        ]
    );
}

/// R8.10: whatever killed the spawn, Death Throes included.
#[test]
fn r8_10_a_spawn_killed_by_death_throes_explodes() {
    let units = vec![
        thrall(SPAWN, beside(0)),
        unit(FOE, UnitKind::Berserker, beside(40)),
        unit(FOE_2, UnitKind::Striker, beside(-30)),
    ];
    let mut state = scene(&[Tech::AcidicRetort], units);
    give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::DeathThroes]);
    let index = at(&state, SPAWN);
    state.units[index].hp = whole(200);
    let frame = kill_by(&mut state, FOE, SUMMONER);
    assert!(frame.deaths[1].by_death_throes);
    assert_eq!(frame.deaths[1].victim, UnitId(SPAWN));
    assert_eq!(hp_of(&state, FOE_2), whole(500));
    assert_eq!(state.grounds, [acid_at(beside(0))]);
}

/// R8.10 and P77.2: a unit that Necromancy raises in this step is hit by the
/// explosions of the deaths after it.
#[test]
fn r8_10_an_explosion_reaches_a_copy_made_earlier_in_the_step() {
    let mut theirs = unit(FOE_2, UnitKind::Summoner, beside(100));
    theirs.essence = 15;
    let units = vec![
        unit(ALLY, UnitKind::Striker, beside(20)),
        thrall(SPAWN, beside(0)),
        unit(FOE, UnitKind::Striker, point(1_400, 100)),
        theirs,
    ];
    let mut state = scene(&[Tech::AcidicRetort], units);
    give_techs(&mut state, 1, UnitKind::Summoner, &[Tech::Necromancy]);
    let mut frame = frame_of(&state);
    // The Striker dies and is copied for player 1; then the Thrall's
    // explosion hits the copy.
    for victim in [ALLY, SPAWN] {
        let blow = Blow::new(UnitId(victim), UnitId(FOE), whole(100_000), true);
        deal_damage(&mut state, &mut frame, blow);
    }
    process_kill_effects(&mut state, &mut frame);
    let copy = of(&state, SLOT_1 | (0x0080_0000 + 41));
    assert_eq!((copy.kind, copy.copied), (UnitKind::Striker, true));
    assert_eq!(copy.hp, whole(500));
}

/// R8.10: the explosion comes before Necromancy for the same death: the copy
/// it leaves is not hurt by it, and a Summoner that it kills gathers nothing
/// and makes no copy.
#[test]
fn p77_2_the_explosion_comes_before_the_copy_of_the_same_death() {
    for (hp, copies) in [(1_200, 1), (100, 0)] {
        let theirs = Unit {
            essence: 15,
            hp: whole(hp),
            ..unit(FOE, UnitKind::Summoner, beside(30))
        };
        let units = vec![thrall(SPAWN, beside(0)), theirs];
        let mut state = scene(&[Tech::AcidicRetort], units);
        give_techs(&mut state, 1, UnitKind::Summoner, &[Tech::Necromancy]);
        kill_by(&mut state, SPAWN, FOE);
        assert_eq!(hp_of(&state, FOE), whole(hp - 100));
        let made: Vec<Fx> = state
            .units
            .iter()
            .filter(|unit| unit.owner.0 == 1 && unit.copied)
            .map(|unit| unit.hp)
            .collect();
        // The copy of the Thrall has its row's 600.
        assert_eq!(made, vec![whole(600); copies]);
        assert_eq!(of(&state, FOE).essence, if copies == 1 { 0 } else { 15 });
    }
}

/// R8.10: enemies and allies go by the team, not by the player: a team mate's
/// unit is healed, by the Thrall's 600, and not hurt.
#[test]
fn r8_10_a_team_mates_unit_is_healed_and_not_hurt() {
    const THIRD: u32 = (2 << 24) | 1;
    let mut state = battle_of(
        &[0, 0, 1],
        Vec::new(),
        vec![
            thrall(SPAWN, beside(0)),
            Unit {
                hp: whole(200),
                ..unit_on_team(FOE, 0, UnitKind::Sentinel, beside(30))
            },
            Unit {
                hp: whole(200),
                ..unit_on_team(THIRD, 1, UnitKind::Striker, beside(-30))
            },
        ],
    );
    let techs = [Tech::AcidicRetort, Tech::HealingSpawns];
    give_techs(&mut state, 0, UnitKind::Summoner, &techs);
    count_spawns(&mut state);
    kill_by(&mut state, SPAWN, THIRD);
    assert_eq!(hp_of(&state, FOE), whole(800));
    assert_eq!(hp_of(&state, THIRD), whole(100));
}

// ---- Acid ----

/// AC142: on the acid a unit of either side has half its armour and takes
/// 6/5 of each amount, also one that ignores armour.
#[test]
fn ac142_on_acid_a_unit_of_either_side_has_half_its_armour_and_takes_six_fifths() {
    let units = vec![
        unit(ALLY, UnitKind::Sentinel, beside(-60)),
        unit(FOE, UnitKind::Sentinel, beside(60)),
        unit(FOE_2, UnitKind::Sentinel, beside(61)),
    ];
    let mut state = scene(&[], units);
    state.grounds = vec![acid_at(beside(0))];
    timers(&mut state);
    for (id, acid_ticks, armour) in [(ALLY, 2, 30), (FOE, 2, 30), (FOE_2, 0, 60)] {
        let sentinel = of(&state, id);
        assert_eq!(sentinel.acid_ticks, acid_ticks, "{id:#x}");
        assert_eq!(sentinel.is_on_acid(), acid_ticks > 0);
        assert_eq!(state.armour_of(&sentinel), whole(armour));
        // Nothing else of a ground is on it.
        assert_eq!(sentinel.hp, whole(2_200));
        assert_eq!((sentinel.slow_ticks, sentinel.burn_ticks), (0, 0));
    }

    let mut frame = frame_of(&state);
    let mut take = |victim, amount, ignores_armour| {
        let attacker = if victim == ALLY { FOE } else { ALLY };
        let blow = Blow::new(
            UnitId(victim),
            UnitId(attacker),
            whole(amount),
            ignores_armour,
        );
        deal_damage(&mut state, &mut frame, blow)
    };
    // 200 x 6/5 = 240, less 30; ignoring armour, 240; off the acid 200 less
    // 60. The least damage of a hit holds: 20 x 6/5 = 24 is under the 30.
    for on_acid in [ALLY, FOE] {
        assert_eq!(take(on_acid, 200, false), whole(210));
        assert_eq!(take(on_acid, 200, true), whole(240));
        assert_eq!(take(on_acid, 20, false), Fx::ONE);
    }
    assert_eq!(take(FOE_2, 200, false), whole(140));
}

/// R21.17: half of what is left of the armour after Corrosive Darts and the
/// like (R20.26), never below 0.
#[test]
fn r21_17_the_half_is_of_the_armour_that_is_left() {
    let mut state = scene(&[], vec![unit(FOE, UnitKind::Sentinel, beside(0))]);
    for (lost, left) in [
        (0, whole(30)),
        (10, whole(25)),
        (60, Fx::ZERO),
        (70, Fx::ZERO),
    ] {
        let index = at(&state, FOE);
        state.units[index].acid_ticks = 1;
        state.units[index].armour_lost = whole(lost);
        assert_eq!(state.armour_of(&of(&state, FOE)), left, "{lost} lost");
    }
}

/// R21.17: two acid grounds are one; a unit that leaves is on acid for one
/// tick more; an intangible unit is not held, and its ticks run down.
#[test]
fn r21_17_acid_holds_a_unit_and_one_tick_more_and_no_intangible_one() {
    let mut state = scene(&[], vec![unit(FOE, UnitKind::Striker, beside(0))]);
    state.grounds = vec![acid_at(beside(0)), acid_at(beside(10))];
    let index = at(&state, FOE);
    for _ in 0..5 {
        timers(&mut state);
        assert_eq!(state.units[index].acid_ticks, 2);
    }
    state.units[index].pos = beside(300);
    timers(&mut state);
    assert_eq!(state.units[index].acid_ticks, 1);
    assert!(state.units[index].is_on_acid());
    timers(&mut state);
    assert!(!state.units[index].is_on_acid());
    timers(&mut state);
    assert_eq!(state.units[index].acid_ticks, 0);

    // P77.5: its intangible time ends in the third step 4, and the acid
    // holds it in that one.
    state.units[index].pos = beside(0);
    state.units[index].intangible_ticks = 3;
    let mut seen = Vec::new();
    for _ in 0..3 {
        timers(&mut state);
        seen.push(state.units[index].acid_ticks);
    }
    assert_eq!(seen, [0, 0, 2]);
}

/// AC142, in whole ticks: the acid of a spawn that dies in tick T holds a
/// unit that stands on it in the 180 ticks T + 1 to T + 180, and is gone.
#[test]
fn ac142_the_acid_lies_for_180_ticks_after_the_death() {
    // The unit on the acid is a frozen Summoner of player 1, which neither
    // moves nor attacks, and the Thrall burns to death.
    let mut dying = thrall(SPAWN, beside(0));
    dying.hp = Fx::ONE;
    dying.burn_ticks = 30;
    dying.burn_by = UnitId(FOE);
    let mut held = unit(FOE, UnitKind::Summoner, beside(40));
    held.frozen_ticks = 1_000;
    let mut state = scene(&[Tech::AcidicRetort], vec![dying, held]);
    build_fields(&mut state);

    let mut frame = frame_of(&state);
    let mut ticks_on_acid = Vec::new();
    for tick in 0..250 {
        step(&mut state, &mut frame);
        if of(&state, FOE).acid_ticks == 2 {
            ticks_on_acid.push(tick);
        }
    }
    let first = ticks_on_acid[0];
    assert_eq!(ticks_on_acid, (first..first + 180).collect::<Vec<_>>());
    assert!(!of(&state, SPAWN).alive);
    assert!(state.grounds.is_empty());
}

/// AC147 for the parts of R21.2 this package adds, with the ones around
/// them: marked, on acid, armour short and halved, all worked by hand.
#[test]
fn ac147_the_mark_then_the_acid_then_half_the_armour() {
    let mut state = scene(&[], vec![unit(FOE, UnitKind::Sentinel, beside(0))]);
    let index = at(&state, FOE);
    state.units[index].mark_ticks = 100;
    state.units[index].mark_pct = 25;
    state.units[index].acid_ticks = 2;
    state.units[index].armour_lost = whole(20);
    let mut frame = frame_of(&state);
    let mut take = |amount: Fx, ignores_armour| {
        let blow = Blow::new(UnitId(FOE), UnitId(SUMMONER), amount, ignores_armour);
        deal_damage(&mut state, &mut frame, blow)
    };
    // 200 x 5/4 = 250, x 6/5 = 300, less (60 - 20) / 2 = 20.
    assert_eq!(take(whole(200), false), whole(280));
    assert_eq!(take(whole(200), true), whole(300));
    // The mark before the acid shows in the last digit: raw 65,544 x 5/4 =
    // 81,930, x 6/5 = 98,316; the other way 78,652, then 98,315.
    assert_eq!(take(Fx::from_raw(65_544), true), Fx::from_raw(98_316));
}

// ---- Healing Spawns ----

/// AC142: with Healing Spawns each ally within 60 gains the dead Thrall's
/// 600, up to its own maximum HP (a Striker's 600, a Thrall's 600); an
/// enemy, an ally at 61 and a shield or a barrier gain nothing.
#[test]
fn ac142_a_dead_thrall_heals_each_ally_within_60_by_its_maximum_hp() {
    let hurt = |id, kind, pos, hp| Unit {
        hp: whole(hp),
        ..unit(id, kind, pos)
    };
    let mut shield = hurt(ALLY + 3, UnitKind::Shield, beside(30), 100);
    shield.barrier_hp = whole(5);
    shield.shield_hp = whole(7);
    let units = vec![
        hurt(ALLY, UnitKind::Sentinel, beside(60), 100),
        hurt(ALLY + 1, UnitKind::Striker, beside(-20), 450),
        hurt(ALLY + 2, UnitKind::Striker, beside(61), 100),
        shield,
        thrall(SPAWN, beside(0)),
        hurt(SPAWN + 1, UnitKind::Thrall, beside(10), 20),
        hurt(FOE, UnitKind::Striker, beside(20), 100),
    ];
    let mut state = scene(&[Tech::HealingSpawns], units);
    let frame = kill_by(&mut state, SPAWN, FOE);
    assert_eq!(hp_of(&state, ALLY), whole(700));
    assert_eq!(hp_of(&state, ALLY + 1), whole(600));
    assert_eq!(hp_of(&state, ALLY + 2), whole(100));
    assert_eq!(hp_of(&state, ALLY + 3), whole(700));
    assert_eq!(of(&state, ALLY + 3).barrier_hp, whole(5));
    assert_eq!(of(&state, ALLY + 3).shield_hp, whole(7));
    assert_eq!(hp_of(&state, SPAWN + 1), whole(600));
    assert_eq!(hp_of(&state, FOE), whole(100));
    assert!(!of(&state, SPAWN).alive);
    assert_eq!(hp_of(&state, SPAWN), Fx::ZERO);
    // It leaves no ground, and healing has no event.
    assert!(state.grounds.is_empty());
    assert_eq!(frame.events.len(), 2);
}

/// R8.10 (A228): a copied Sentinel heals by its own 2,200, and a level 2
/// Thrall by 1,200, whatever hurt it before.
#[test]
fn ac142_a_copy_and_a_levelled_thrall_heal_by_their_own_maximum_hp() {
    let ally = || Unit {
        hp: whole(1),
        ..unit(ALLY, UnitKind::Sentinel, beside(30))
    };
    let foe = || unit(FOE, UnitKind::Striker, beside(300));
    let sentinel = Unit {
        hp: whole(3),
        ..copy(SPAWN, UnitKind::Sentinel, beside(0))
    };
    let mut state = scene(&[Tech::HealingSpawns], vec![ally(), sentinel, foe()]);
    let max = state.stats_of(&of(&state, ALLY)).max_hp;
    assert_eq!(max, whole(2_200));
    kill_by(&mut state, SPAWN, FOE);
    assert_eq!(hp_of(&state, ALLY), whole(2_200));

    let mut level_2 = thrall(SPAWN, beside(0));
    level_2.level = 2;
    let mut state = scene(&[Tech::HealingSpawns], vec![ally(), level_2, foe()]);
    state.players[0].levelled = vec![LevelledStats {
        kind: UnitKind::Thrall,
        level: 2,
        stats: effective_stats_at_level(UnitKind::Thrall, &[], 2),
    }];
    kill_by(&mut state, SPAWN, FOE);
    assert_eq!(hp_of(&state, ALLY), whole(1_201));
}

/// P77.4: the maximum HP is the one the spawn had when it was killed, its
/// Soul Link included. Three linked Thralls have 600 x 22/20 = 660 each; the
/// first dies with 660, the second, killed after it, with 630, though both
/// effects run after both deaths.
#[test]
fn p77_4_the_healing_reads_the_maximum_hp_at_the_kill() {
    let units = vec![
        Unit {
            hp: whole(100),
            ..unit(ALLY, UnitKind::Bruiser, beside(30))
        },
        thrall(SPAWN, beside(0)),
        thrall(SPAWN + 1, beside(5)),
        thrall(SPAWN + 2, beside(300)),
        unit(FOE, UnitKind::Striker, beside(400)),
    ];
    let techs = [Tech::HealingSpawns, Tech::SoulLink];
    let mut state = scene(&techs, units);
    let mut frame = frame_of(&state);
    for victim in [SPAWN, SPAWN + 1] {
        let blow = Blow::new(UnitId(victim), UnitId(FOE), whole(100_000), true);
        deal_damage(&mut state, &mut frame, blow);
    }
    let kept: Vec<Fx> = frame.deaths.iter().map(|death| death.max_hp).collect();
    assert_eq!(kept, [whole(660), whole(630)]);
    process_kill_effects(&mut state, &mut frame);
    // Under a Bruiser's 1,500.
    assert_eq!(hp_of(&state, ALLY), whole(100 + 660 + 630));
}

/// P77.4: the Chaff of a copied Sentinel's Chaff Bay are counted from its
/// maximum HP at the kill too: with eleven other spawns it is 2,200 x 31/20
/// = 3,410, and 3,410 x 5 / 2,200 = 7 Chaff, though all eleven die in the
/// same tick; alone it is 5.
#[test]
fn p77_4_chaff_bay_reads_the_maximum_hp_at_the_kill() {
    let mut units = vec![copy(SPAWN, UnitKind::Sentinel, beside(0))];
    for n in 1..=11 {
        units.push(thrall(SPAWN + n, beside(200 + n.cast_signed())));
    }
    units.push(unit(FOE, UnitKind::Striker, beside(700)));
    let mut state = scene(&[Tech::SoulLink], units);
    give_techs(&mut state, 0, UnitKind::Sentinel, &[Tech::ChaffBay]);
    let mut frame = frame_of(&state);
    for n in 0..=11 {
        let blow = Blow::new(UnitId(SPAWN + n), UnitId(FOE), whole(100_000), true);
        deal_damage(&mut state, &mut frame, blow);
    }
    process_kill_effects(&mut state, &mut frame);
    let chaff = state.units.iter().filter(|u| u.kind == UnitKind::Chaff);
    assert_eq!(chaff.count(), 7);
}

/// R8.10: the fall of a copied Berserker under Undying explodes and heals
/// as a death, though it lives; it heals nobody who revives, itself
/// included, and its real death does both again.
#[test]
fn r21_6_a_copied_berserkers_fall_explodes_and_heals_and_a_reviving_one_gains_nothing() {
    let units = vec![
        Unit {
            hp: whole(10),
            ..unit(ALLY, UnitKind::Sentinel, beside(30))
        },
        copy(SPAWN, UnitKind::Berserker, beside(0)),
        copy(SPAWN + 1, UnitKind::Berserker, beside(20)),
        unit(FOE, UnitKind::Striker, beside(-30)),
    ];
    let techs = [Tech::AcidicRetort, Tech::HealingSpawns];
    let mut state = scene(&techs, units);
    give_techs(&mut state, 0, UnitKind::Berserker, &[Tech::Undying]);
    // Both fall in the same step: neither heals the other.
    let mut frame = frame_of(&state);
    for victim in [SPAWN, SPAWN + 1] {
        let blow = Blow::new(UnitId(victim), UnitId(FOE), whole(100_000), true);
        deal_damage(&mut state, &mut frame, blow);
    }
    process_kill_effects(&mut state, &mut frame);
    assert!(frame.deaths.iter().all(|death: &Death| death.fall));
    for id in [SPAWN, SPAWN + 1] {
        assert!(of(&state, id).alive && of(&state, id).is_reviving());
        assert_eq!(hp_of(&state, id), Fx::ZERO);
    }
    assert_eq!(hp_of(&state, ALLY), whole(10 + 2 * 1_000));
    assert_eq!(hp_of(&state, FOE), whole(600 - 2 * 100));
    assert_eq!(state.grounds.len(), 2);

    // It has risen, and dies.
    let index = at(&state, SPAWN);
    state.units[index].revive_ticks = 0;
    state.units[index].intangible_ticks = 0;
    state.units[index].hp = whole(300);
    let ally = at(&state, ALLY);
    state.units[ally].hp = whole(10);
    kill_by(&mut state, SPAWN, FOE);
    assert!(!of(&state, SPAWN).alive);
    assert_eq!(hp_of(&state, ALLY), whole(1_010));
    assert_eq!(hp_of(&state, FOE), whole(300));
    assert_eq!(state.grounds.len(), 3);
}

/// P77.2: Toxic Swarm stands before the Summoner's effects: a copied Chaff
/// leaves its pool, then its acid.
#[test]
fn p77_2_a_copied_chaffs_pool_comes_before_its_acid() {
    let units = vec![
        copy(SPAWN, UnitKind::Chaff, beside(0)),
        unit(FOE, UnitKind::Striker, beside(300)),
    ];
    let mut state = scene(&[Tech::AcidicRetort], units);
    give_cards(&mut state, 0, &[Card::ToxicSwarm]);
    kill_by(&mut state, SPAWN, FOE);
    let kinds: Vec<_> = state.grounds.iter().map(|g| (g.toxic, g.acid)).collect();
    assert_eq!(kinds, [(true, false), (false, true)]);
}

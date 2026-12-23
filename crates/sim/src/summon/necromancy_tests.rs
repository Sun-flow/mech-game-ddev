//! AC141, Necromancy (SPECS.md rule R21.16): the soul essence of the deaths
//! near a Summoner, the copy at 15, what a copy is, who makes it, and that
//! one step 8 always ends (P77.1).

use super::necromancy::Necromancers;
use crate::attack::{Blow, deal_damage};
use crate::data::{Card, Tech, UnitKind};
use crate::num::{Fx, PackId, Slot, TeamId, UnitId, Vec2};
use crate::projectile::process_kill_effects;
use crate::state::{
    BattleEvent, BattleState, LevelledStats, TickFrame, Unit, confine_position,
    effective_stats_at_level, step,
};
use crate::testing::{
    SLOT_1, at, battle, battle_of, count_spawns, frame_of, give_cards, give_techs, of, point, unit,
    wall, whole,
};

/// The Summoner of player 0, from the pack 7, at (500, 500).
const SUMMONER: u32 = 9;
/// Its pack.
const PACK: u32 = 7;
/// Another unit of player 0, of a lower ID than its Summoner.
const ALLY: u32 = 2;
/// The first unit spawned for player 0 (R6.19).
const SPAWN_1: u32 = 0x0080_0001;
/// The first two units of player 1.
const FOE: u32 = SLOT_1 | 1;
const FOE_2: u32 = SLOT_1 | 2;
/// The first unit spawned for player 1.
const FOE_SPAWN_1: u32 = SLOT_1 | SPAWN_1;

/// A Summoner at `pos` with `essence`, from the pack 7.
fn summoner(id: u32, pos: Vec2, essence: u8) -> Unit {
    Unit {
        pack_id: PackId(PACK),
        essence,
        ..unit(id, UnitKind::Summoner, pos)
    }
}

/// Player 0's Summoner at (500, 500) with `essence`, its owner's techs being
/// `techs`, and `others`.
fn scene(essence: u8, techs: &[Tech], others: Vec<Unit>) -> BattleState {
    let mut units = vec![summoner(SUMMONER, point(500, 500), essence)];
    units.extend(others);
    units.sort_by_key(|unit| unit.id);
    let mut state = battle(Vec::new(), units);
    give_techs(&mut state, 0, UnitKind::Summoner, techs);
    count_spawns(&mut state);
    state
}

/// Kills each of `victims` with a blow of player 1's or player 0's first
/// unit in the list, whichever is its enemy, then runs step 8's effects.
fn kill_all(state: &mut BattleState, victims: &[u32]) -> TickFrame {
    let mut frame = frame_of(state);
    for &victim in victims {
        let team = of(state, victim).team;
        let killer = state.units.iter().find(|unit| unit.team != team);
        let killer = killer.expect("an enemy").id;
        let blow = Blow::new(UnitId(victim), killer, whole(100_000), true);
        deal_damage(state, &mut frame, blow);
        assert!(!of(state, victim).alive);
    }
    process_kill_effects(state, &mut frame);
    frame
}

/// The copies in the battle, in ID order.
fn copies(state: &BattleState) -> Vec<Unit> {
    let copies = state.units.iter().filter(|unit| unit.copied);
    copies.cloned().collect()
}

fn essence_of(state: &BattleState, id: u32) -> u8 {
    of(state, id).essence
}

// ---- Essence ----

/// AC141: one essence for a death at 200 and none for one at 201, the
/// centres measured, whatever the Summoner's level or techs.
#[test]
fn ac141_a_death_within_200_gives_one_essence_and_one_at_201_none() {
    for (distance, gained) in [(0, 1), (199, 1), (200, 1), (201, 0)] {
        let foe = unit(FOE, UnitKind::Striker, point(500 + distance, 500));
        let mut state = scene(0, &[Tech::Necromancy], vec![foe]);
        kill_all(&mut state, &[FOE]);
        assert_eq!(essence_of(&state, SUMMONER), gained, "at {distance}");
        assert!(copies(&state).is_empty());
    }
}

/// AC141: an ally's death counts, and so does that of the Summoner's own
/// Thrall and of a copy.
#[test]
fn ac141_an_allys_death_and_its_own_spawns_count_too() {
    let near = point(520, 500);
    let foe = || unit(FOE, UnitKind::Striker, point(900, 900));
    let spawned = |kind, copied| Unit {
        copied,
        ..unit(SPAWN_1, kind, near)
    };
    for (id, dead) in [
        (ALLY, unit(ALLY, UnitKind::Ranger, near)),
        (SPAWN_1, spawned(UnitKind::Thrall, false)),
        (SPAWN_1, spawned(UnitKind::Bruiser, true)),
    ] {
        let mut state = scene(3, &[Tech::Necromancy], vec![dead, foe()]);
        kill_all(&mut state, &[id]);
        assert_eq!(essence_of(&state, SUMMONER), 4);
    }
}

/// R21.16: it is the tech of the Summoner's owner, a dead Summoner gathers
/// nothing, not even from its own death, and no other kind does.
#[test]
fn r21_16_only_a_living_summoner_whose_owner_has_the_tech_gathers() {
    let near = point(520, 500);
    let foe = unit(FOE, UnitKind::Striker, near);
    let mut state = scene(0, &[Tech::SoulLink], vec![foe.clone()]);
    kill_all(&mut state, &[FOE]);
    assert_eq!(essence_of(&state, SUMMONER), 0);

    // Player 1's Summoner is beside it: the tech is player 0's alone.
    let theirs = summoner(FOE_2, near, 0);
    let ranger = unit(ALLY, UnitKind::Ranger, near);
    let others = vec![foe, theirs, ranger];
    let mut state = scene(0, &[Tech::Necromancy], others);
    kill_all(&mut state, &[FOE]);
    assert_eq!(essence_of(&state, SUMMONER), 1);
    assert_eq!(essence_of(&state, FOE_2), 0);
    assert_eq!(essence_of(&state, ALLY), 0);

    kill_all(&mut state, &[SUMMONER]);
    assert_eq!(essence_of(&state, SUMMONER), 1);
    kill_all(&mut state, &[FOE_2]);
    assert_eq!(essence_of(&state, SUMMONER), 1);
}

/// R21.16: a frozen Summoner gathers and copies as any other.
#[test]
fn r21_16_a_frozen_summoner_gathers_and_copies() {
    let foes = vec![
        unit(FOE, UnitKind::Striker, point(520, 500)),
        unit(FOE_2, UnitKind::Striker, point(540, 500)),
    ];
    let mut state = scene(14, &[Tech::Necromancy], foes);
    let index = at(&state, SUMMONER);
    state.units[index].frozen_ticks = 50;
    kill_all(&mut state, &[FOE, FOE_2]);
    assert_eq!(copies(&state).len(), 1);
    assert_eq!(essence_of(&state, SUMMONER), 0);
}

/// R21.16: the deaths of one tick count one by one, in the order they
/// happened: from 13, the first two bring 15 and the third is copied.
#[test]
fn r21_16_the_fifteenth_death_fills_it_and_the_sixteenth_is_copied() {
    let foes = [UnitKind::Striker, UnitKind::Ranger, UnitKind::Bruiser]
        .into_iter()
        .zip(1..)
        .map(|(kind, n)| unit(SLOT_1 | n, kind, point(500 + 30 * n.cast_signed(), 500)));
    let mut state = scene(13, &[Tech::Necromancy], foes.collect());
    kill_all(&mut state, &[FOE, FOE_2, SLOT_1 | 3]);
    let made = copies(&state);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].kind, UnitKind::Bruiser);
    assert_eq!(essence_of(&state, SUMMONER), 0);

    // A copy at 0 starts the count again, and the maximum is 15.
    let foe = unit(FOE, UnitKind::Striker, point(520, 500));
    let mut state = scene(14, &[Tech::Necromancy], vec![foe]);
    kill_all(&mut state, &[FOE]);
    assert_eq!(essence_of(&state, SUMMONER), 15);
    assert!(copies(&state).is_empty());
}

// ---- The copy ----

/// AC141: at 15 the next death within range leaves a copy of that kind and
/// level on the Summoner's side, with its owner's techs, at the place of the
/// dead, at full strength; the essence is 0.
#[test]
fn ac141_at_15_the_next_death_leaves_a_copy_with_its_new_owners_techs() {
    let mut foe = unit(FOE, UnitKind::Bruiser, point(560, 500));
    foe.level = 2;
    foe.pack_id = PackId(SLOT_1 | 1);
    let mut state = scene(15, &[Tech::Necromancy], vec![foe]);
    // Its first owner has High-Caliber; the Summoner's has Hardened Frame
    // for another kind and Armour for this one, at level 2.
    give_techs(&mut state, 1, UnitKind::Bruiser, &[Tech::HighCaliber]);
    let ours = [Tech::ArmourBoost, Tech::Charge, Tech::BulkUp];
    give_techs(&mut state, 0, UnitKind::Bruiser, &ours);
    let at_level_2 = effective_stats_at_level(UnitKind::Bruiser, &ours, 2);
    state.players[0].levelled = vec![LevelledStats {
        kind: UnitKind::Bruiser,
        level: 2,
        stats: at_level_2,
    }];
    let frame = kill_all(&mut state, &[FOE]);

    assert_eq!(essence_of(&state, SUMMONER), 0);
    let made = copies(&state);
    assert_eq!(made.len(), 1);
    // Every field that is not named here is that of a new unit.
    let expected = Unit {
        id: UnitId(SPAWN_1),
        owner: Slot(0),
        team: TeamId(0),
        pack_id: PackId(PACK),
        level: 2,
        copied: true,
        hp: at_level_2.max_hp,
        ..unit(SPAWN_1, UnitKind::Bruiser, point(560, 500))
    };
    assert_eq!(made[0], expected);
    // Level 2 doubles its 1,500 HP and its armour of 25 (R17.7), to which
    // Armour adds 30, worked by hand.
    let stats = state.stats_of(&made[0]);
    assert_eq!(stats.max_hp, whole(3_000));
    assert_eq!(made[0].hp, whole(3_000));
    assert_eq!(stats.armour, whole(80));
    assert_eq!(state.spawns, [1, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(state.spawn_count[0], 1);
    assert_eq!(
        frame.events.last(),
        Some(&BattleEvent::Spawned {
            unit: UnitId(SPAWN_1),
            pos: point(560, 500),
        })
    );
    // The one that died is still dead.
    assert!(!of(&state, FOE).alive);
}

/// AC141: a copied Shield has its barrier, a new owner's Fortress Mode
/// included.
#[test]
fn ac141_a_copied_shield_has_its_barrier() {
    let foe = || unit(FOE, UnitKind::Shield, point(560, 500));
    let mut state = scene(15, &[Tech::Necromancy], vec![foe()]);
    kill_all(&mut state, &[FOE]);
    let plain = copies(&state)[0].barrier_hp;
    assert_eq!(plain, crate::data::unit_stats(UnitKind::Shield).barrier_hp);
    assert!(plain > Fx::ZERO);

    let mut state = scene(15, &[Tech::Necromancy], vec![foe()]);
    give_techs(&mut state, 0, UnitKind::Shield, &[Tech::FortressMode]);
    kill_all(&mut state, &[FOE]);
    assert_eq!(copies(&state)[0].barrier_hp, plain + whole(1_500));
}

/// R21.16: the once-a-battle techs of the dead are unused in its copy, and
/// nothing it suffered from is on it.
#[test]
fn r21_16_a_copy_of_a_spent_unit_is_unspent() {
    let mut foe = unit(FOE, UnitKind::Berserker, point(560, 500));
    foe.final_stand_used = true;
    foe.undying_used = true;
    foe.burn_ticks = 40;
    foe.slow_ticks = 9;
    foe.acid_ticks = 2;
    foe.damage_dealt = 77;
    foe.kills = 3;
    foe.xp_earned = 12;
    let mut state = scene(15, &[Tech::Necromancy], vec![foe]);
    kill_all(&mut state, &[FOE]);
    let expected = Unit {
        pack_id: PackId(PACK),
        copied: true,
        ..unit(SPAWN_1, UnitKind::Berserker, point(560, 500))
    };
    assert_eq!(copies(&state), [expected]);
}

/// R21.16 and R21.19: a copy counts for Soul Link and has it: beside three
/// Thralls a copied Striker (600 HP) has 23/20, 690, and appears with them;
/// each Thrall rises from 22/20 to 23/20 of its 300.
#[test]
fn r21_16_a_copy_appears_with_the_hp_of_its_link() {
    let thralls = (0..3).map(|n| Unit {
        hp: whole(330),
        ..unit(
            SPAWN_1 + n,
            UnitKind::Thrall,
            point(100 + 30 * n.cast_signed(), 100),
        )
    });
    let mut others: Vec<Unit> = thralls.collect();
    others.push(unit(FOE, UnitKind::Striker, point(560, 500)));
    let techs = [Tech::Necromancy, Tech::SoulLink];
    let mut state = scene(15, &techs, others);
    state.spawn_count[0] = 3;
    // The shield of P77.3 is a tenth of the 690.
    give_cards(&mut state, 0, &[Card::DeploymentShields]);
    kill_all(&mut state, &[FOE]);
    let copy = &copies(&state)[0];
    assert_eq!(copy.id, UnitId(SPAWN_1 + 3));
    assert_eq!(copy.hp, whole(690));
    assert_eq!(copy.shield_hp, whole(69));
    assert_eq!(state.spawns[0], 4);
    for n in 0..3 {
        assert_eq!(of(&state, SPAWN_1 + n).hp, whole(345));
        assert_eq!(of(&state, SPAWN_1 + n).shield_hp, Fx::ZERO);
    }
}

/// R21.16 and R20.21: a copy has a shield only if its new owner holds the
/// card, not if the dead unit's owner does.
#[test]
fn r21_16_the_shield_is_the_new_owners_card() {
    for (holder, shield) in [(0, whole(60)), (1, Fx::ZERO)] {
        let foe = unit(FOE, UnitKind::Striker, point(560, 500));
        let mut state = scene(15, &[Tech::Necromancy], vec![foe]);
        give_cards(&mut state, holder, &[Card::DeploymentShields]);
        kill_all(&mut state, &[FOE]);
        assert_eq!(copies(&state)[0].shield_hp, shield, "player {holder}");
    }
}

/// R21.16: a copied Thrall has the new owner's Ranged Spawns; it is a Thrall
/// that is also a copy.
#[test]
fn r21_16_a_copied_thrall_has_the_techs_of_its_new_owner() {
    let mut thrall = unit(FOE_SPAWN_1, UnitKind::Thrall, point(560, 500));
    thrall.pack_id = PackId(SLOT_1 | 1);
    let far = unit(FOE, UnitKind::Striker, point(900, 900));
    let techs = [Tech::Necromancy, Tech::RangedSpawns];
    let mut state = scene(15, &techs, vec![far, thrall]);
    kill_all(&mut state, &[FOE_SPAWN_1]);
    let copy = &copies(&state)[0];
    assert_eq!(copy.kind, UnitKind::Thrall);
    assert_eq!(copy.pack_id, PackId(PACK));
    assert_eq!(state.stats_of(copy).attack_range, whole(140));
    assert_eq!(state.spawns, [1, 0, 0, 0, 0, 0, 0, 0]);
}

/// R21.16 (Scavenge's way of creating a unit): the copy is moved out of a
/// wall and into the arena by the radius of its own kind.
#[test]
fn r21_16_a_copy_is_kept_out_of_walls_and_inside_the_arena() {
    let foe = unit(FOE, UnitKind::Striker, point(0, 500));
    let mut state = battle(
        vec![wall(point(560, 500), 20, 20)],
        vec![
            summoner(SUMMONER, point(150, 500), 15),
            summoner(SUMMONER + 1, point(550, 640), 15),
            foe,
            unit(FOE_2, UnitKind::Striker, point(560, 515)),
        ],
    );
    give_techs(&mut state, 0, UnitKind::Summoner, &[Tech::Necromancy]);
    kill_all(&mut state, &[FOE, FOE_2]);
    let made = copies(&state);
    let radius = crate::data::unit_stats(UnitKind::Striker).radius;
    // The first died with its centre on the arena's edge, the second inside
    // the wall: steps 4 to 6 of R8.4 say where each stands.
    let out_of_the_wall = confine_position(&state, point(560, 515), radius);
    assert!(out_of_the_wall.y >= whole(520) + radius);
    let expected = [
        Vec2 {
            x: radius,
            y: whole(500),
        },
        out_of_the_wall,
    ];
    assert_eq!(
        made.iter().map(|copy| copy.pos).collect::<Vec<_>>(),
        expected
    );
}

// ---- Who makes it ----

/// AC141: two Summoners of one player at 15 make one copy; the one of the
/// lower ID makes it, and the second keeps its 15 and copies the next death.
#[test]
fn ac141_two_summoners_of_one_player_make_one_copy_and_the_second_keeps_15() {
    let others = vec![
        summoner(SUMMONER + 1, point(540, 500), 15),
        unit(FOE, UnitKind::Striker, point(520, 500)),
        unit(FOE_2, UnitKind::Ranger, point(520, 520)),
    ];
    let mut state = scene(15, &[Tech::Necromancy], others);
    kill_all(&mut state, &[FOE]);
    assert_eq!(copies(&state).len(), 1);
    assert_eq!(essence_of(&state, SUMMONER), 0);
    assert_eq!(essence_of(&state, SUMMONER + 1), 15);

    kill_all(&mut state, &[FOE_2]);
    let made = copies(&state);
    assert_eq!(made.len(), 2);
    assert_eq!(made[1].kind, UnitKind::Ranger);
    assert_eq!(essence_of(&state, SUMMONER), 1);
    assert_eq!(essence_of(&state, SUMMONER + 1), 0);
}

/// R21.16: the Summoners of two players at 15 each copy the same death, each
/// for its own side; so do those of two players of one team.
#[test]
fn r21_16_two_players_each_make_a_copy_of_the_same_death() {
    for teams in [[0, 1], [0, 0]] {
        let mut theirs = summoner(FOE_2, point(540, 500), 15);
        theirs.team = TeamId(teams[1]);
        theirs.pack_id = PackId(FOE_2);
        let mut state = battle_of(
            &[teams[0], teams[1], 2],
            Vec::new(),
            vec![
                summoner(SUMMONER, point(500, 500), 15),
                theirs,
                unit((2 << 24) | 1, UnitKind::Striker, point(520, 500)),
            ],
        );
        for slot in [0, 1] {
            give_techs(&mut state, slot, UnitKind::Summoner, &[Tech::Necromancy]);
        }
        kill_all(&mut state, &[(2 << 24) | 1]);
        let made: Vec<_> = copies(&state)
            .iter()
            .map(|copy| (copy.id.0, copy.owner.0, copy.team.0, copy.pack_id.0))
            .collect();
        assert_eq!(
            made,
            [
                (SPAWN_1, 0, teams[0], PACK),
                (FOE_SPAWN_1, 1, teams[1], FOE_2)
            ]
        );
        assert_eq!(essence_of(&state, SUMMONER), 0);
        assert_eq!(essence_of(&state, FOE_2), 0);
        assert_eq!(state.spawns, [1, 1, 0, 0, 0, 0, 0, 0]);
    }
}

/// P77.1: a Summoner makes at most one copy in a tick: with 32 deaths around
/// it, from 15, it copies the first, fills up with the next 15 and keeps its
/// 15 for the last 16; it copies again in the next tick.
#[test]
fn p77_1_a_summoner_makes_one_copy_in_a_tick() {
    let foes = (1..=33).map(|n| unit(SLOT_1 | n, UnitKind::Chaff, point(520, 500)));
    let mut state = scene(15, &[Tech::Necromancy], foes.collect());
    let first: Vec<u32> = (1..=32).map(|n| SLOT_1 | n).collect();
    kill_all(&mut state, &first);
    assert_eq!(copies(&state).len(), 1);
    assert_eq!(essence_of(&state, SUMMONER), 15);

    kill_all(&mut state, &[SLOT_1 | 33]);
    assert_eq!(copies(&state).len(), 2);
    assert_eq!(essence_of(&state, SUMMONER), 0);
}

/// P77.1: the case the rule is for. Twenty Summoners a side, all at 15 and
/// all within reach of each other, with Acidic Retort on both sides and
/// Thralls of 1 HP between them: every death leaves a copy that the next
/// explosions hurt. The step ends, with at most one copy a Summoner.
#[test]
fn p77_1_a_step_full_of_summoners_copies_and_explosions_ends() {
    let mut units = Vec::new();
    for side in [0, SLOT_1] {
        for n in 1..=20 {
            units.push(summoner(side | n, point(480, 500), 15));
        }
        for n in 0..20 {
            units.push(Unit {
                hp: Fx::ONE,
                ..unit(side | (SPAWN_1 + n), UnitKind::Thrall, point(500, 500))
            });
        }
    }
    let mut state = battle(Vec::new(), units);
    state.spawn_count[0] = 20;
    state.spawn_count[1] = 20;
    count_spawns(&mut state);
    for slot in [0, 1] {
        let techs = [Tech::Necromancy, Tech::AcidicRetort];
        give_techs(&mut state, slot, UnitKind::Summoner, &techs);
    }
    kill_all(&mut state, &[SPAWN_1]);
    for slot in [0, 1] {
        let made = copies(&state);
        let made = made.iter().filter(|copy| copy.owner == Slot(slot));
        assert!((1..=20).contains(&made.count()), "player {slot}");
    }
}

// ---- A copied Summoner ----

/// AC141 and P77.6: a copied Summoner summons 210 ticks after it appeared,
/// from the start of the offsets; its timer does not fall in the tick it
/// appeared in.
#[test]
fn ac141_a_copied_summoner_summons_210_ticks_later() {
    // One Summoner of player 0 at 15 beside one of player 1 with 1 HP that
    // burns to death in the first tick.
    let mut theirs = summoner(FOE, point(560, 500), 9);
    theirs.hp = Fx::ONE;
    theirs.burn_ticks = 30;
    theirs.burn_by = UnitId(SUMMONER);
    theirs.summoned = 5;
    theirs.summon_ticks = 90;
    // Something far away, so that the battle goes on.
    let far = unit(FOE_2, UnitKind::Artillery, point(1_400, 2_400));
    let mut state = scene(15, &[Tech::Necromancy], vec![theirs, far]);
    crate::field::build_fields(&mut state);

    let mut frame = frame_of(&state);
    let mut appeared = None;
    let mut first_thrall = None;
    while first_thrall.is_none() && state.tick < 600 {
        let tick = state.tick;
        step(&mut state, &mut frame);
        if appeared.is_none() && !copies(&state).is_empty() {
            let copy = of(&state, SPAWN_1);
            assert_eq!(copy.kind, UnitKind::Summoner);
            assert_eq!(
                (copy.summon_ticks, copy.summoned, copy.essence),
                (210, 0, 0)
            );
            appeared = Some(tick);
        }
        // The copy's Thrall is the first with its place; the Summoner's own
        // comes at T = 209, before or beside it.
        let copy = state.unit(UnitId(SPAWN_1)).map_or(0, |copy| copy.summoned);
        if copy == 1 {
            first_thrall = Some(tick);
        }
    }
    let appeared = appeared.expect("a copy of the Summoner");
    assert_eq!(first_thrall, Some(appeared + 210));
}

/// R21.16: a copied Summoner gathers essence from the next death on, also in
/// the tick it appeared in, but makes no copy in it (P77.1).
#[test]
fn p77_1_a_copied_summoner_gathers_at_once_and_copies_from_the_next_tick() {
    let mut others = vec![summoner(FOE, point(520, 500), 0)];
    others.extend((2..=19).map(|n| unit(SLOT_1 | n, UnitKind::Chaff, point(520, 500))));
    let mut state = scene(15, &[Tech::Necromancy], others);
    // The Summoner of player 1, then 17 Chaff.
    let victims: Vec<u32> = (1..=18).map(|n| SLOT_1 | n).collect();
    kill_all(&mut state, &victims);
    let made = copies(&state);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].kind, UnitKind::Summoner);
    assert_eq!(made[0].essence, 15);
    assert_eq!(essence_of(&state, SUMMONER), 15);

    // In the next tick each may copy; the lower ID is the one that was
    // placed, and it does.
    kill_all(&mut state, &[SLOT_1 | 19]);
    assert_eq!(copies(&state).len(), 2);
    assert_eq!(essence_of(&state, SUMMONER), 0);
    assert_eq!(essence_of(&state, SPAWN_1), 15);
}

// ---- A fall under Undying ----

/// Q456: Undying's first fall counts as a death: it gives essence, and at
/// 15 the fallen Berserker is copied while it revives itself.
#[test]
fn r21_16_a_fall_under_undying_gives_essence_and_is_copied() {
    for (essence, after, made) in [(4, 5, 0), (15, 0, 1)] {
        let foe = unit(FOE, UnitKind::Berserker, point(560, 500));
        let mut state = scene(essence, &[Tech::Necromancy], vec![foe]);
        give_techs(&mut state, 1, UnitKind::Berserker, &[Tech::Undying]);
        let mut frame = frame_of(&state);
        let blow = Blow::new(UnitId(FOE), UnitId(SUMMONER), whole(9_000), true);
        deal_damage(&mut state, &mut frame, blow);
        process_kill_effects(&mut state, &mut frame);

        let fallen = of(&state, FOE);
        assert!(fallen.alive && fallen.is_reviving());
        assert_eq!(essence_of(&state, SUMMONER), after);
        let copies = copies(&state);
        assert_eq!(copies.len(), made);
        for copy in copies {
            assert_eq!((copy.kind, copy.owner), (UnitKind::Berserker, Slot(0)));
            assert_eq!(copy.hp, whole(1_000));
            assert!(!copy.undying_used && !copy.is_reviving());
        }
    }
}

// ---- The list ----

/// Most battles have no Necromancy: the list is empty and nothing is read.
#[test]
fn the_list_holds_the_living_summoners_whose_owners_have_the_tech() {
    let mut dead = summoner(SUMMONER + 1, point(540, 500), 0);
    dead.alive = false;
    let others = || {
        vec![
            dead.clone(),
            summoner(FOE, point(560, 500), 0),
            unit(ALLY, UnitKind::Ranger, point(1, 1)),
        ]
    };
    let foe_dies = |techs: &[Tech]| {
        let mut state = scene(0, techs, others());
        let victim = of(&state, FOE);
        let mut frame = frame_of(&state);
        let mut list = Necromancers::of(&state);
        assert!(!list.gather(&mut state, &mut frame, &victim));
        state
            .units
            .iter()
            .map(|unit| unit.essence)
            .collect::<Vec<_>>()
    };
    assert_eq!(foe_dies(&[Tech::Necromancy]), [0, 1, 0, 0]);
    assert_eq!(foe_dies(&[Tech::AcidicRetort]), [0, 0, 0, 0]);
}

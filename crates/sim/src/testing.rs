//! Builders the unit tests of this crate share. A folder keeps a `testing`
//! module of its own only for what no other folder needs.

use crate::data::{Card, Tech, UnitKind, Wall, WallLayoutId, wall_layout};
use crate::num::{Fx, PackId, Rng, Slot, TeamId, UnitId, Vec2};
use crate::state::{
    BattleCard, BattlePlayer, BattleState, EffectiveStats, TechLevels, TickFrame, Unit,
    effective_stats, tech_levels,
};

/// Added to a counter, it gives a unit ID of slot 1: `SLOT_1 | 1` is the
/// first unit of player 1. It leaves 4 when divided by 6, so the ID
/// `SLOT_1 | n` leaves (4 + n) % 6.
pub(crate) const SLOT_1: u32 = 0x0100_0000;

/// The smallest step an `Fx` can make.
pub(crate) const RAW_1: Fx = Fx::from_raw(1);

/// The whole number `n`.
pub(crate) fn whole(n: i32) -> Fx {
    Fx::from_int(n)
}

/// The raw value of the whole number `n`, as the statistics count it.
pub(crate) fn raw_of(n: i32) -> i64 {
    i64::from(Fx::from_int(n).raw())
}

/// The point (`x`, `y`) in whole arena units.
pub(crate) fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// The point (`x`, `y`) in raw `Fx` steps.
pub(crate) fn raw_point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_raw(x),
        y: Fx::from_raw(y),
    }
}

/// A wall with the given centre and half extents, in whole arena units.
pub(crate) fn wall(centre: Vec2, half_width: i32, half_height: i32) -> Wall {
    Wall {
        centre,
        half_width: Fx::from_int(half_width),
        half_height: Fx::from_int(half_height),
    }
}

/// The walls of wall layout `number` (section 12.5).
pub(crate) fn layout_walls(number: u8) -> Vec<Wall> {
    wall_layout(WallLayoutId(number))
        .expect("wall layouts 1 to 5 exist")
        .walls
        .to_vec()
}

/// The walls of wall layout `number` (1 to 5) as they stood on the duel
/// arena up to version 0.4.0, two thirds of their size since A140: for
/// tests on the 960 x 1,680 test arena of [`bare_battle`], where the walls of
/// the layouts would stand off centre or past its edge.
pub(crate) fn test_arena_walls(number: u8) -> Vec<Wall> {
    let walls: &[(i32, i32, i32, i32)] = match number {
        1 => &[(480, 840, 40, 80)],
        2 => &[(480, 504, 30, 60), (480, 1_176, 30, 60)],
        3 => &[(480, 420, 50, 40), (480, 840, 50, 40), (480, 1_260, 50, 40)],
        4 => &[(450, 672, 20, 60), (510, 1_008, 20, 60)],
        5 => &[(480, 336, 60, 30), (480, 1_344, 60, 30)],
        _ => &[],
    };
    walls
        .iter()
        .map(|&(x, y, half_width, half_height)| wall(point(x, y), half_width, half_height))
        .collect()
}

/// A living unit with the given ID on `team`, owned by the slot in the ID's
/// top bits, its own pack, at full HP of its kind without techs, with no
/// barrier, no target and a cooldown of zero. The literal is written out
/// here, apart from [`Unit::at_full_strength`], so that the tests do not
/// lean on the code they test.
pub(crate) fn unit_on_team(id: u32, team: u8, kind: UnitKind, pos: Vec2) -> Unit {
    let id = UnitId(id);
    Unit {
        id,
        owner: id.owner(),
        team: TeamId(team),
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
        level: 1,
        xp_earned: 0,
        damagers: Vec::new(),
        poison_stacks: 0,
        poison_ticks: 0,
        poison_by: UnitId::NONE,
        burn_ticks: 0,
        burn_by: UnitId::NONE,
        fire_ticks: 0,
        frost_ticks: 0,
        frozen_ticks: 0,
        intercepts: 0,
        intangible_ticks: 0,
        final_stand_used: false,
        undying_used: false,
        revive_ticks: 0,
        haste_ticks: 0,
        bulk_used: false,
        bulk_ticks: 0,
        elusive: 0,
        shrouded: false,
        attacked: false,
        shield_hp: Fx::ZERO,
        unhit_ticks: 0,
        armour_lost: Fx::ZERO,
        mark_ticks: 0,
        mark_pct: 0,
        chill: 0,
        chill_ticks: 0,
        chill_immune: 0,
        toxic_stand: 0,
        blows: 0,
        route_left: 0,
        route_offset: Vec2::ZERO,
        // R21.14: 1 when it is created.
        summon_ticks: if kind == UnitKind::Summoner { 1 } else { 0 },
        summoned: 0,
        essence: 0,
        acid_ticks: 0,
        copied: false,
    }
}

/// [`unit_on_team`] on the team of its owner's slot number, as in the duel.
pub(crate) fn unit(id: u32, kind: UnitKind, pos: Vec2) -> Unit {
    unit_on_team(id, UnitId(id).owner().0, kind, pos)
}

/// A player with no techs.
pub(crate) fn player(slot: u8, team: u8) -> BattlePlayer {
    BattlePlayer {
        slot: Slot(slot),
        team: TeamId(team),
        stats: UnitKind::EVERY.map(|kind| effective_stats(kind, &[])),
        techs: UnitKind::ALL.map(|_| tech_levels(&[])),
        levelled: Vec::new(),
        cards: Vec::new(),
        beacon: None,
        salvage: 0,
    }
}

/// A player whose stats are all zero, for tests of code that reads none.
pub(crate) fn bare_player(slot: u8, team: u8) -> BattlePlayer {
    let no_stats = EffectiveStats {
        max_hp: Fx::ZERO,
        damage: Fx::ZERO,
        attack_range: Fx::ZERO,
        min_range: Fx::ZERO,
        attacks_per_second: Fx::ZERO,
        projectile_speed_per_tick: Fx::ZERO,
        move_speed_per_tick: Fx::ZERO,
        radius: Fx::ZERO,
        armour: Fx::ZERO,
        splash_radius: Fx::ZERO,
        barrier_radius: Fx::ZERO,
        barrier_hp: Fx::ZERO,
    };
    BattlePlayer {
        slot: Slot(slot),
        team: TeamId(team),
        stats: [no_stats; UnitKind::TOTAL],
        techs: [TechLevels::NONE; UnitKind::COUNT],
        levelled: Vec::new(),
        cards: Vec::new(),
        beacon: None,
        salvage: 0,
    }
}

/// A battle at tick 0 in a test arena of 960 along x by 1,680 along y (the
/// duel's size up to version 0.4.0, smaller than any arena of a match since
/// A140), with no projectiles and no fields.
fn state(rng: Rng, players: Vec<BattlePlayer>, walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
    assert!(units.is_sorted_by_key(|unit| unit.id));
    BattleState {
        tick: 0,
        rng,
        next_projectile_id: 1,
        spawn_count: [0; Slot::COUNT],
        arena_width: Fx::from_int(960),
        arena_height: Fx::from_int(1_680),
        walls,
        players,
        units,
        projectiles: Vec::new(),
        delayed_blasts: Vec::new(),
        grounds: Vec::new(),
        fields: Vec::new(),
        spawns: [0; Slot::COUNT],
        longest_battle_ticks: crate::data::rule_constants().longest_battle_ticks,
    }
}

/// A battle in an arena of the duel's size with one [`player`] per entry of
/// `teams` (slot 0 first), no projectiles and no fields. The round seed is
/// 1. `units` must be in ascending ID order.
pub(crate) fn battle_of(teams: &[u8], walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
    let players = teams.iter().zip(0u8..);
    let players = players.map(|(&team, slot)| player(slot, team)).collect();
    state(Rng::from_seed(1), players, walls, units)
}

/// [`battle_of`] the duel: player 0 on team 0 and player 1 on team 1.
pub(crate) fn battle(walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
    battle_of(&[0, 1], walls, units)
}

/// [`battle_of`] with a [`bare_player`] per entry of `teams` and a generator
/// in a fixed state rather than seeded.
pub(crate) fn bare_battle(teams: &[u8], walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
    let players = teams.iter().zip(0u8..);
    let players = players
        .map(|(&team, slot)| bare_player(slot, team))
        .collect();
    state(Rng { s: [1, 2, 3, 4] }, players, walls, units)
}

/// Gives the player in `slot` the techs `bought` for `kind`: the stats and
/// the tech levels, as creating a battle would (R8.1); for the Summoner the
/// Thrall's stats too (R21.13). Units already in the state keep their HP
/// and barrier HP.
pub(crate) fn give_techs(state: &mut BattleState, slot: u8, kind: UnitKind, bought: &[Tech]) {
    let player = &mut state.players[usize::from(slot)];
    player.stats[kind as usize] = effective_stats(kind, bought);
    player.techs[kind as usize] = tech_levels(bought);
    if kind == UnitKind::Summoner {
        let thrall = UnitKind::Thrall;
        player.stats[thrall as usize] = effective_stats(thrall, bought);
    }
}

/// Counts the living spawns of each player into the header's `spawns`, as
/// the rules keep it (R21.19): for a state whose units a test wrote by
/// hand.
pub(crate) fn count_spawns(state: &mut BattleState) {
    state.spawns = [0; Slot::COUNT];
    for unit in &state.units {
        if unit.alive && unit.is_spawn() {
            state.spawns[usize::from(unit.owner.0)] += 1;
        }
    }
}

/// Gives the player in `slot` the cards `cards`, each held with no kind and
/// no tech, after those already held. Neither the player's stats nor the
/// units already in the state change.
pub(crate) fn give_cards(state: &mut BattleState, slot: u8, cards: &[Card]) {
    let held = cards.iter().map(|&card| BattleCard {
        card,
        kind: None,
        tech: None,
    });
    state.players[usize::from(slot)].cards.extend(held);
}

/// A frame whose grid holds the units of `state` where they stand now, as
/// the tick hands it to steps 2 and 3 and as it is again after step 3.
pub(crate) fn frame_of(state: &BattleState) -> TickFrame {
    let mut frame = TickFrame::default();
    frame.grid.rebuild(state);
    frame
}

/// The unit with `id`.
pub(crate) fn of(state: &BattleState, id: u32) -> Unit {
    state.unit(UnitId(id)).unwrap().clone()
}

/// The place in `state.units` of the unit with ID `id`.
pub(crate) fn at(state: &BattleState, id: u32) -> usize {
    state.unit_index(UnitId(id)).unwrap()
}

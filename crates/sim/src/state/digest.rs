//! The canonical bytes of the state (SPECS.md rule R6.26).
//!
//! `sim` writes the bytes; hashing them into a digest with BLAKE3 is done by
//! `protocol` (section 5.1).
//!
//! Every writer here takes its structure apart by field name with no `..`,
//! so a field added to a structure of section 6.5 does not compile until it
//! is written too (HR9).

use super::{
    BattleCard, BattlePlayer, BattleState, DelayedBlast, DistanceField, EffectiveStats, FieldCell,
    Ground, Projectile, TechLevels, Unit,
};
use crate::data::Wall;
use crate::num::{Fx, Rng, Vec2};
use crate::rules::PlannedBeacon;

/// The text every digest input begins with (R6.26).
const STATE_TEXT: &[u8] = b"mgd/state/1";

/// R6.26: appends the digest input of `state` to `out`: the ASCII text
/// `mgd/state/1` followed by the state's fields in the order of section 6.5.
/// Integers are little-endian at their stated width; an `Fx` is its raw
/// `i32`; a list is a `u32` count followed by its items; a group whose size
/// the rules fix is written with no count; nothing else is written.
pub fn write_state_bytes(state: &BattleState, out: &mut Vec<u8>) {
    let BattleState {
        tick,
        rng: Rng { s: rng_words },
        next_projectile_id,
        spawn_count,
        arena_width,
        arena_height,
        walls,
        players,
        units,
        projectiles,
        delayed_blasts,
        grounds,
        fields,
        spawns,
        // Not a field of section 6.5: it comes from the lobby settings and
        // is in no digest (A142).
        longest_battle_ticks: _,
    } = state;
    out.extend_from_slice(STATE_TEXT);

    // The header.
    put_u32(out, *tick);
    for word in rng_words {
        out.extend_from_slice(&word.to_le_bytes());
    }
    put_u32(out, *next_projectile_id);
    for count in spawn_count {
        put_u32(out, *count);
    }
    put_fx(out, *arena_width);
    put_fx(out, *arena_height);
    put_list(out, walls, write_wall_bytes);
    put_list(out, players, write_player_bytes);
    // The last field of the header (R21.19).
    for count in spawns {
        put_u16(out, *count);
    }

    put_list(out, units, write_unit_bytes);
    put_list(out, projectiles, write_projectile_bytes);
    put_list(out, delayed_blasts, write_delayed_blast_bytes);
    put_list(out, grounds, write_ground_bytes);
    put_list(out, fields, write_field_bytes);
}

/// Appends the canonical bytes of one unit to `out`: its fields in the order
/// of section 6.5, written as R6.26 says. The mismatch report hashes each
/// entity from these (section 13.4).
pub fn write_unit_bytes(unit: &Unit, out: &mut Vec<u8>) {
    let Unit {
        id,
        owner,
        team,
        kind,
        pack_id,
        alive,
        pos,
        start_pos,
        hp,
        barrier_hp,
        target,
        cooldown,
        slow_ticks,
        still_ticks,
        anchor,
        expendable_stacks,
        expendable_ticks,
        charge_used,
        damage_dealt,
        damage_soaked,
        kills,
        level,
        xp_earned,
        damagers,
        poison_stacks,
        poison_ticks,
        poison_by,
        burn_ticks,
        burn_by,
        fire_ticks,
        frost_ticks,
        frozen_ticks,
        intercepts,
        intangible_ticks,
        final_stand_used,
        undying_used,
        revive_ticks,
        haste_ticks,
        bulk_used,
        bulk_ticks,
        elusive,
        shrouded,
        attacked,
        shield_hp,
        unhit_ticks,
        armour_lost,
        mark_ticks,
        mark_pct,
        chill,
        chill_ticks,
        chill_immune,
        toxic_stand,
        blows,
        route_left,
        route_offset,
        summon_ticks,
        summoned,
        essence,
        acid_ticks,
        copied,
    } = unit;
    put_u32(out, id.0);
    out.push(owner.0);
    out.push(team.0);
    out.push(*kind as u8);
    put_u32(out, pack_id.0);
    out.push(u8::from(*alive));
    put_vec2(out, *pos);
    put_vec2(out, *start_pos);
    put_fx(out, *hp);
    put_fx(out, *barrier_hp);
    put_u32(out, target.0);
    put_fx(out, *cooldown);
    put_u16(out, *slow_ticks);
    put_u16(out, *still_ticks);
    put_vec2(out, *anchor);
    out.push(*expendable_stacks);
    put_u16(out, *expendable_ticks);
    out.push(u8::from(*charge_used));
    out.extend_from_slice(&damage_dealt.to_le_bytes());
    out.extend_from_slice(&damage_soaked.to_le_bytes());
    put_u32(out, *kills);
    out.push(*level);
    put_u32(out, *xp_earned);
    put_list(out, damagers, |unit, out| put_u32(out, unit.0));
    out.push(*poison_stacks);
    put_u16(out, *poison_ticks);
    put_u32(out, poison_by.0);
    put_u16(out, *burn_ticks);
    put_u32(out, burn_by.0);
    put_u16(out, *fire_ticks);
    put_u16(out, *frost_ticks);
    put_u16(out, *frozen_ticks);
    put_u16(out, *intercepts);
    put_u16(out, *intangible_ticks);
    out.push(u8::from(*final_stand_used));
    out.push(u8::from(*undying_used));
    put_u16(out, *revive_ticks);
    put_u16(out, *haste_ticks);
    out.push(u8::from(*bulk_used));
    put_u16(out, *bulk_ticks);
    out.push(*elusive);
    out.push(u8::from(*shrouded));
    out.push(u8::from(*attacked));
    put_fx(out, *shield_hp);
    put_u16(out, *unhit_ticks);
    put_fx(out, *armour_lost);
    put_u16(out, *mark_ticks);
    out.push(*mark_pct);
    out.push(*chill);
    put_u16(out, *chill_ticks);
    put_u16(out, *chill_immune);
    put_u16(out, *toxic_stand);
    out.push(*blows);
    out.push(*route_left);
    put_vec2(out, *route_offset);
    put_u16(out, *summon_ticks);
    put_u16(out, *summoned);
    out.push(*essence);
    put_u16(out, *acid_ticks);
    out.push(u8::from(*copied));
}

/// Appends the canonical bytes of one projectile to `out`, as
/// [`write_unit_bytes`] does for a unit.
pub fn write_projectile_bytes(projectile: &Projectile, out: &mut Vec<u8>) {
    let Projectile {
        id,
        team,
        attacker,
        kind,
        pos,
        step,
        travel_left,
        damage,
        splash_radius,
        armour_pierce,
        slows,
        pierce_left,
        tested,
        poisons,
        burns,
        missed,
    } = projectile;
    put_u32(out, id.0);
    out.push(team.0);
    put_u32(out, attacker.0);
    out.push(*kind as u8);
    put_vec2(out, *pos);
    put_vec2(out, *step);
    put_fx(out, *travel_left);
    put_fx(out, *damage);
    put_fx(out, *splash_radius);
    out.push(u8::from(*armour_pierce));
    out.push(u8::from(*slows));
    out.push(*pierce_left);
    put_list(out, tested, |unit, out| put_u32(out, unit.0));
    out.push(u8::from(*poisons));
    out.push(u8::from(*burns));
    out.push(u8::from(*missed));
}

/// Appends the canonical bytes of one delayed blast to `out`: its fields in
/// the order of section 6.5, written as R6.26 says.
pub fn write_delayed_blast_bytes(blast: &DelayedBlast, out: &mut Vec<u8>) {
    let DelayedBlast {
        team,
        attacker,
        pos,
        ticks_left,
        damage,
        splash_radius,
        slows,
    } = blast;
    out.push(team.0);
    put_u32(out, attacker.0);
    put_vec2(out, *pos);
    put_u16(out, *ticks_left);
    put_fx(out, *damage);
    put_fx(out, *splash_radius);
    out.push(u8::from(*slows));
}

/// Appends the canonical bytes of one ground to `out`: its fields in the
/// order of section 6.5, written as R6.26 says.
pub fn write_ground_bytes(ground: &Ground, out: &mut Vec<u8>) {
    let Ground {
        team,
        attacker,
        pos,
        radius,
        delay,
        ticks_left,
        burns,
        freezes,
        toxic,
        slows,
        acid,
    } = ground;
    out.push(team.0);
    put_u32(out, attacker.0);
    put_vec2(out, *pos);
    put_fx(out, *radius);
    put_u16(out, *delay);
    put_u16(out, *ticks_left);
    out.push(u8::from(*burns));
    out.push(u8::from(*freezes));
    out.push(u8::from(*toxic));
    out.push(u8::from(*slows));
    out.push(u8::from(*acid));
}

/// A wall: centre x, centre y, half width, half height.
fn write_wall_bytes(wall: &Wall, out: &mut Vec<u8>) {
    let Wall {
        centre,
        half_width,
        half_height,
    } = wall;
    put_vec2(out, *centre);
    put_fx(out, *half_width);
    put_fx(out, *half_height);
}

/// A player of the header: slot, team, the effective stats of each of the 17
/// kinds, then the tech levels of each of the 16 kinds that can be bought:
/// one byte per tech number of section 12.3, 1 to 52. Each of these groups
/// has a size the rules fix, so none has a count. The cards held follow, a
/// counted list, then the player's beacon, a list of at most one, and then
/// `salvage` (R20.11).
fn write_player_bytes(player: &BattlePlayer, out: &mut Vec<u8>) {
    let BattlePlayer {
        slot,
        team,
        stats,
        techs,
        // Not a field of section 6.5: the header keeps the stats at level
        // 1 (R17.7).
        levelled: _,
        cards,
        beacon,
        salvage,
    } = player;
    out.push(slot.0);
    out.push(team.0);
    for kind_stats in stats {
        write_stats_bytes(kind_stats, out);
    }
    for TechLevels(levels) in techs {
        out.extend_from_slice(levels);
    }
    put_list(out, cards, write_card_bytes);
    put_list(out, beacon.as_slice(), write_beacon_bytes);
    put_u32(out, *salvage);
}

/// The number that stands for "none" where a held card has no kind or no
/// tech (R20.7).
const NO_CHOICE: u8 = 255;

/// A card held: its number, its kind and its tech, 255 for none.
fn write_card_bytes(held: &BattleCard, out: &mut Vec<u8>) {
    let BattleCard { card, kind, tech } = held;
    out.push(card.number());
    out.push(kind.map_or(NO_CHOICE, |kind| kind as u8));
    out.push(tech.map_or(NO_CHOICE, |tech| tech as u8));
}

/// A player's beacon (R20.25): the circle's centre, the bend and the end.
fn write_beacon_bytes(beacon: &PlannedBeacon, out: &mut Vec<u8>) {
    let PlannedBeacon { centre, bend, end } = beacon;
    put_vec2(out, *centre);
    put_vec2(out, *bend);
    put_vec2(out, *end);
}

/// The effective stats of one kind: twelve `Fx` in the order of section 6.5.
fn write_stats_bytes(stats: &EffectiveStats, out: &mut Vec<u8>) {
    let EffectiveStats {
        max_hp,
        damage,
        attack_range,
        min_range,
        attacks_per_second,
        projectile_speed_per_tick,
        move_speed_per_tick,
        radius,
        armour,
        splash_radius,
        barrier_radius,
        barrier_hp,
    } = stats;
    for value in [
        max_hp,
        damage,
        attack_range,
        min_range,
        attacks_per_second,
        projectile_speed_per_tick,
        move_speed_per_tick,
        radius,
        armour,
        splash_radius,
        barrier_radius,
        barrier_hp,
    ] {
        put_fx(out, *value);
    }
}

/// A distance field: the team, then the list of its cells, each `dist` then
/// `label`.
fn write_field_bytes(field: &DistanceField, out: &mut Vec<u8>) {
    let DistanceField { team, cells } = field;
    out.push(team.0);
    let cells = cells.read();
    out.reserve(cells.len() * 6);
    put_list(out, &cells, |cell, out| {
        let FieldCell { dist, label } = cell;
        put_u16(out, *dist);
        put_u32(out, label.0);
    });
}

/// A list: a `u32` count followed by its items.
fn put_list<T>(out: &mut Vec<u8>, items: &[T], write_item: impl Fn(&T, &mut Vec<u8>)) {
    // No list of a battle comes near `u32::MAX` items (section 9.2).
    put_u32(out, u32::try_from(items.len()).unwrap_or(u32::MAX));
    for item in items {
        write_item(item, out);
    }
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

/// An `Fx` is its raw `i32`.
fn put_fx(out: &mut Vec<u8>, value: Fx) {
    out.extend_from_slice(&value.raw().to_le_bytes());
}

/// A point or a vector: x, then y.
fn put_vec2(out: &mut Vec<u8>, value: Vec2) {
    let Vec2 { x, y } = value;
    put_fx(out, x);
    put_fx(out, y);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Card, ProjectileKind, Tech, UnitKind, Wall};
    use crate::num::{Fx, PackId, ProjectileId, Rng, Slot, TeamId, UnitId, Vec2};
    use crate::state::{DelayedBlast, DistanceField, FieldCell, Ground};
    use crate::testing::{battle_of, player, point, unit_on_team};

    /// A unit in which every field has a value of its own.
    fn sample_unit() -> Unit {
        Unit {
            id: UnitId(0x0200_0007),
            owner: Slot(2),
            team: TeamId(3),
            kind: UnitKind::Dragoon,
            pack_id: PackId(0x0200_0005),
            alive: true,
            pos: Vec2 {
                x: Fx::from_raw(0x0102_0304),
                y: Fx::from_raw(-2),
            },
            start_pos: Vec2 {
                x: Fx::from_raw(11),
                y: Fx::from_raw(12),
            },
            hp: Fx::from_raw(13),
            barrier_hp: Fx::from_raw(14),
            target: UnitId(0x0100_0009),
            cooldown: Fx::from_raw(-15),
            slow_ticks: 0x1617,
            still_ticks: 0x1819,
            anchor: Vec2 {
                x: Fx::from_raw(20),
                y: Fx::from_raw(21),
            },
            expendable_stacks: 3,
            expendable_ticks: 0x2223,
            charge_used: true,
            damage_dealt: 0x0102_0304_0506_0708,
            damage_soaked: -3,
            kills: 0x2425_2627,
            level: 0x28,
            xp_earned: 0x292A_2B2C,
            damagers: vec![UnitId(0x0100_0002), UnitId(0x0300_0001)],
            poison_stacks: 4,
            poison_ticks: 0x2829,
            poison_by: UnitId(0x0100_000A),
            burn_ticks: 0x2B2C,
            burn_by: UnitId(0x0200_000B),
            fire_ticks: 0x2D2E,
            frost_ticks: 0x2F30,
            frozen_ticks: 0x3132,
            intercepts: 0x3334,
            intangible_ticks: 0x3536,
            final_stand_used: true,
            undying_used: true,
            revive_ticks: 0x3738,
            haste_ticks: 0x393A,
            bulk_used: true,
            bulk_ticks: 0x3B3C,
            elusive: 0x3D,
            shrouded: true,
            attacked: true,
            shield_hp: Fx::from_raw(0x3E3F_4041),
            unhit_ticks: 0x4243,
            armour_lost: Fx::from_raw(0x4445_4647),
            mark_ticks: 0x4849,
            mark_pct: 0x4A,
            chill: 0x4B,
            chill_ticks: 0x4C4D,
            chill_immune: 0x4E4F,
            toxic_stand: 0x5051,
            blows: 0x52,
            route_left: 0x53,
            route_offset: Vec2 {
                x: Fx::from_raw(0x5455_5657),
                y: Fx::from_raw(0x5859_5A5B),
            },
            summon_ticks: 0x5C5D,
            summoned: 0x5E5F,
            essence: 0x60,
            acid_ticks: 0x6162,
            copied: true,
        }
    }

    /// The bytes of [`sample_unit`], field by field in the order and at the
    /// widths of the Units table of section 6.5.
    fn sample_unit_bytes() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend([0x07, 0x00, 0x00, 0x02]); // 1 id, u32
        b.push(2); // 2 owner, u8
        b.push(3); // 3 team, u8
        b.push(9); // 4 kind, u8: Dragoon is number 9
        b.extend([0x05, 0x00, 0x00, 0x02]); // 5 pack_id, u32
        b.push(1); // 6 alive, u8
        b.extend([0x04, 0x03, 0x02, 0x01]); // 7 pos x
        b.extend([0xFE, 0xFF, 0xFF, 0xFF]); //   pos y = -2
        b.extend([11, 0, 0, 0, 12, 0, 0, 0]); // 8 start_pos
        b.extend([13, 0, 0, 0]); // 9 hp
        b.extend([14, 0, 0, 0]); // 10 barrier_hp
        b.extend([0x09, 0x00, 0x00, 0x01]); // 11 target, u32
        b.extend([0xF1, 0xFF, 0xFF, 0xFF]); // 12 cooldown = -15
        b.extend([0x17, 0x16]); // 13 slow_ticks, u16
        b.extend([0x19, 0x18]); // 14 still_ticks, u16
        b.extend([20, 0, 0, 0, 21, 0, 0, 0]); // 15 anchor
        b.push(3); // 16 expendable_stacks, u8
        b.extend([0x23, 0x22]); // 17 expendable_ticks, u16
        b.push(1); // 18 charge_used, u8
        b.extend([0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]); // 19 damage_dealt, i64
        b.extend([0xFD, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]); // 20 damage_soaked = -3
        b.extend([0x27, 0x26, 0x25, 0x24]); // 21 kills, u32
        b.push(0x28); // 22 level, u8
        b.extend([0x2C, 0x2B, 0x2A, 0x29]); // 23 xp_earned, u32
        b.extend([2, 0, 0, 0]); // 24 damagers: the count as u32
        b.extend([0x02, 0x00, 0x00, 0x01]); //    then each ID, u32
        b.extend([0x01, 0x00, 0x00, 0x03]);
        b.push(4); // 25 poison_stacks, u8
        b.extend([0x29, 0x28]); // 26 poison_ticks, u16
        b.extend([0x0A, 0x00, 0x00, 0x01]); // 27 poison_by, u32
        b.extend([0x2C, 0x2B]); // 28 burn_ticks, u16
        b.extend([0x0B, 0x00, 0x00, 0x02]); // 29 burn_by, u32
        b.extend([0x2E, 0x2D]); // 30 fire_ticks, u16
        b.extend([0x30, 0x2F]); // 31 frost_ticks, u16
        b.extend([0x32, 0x31]); // 32 frozen_ticks, u16
        b.extend([0x34, 0x33]); // 33 intercepts, u16
        b.extend([0x36, 0x35]); // 34 intangible_ticks, u16
        b.push(1); // 35 final_stand_used, u8
        b.push(1); // 36 undying_used, u8
        b.extend([0x38, 0x37]); // 37 revive_ticks, u16
        b.extend([0x3A, 0x39]); // 38 haste_ticks, u16
        b.push(1); // 39 bulk_used, u8
        b.extend([0x3C, 0x3B]); // 40 bulk_ticks, u16
        b.push(0x3D); // 41 elusive, u8
        b.push(1); // 42 shrouded, u8
        b.push(1); // 43 attacked, u8
        b.extend([0x41, 0x40, 0x3F, 0x3E]); // 44 shield_hp
        b.extend([0x43, 0x42]); // 45 unhit_ticks, u16
        b.extend([0x47, 0x46, 0x45, 0x44]); // 46 armour_lost
        b.extend([0x49, 0x48]); // 47 mark_ticks, u16
        b.push(0x4A); // 48 mark_pct, u8
        b.push(0x4B); // 49 chill, u8
        b.extend([0x4D, 0x4C]); // 50 chill_ticks, u16
        b.extend([0x4F, 0x4E]); // 51 chill_immune, u16
        b.extend([0x51, 0x50]); // 52 toxic_stand, u16
        b.push(0x52); // 53 blows, u8
        b.push(0x53); // 54 route_left, u8
        b.extend([0x57, 0x56, 0x55, 0x54, 0x5B, 0x5A, 0x59, 0x58]); // 55 route_offset
        b.extend([0x5D, 0x5C]); // 56 summon_ticks, u16
        b.extend([0x5F, 0x5E]); // 57 summoned, u16
        b.push(0x60); // 58 essence, u8
        b.extend([0x62, 0x61]); // 59 acid_ticks, u16
        b.push(1); // 60 copied, u8
        b
    }

    /// A beacon whose six numbers are raw 1 to 6.
    fn sample_beacon() -> PlannedBeacon {
        let raw_point = |x, y| Vec2 {
            x: Fx::from_raw(x),
            y: Fx::from_raw(y),
        };
        PlannedBeacon {
            centre: raw_point(1, 2),
            bend: raw_point(3, 4),
            end: raw_point(5, 6),
        }
    }

    fn sample_projectile() -> Projectile {
        Projectile {
            id: ProjectileId(0x0A0B_0C0D),
            team: TeamId(1),
            attacker: UnitId(0x0100_0002),
            kind: ProjectileKind::Rocket,
            pos: Vec2 {
                x: Fx::from_raw(-1),
                y: Fx::from_raw(2),
            },
            step: Vec2 {
                x: Fx::from_raw(3),
                y: Fx::from_raw(-4),
            },
            travel_left: Fx::from_raw(5),
            damage: Fx::from_raw(6),
            splash_radius: Fx::from_raw(7),
            armour_pierce: false,
            slows: true,
            pierce_left: 2,
            tested: vec![UnitId(0x0000_0031), UnitId(0x0000_0030)],
            poisons: true,
            burns: false,
            missed: true,
        }
    }

    fn sample_projectile_bytes() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend([0x0D, 0x0C, 0x0B, 0x0A]); // 1 id
        b.push(1); // 2 team
        b.extend([0x02, 0x00, 0x00, 0x01]); // 3 attacker
        b.push(3); // 4 kind: rocket
        b.extend([0xFF, 0xFF, 0xFF, 0xFF, 2, 0, 0, 0]); // 5 pos
        b.extend([3, 0, 0, 0, 0xFC, 0xFF, 0xFF, 0xFF]); // 6 step
        b.extend([5, 0, 0, 0]); // 7 travel_left
        b.extend([6, 0, 0, 0]); // 8 damage
        b.extend([7, 0, 0, 0]); // 9 splash_radius
        b.push(0); // 10 armour_pierce
        b.push(1); // 11 slows
        b.push(2); // 12 pierce_left
        b.extend([2, 0, 0, 0]); // 13 tested: count, then IDs in the order tested
        b.extend([0x31, 0, 0, 0, 0x30, 0, 0, 0]);
        b.push(1); // 14 poisons
        b.push(0); // 15 burns
        b.push(1); // 16 missed
        b
    }

    /// A delayed blast in which every field has a value of its own.
    fn sample_blast() -> DelayedBlast {
        DelayedBlast {
            team: TeamId(4),
            attacker: UnitId(0x0300_0006),
            pos: Vec2 {
                x: Fx::from_raw(-3),
                y: Fx::from_raw(8),
            },
            ticks_left: 0x1A1B,
            damage: Fx::from_raw(9),
            splash_radius: Fx::from_raw(10),
            slows: true,
        }
    }

    fn sample_blast_bytes() -> Vec<u8> {
        let mut b = Vec::new();
        b.push(4); // 1 team, u8
        b.extend([0x06, 0x00, 0x00, 0x03]); // 2 attacker, u32
        b.extend([0xFD, 0xFF, 0xFF, 0xFF, 8, 0, 0, 0]); // 3 pos
        b.extend([0x1B, 0x1A]); // 4 ticks_left, u16
        b.extend([9, 0, 0, 0]); // 5 damage
        b.extend([10, 0, 0, 0]); // 6 splash_radius
        b.push(1); // 7 slows, u8
        b
    }

    fn blast_bytes(blast: &DelayedBlast) -> Vec<u8> {
        let mut out = Vec::new();
        write_delayed_blast_bytes(blast, &mut out);
        out
    }

    /// A ground in which every field has a value of its own.
    fn sample_ground() -> Ground {
        Ground {
            team: TeamId(5),
            attacker: UnitId(0x0400_0007),
            pos: Vec2 {
                x: Fx::from_raw(-5),
                y: Fx::from_raw(11),
            },
            radius: Fx::from_raw(12),
            delay: 0x1C1D,
            ticks_left: 0x1E1F,
            burns: true,
            freezes: false,
            toxic: true,
            slows: false,
            acid: true,
        }
    }

    /// The bytes of [`sample_ground`], field by field in the order and at
    /// the widths of the Grounds table of section 6.5.
    fn sample_ground_bytes() -> Vec<u8> {
        let mut b = Vec::new();
        b.push(5); // 1 team, u8
        b.extend([0x07, 0x00, 0x00, 0x04]); // 2 attacker, u32
        b.extend([0xFB, 0xFF, 0xFF, 0xFF, 11, 0, 0, 0]); // 3 pos
        b.extend([12, 0, 0, 0]); // 4 radius
        b.extend([0x1D, 0x1C]); // 5 delay, u16
        b.extend([0x1F, 0x1E]); // 6 ticks_left, u16
        b.push(1); // 7 burns, u8
        b.push(0); // 8 freezes, u8
        b.push(1); // 9 toxic, u8
        b.push(0); // 10 slows, u8
        b.push(1); // 11 acid, u8
        b
    }

    fn ground_bytes(ground: &Ground) -> Vec<u8> {
        let mut out = Vec::new();
        write_ground_bytes(ground, &mut out);
        out
    }

    fn bytes_of(state: &BattleState) -> Vec<u8> {
        let mut out = Vec::new();
        write_state_bytes(state, &mut out);
        out
    }

    fn unit_bytes(unit: &Unit) -> Vec<u8> {
        let mut out = Vec::new();
        write_unit_bytes(unit, &mut out);
        out
    }

    fn projectile_bytes(projectile: &Projectile) -> Vec<u8> {
        let mut out = Vec::new();
        write_projectile_bytes(projectile, &mut out);
        out
    }

    /// A state with nothing in any list.
    fn bare_state() -> BattleState {
        let mut state = battle_of(&[], Vec::new(), Vec::new());
        state.tick = 0x0102_0304;
        state.rng = Rng {
            s: [1, 0x0202_0202_0202_0202, 3, u64::MAX],
        };
        state.next_projectile_id = 0x0506_0708;
        state.spawn_count = [10, 11, 12, 13, 14, 15, 16, 0x1718_191A];
        state.arena_width = Fx::from_int(960);
        state.arena_height = Fx::from_int(1_680);
        state.spawns = [0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x2829];
        state
    }

    fn bare_state_bytes() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend(b"mgd/state/1");
        b.extend([0x04, 0x03, 0x02, 0x01]); // 1 tick
        b.extend([1, 0, 0, 0, 0, 0, 0, 0]); // 2 rng: four u64, no count
        b.extend([2; 8]);
        b.extend([3, 0, 0, 0, 0, 0, 0, 0]);
        b.extend([0xFF; 8]);
        b.extend([0x08, 0x07, 0x06, 0x05]); // 3 next_projectile_id
        for n in 10u8..17 {
            b.extend([n, 0, 0, 0]); // 4 spawn_count: eight u32, no count
        }
        b.extend([0x1A, 0x19, 0x18, 0x17]);
        b.extend([0x00, 0x00, 0xC0, 0x03]); // 5 arena_width 960 = 0x03C0 whole
        b.extend([0x00, 0x00, 0x90, 0x06]); //   arena_height 1,680 = 0x0690 whole
        b.extend([0, 0, 0, 0]); // 6 walls: count 0
        b.extend([0, 0, 0, 0]); // 7 players: count 0
        for n in 0x21u8..0x28 {
            b.extend([n, 0]); // 8 spawns: eight u16, no count
        }
        b.extend([0x29, 0x28]);
        b.extend([0, 0, 0, 0]); // units: count 0
        b.extend([0, 0, 0, 0]); // projectiles: count 0
        b.extend([0, 0, 0, 0]); // delayed blasts: count 0
        b.extend([0, 0, 0, 0]); // grounds: count 0
        b.extend([0, 0, 0, 0]); // distance fields: count 0
        b
    }

    #[test]
    fn r6_26_a_units_bytes_are_its_fields_in_table_order() {
        let bytes = unit_bytes(&sample_unit());
        // 162 with no damagers, and 4 for each of the two.
        assert_eq!(bytes.len(), 162 + 2 * 4);
        assert_eq!(bytes, sample_unit_bytes());
    }

    #[test]
    fn r6_26_a_dead_unit_and_an_unused_charge_write_zero() {
        let mut unit = sample_unit();
        unit.alive = false;
        unit.charge_used = false;
        let bytes = unit_bytes(&unit);
        let mut expected = sample_unit_bytes();
        expected[11] = 0;
        expected[59] = 0;
        assert_eq!(bytes, expected);
    }

    #[test]
    fn r6_26_a_projectiles_bytes_are_its_fields_in_table_order() {
        let bytes = projectile_bytes(&sample_projectile());
        assert_eq!(bytes.len(), 41 + 4 + 8 + 3);
        assert_eq!(bytes, sample_projectile_bytes());

        let mut untested = sample_projectile();
        untested.tested.clear();
        untested.kind = ProjectileKind::Bullet;
        untested.armour_pierce = true;
        untested.slows = false;
        untested.poisons = false;
        untested.burns = true;
        untested.missed = false;
        let bytes = projectile_bytes(&untested);
        assert_eq!(bytes.len(), 48);
        assert_eq!(bytes[9], 1);
        assert_eq!(bytes[38..], [1, 0, 2, 0, 0, 0, 0, 0, 1, 0]);
    }

    #[test]
    fn r6_26_a_delayed_blasts_bytes_are_its_fields_in_table_order() {
        let bytes = blast_bytes(&sample_blast());
        assert_eq!(bytes.len(), 24);
        assert_eq!(bytes, sample_blast_bytes());

        let mut plain = sample_blast();
        plain.slows = false;
        let mut expected = sample_blast_bytes();
        expected[23] = 0;
        assert_eq!(blast_bytes(&plain), expected);
    }

    #[test]
    fn r6_26_a_grounds_bytes_are_its_fields_in_table_order() {
        let bytes = ground_bytes(&sample_ground());
        assert_eq!(bytes.len(), 26);
        assert_eq!(bytes, sample_ground_bytes());

        let mut other = sample_ground();
        other.burns = false;
        other.freezes = true;
        other.toxic = false;
        other.slows = true;
        other.acid = false;
        let mut expected = sample_ground_bytes();
        expected[21] = 0;
        expected[22] = 1;
        expected[23] = 0;
        expected[24] = 1;
        expected[25] = 0;
        assert_eq!(ground_bytes(&other), expected);
    }

    #[test]
    fn the_writers_append_and_keep_what_is_there() {
        let mut out = vec![0xAA, 0xBB];
        write_unit_bytes(&sample_unit(), &mut out);
        write_projectile_bytes(&sample_projectile(), &mut out);
        write_state_bytes(&bare_state(), &mut out);
        let mut expected = vec![0xAA, 0xBB];
        expected.extend(sample_unit_bytes());
        expected.extend(sample_projectile_bytes());
        expected.extend(bare_state_bytes());
        assert_eq!(out, expected);
    }

    #[test]
    fn r6_26_the_header_follows_the_text_and_empty_lists_are_a_zero_count() {
        let bytes = bytes_of(&bare_state());
        assert_eq!(bytes.len(), 135);
        assert_eq!(bytes, bare_state_bytes());
    }

    #[test]
    fn r6_26_walls_are_a_counted_list_of_four_fx_each() {
        let mut state = bare_state();
        state.walls = vec![
            Wall {
                centre: point(480, 504),
                half_width: Fx::from_int(30),
                half_height: Fx::from_int(60),
            },
            Wall {
                centre: point(1, 2),
                half_width: Fx::from_raw(3),
                half_height: Fx::from_raw(4),
            },
        ];
        let bytes = bytes_of(&state);
        let mut expected = bare_state_bytes();
        let mut walls = vec![2, 0, 0, 0];
        walls.extend([0, 0, 0xE0, 0x01]); // 480 = 0x01E0
        walls.extend([0, 0, 0xF8, 0x01]); // 504 = 0x01F8
        walls.extend([0, 0, 30, 0]);
        walls.extend([0, 0, 60, 0]);
        walls.extend([0, 0, 1, 0, 0, 0, 2, 0, 3, 0, 0, 0, 4, 0, 0, 0]);
        // The walls replace the zero count that follows the arena size.
        let at = 11 + 4 + 32 + 4 + 32 + 8;
        expected.splice(at..at + 4, walls);
        assert_eq!(bytes, expected);
    }

    /// A value of its own for the level of tech number `tech` + 1 of kind
    /// number `kind`: no two of a kind, nor the same tech of two kinds that
    /// follow each other, share one.
    fn level_of(kind: u8, tech: u8) -> u8 {
        u8::try_from((u16::from(kind) * 31 + u16::from(tech)) % 251).unwrap()
    }

    #[test]
    fn r6_26_a_player_is_slot_team_204_stats_16_times_52_tech_levels_cards_beacon_and_salvage() {
        let mut state = bare_state();
        let mut p = player(4, 5);
        p.salvage = 0x0102_0304;
        // Give every stat and every tech level of every kind a value of its
        // own.
        for (kind, stats) in (0i32..).zip(p.stats.iter_mut()) {
            let v = |n: i32| Fx::from_raw(kind * 100 + n);
            *stats = crate::state::EffectiveStats {
                max_hp: v(1),
                damage: v(2),
                attack_range: v(3),
                min_range: v(4),
                attacks_per_second: v(5),
                projectile_speed_per_tick: v(6),
                move_speed_per_tick: v(7),
                radius: v(8),
                armour: v(9),
                splash_radius: v(10),
                barrier_radius: v(11),
                barrier_hp: v(12),
            };
        }
        for (kind, levels) in (0u8..).zip(p.techs.iter_mut()) {
            for (tech, level) in (0u8..).zip(levels.0.iter_mut()) {
                *level = level_of(kind, tech);
            }
        }
        p.cards = vec![
            BattleCard {
                card: Card::Improved,
                kind: Some(UnitKind::Ranger),
                tech: None,
            },
            BattleCard {
                card: Card::Mastery,
                kind: Some(UnitKind::Striker),
                tech: Some(Tech::RangeBoost),
            },
            BattleCard {
                card: Card::HardenedArmy,
                kind: None,
                tech: None,
            },
        ];
        state.players = vec![p.clone()];

        let mut players = vec![1, 0, 0, 0, 4, 5];
        for kind in 0i32..17 {
            for n in 1..=12 {
                players.extend((kind * 100 + n).to_le_bytes());
            }
        }
        // One byte per tech number, in order, kind that can be bought after
        // kind; no count. The Thrall has no levels of its own (R21.13).
        for kind in 0u8..16 {
            for tech in 0u8..52 {
                players.push(level_of(kind, tech));
            }
        }
        assert_eq!(players.len(), 4 + 2 + 17 * 12 * 4 + 16 * 52);
        // The cards held: a count, then card, kind and tech, 255 for none.
        players.extend([3, 0, 0, 0]);
        players.extend([16, 2, 255, 72, 0, 1, 44, 255, 255]);
        // No beacon: a list of none.
        let mut with_beacon = players.clone();
        players.extend([0, 0, 0, 0]);
        let salvage = [0x04, 0x03, 0x02, 0x01]; // u32
        players.extend(salvage);

        let mut expected = bare_state_bytes();
        let at = 11 + 4 + 32 + 4 + 32 + 8 + 4;
        expected.splice(at..at + 4, players);
        assert_eq!(bytes_of(&state), expected);

        // R20.25: a list of one: the centre, the bend and the end.
        p.beacon = Some(sample_beacon());
        state.players = vec![p];
        with_beacon.extend([1, 0, 0, 0]);
        for raw in [1i32, 2, 3, 4, 5, 6] {
            with_beacon.extend(raw.to_le_bytes());
        }
        with_beacon.extend(salvage);
        let mut expected = bare_state_bytes();
        expected.splice(at..at + 4, with_beacon);
        assert_eq!(bytes_of(&state), expected);
    }

    #[test]
    fn r6_26_units_projectiles_blasts_grounds_and_fields_are_counted_lists_in_that_order() {
        let mut state = bare_state();
        let second = Unit {
            id: UnitId(0x0200_0008),
            ..sample_unit()
        };
        state.units = vec![sample_unit(), second];
        state.projectiles = vec![sample_projectile()];
        let later = DelayedBlast {
            ticks_left: 30,
            ..sample_blast()
        };
        // In the order created, whatever their ticks: the list is not sorted.
        state.delayed_blasts = vec![later, sample_blast()];
        let flying = Ground {
            delay: 3,
            ..sample_ground()
        };
        // The grounds too are in the order created, not sorted.
        state.grounds = vec![sample_ground(), flying];
        state.fields = vec![
            DistanceField {
                team: TeamId(0),
                cells: vec![
                    FieldCell {
                        dist: 0x0A0B,
                        label: UnitId(0x0100_0002),
                    },
                    FieldCell {
                        dist: 65_535,
                        label: UnitId::NONE,
                    },
                ]
                .into(),
            },
            DistanceField {
                team: TeamId(6),
                cells: Vec::new().into(),
            },
        ];

        let mut tail = vec![2, 0, 0, 0];
        tail.extend(sample_unit_bytes());
        let mut second_bytes = sample_unit_bytes();
        second_bytes[0] = 8;
        tail.extend(second_bytes);
        tail.extend([1, 0, 0, 0]);
        tail.extend(sample_projectile_bytes());
        tail.extend([2, 0, 0, 0]); // two delayed blasts, after the projectiles
        let mut later_bytes = sample_blast_bytes();
        later_bytes[13..15].copy_from_slice(&[30, 0]);
        tail.extend(later_bytes);
        tail.extend(sample_blast_bytes());
        tail.extend([2, 0, 0, 0]); // two grounds, after the delayed blasts
        tail.extend(sample_ground_bytes());
        let mut flying_bytes = sample_ground_bytes();
        flying_bytes[17..19].copy_from_slice(&[3, 0]);
        tail.extend(flying_bytes);
        tail.extend([2, 0, 0, 0]); // two fields
        tail.push(0); // team 0
        tail.extend([2, 0, 0, 0]); // its cells are a counted list too
        tail.extend([0x0B, 0x0A, 0x02, 0x00, 0x00, 0x01]); // dist u16, label u32
        tail.extend([0xFF, 0xFF, 0, 0, 0, 0]);
        tail.push(6); // team 6
        tail.extend([0, 0, 0, 0]);

        let mut expected = bare_state_bytes();
        let at = expected.len() - 20;
        expected.splice(at.., tail);
        assert_eq!(bytes_of(&state), expected);
    }

    #[test]
    fn r6_26_the_state_writes_each_entity_as_its_own_writer_does() {
        let state = {
            let mut state = battle_of(
                &[0, 1],
                Vec::new(),
                vec![
                    unit_on_team(1, 0, UnitKind::Striker, point(100, 100)),
                    unit_on_team(0x0100_0001, 1, UnitKind::Chaff, point(900, 100)),
                ],
            );
            state.projectiles.push(sample_projectile());
            state.delayed_blasts.push(sample_blast());
            state.grounds.push(sample_ground());
            crate::field::build_fields(&mut state);
            state
        };
        let bytes = bytes_of(&state);
        // 135 for the bare state, two players, two units, one projectile, one
        // delayed blast, one ground and two fields of 96 x 168 cells.
        let cells = 96 * 168 * 6;
        assert_eq!(
            bytes.len(),
            135 + 2 * 1_662 + 2 * 162 + 56 + 24 + 26 + 2 * (1 + 4 + cells)
        );
        // The eight `spawns` stand between the players and the units.
        let units_at = 11 + 4 + 32 + 4 + 32 + 8 + 4 + 4 + 2 * 1_662 + 16 + 4;
        assert_eq!(bytes[units_at..units_at + 162], unit_bytes(&state.units[0]));
        assert_eq!(
            bytes[units_at + 162..units_at + 324],
            unit_bytes(&state.units[1])
        );
        assert_eq!(
            bytes[units_at + 328..units_at + 328 + 56],
            projectile_bytes(&state.projectiles[0])
        );
        assert_eq!(
            bytes[units_at + 388..units_at + 388 + 24],
            blast_bytes(&state.delayed_blasts[0])
        );
        assert_eq!(
            bytes[units_at + 416..units_at + 416 + 26],
            ground_bytes(&state.grounds[0])
        );
    }

    /// HR9: every field of the state changes the bytes. The writers take
    /// each struct apart by name with no `..`, so a field added to a
    /// structure of section 6.5 without being written does not compile; this
    /// test checks that each field that is taken apart is also written.
    #[test]
    fn hr9_changing_any_field_changes_the_bytes() {
        let unit = sample_unit();
        let base = unit_bytes(&unit);
        let changes: [fn(&mut Unit); 62] = [
            |u| u.id.0 += 1,
            |u| u.owner.0 += 1,
            |u| u.team.0 += 1,
            |u| u.kind = UnitKind::Shield,
            |u| u.pack_id.0 += 1,
            |u| u.alive = !u.alive,
            |u| u.pos.x += Fx::from_raw(1),
            |u| u.pos.y += Fx::from_raw(1),
            |u| u.start_pos.x += Fx::from_raw(1),
            |u| u.start_pos.y += Fx::from_raw(1),
            |u| u.hp += Fx::from_raw(1),
            |u| u.barrier_hp += Fx::from_raw(1),
            |u| u.target.0 += 1,
            |u| u.cooldown += Fx::from_raw(1),
            |u| u.slow_ticks += 1,
            |u| u.still_ticks += 1,
            |u| u.anchor.x += Fx::from_raw(1),
            |u| u.anchor.y += Fx::from_raw(1),
            |u| u.expendable_stacks += 1,
            |u| u.expendable_ticks += 1,
            |u| u.charge_used = !u.charge_used,
            |u| u.damage_dealt += 1 << 40,
            |u| u.damage_soaked -= 1 << 40,
            |u| u.level += 1,
            |u| u.xp_earned += 1,
            |u| u.poison_stacks += 1,
            |u| u.poison_ticks += 1,
            |u| u.poison_by.0 += 1,
            |u| u.burn_ticks += 1,
            |u| u.burn_by.0 += 1,
            |u| u.fire_ticks += 1,
            |u| u.frost_ticks += 1,
            |u| u.frozen_ticks += 1,
            |u| u.intercepts += 1,
            |u| u.intangible_ticks += 1,
            |u| u.final_stand_used = !u.final_stand_used,
            |u| u.undying_used = !u.undying_used,
            |u| u.revive_ticks += 1,
            |u| u.haste_ticks += 1,
            |u| u.bulk_used = !u.bulk_used,
            |u| u.bulk_ticks += 1,
            |u| u.elusive += 1,
            |u| u.shrouded = !u.shrouded,
            |u| u.attacked = !u.attacked,
            |u| u.shield_hp += Fx::from_raw(1),
            |u| u.unhit_ticks += 1,
            |u| u.armour_lost += Fx::from_raw(1),
            |u| u.mark_ticks += 1,
            |u| u.mark_pct += 1,
            |u| u.chill += 1,
            |u| u.chill_ticks += 1,
            |u| u.chill_immune += 1,
            |u| u.toxic_stand += 1,
            |u| u.blows += 1,
            |u| u.route_left -= 1,
            |u| u.route_offset.x += Fx::from_raw(1),
            |u| u.route_offset.y += Fx::from_raw(1),
            |u| u.summon_ticks += 1,
            |u| u.summoned += 1,
            |u| u.essence += 1,
            |u| u.acid_ticks += 1,
            |u| u.copied = !u.copied,
        ];
        let mut seen = vec![base.clone()];
        for change in changes {
            let mut changed = unit.clone();
            change(&mut changed);
            let bytes = unit_bytes(&changed);
            assert_eq!(bytes.len(), base.len());
            assert!(!seen.contains(&bytes), "two changes gave the same bytes");
            seen.push(bytes);
        }
        let mut more_kills = unit.clone();
        more_kills.kills += 1;
        assert!(!seen.contains(&unit_bytes(&more_kills)));
        // The damagers are a counted list: each ID and the count are written.
        let damager_changes: [fn(&mut Unit); 3] = [
            |u| u.damagers[0].0 += 1,
            |u| u.damagers[1].0 += 1,
            |u| u.damagers.push(UnitId(0x0300_0002)),
        ];
        for change in damager_changes {
            let mut changed = unit.clone();
            change(&mut changed);
            let bytes = unit_bytes(&changed);
            assert!(!seen.contains(&bytes), "two changes gave the same bytes");
            seen.push(bytes);
        }

        let projectile = sample_projectile();
        let base = projectile_bytes(&projectile);
        let changes: [fn(&mut Projectile); 19] = [
            |p| p.id.0 += 1,
            |p| p.team.0 += 1,
            |p| p.attacker.0 += 1,
            |p| p.kind = ProjectileKind::Laser,
            |p| p.pos.x += Fx::from_raw(1),
            |p| p.pos.y += Fx::from_raw(1),
            |p| p.step.x += Fx::from_raw(1),
            |p| p.step.y += Fx::from_raw(1),
            |p| p.travel_left += Fx::from_raw(1),
            |p| p.damage += Fx::from_raw(1),
            |p| p.splash_radius += Fx::from_raw(1),
            |p| p.armour_pierce = !p.armour_pierce,
            |p| p.slows = !p.slows,
            |p| p.pierce_left += 1,
            |p| p.tested.swap(0, 1),
            |p| p.tested.push(UnitId(9)),
            |p| p.poisons = !p.poisons,
            |p| p.burns = !p.burns,
            |p| p.missed = !p.missed,
        ];
        let mut seen = vec![base];
        for change in changes {
            let mut changed = projectile.clone();
            change(&mut changed);
            let bytes = projectile_bytes(&changed);
            assert!(!seen.contains(&bytes), "two changes gave the same bytes");
            seen.push(bytes);
        }

        let blast = sample_blast();
        let base = blast_bytes(&blast);
        let changes: [fn(&mut DelayedBlast); 8] = [
            |b| b.team.0 += 1,
            |b| b.attacker.0 += 1,
            |b| b.pos.x += Fx::from_raw(1),
            |b| b.pos.y += Fx::from_raw(1),
            |b| b.ticks_left += 1,
            |b| b.damage += Fx::from_raw(1),
            |b| b.splash_radius += Fx::from_raw(1),
            |b| b.slows = !b.slows,
        ];
        let mut seen = vec![base.clone()];
        for change in changes {
            let mut changed = blast;
            change(&mut changed);
            let bytes = blast_bytes(&changed);
            assert_eq!(bytes.len(), base.len());
            assert!(!seen.contains(&bytes), "two changes gave the same bytes");
            seen.push(bytes);
        }

        let ground = sample_ground();
        let base = ground_bytes(&ground);
        let changes: [fn(&mut Ground); 12] = [
            |g| g.team.0 += 1,
            |g| g.attacker.0 += 1,
            |g| g.pos.x += Fx::from_raw(1),
            |g| g.pos.y += Fx::from_raw(1),
            |g| g.radius += Fx::from_raw(1),
            |g| g.delay += 1,
            |g| g.ticks_left += 1,
            |g| g.burns = !g.burns,
            |g| g.freezes = !g.freezes,
            |g| g.toxic = !g.toxic,
            |g| g.slows = !g.slows,
            |g| g.acid = !g.acid,
        ];
        let mut seen = vec![base.clone()];
        for change in changes {
            let mut changed = ground;
            change(&mut changed);
            let bytes = ground_bytes(&changed);
            assert_eq!(bytes.len(), base.len());
            assert!(!seen.contains(&bytes), "two changes gave the same bytes");
            seen.push(bytes);
        }

        let state = {
            let mut state = bare_state();
            state.walls.push(Wall {
                centre: point(1, 2),
                half_width: Fx::from_int(3),
                half_height: Fx::from_int(4),
            });
            state.players.push(player(0, 0));
            state.players[0].cards.push(BattleCard {
                card: Card::Improved,
                kind: Some(UnitKind::Ranger),
                tech: None,
            });
            state.units.push(sample_unit());
            state.projectiles.push(sample_projectile());
            state.delayed_blasts.push(sample_blast());
            state.grounds.push(sample_ground());
            state.fields.push(DistanceField {
                team: TeamId(0),
                cells: vec![FieldCell {
                    dist: 7,
                    label: UnitId(1),
                }]
                .into(),
            });
            state
        };
        fn one_cell(dist: u16, label: u32) -> crate::field::FieldCells {
            let label = UnitId(label);
            vec![FieldCell { dist, label }].into()
        }
        let changes: [fn(&mut BattleState); 39] = [
            |s| s.tick += 1,
            |s| s.rng.s[0] += 1,
            |s| s.rng.s[3] -= 1,
            |s| s.next_projectile_id += 1,
            |s| s.spawn_count[0] += 1,
            |s| s.spawn_count[7] += 1,
            |s| s.arena_width += Fx::from_raw(1),
            |s| s.arena_height += Fx::from_raw(1),
            |s| s.walls[0].centre.x += Fx::from_raw(1),
            |s| s.walls[0].centre.y += Fx::from_raw(1),
            |s| s.walls[0].half_width += Fx::from_raw(1),
            |s| s.walls[0].half_height += Fx::from_raw(1),
            |s| s.walls.clear(),
            |s| s.players[0].slot.0 += 1,
            |s| s.players[0].team.0 += 1,
            |s| s.players[0].stats[0].max_hp += Fx::from_raw(1),
            |s| s.players[0].stats[16].barrier_hp += Fx::from_raw(1),
            |s| s.players[0].techs[0].0[0] += 1,
            |s| s.players[0].techs[15].0[51] += 1,
            |s| s.players[0].cards[0].card = Card::Reinforced,
            |s| s.players[0].cards[0].kind = None,
            |s| s.players[0].cards[0].tech = Some(Tech::RangeBoost),
            |s| s.players[0].cards.clear(),
            |s| s.players[0].beacon = Some(sample_beacon()),
            |s| s.spawns[0] += 1,
            |s| s.spawns[7] += 1,
            |s| s.units[0].kills += 1,
            |s| s.units[0].summon_ticks += 1,
            |s| s.units[0].copied = false,
            |s| s.units.clear(),
            |s| s.projectiles[0].damage += Fx::from_raw(1),
            |s| s.delayed_blasts[0].ticks_left -= 1,
            |s| s.delayed_blasts.clear(),
            |s| s.grounds[0].ticks_left -= 1,
            |s| s.grounds.clear(),
            |s| s.fields[0].team.0 += 1,
            |s| s.fields[0].cells = one_cell(8, 1),
            |s| s.fields[0].cells = one_cell(7, 2),
            |s| s.fields[0].cells = Vec::new().into(),
        ];
        let mut seen = vec![bytes_of(&state)];
        for change in changes {
            let mut changed = state.clone();
            change(&mut changed);
            let bytes = bytes_of(&changed);
            assert!(!seen.contains(&bytes), "two changes gave the same bytes");
            seen.push(bytes);
        }
    }

    #[test]
    fn hr9_each_of_the_twelve_stats_of_a_kind_is_written() {
        let mut state = bare_state();
        state.players.push(player(0, 0));
        let base = bytes_of(&state);
        let raw_1 = Fx::from_raw(1);
        let changes: [fn(&mut crate::state::EffectiveStats, Fx); 12] = [
            |s, d| s.max_hp += d,
            |s, d| s.damage += d,
            |s, d| s.attack_range += d,
            |s, d| s.min_range += d,
            |s, d| s.attacks_per_second += d,
            |s, d| s.projectile_speed_per_tick += d,
            |s, d| s.move_speed_per_tick += d,
            |s, d| s.radius += d,
            |s, d| s.armour += d,
            |s, d| s.splash_radius += d,
            |s, d| s.barrier_radius += d,
            |s, d| s.barrier_hp += d,
        ];
        // Stat n of kind 5 is the only `Fx` that differs, at its own place.
        let stats_at = 11 + 4 + 32 + 4 + 32 + 8 + 4 + 4 + 2;
        for (n, change) in changes.into_iter().enumerate() {
            let mut changed = state.clone();
            change(&mut changed.players[0].stats[5], raw_1);
            let bytes = bytes_of(&changed);
            let differing: Vec<usize> = (0..base.len()).filter(|&i| bytes[i] != base[i]).collect();
            assert_eq!(differing, [stats_at + (5 * 12 + n) * 4], "stat {n}");
        }
    }

    #[test]
    fn hr9_each_tech_level_of_each_kind_is_written_at_its_own_place() {
        let mut state = bare_state();
        state.players.push(player(0, 0));
        let base = bytes_of(&state);
        // The levels follow the 17 x 12 stats: one byte per tech number of
        // section 12.3 in order, kind after kind, and the level is the byte.
        let levels_at = 11 + 4 + 32 + 4 + 32 + 8 + 4 + 4 + 2 + 17 * 12 * 4;
        for kind in UnitKind::ALL {
            for tech in Tech::ALL {
                for level in [1, 2, 3] {
                    let mut changed = state.clone();
                    changed.players[0].techs[kind as usize].set(tech, level);
                    let bytes = bytes_of(&changed);
                    let at = levels_at + kind as usize * Tech::COUNT + (tech as usize - 1);
                    let differing: Vec<usize> =
                        (0..base.len()).filter(|&i| bytes[i] != base[i]).collect();
                    assert_eq!(differing, [at], "{tech:?} of {kind:?}");
                    assert_eq!(bytes[at], level);
                }
            }
        }
    }
}

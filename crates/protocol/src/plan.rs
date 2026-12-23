//! The bytes of a round plan and of a ban list (SPECS.md section 7.2).
//!
//! The `plan` of a `Reveal` is the postcard encoding of a round plan in a
//! build phase, or of a ban list in the ban phase. These functions only
//! decode: whether a plan follows the game's rules is judged by
//! `sim::rules::validate_plan` and `sim::rules::validate_ban_list`.

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sim::{
    Fx, PlannedBeacon, PlannedDrop, PlannedMove, PlannedPack, PlannedTech, RoundPlan, UnitId, Vec2,
};

use crate::envelope::{DecodeError, decode_postcard, encode_postcard};

/// R7.11: why the bytes of a revealed plan are not a plan. The event log
/// names these `decode` and `leftover` (section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlanDecodeError {
    /// The bytes do not decode.
    Decode,
    /// Bytes are left over after decoding.
    Leftover,
}

impl fmt::Display for PlanDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PlanDecodeError::Decode => "the plan's bytes do not decode",
            PlanDecodeError::Leftover => "bytes are left over after the plan",
        })
    }
}

/// A pack of a round plan as it travels: the fields of R8.21 in order.
#[derive(Serialize, Deserialize)]
struct WirePack {
    kind: u8,
    x: i32,
    y: i32,
    rotated: bool,
    first_unit_id: u32,
}

/// A drop as it travels: the fields of its pack, then its level (R20.8).
#[derive(Serialize, Deserialize)]
struct WireDrop {
    pack: WirePack,
    level: u8,
}

/// A tech purchase as it travels.
#[derive(Serialize, Deserialize)]
struct WireTech {
    kind: u8,
    tech: u8,
}

/// A move as it travels: the fields of R20.8 in order.
#[derive(Serialize, Deserialize)]
struct WireMove {
    first_unit_id: u32,
    x: i32,
    y: i32,
    rotated: bool,
}

/// A beacon as it travels: "three points as x, y": the circle's centre,
/// the bend and the end (R20.8).
#[derive(Serialize, Deserialize)]
struct WireBeacon {
    centre_x: i32,
    centre_y: i32,
    bend_x: i32,
    bend_y: i32,
    end_x: i32,
    end_y: i32,
}

/// A round plan as it travels: `packs`, then `techs`, then `levels`, then
/// the fields of R20.8.
#[derive(Serialize, Deserialize)]
struct WirePlan {
    packs: Vec<WirePack>,
    techs: Vec<WireTech>,
    levels: Vec<u32>,
    card: u8,
    card_kind: u8,
    card_tech: u8,
    card_pack: u32,
    drops: Vec<WireDrop>,
    moves: Vec<WireMove>,
    sells: Vec<u32>,
    beacon: Vec<WireBeacon>,
}

/// A point as the raw `Fx` values it travels as.
fn raw(point: Vec2) -> (i32, i32) {
    (point.x.raw(), point.y.raw())
}

/// The point of two raw `Fx` values.
fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_raw(x),
        y: Fx::from_raw(y),
    }
}

impl From<&PlannedMove> for WireMove {
    fn from(moved: &PlannedMove) -> WireMove {
        let (x, y) = raw(moved.centre);
        WireMove {
            first_unit_id: moved.first_unit_id.0,
            x,
            y,
            rotated: moved.rotated,
        }
    }
}

impl From<WireMove> for PlannedMove {
    fn from(moved: WireMove) -> PlannedMove {
        PlannedMove {
            first_unit_id: UnitId(moved.first_unit_id),
            centre: point(moved.x, moved.y),
            rotated: moved.rotated,
        }
    }
}

impl From<&PlannedBeacon> for WireBeacon {
    fn from(beacon: &PlannedBeacon) -> WireBeacon {
        let (centre_x, centre_y) = raw(beacon.centre);
        let (bend_x, bend_y) = raw(beacon.bend);
        let (end_x, end_y) = raw(beacon.end);
        WireBeacon {
            centre_x,
            centre_y,
            bend_x,
            bend_y,
            end_x,
            end_y,
        }
    }
}

impl From<WireBeacon> for PlannedBeacon {
    fn from(beacon: WireBeacon) -> PlannedBeacon {
        PlannedBeacon {
            centre: point(beacon.centre_x, beacon.centre_y),
            bend: point(beacon.bend_x, beacon.bend_y),
            end: point(beacon.end_x, beacon.end_y),
        }
    }
}

impl From<&PlannedPack> for WirePack {
    fn from(pack: &PlannedPack) -> WirePack {
        WirePack {
            kind: pack.kind,
            x: pack.centre.x.raw(),
            y: pack.centre.y.raw(),
            rotated: pack.rotated,
            first_unit_id: pack.first_unit_id.0,
        }
    }
}

impl From<WirePack> for PlannedPack {
    fn from(pack: WirePack) -> PlannedPack {
        PlannedPack {
            kind: pack.kind,
            centre: Vec2 {
                x: Fx::from_raw(pack.x),
                y: Fx::from_raw(pack.y),
            },
            rotated: pack.rotated,
            first_unit_id: UnitId(pack.first_unit_id),
        }
    }
}

impl From<&PlannedDrop> for WireDrop {
    fn from(drop: &PlannedDrop) -> WireDrop {
        WireDrop {
            pack: WirePack::from(&drop.pack),
            level: drop.level,
        }
    }
}

impl From<WireDrop> for PlannedDrop {
    fn from(drop: WireDrop) -> PlannedDrop {
        PlannedDrop {
            pack: PlannedPack::from(drop.pack),
            level: drop.level,
        }
    }
}

/// Reads bytes that must hold exactly one `T`.
fn decode_exactly<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, PlanDecodeError> {
    decode_postcard(bytes).map_err(|error| match error {
        DecodeError::Leftover => PlanDecodeError::Leftover,
        _ => PlanDecodeError::Decode,
    })
}

impl std::error::Error for PlanDecodeError {}

/// The bytes of a round plan (R8.21): `packs` as a list of `kind` `u8`, `x`
/// `i32`, `y` `i32`, `rotated` yes/no, `first_unit_id` `u32`; then `techs` as
/// a list of `kind` `u8`, `tech` `u8`; then `levels` as a list of `u32`, each
/// a pack's `first_unit_id` (R17.10); then the fields of R20.8: `card`,
/// `card_kind` and `card_tech` as `u8`, `card_pack` as `u32`, `drops` as a
/// list of packs, each followed by its `level` `u8`, `moves` as a list of `first_unit_id` `u32`, `x` `i32`, `y`
/// `i32`, `rotated` yes/no, `sells` as a list of `u32`, and `beacon` as a
/// list of six `i32`. `x` and `y` are the raw `Fx` values of a centre or a
/// point.
pub fn encode_round_plan(plan: &RoundPlan) -> Vec<u8> {
    encode_postcard(&WirePlan {
        packs: plan.packs.iter().map(WirePack::from).collect(),
        techs: plan
            .techs
            .iter()
            .map(|tech| WireTech {
                kind: tech.kind,
                tech: tech.tech,
            })
            .collect(),
        levels: plan.levels.iter().map(|pack| pack.0).collect(),
        card: plan.card,
        card_kind: plan.card_kind,
        card_tech: plan.card_tech,
        card_pack: plan.card_pack.0,
        drops: plan.drops.iter().map(WireDrop::from).collect(),
        moves: plan.moves.iter().map(WireMove::from).collect(),
        sells: plan.sells.iter().map(|pack| pack.0).collect(),
        beacon: plan.beacon.iter().map(WireBeacon::from).collect(),
    })
}

/// Reads the bytes of a round plan. Bytes left over make it an invalid plan.
pub fn decode_round_plan(bytes: &[u8]) -> Result<RoundPlan, PlanDecodeError> {
    let wire: WirePlan = decode_exactly(bytes)?;
    Ok(RoundPlan {
        packs: wire.packs.into_iter().map(PlannedPack::from).collect(),
        techs: wire
            .techs
            .into_iter()
            .map(|tech| PlannedTech {
                kind: tech.kind,
                tech: tech.tech,
            })
            .collect(),
        levels: wire.levels.into_iter().map(UnitId).collect(),
        card: wire.card,
        card_kind: wire.card_kind,
        card_tech: wire.card_tech,
        card_pack: UnitId(wire.card_pack),
        drops: wire.drops.into_iter().map(PlannedDrop::from).collect(),
        moves: wire.moves.into_iter().map(PlannedMove::from).collect(),
        sells: wire.sells.into_iter().map(UnitId).collect(),
        beacon: wire.beacon.into_iter().map(PlannedBeacon::from).collect(),
    })
}

/// The bytes of a ban list: a list of kind numbers as `u8` (R8.29).
pub fn encode_ban_list(kinds: &[u8]) -> Vec<u8> {
    encode_postcard(&kinds)
}

/// Reads the bytes of a ban list, as kind numbers that are not yet checked.
pub fn decode_ban_list(bytes: &[u8]) -> Result<Vec<u8>, PlanDecodeError> {
    decode_exactly(bytes)
}

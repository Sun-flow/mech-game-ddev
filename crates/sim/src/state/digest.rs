//! The canonical bytes of the state (SPECS.md rule R6.26).
//!
//! `sim` writes the bytes; hashing them into a digest with BLAKE3 is done by
//! `protocol` (section 5.1).

#![expect(
    unused_variables,
    clippy::ptr_arg,
    reason = "the bodies are placeholders until package 14 fills them; each appends to its vector"
)]

use super::{BattleState, Projectile, Unit};

/// R6.26: appends the digest input of `state` to `out`: the ASCII text
/// `mgd/state/1` followed by the state's fields in the order of section 6.5.
/// Integers are little-endian at their stated width; an `Fx` is its raw
/// `i32`; a list is a `u32` count followed by its items; a group whose size
/// the rules fix is written with no count; nothing else is written.
pub fn write_state_bytes(state: &BattleState, out: &mut Vec<u8>) {
    todo!()
}

/// Appends the canonical bytes of one unit to `out`: its fields in the order
/// of section 6.5, written as R6.26 says. The mismatch report hashes each
/// entity from these (section 13.4).
pub fn write_unit_bytes(unit: &Unit, out: &mut Vec<u8>) {
    todo!()
}

/// Appends the canonical bytes of one projectile to `out`, as
/// [`write_unit_bytes`] does for a unit.
pub fn write_projectile_bytes(projectile: &Projectile, out: &mut Vec<u8>) {
    todo!()
}

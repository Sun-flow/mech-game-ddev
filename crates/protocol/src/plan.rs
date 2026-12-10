//! The bytes of a round plan and of a ban list (SPECS.md section 7.2).
//!
//! The `plan` of a `Reveal` is the postcard encoding of a round plan in a
//! build phase, or of a ban list in the ban phase. These functions only
//! decode: whether a plan follows the game's rules is judged by
//! `sim::rules::validate_plan` and `sim::rules::validate_ban_list`.

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 5 fills them"
)]

use std::fmt;

use sim::RoundPlan;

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
        todo!()
    }
}

impl std::error::Error for PlanDecodeError {}

/// The bytes of a round plan (R8.21): `packs` as a list of `kind` `u8`, `x`
/// `i32`, `y` `i32`, `rotated` yes/no, `first_unit_id` `u32`; then `techs` as
/// a list of `kind` `u8`, `tech` `u8`. `x` and `y` are the raw `Fx` values of
/// the pack's centre.
pub fn encode_round_plan(plan: &RoundPlan) -> Vec<u8> {
    todo!()
}

/// Reads the bytes of a round plan. Bytes left over make it an invalid plan.
pub fn decode_round_plan(bytes: &[u8]) -> Result<RoundPlan, PlanDecodeError> {
    todo!()
}

/// The bytes of a ban list: a list of kind numbers as `u8` (R8.29).
pub fn encode_ban_list(kinds: &[u8]) -> Vec<u8> {
    todo!()
}

/// Reads the bytes of a ban list, as kind numbers that are not yet checked.
pub fn decode_ban_list(bytes: &[u8]) -> Result<Vec<u8>, PlanDecodeError> {
    todo!()
}

//! Draft and ban (SPECS.md rule R8.29).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 15 fills them"
)]

use super::{MatchState, PlanError};
use crate::data::UnitKind;

/// R8.29: checks one player's revealed pick list, given as kind numbers. A
/// list with more than 2 entries, a repeated kind or an unknown kind is an
/// invalid plan (R7.11): the error's fault is `BanList`.
pub fn validate_ban_list(picks: &[u8]) -> Result<Vec<UnitKind>, PlanError> {
    todo!()
}

/// R8.29: adds one player's valid picks to the banned set of the match, which
/// is the union of all players' picks.
pub fn apply_bans(state: &mut MatchState, picks: &[UnitKind]) {
    todo!()
}

/// Whether `kind` is banned in this match: it cannot be bought by anyone and
/// is absent from every shop (domain rule 16).
pub fn is_banned(state: &MatchState, kind: UnitKind) -> bool {
    todo!()
}

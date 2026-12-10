//! The re-run (SPECS.md section 13.4).
//!
//! Owned by package 24, which fills in the body in this file.

#![expect(
    unused_variables,
    reason = "the body is a placeholder until package 24 fills it"
)]

use protocol::MismatchReport;

use super::request::ReportRequest;

/// Section 13.4: runs the battle of the request again from its recorded
/// inputs and returns the report, touching nothing else.
///
/// The report holds the match, round, attempt and player; the match file as
/// handed in; `first_bad_tick`, the lowest tick at which a received digest
/// differed from the local one, a digest with no counterpart counting at the
/// tick section 7.5 gives it; every digest of the request; whether this
/// second run reproduced the digests this client sent; and the window of
/// ticks before `first_bad_tick` with a hash per unit and projectile.
///
/// The match file comes from this client's own memory, but the function is
/// also called by tools on files, so nothing in it may panic on its input
/// (R5.5).
pub fn rerun(request: &ReportRequest) -> MismatchReport {
    todo!()
}

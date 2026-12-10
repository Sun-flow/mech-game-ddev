//! The re-run that builds a mismatch report (SPECS.md section 13.4).
//!
//! Owned by package 24, which fills in the body in `rerun.rs` and may add
//! private submodules beneath it. This file and `request.rs` belong to the
//! interface.
//!
//! When a round is not verified (R7.12), the session returns a
//! [`ReportRequest`] from its update. `game` hands it to its worker thread
//! (section 5.3), which calls [`rerun()`] and hands the report to `gamelog`;
//! tests call [`rerun()`] directly.

mod request;
mod rerun;

pub use request::ReportRequest;
pub use rerun::rerun;

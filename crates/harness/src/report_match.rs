//! `mech-harness report-match REPORT --out FILE` (SPECS.md section 13.5,
//! Q303): writes out the match file a mismatch report holds, so that `run`
//! and `verify` replay it.

use std::path::Path;

use crate::compare::read_report;
use crate::{fail, usage, write_match_file};

/// What it prints for a report it cannot use.
const CANNOT_READ: &str = "That mismatch report could not be read.";

/// `mech-harness report-match REPORT --out FILE`, the two in either order.
pub fn report_match_command(args: &[String]) -> u8 {
    let Some((report, out)) = parse(args) else {
        return usage();
    };
    match read_match_file(report) {
        Some(match_file) => write_match_file(Path::new(out), &match_file),
        None => fail(CANNOT_READ),
    }
}

/// REPORT and `--out FILE`, in either order; anything else is not
/// understood.
fn parse(args: &[String]) -> Option<(&str, &str)> {
    match args {
        [report, flag, out] | [flag, out, report] if flag == "--out" && report != "--out" => {
            Some((report, out))
        }
        _ => None,
    }
}

/// The match file the report at `path` holds in its `match_file` field:
/// `None` when the report cannot be read or that field is empty. The match
/// file itself is not checked here: `run` does that.
fn read_match_file(path: &str) -> Option<Vec<u8>> {
    let report = read_report(path)?;
    (!report.match_file.is_empty()).then_some(report.match_file)
}

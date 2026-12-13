//! `mech-harness report-match REPORT --out FILE` (SPECS.md section 13.5,
//! Q303): writes out the match file a mismatch report holds, so that `run`
//! and `verify` replay it.

use std::path::Path;

use gamelog::report_from_json;

use crate::usage;

/// What it prints for a report it cannot use.
const CANNOT_READ: &str = "That mismatch report could not be read.";

/// What it prints when FILE cannot be written.
const CANNOT_WRITE: &str = "The match file could not be written.";

/// `mech-harness report-match REPORT --out FILE`, the two in either order.
pub fn report_match_command(args: &[String]) -> u8 {
    let Some((report, out)) = parse(args) else {
        return usage();
    };
    let Some(match_file) = read_match_file(report) else {
        eprintln!("{CANNOT_READ}");
        return 1;
    };
    // Written as match files are (section 13.3): to `FILE.tmp` beside it,
    // which then replaces it.
    match gamelog::write_replacing(Path::new(out), &match_file) {
        Ok(()) => 0,
        Err(_) => {
            eprintln!("{CANNOT_WRITE}");
            1
        }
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
    let text = std::fs::read_to_string(path).ok()?;
    let report = report_from_json(&text).ok()?;
    (!report.match_file.is_empty()).then_some(report.match_file)
}

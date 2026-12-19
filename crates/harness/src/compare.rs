//! `mech-harness compare REPORT_A REPORT_B` (SPECS.md section 13.4): where
//! two mismatch reports' windows first part.

use gamelog::report_from_json;
use protocol::MismatchReport;
use protocol::report::{EntityHash, ReportTick};

use crate::{fail, print_all, usage};

/// `mech-harness compare REPORT_A REPORT_B`.
pub fn compare_command(args: &[String]) -> u8 {
    let [path_a, path_b] = args else {
        return usage();
    };
    let (Some(a), Some(b)) = (read_report(path_a), read_report(path_b)) else {
        return fail("A mismatch report could not be read.");
    };
    match first_difference(&a.window, &b.window) {
        Some((tick, entity)) => print_all(&format!("tick {tick}\n{entity}\n")),
        None => {
            // "If the two windows share no tick or do not differ, it prints
            // `no difference` and exits with status 1."
            print_all("no difference\n");
            1
        }
    }
}

/// Reads the report at `path`, or `None` when it cannot be read: for
/// `compare` and `report-match`.
pub(crate) fn read_report(path: &str) -> Option<MismatchReport> {
    let text = std::fs::read_to_string(path).ok()?;
    report_from_json(&text).ok()
}

/// The first tick both windows hold at which their digests differ, with
/// the line naming the first entity there that differs: `unit ID`,
/// `projectile ID` or `state`.
fn first_difference(a: &[ReportTick], b: &[ReportTick]) -> Option<(u32, String)> {
    let mut ticks: Vec<u32> = a.iter().map(|tick| tick.tick).collect();
    ticks.sort_unstable();
    ticks.dedup();
    ticks.into_iter().find_map(|tick| {
        let in_a = a.iter().find(|held| held.tick == tick)?;
        let in_b = b.iter().find(|held| held.tick == tick)?;
        (in_a.digest != in_b.digest).then(|| (tick, entity_line(in_a, in_b)))
    })
}

/// Units by ID, then projectiles by ID: the first whose hash differs or that
/// only one side has; `state` when none does.
fn entity_line(a: &ReportTick, b: &ReportTick) -> String {
    if let Some(id) = first_differing(&a.units, &b.units) {
        return format!("unit {id}");
    }
    if let Some(id) = first_differing(&a.projectiles, &b.projectiles) {
        return format!("projectile {id}");
    }
    "state".to_string()
}

/// The lowest ID that only one list has, or whose hash differs.
fn first_differing(a: &[EntityHash], b: &[EntityHash]) -> Option<u32> {
    let mut ids: Vec<u32> = a.iter().chain(b).map(|entity| entity.id).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .find(|id| hash_of(a, *id) != hash_of(b, *id))
}

/// The hash of the entity `id` in `list`, the first listed if it is there
/// twice.
fn hash_of(list: &[EntityHash], id: u32) -> Option<[u8; 8]> {
    list.iter()
        .find(|entity| entity.id == id)
        .map(|entity| entity.hash)
}

//! The re-run (SPECS.md section 13.4).
//!
//! Owned by package 24, which fills in the body in this file and its private
//! submodules:
//!
//! | File | Holds |
//! | --- | --- |
//! | `rerun/first_bad.rs` | The first bad tick, from the digests seen (section 7.5) |
//! | `rerun/rebuild.rs` | The battle of a round and attempt, built again from the match file (section 13.3) |
//! | `rerun/round_robin.rs` | The same for one board of a round robin (sections 16.3 and 16.9) |
//! | `rerun/ticks.rs` | Running a battle tick by tick, with the fault injection (section 13.7) |
//! | `rerun/second_run.rs` | The second run: its digests and its window (section 13.4) |

mod first_bad;
mod rebuild;
mod round_robin;
mod second_run;
mod ticks;

use protocol::MismatchReport;
use protocol::match_file::encode_match_file;
use protocol::report::ReportDigest;

use self::second_run::SecondRun;
use super::request::ReportRequest;

/// How many ticks before the first bad tick the window starts.
const WINDOW_TICKS_BEFORE: u32 = 30;

/// Section 13.4: runs the battle of the request again from its recorded
/// inputs and returns the report, touching nothing else.
///
/// The report holds the match, round, attempt, board and player; the match file as
/// handed in; `first_bad_tick`, the lowest tick at which a received digest
/// differed from the local one, a digest with no counterpart counting at the
/// tick section 7.5 gives it; every digest of the request; whether this
/// second run reproduced the digests this client sent; and the window of
/// ticks before `first_bad_tick` with a hash per unit and projectile.
///
/// The match file comes from this client's own memory, but the function is
/// also called by tools on files, so nothing in it may panic on its input
/// (R5.5).
///
/// Where the request leaves something open, it reads as follows. When no
/// received digest differs, the first bad tick is the local final tick (0
/// without one), so that the window shows the end of the battle. When the
/// battle cannot be built from the file (an unknown layout, a round,
/// attempt or board the file does not give, a plan of the round that is not
/// valid),
/// the window is empty and the report is not self-consistent. The window
/// ends early if the second run's battle ends before the first bad tick.
pub fn rerun(request: &ReportRequest) -> MismatchReport {
    let first_bad_tick = first_bad::first_bad_tick(&request.digests, request.player)
        .or_else(|| first_bad::local_final_tick(&request.digests, request.player))
        .unwrap_or(0);
    let window = first_bad_tick.saturating_sub(WINDOW_TICKS_BEFORE)..=first_bad_tick;
    let sent: Vec<ReportDigest> = request
        .digests
        .iter()
        .filter(|digest| digest.player == request.player)
        .copied()
        .collect();
    let last_sent_tick = sent.iter().map(|digest| digest.tick).max().unwrap_or(0);
    let second_run = rebuild::battle_of(
        &request.match_file,
        request.round,
        request.attempt,
        request.board,
        request.corrupt_tick,
    )
    .map(|battle| {
        second_run::run(
            battle,
            request.corrupt_tick,
            window,
            first_bad_tick.max(last_sent_tick),
        )
    });
    let self_consistent = second_run.as_ref().is_some_and(|run| run.reproduces(&sent));
    MismatchReport {
        match_id: request.match_file.match_id,
        round: request.round,
        attempt: request.attempt,
        board: request.board,
        player: request.player,
        match_file: encode_match_file(&request.match_file),
        first_bad_tick,
        digests: request.digests.clone(),
        self_consistent,
        window: second_run.map(SecondRun::into_window).unwrap_or_default(),
    }
}

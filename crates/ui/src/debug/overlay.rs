//! The debug overlay (SPECS.md section 13.7, `debug.overlay`): tick time,
//! unit and projectile counts, the current tick, the last digest, the status
//! (verified, not verified, not confirmed) and result code of the last
//! finished round and of the match, frame time, the connection path and the
//! round trip of the last `Ping`. The statuses and result codes come from
//! the view of the match (`MatchView::last_round` and
//! `MatchView::match_check`); the result screens show neither.
//!
//! Owned by package 31, which fills in this file and chooses the fields of
//! [`State`].
//!
//! The overlay is a debug screen: English only, not in the text table and
//! outside the accessibility checks (section 13.7). It has no control, so
//! nothing in it takes focus or a key. It works in an online match too.

use egui::{Align2, Id, RichText};
use protocol::event::PathKind;
use protocol::hash::to_hex;
use protocol::match_file::AttemptStatus;
use session::view::{PhaseView, Place, View};

use crate::base::context::ScreenContext;
use crate::base::theme::{COLOURS, PANEL_MARGIN_POINTS, colour};
use crate::frame::DebugTimings;

#[cfg(test)]
mod tests;

/// What it keeps from one frame to the next: nothing; every line comes from
/// the frame's input.
#[derive(Debug, Default)]
pub struct State {
    _private: (),
}

/// Shows it for one frame, when it is open: a block of lines in the
/// monospace font at the upper left, over the screen.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let _ = state;
    let lines = lines(context.input.view, &context.input.app.timings);
    egui::Area::new(Id::unique("debug_overlay"))
        .anchor(
            Align2::LEFT_TOP,
            egui::vec2(PANEL_MARGIN_POINTS, PANEL_MARGIN_POINTS * 4.0),
        )
        .interactable(false)
        .order(egui::Order::Debug)
        .show(context.egui, |ui| {
            egui::Frame::new()
                .fill(colour(COLOURS.panel))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    for line in &lines {
                        ui.label(RichText::new(line).monospace().small());
                    }
                });
        });
}

/// The overlay's lines for this frame, in the order of section 13.7.
fn lines(view: &View<'_>, timings: &DebugTimings) -> Vec<String> {
    let mut lines = vec![format!(
        "Tick time: last {}, average {}",
        milliseconds(timings.tick_last_us),
        milliseconds(timings.tick_average_us)
    )];
    let in_match = match &view.place {
        Place::Match(in_match) => Some(in_match),
        Place::Menu | Place::Lobby(_) => None,
    };
    let battle = in_match.and_then(|in_match| match &in_match.phase {
        PhaseView::Battle(battle) => Some(battle.battle),
        PhaseView::Result(result) => Some(result.battle),
        PhaseView::Ban(_) | PhaseView::Build(_) | PhaseView::GameOver(_) => None,
    });
    match battle {
        Some(battle) => {
            let living = battle.units.iter().filter(|unit| unit.alive).count();
            lines.push(format!(
                "Units: {living}  Projectiles: {}",
                battle.projectiles.len()
            ));
            lines.push(format!("Tick: {}", battle.tick));
        }
        None => {
            lines.push("Units: -  Projectiles: -".to_string());
            lines.push("Tick: -".to_string());
        }
    }
    lines.push(match in_match.and_then(|in_match| in_match.last_digest) {
        Some(digest) => format!(
            "Last digest: tick {} {}",
            digest.tick,
            to_hex(&digest.digest.0)
        ),
        None => "Last digest: -".to_string(),
    });
    lines.push(match in_match.and_then(|in_match| in_match.last_round) {
        Some(check) => format!(
            "Last round: round {} attempt {}, {}, result code {}",
            check.round,
            check.attempt,
            status_words(check.status),
            check.digest.result_code()
        ),
        None => "Last round: -".to_string(),
    });
    lines.push(match in_match.and_then(|in_match| in_match.match_check) {
        Some(check) => format!(
            "Match: {}, result code {}",
            status_words(check.status),
            check.digest.result_code()
        ),
        None => "Match: -".to_string(),
    });
    lines.push(format!("Frame time: {}", milliseconds(timings.frame_us)));
    if view.online.connections.is_empty() {
        lines.push("Connection: none".to_string());
    }
    for connection in &view.online.connections {
        let path = match connection.path {
            PathKind::Direct => "direct",
            PathKind::Relay => "relayed",
        };
        let round_trip = connection
            .round_trip_ms
            .map_or_else(|| "-".to_string(), |ms| format!("{ms} ms"));
        lines.push(format!(
            "Connection to player {}: {path}, last Ping round trip {round_trip}",
            connection.slot.0
        ));
    }
    lines
}

/// A status in the words of section 13.7.
fn status_words(status: AttemptStatus) -> &'static str {
    match status {
        AttemptStatus::Verified => "verified",
        AttemptStatus::NotVerified => "not verified",
        AttemptStatus::NotConfirmed => "not confirmed",
        AttemptStatus::NotFinished => "not finished",
    }
}

/// Microseconds as milliseconds with three decimals, e.g. `1.250 ms`.
fn milliseconds(micros: u32) -> String {
    format!("{}.{:03} ms", micros / 1_000, micros % 1_000)
}

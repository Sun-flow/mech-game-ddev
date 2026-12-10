//! The diagnostics file (SPECS.md section 13.2): `tracing` output, and the
//! `log` output of dependencies, go to `diag-YYYYMMDD-INSTANCE.log`. Our own
//! crates log at the diagnostics level; other crates at warn; the network
//! library and the crates it brings in not at all unless network diagnostics
//! is on, and then at debug. A change of level takes effect when applied.
//!
//! The `tracing` subscriber is global to a process, so this file holds one
//! test, which runs alone in its own process.

mod common;

use common::{diag_path, read_lines, remove_folders, temp_folders};
use gamelog::{DiagLevel, GameLog, Levels, LogConfig};
use protocol::EventLevel;
use tracing_log::log;

fn levels(diag_level: DiagLevel, network_diagnostics: bool) -> Levels {
    Levels {
        event_level: EventLevel::Normal,
        diag_level,
        network_diagnostics,
    }
}

/// Writes one line of every kind at one step of the test; each message
/// names its step and what it is, so the file can be searched for it.
fn emit_all(step: &str) {
    tracing::error!(target: "session::online", "{step}-ours-error");
    tracing::warn!(target: "session::online", "{step}-ours-warn");
    tracing::info!(target: "session", "{step}-ours-info");
    tracing::debug!(target: "net::network", "{step}-ours-debug");
    tracing::trace!(target: "sim", "{step}-ours-trace");
    tracing::info!(target: "mech_game", "{step}-binary-info");

    tracing::error!(target: "wgpu_core::device", "{step}-dep-error");
    tracing::warn!(target: "winit::platform", "{step}-dep-warn");
    tracing::info!(target: "wgpu_hal::vulkan", "{step}-dep-info");
    tracing::debug!(target: "naga", "{step}-dep-debug");

    tracing::error!(target: "iroh::socket", "{step}-net-error");
    tracing::warn!(target: "iroh_relay::client", "{step}-net-warn");
    tracing::info!(target: "noq_proto::connection", "{step}-net-info");
    tracing::debug!(target: "portmapper", "{step}-net-debug");
    tracing::trace!(target: "iroh", "{step}-net-trace");

    log::warn!(target: "wgpu_hal::gles", "{step}-log-dep-warn");
    log::info!(target: "wgpu_hal::gles", "{step}-log-dep-info");
    log::error!(target: "rustls::conn", "{step}-log-net-error");
    log::debug!(target: "netwatch::interfaces", "{step}-log-net-debug");
}

fn assert_written(lines: &[String], step: &str, written: &[&str], dropped: &[&str]) {
    for what in written {
        let marker = format!("{step}-{what}");
        assert!(
            lines.iter().any(|line| line.contains(&marker)),
            "{marker} is written"
        );
    }
    for what in dropped {
        let marker = format!("{step}-{what}");
        assert!(
            !lines.iter().any(|line| line.contains(&marker)),
            "{marker} is dropped"
        );
    }
}

#[test]
fn diagnostics_follow_the_levels_of_section_13_2() {
    let folders = temp_folders("diag");
    let config = LogConfig {
        instance: "main".into(),
        log_dir: None,
        levels: levels(DiagLevel::Info, false),
    };
    let log = GameLog::start_in(folders.clone(), config).unwrap();

    emit_all("info");
    log.set_levels(levels(DiagLevel::Debug, true));
    emit_all("debug");
    log.set_levels(levels(DiagLevel::Error, false));
    emit_all("error");
    log.set_levels(levels(DiagLevel::Warn, true));
    emit_all("warn");
    log.flush();

    let lines = read_lines(&diag_path(&folders, "main"));
    assert_written(
        &lines,
        "info",
        &[
            "ours-error",
            "ours-warn",
            "ours-info",
            "binary-info",
            "dep-error",
            "dep-warn",
            "log-dep-warn",
        ],
        &[
            "ours-debug",
            "ours-trace",
            "dep-info",
            "dep-debug",
            "net-error",
            "net-warn",
            "net-info",
            "net-debug",
            "net-trace",
            "log-dep-info",
            "log-net-error",
            "log-net-debug",
        ],
    );
    assert_written(
        &lines,
        "debug",
        &[
            "ours-error",
            "ours-warn",
            "ours-info",
            "ours-debug",
            "dep-error",
            "dep-warn",
            "net-error",
            "net-warn",
            "net-info",
            "net-debug",
            "log-dep-warn",
            "log-net-error",
            "log-net-debug",
        ],
        &[
            "ours-trace",
            "dep-info",
            "dep-debug",
            "net-trace",
            "log-dep-info",
        ],
    );
    assert_written(
        &lines,
        "error",
        &["ours-error", "dep-error", "dep-warn", "log-dep-warn"],
        &[
            "ours-warn",
            "ours-info",
            "binary-info",
            "net-error",
            "net-warn",
            "log-net-error",
        ],
    );
    assert_written(
        &lines,
        "warn",
        &[
            "ours-error",
            "ours-warn",
            "net-error",
            "net-debug",
            "dep-warn",
        ],
        &["ours-info", "ours-debug", "net-trace", "dep-info"],
    );

    // A diagnostics line starts with its UTC time.
    let line = lines
        .iter()
        .find(|line| line.contains("info-ours-info"))
        .unwrap();
    assert!(common::is_rfc3339_millis_utc(&line[..24]), "{line}");
    drop(log);

    // A log started later in the same process gets the diagnostics.
    let folders_2 = temp_folders("diag-again");
    let config = LogConfig {
        instance: "main".into(),
        log_dir: None,
        levels: levels(DiagLevel::Info, false),
    };
    let log = GameLog::start_in(folders_2.clone(), config).unwrap();
    tracing::info!(target: "ui", "second-log-info");
    log.flush();
    let lines = read_lines(&diag_path(&folders_2, "main"));
    assert!(lines.iter().any(|line| line.contains("second-log-info")));
    drop(log);
    remove_folders(&folders);
    remove_folders(&folders_2);
}

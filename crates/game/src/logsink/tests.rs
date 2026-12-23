//! SPECS.md sections 5.4 (step 2), 13.2 and 13.3: what an update returns is
//! handed to the log in an order that lets the log name a match file.

use std::path::PathBuf;

use protocol::event::PhaseName;
use protocol::match_file::encode_match_file;
use protocol::{EventContext, EventKind, EventLevel, GameEvent, MatchFile, MatchId};

use super::test_support::{Entry, Recording, match_file, temp_folder};
use super::{FileLog, LogSink, NoLog, hand_to_log, levels_of, log_dir_of};

fn phase(id: u8, phase: PhaseName) -> GameEvent {
    GameEvent {
        context: EventContext {
            match_id: Some(MatchId([id; 16])),
            ..EventContext::default()
        },
        kind: EventKind::PhaseStarted { phase },
    }
}

#[test]
fn game_events_reach_the_log_in_order_and_before_the_match_files_of_the_update() {
    // `match_started` must reach the log before the first match file, so
    // that the file is dated by the start of the match (section 13.3).
    let log = Recording::default();
    let events = vec![
        phase(7, PhaseName::Result),
        phase(7, PhaseName::GameOver),
        phase(7, PhaseName::Build),
    ];
    let files = vec![match_file(7), match_file(8)];
    hand_to_log(&log, events.clone(), files.clone());
    assert_eq!(
        log.entries(),
        vec![
            Entry::Event(events[0].clone()),
            Entry::Event(events[1].clone()),
            Entry::Event(events[2].clone()),
            Entry::MatchFile(MatchId([7; 16]), encode_match_file(&files[0])),
            Entry::MatchFile(MatchId([8; 16]), encode_match_file(&files[1])),
        ]
    );
}

#[test]
fn an_update_with_nothing_for_the_log_writes_nothing() {
    let log = Recording::default();
    hand_to_log(&log, Vec::new(), Vec::new());
    assert_eq!(log.entries(), Vec::new());
}

#[test]
fn the_logging_settings_become_the_logs_levels() {
    let mut logging = settings::Settings::default().logging;
    let levels = levels_of(&logging);
    assert_eq!(levels.event_level, EventLevel::Normal);
    assert_eq!(levels.diag_level, gamelog::DiagLevel::Warn);
    assert!(!levels.network_diagnostics);

    logging.event_level = settings::EventLevel::Detail;
    logging.network_diagnostics = true;
    for (setting, level) in [
        (settings::DiagLevel::Error, gamelog::DiagLevel::Error),
        (settings::DiagLevel::Warn, gamelog::DiagLevel::Warn),
        (settings::DiagLevel::Info, gamelog::DiagLevel::Info),
        (settings::DiagLevel::Debug, gamelog::DiagLevel::Debug),
    ] {
        logging.diag_level = setting;
        let levels = levels_of(&logging);
        assert_eq!(levels.diag_level, level);
        assert_eq!(levels.event_level, EventLevel::Detail);
        assert!(levels.network_diagnostics);
    }
}

#[test]
fn the_command_line_wins_over_the_settings_for_the_log_folder() {
    // Section 13.1: "`--log-dir`, which wins".
    let mut logging = settings::Settings::default().logging;
    assert_eq!(log_dir_of(None, &logging), None);
    logging.log_dir = "from-settings".to_string();
    assert_eq!(
        log_dir_of(None, &logging),
        Some(PathBuf::from("from-settings"))
    );
    assert_eq!(
        log_dir_of(Some(&PathBuf::from("from-option")), &logging),
        Some(PathBuf::from("from-option"))
    );
}

#[test]
fn a_game_with_no_log_carries_on() {
    let log = NoLog;
    log.event(phase(1, PhaseName::Build));
    log.save_match_file(match_file(1));
    assert_eq!(log.keep_match_file(MatchId([1; 16])), None);
    assert_eq!(log.data_folder(), None);
    log.flush();
}

#[test]
fn keeping_a_match_file_gives_its_name_and_moves_it() {
    // Section 13.3: "Save match file" moves the file to `matches/kept/`;
    // the Game over screen shows the file's name (section 10.8).
    let data = temp_folder("keep");
    let log = FileLog::start_in(&data, "keep-test").expect("a log in the test folder");
    let id = MatchId([0x5A; 16]);
    let file = MatchFile {
        match_id: id,
        ..match_file(0)
    };
    // The match was never saved: there is nothing to keep.
    assert_eq!(log.keep_match_file(id), None);

    hand_to_log(&log, Vec::new(), vec![file]);
    let name = log.keep_match_file(id).expect("the kept file's name");
    // The file of the test has no seats, so no people.
    assert!(name.starts_with("AI_duel_"), "{name}");
    assert!(name.ends_with(".mgm"), "{name}");
    assert!(data.join("matches").join("kept").join(&name).is_file());
    assert!(!data.join("matches").join(&name).exists());
    // Asked again, the name is the same.
    assert_eq!(log.keep_match_file(id), Some(name));
    assert_eq!(log.data_folder(), Some(data.clone()));
    drop(log);
    let _ = std::fs::remove_dir_all(&data);
}

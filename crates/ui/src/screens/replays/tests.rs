//! Tests of the Replays screen against SPECS.md section 10.16 (with 10.1 and
//! R11.8): its rows, its keys and buttons, its states, and the checks every
//! screen passes.

use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::base::access::harness::{
    Checks, Fixture, check_screen_with, click, driven_harness, focused_label, menu_view, press,
    requests, shows, shows_part, stops,
};
use crate::base::context::ScreenRequest;

fn at(day: u8, hour: u8, minute: u8) -> Option<LocalTime> {
    Some(LocalTime {
        year: 2026,
        month: 12,
        day,
        hour,
        minute,
    })
}

fn seat(slot: u8, name: &str) -> ReplayName {
    ReplayName {
        slot,
        name: name.to_string(),
    }
}

fn duel(mode: ReplayMode, a: &str, b: &str, rounds: u32, result: ReplayResult) -> ReplaySummary {
    ReplaySummary::Match {
        mode,
        players: ReplayPlayers::Duel([seat(0, a), seat(1, b)]),
        rounds,
        first_round: 1,
        result,
    }
}

fn row(name: &str, saved: bool, played: Option<LocalTime>, summary: ReplaySummary) -> ReplayRow {
    ReplayRow {
        name: name.to_string(),
        place: if saved {
            ReplayPlace::Saved
        } else {
            ReplayPlace::Recent
        },
        played,
        summary,
    }
}

/// The rows of the mockup (`context/design/mockups/10-16-replays.png`),
/// with a Recent file that cannot be read in place of its last row.
fn mockup_rows() -> Vec<ReplayRow> {
    vec![
        row(
            "match-20261213-130500-0a000001.mgm",
            true,
            at(13, 14, 5),
            duel(
                ReplayMode::Duel,
                "Kestrel",
                "Halcyon",
                6,
                ReplayResult::Won(seat(0, "Kestrel")),
            ),
        ),
        row(
            "match-20261212-204000-0a000002.mgm",
            true,
            at(12, 21, 40),
            duel(
                ReplayMode::DuelAgainstAi,
                "Kestrel",
                "Bastion",
                4,
                ReplayResult::Won(seat(1, "Bastion")),
            ),
        ),
        row(
            "match-20261211-171200-0a000003.mgm",
            true,
            at(11, 18, 12),
            ReplaySummary::OtherVersion("0.2.0".to_string()),
        ),
        row(
            "match-20261213-143000-0a000004.mgm",
            false,
            at(13, 15, 30),
            duel(
                ReplayMode::DuelAgainstAi,
                "Kestrel",
                "",
                3,
                ReplayResult::NotFinished,
            ),
        ),
        row(
            "match-20261213-122200-0a000005.mgm",
            false,
            at(13, 13, 22),
            duel(ReplayMode::Duel, "Marlin", "Kestrel", 1, ReplayResult::Draw),
        ),
        row(
            "match-20261213-115100-0a000006.mgm",
            false,
            at(13, 12, 51),
            ReplaySummary::Unreadable,
        ),
    ]
}

/// The label of the first row: its cells, joined.
const FIRST: &str = "13 Dec 2026, 14:05, Duel, Kestrel vs Halcyon, 6 rounds, Kestrel won";
/// The label of the second row.
const SECOND: &str =
    "12 Dec 2026, 21:40, Duel against the AI, Kestrel vs Bastion, 4 rounds, Bastion won";
/// The label of the first Recent row: the AI seat has no name of its own.
const FIRST_RECENT: &str =
    "13 Dec 2026, 15:30, Duel against the AI, Kestrel vs Player 2, 3 rounds, Not finished";

/// A fixture in which `game` has read `rows`.
fn fixture_with(rows: Vec<ReplayRow>) -> Fixture {
    let rows: &'static [ReplayRow] = Box::leak(rows.into_boxed_slice());
    let mut fixture = Fixture::default();
    fixture.app.replays.rows = Some(rows);
    fixture
}

/// R11.8: the screen passes the checks of every screen at every scale,
/// with the mockup's rows, while the files are read, and with none.
#[test]
fn r11_8_the_screen_passes_the_checks() {
    let view = menu_view();
    for fixture in [
        fixture_with(mockup_rows()),
        Fixture::default(),
        fixture_with(Vec::new()),
    ] {
        check_screen_with(&view, &fixture, Checks::STANDARD, State::default, show);
    }
}

/// Section 10.16: the list is read "when the screen opens": it asks once,
/// and until the files are read the list shows "Reading matches..." and
/// Watch and Save are disabled.
#[test]
fn section_10_16_the_files_are_asked_for_once_and_read() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    harness.run_ok();
    assert_eq!(requests(&harness), [AppRequest::ListReplays]);
    assert!(shows(&harness, "Reading matches..."));
    assert!(shows(&harness, "Replays"));
    assert!(shows(
        &harness,
        "Matches you saved stay until you delete them; the 20 newest of the others are kept."
    ));
    assert!(harness.get_by_label("Watch").accesskit_node().is_disabled());
    assert!(harness.get_by_label("Save").accesskit_node().is_disabled());
}

/// Section 10.16, "Default": the newest row that can be chosen is chosen,
/// Saved before Recent, and focus is on the list; a Saved match chosen
/// disables Save, so Tab visits the list, Watch, Open data folder and Back.
#[test]
fn section_10_16_opens_on_the_newest_saved_match() {
    let view = menu_view();
    let mut harness = driven_harness(&view, fixture_with(mockup_rows()), show);
    assert_eq!(focused_label(&harness).as_deref(), Some(FIRST));
    assert_eq!(
        harness.state().state.state.chosen(),
        Some(("match-20261213-130500-0a000001.mgm", &ReplayPlace::Saved))
    );
    assert!(harness.get_by_label("Save").accesskit_node().is_disabled());
    assert_eq!(
        stops(&mut harness),
        [FIRST, "Watch", "Open data folder", "Back"]
    );
}

/// Section 10.16: the groups, their column headings, and each row's cells;
/// an empty name reads "Player 2"; "1 round"; the disabled rows of another
/// version and of a file that cannot be read.
#[test]
fn section_10_16_the_rows() {
    let view = menu_view();
    let harness = driven_harness(&view, fixture_with(mockup_rows()), show);
    for words in [
        "Saved", "Recent", "Played", "Mode", "Players", "Rounds", "Result",
    ] {
        assert!(shows(&harness, words), "{words}");
    }
    assert!(shows(&harness, SECOND));
    assert!(shows(&harness, FIRST_RECENT));
    assert!(shows(
        &harness,
        "13 Dec 2026, 13:22, Duel, Marlin vs Kestrel, 1 round, Draw"
    ));
    assert!(shows(&harness, "Made by version 0.2.0: cannot be watched"));
    assert!(shows(&harness, "11 Dec 2026, 18:12"));
    assert!(shows(&harness, "Cannot be read"));
    let disabled = harness.get_by_label("Cannot be read");
    assert!(disabled.accesskit_node().is_disabled(), "a disabled row");
}

/// Section 10.16, "Controls": Up and Down move through the rows that can be
/// chosen, passing over the disabled ones; a Recent match chosen enables
/// Save, which Tab visits after Watch.
#[test]
fn section_10_16_up_and_down_pass_over_disabled_rows() {
    let view = menu_view();
    let mut harness = driven_harness(&view, fixture_with(mockup_rows()), show);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused_label(&harness).as_deref(), Some(SECOND));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused_label(&harness).as_deref(), Some(FIRST_RECENT));
    assert_eq!(
        harness.state().state.state.chosen(),
        Some(("match-20261213-143000-0a000004.mgm", &ReplayPlace::Recent))
    );
    assert_eq!(
        stops(&mut harness),
        [FIRST_RECENT, "Watch", "Save", "Open data folder", "Back"]
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(focused_label(&harness).as_deref(), Some(SECOND));
}

/// Section 10.16: Enter on a row watches it, as Watch does.
#[test]
fn section_10_16_enter_on_a_row_and_watch_watch_it() {
    let view = menu_view();
    let mut harness = driven_harness(&view, fixture_with(mockup_rows()), show);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let watch_first = AppRequest::WatchReplay {
        name: "match-20261213-130500-0a000001.mgm".to_string(),
        place: ReplayPlace::Saved,
    };
    assert_eq!(
        requests(&harness),
        [AppRequest::ListReplays, watch_first.clone()]
    );
    click(&mut harness, "Watch");
    assert_eq!(
        requests(&harness),
        [AppRequest::ListReplays, watch_first.clone(), watch_first]
    );
}

/// Section 10.16: a click chooses a row; a double click watches it.
#[test]
fn section_10_16_a_click_chooses_and_a_double_click_watches() {
    let view = menu_view();
    let mut harness = driven_harness(&view, fixture_with(mockup_rows()), show);
    click(&mut harness, SECOND);
    assert_eq!(
        harness.state().state.state.chosen(),
        Some(("match-20261212-204000-0a000002.mgm", &ReplayPlace::Saved))
    );
    assert_eq!(requests(&harness), [AppRequest::ListReplays]);
    // A fresh harness: a third click soon after would count as a triple.
    // The harness lets frames pass between two clicks, so the time a
    // double click may take is made long.
    let mut harness = driven_harness(&view, fixture_with(mockup_rows()), show);
    harness
        .ctx
        .options_mut(|options| options.input_options.max_double_click_delay = 60.0);
    click(&mut harness, FIRST_RECENT);
    click(&mut harness, FIRST_RECENT);
    assert_eq!(
        requests(&harness).last(),
        Some(&AppRequest::WatchReplay {
            name: "match-20261213-143000-0a000004.mgm".to_string(),
            place: ReplayPlace::Recent,
        })
    );
}

/// Section 10.16: Save moves a Recent match to Saved, where it stays
/// chosen; Open data folder and Back.
#[test]
fn section_10_16_save_open_data_folder_and_back() {
    let view = menu_view();
    let mut harness = driven_harness(&view, fixture_with(mockup_rows()), show);
    click(&mut harness, FIRST_RECENT);
    click(&mut harness, "Save");
    assert_eq!(
        requests(&harness).last(),
        Some(&AppRequest::SaveReplay {
            name: "match-20261213-143000-0a000004.mgm".to_string(),
        })
    );
    click(&mut harness, "Open data folder");
    assert_eq!(requests(&harness).last(), Some(&AppRequest::OpenDataFolder));
    click(&mut harness, "Back");
    assert_eq!(harness.state().state.screens, [ScreenRequest::Close]);
}

/// Section 10.16: after a Save the match is found under Saved by its name,
/// and stays chosen; if the Save failed it is found under Recent.
#[test]
fn section_10_16_the_chosen_match_is_found_again_by_its_name() {
    let rows = mockup_rows();
    let choosable: Vec<usize> = (0..rows.len())
        .filter(|index| can_be_chosen(&rows[*index]))
        .collect();
    let mut state = State {
        chosen: Some((
            "match-20261213-122200-0a000005.mgm".to_string(),
            ReplayPlace::Saved,
        )),
        ..State::default()
    };
    follow_rows(&mut state, &rows, &choosable);
    assert_eq!(
        state.chosen(),
        Some(("match-20261213-122200-0a000005.mgm", &ReplayPlace::Recent))
    );
    assert_eq!(state.list.current(), 3);
    let mut moved = rows.clone();
    moved[4].place = ReplayPlace::Saved;
    follow_rows(&mut state, &moved, &choosable);
    assert_eq!(state.list.current(), 3);
    // A match no longer listed: the newest row that can be chosen.
    let mut state = State {
        chosen: Some(("match-gone.mgm".to_string(), ReplayPlace::Recent)),
        ..State::default()
    };
    follow_rows(&mut state, &rows, &choosable);
    assert_eq!(state.list.current(), 0);
}

/// Section 10.16: a group with no files says so; with no row that can be
/// chosen Watch and Save are disabled and focus is on Back.
#[test]
fn section_10_16_with_nothing_to_choose_focus_is_on_back() {
    let view = menu_view();
    let harness = driven_harness(&view, fixture_with(Vec::new()), show);
    assert!(shows(&harness, "No saved matches yet."));
    assert!(shows(&harness, "No recent matches yet."));
    assert_eq!(focused_label(&harness).as_deref(), Some("Back"));
    assert!(harness.get_by_label("Watch").accesskit_node().is_disabled());

    let only_disabled = vec![row(
        "match-20261211-171200-0a000003.mgm",
        false,
        at(11, 18, 12),
        ReplaySummary::Unreadable,
    )];
    let harness = driven_harness(&view, fixture_with(only_disabled), show);
    assert!(shows(&harness, "No saved matches yet."));
    assert!(!shows(&harness, "No recent matches yet."));
    assert_eq!(focused_label(&harness).as_deref(), Some("Back"));
}

/// Section 10.16, "States": the message line of a failed Watch and of a
/// failed Save.
#[test]
fn section_10_16_the_message_line() {
    let view = menu_view();
    for (message, words) in [
        (
            ReplaysMessage::Unreadable,
            "That match file could not be read.",
        ),
        (ReplaysMessage::NotSaved, "That match could not be saved."),
    ] {
        let mut fixture = fixture_with(mockup_rows());
        fixture.app.replays.message = Some(message);
        let harness = driven_harness(&view, fixture, show);
        assert!(shows_part(&harness, words), "{words}");
    }
}

/// Section 10.16, Played: "13 Dec 2026, 14:05", English month
/// abbreviations and a 24-hour clock; Players and Rounds of a larger match.
#[test]
fn section_10_16_the_words_of_the_cells() {
    let time = |month, day, hour, minute| LocalTime {
        year: 2027,
        month,
        day,
        hour,
        minute,
    };
    assert_eq!(played_text(time(1, 2, 0, 7)), "2 Jan 2027, 00:07");
    assert_eq!(played_text(time(9, 30, 23, 59)), "30 Sep 2027, 23:59");
    assert_eq!(players_text(&ReplayPlayers::Count(4)), "4 players");
    assert_eq!(rounds_text(1, 0), "0 rounds");
    assert_eq!(rounds_text(1, 1), "1 round");
    // A match that started from a situation (section 13.11, Q482).
    assert_eq!(rounds_text(3, 0), "0 rounds");
    assert_eq!(rounds_text(3, 1), "Round 3");
    assert_eq!(rounds_text(3, 4), "Rounds 3 to 6");
    assert_eq!(result_text(&ReplayResult::Won(seat(3, ""))), "Player 4 won");
    assert_eq!(
        result_text(&ReplayResult::NotCompleted),
        "Could not be completed"
    );
    assert_eq!(text(mode_entry(ReplayMode::FreeForAll)), "Free-for-all");
    assert_eq!(text(mode_entry(ReplayMode::RoundRobin)), "Round robin");
}

/// Section 10.16 (A246): the rows of the player's folders stand in Saved,
/// under the folder's name and after the files in no folder; such a row
/// names its folder, is watched from there and cannot be saved again.
#[test]
fn section_10_16_the_players_folders() {
    let mut rows = mockup_rows();
    let in_folder = |folder: &str, day: u8| ReplayRow {
        place: ReplayPlace::SavedFolder(folder.to_string()),
        ..row(
            "same name.mgm",
            true,
            at(day, 9, 0),
            duel(ReplayMode::Duel, "Marlin", "Wren", 2, ReplayResult::Draw),
        )
    };
    rows.splice(
        3..3,
        [
            in_folder("Finals", 9),
            in_folder("Finals", 8),
            in_folder("Playtest 3", 7),
        ],
    );
    let view = menu_view();
    let check = fixture_with(rows.clone());
    check_screen_with(&view, &check, Checks::STANDARD, State::default, show);
    let mut harness = driven_harness(&view, fixture_with(rows.clone()), show);
    let top = |label: &str| harness.get_by_label(label).rect().top();
    let label = |day: u8, folder: &str| {
        format!("{day} Dec 2026, 09:00, Duel, Marlin vs Wren, 2 rounds, Draw, {folder}")
    };
    let last = label(7, "Playtest 3");
    let tops = [
        top("Saved"),
        top(SECOND),
        top("Finals"),
        top(&label(9, "Finals")),
        top(&label(8, "Finals")),
        top("Playtest 3"),
        top(&last),
        top("Recent"),
    ];
    assert!(tops.is_sorted(), "{tops:?}");
    click(&mut harness, &last);
    assert!(harness.get_by_label("Save").accesskit_node().is_disabled());
    click(&mut harness, "Watch");
    assert_eq!(
        requests(&harness).last(),
        Some(&AppRequest::WatchReplay {
            name: "same name.mgm".to_string(),
            place: ReplayPlace::SavedFolder("Playtest 3".to_string()),
        })
    );

    // Only folders: Saved is not empty.
    let harness = driven_harness(&view, fixture_with(vec![in_folder("Finals", 9)]), show);
    assert!(shows(&harness, "Finals"));
    assert!(!shows(&harness, "No saved matches yet."));
}

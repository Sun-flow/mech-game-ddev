//! Tests of the feedback form's part of `game` against SPECS.md sections
//! 10.14 and 13.10.

use std::ffi::OsString;
use std::path::PathBuf;

use gamelog::feedback::SavedFeedback;
use protocol::MatchId;
use protocol::event::Os;
use protocol::feedback::{
    FeedbackFile, FeedbackForm, FeedbackKind, FeedbackScreen, GraphicsBackend, Ratings, Repeats,
    SettingValue, SettingsTable, Severity,
};
use settings::{KeyChord, Settings};
use sim::UnitKind;
use ui::frame::FeedbackSave;

use super::{
    ADDRESS_LIMIT, Form, Launch, REPOSITORY, Save, graphics_backend_of, issue_address, issue_body,
    issue_title, launch_command, percent_encode, settings_table,
};
use crate::worker::{FeedbackDone, Upload};

const NAME: &str = "feedback-20261211-101507.json";
const CUT: &str = "(cut: the whole text is in the file)";
const ATTACH: &str = "Attach feedback-20261211-101507.json here: drag it from the folder the game showed into this box.";

/// A problem report from a match.
fn bug_report() -> FeedbackFile {
    let mut id = [0x77; 16];
    id[..4].copy_from_slice(&[0x0a, 0x01, 0x02, 0x03]);
    FeedbackFile {
        format: 2,
        game_version: "0.7.0".to_string(),
        form: Some(FeedbackForm::Problem),
        created: "2026-12-11T10:15:07.000Z".to_string(),
        os: Os::Windows,
        graphics_backend: GraphicsBackend::Dx12,
        instance: "main".to_string(),
        kind: FeedbackKind::Bug,
        severity: Some(Severity::Sev2),
        screen: FeedbackScreen::Build,
        repeats: Some(Repeats::Sometimes),
        ratings: Ratings::default(),
        match_id: Some(MatchId(id)),
        round: Some(3),
        after_crash: false,
        details: "It froze.\nThen it went on.".to_string(),
        wanted: String::new(),
        enjoyed: String::new(),
        frustrated: String::new(),
        too_strong: Vec::new(),
        too_weak: Vec::new(),
        settings: None,
        files: Vec::new(),
    }
}

/// The experience form, from the main menu.
fn experience() -> FeedbackFile {
    FeedbackFile {
        form: Some(FeedbackForm::Experience),
        kind: FeedbackKind::Experience,
        severity: None,
        screen: FeedbackScreen::MainMenu,
        repeats: None,
        ratings: Ratings {
            balance: Some(4),
            look: Some(2),
            ..Ratings::default()
        },
        match_id: None,
        round: None,
        os: Os::Linux,
        graphics_backend: GraphicsBackend::Vulkan,
        enjoyed: "The battles".to_string(),
        frustrated: String::new(),
        details: "The shop list is long.".to_string(),
        wanted: "A map with water".to_string(),
        ..bug_report()
    }
}

/// The balance form.
fn balance_feedback() -> FeedbackFile {
    FeedbackFile {
        form: Some(FeedbackForm::Balance),
        kind: FeedbackKind::Balance,
        severity: None,
        screen: FeedbackScreen::All,
        repeats: None,
        match_id: None,
        round: None,
        os: Os::Linux,
        graphics_backend: GraphicsBackend::Vulkan,
        details: "Snipers win.".to_string(),
        wanted: "Cheaper Chaff".to_string(),
        too_strong: vec![UnitKind::Sniper, UnitKind::Echo],
        too_weak: Vec::new(),
        ..bug_report()
    }
}

/// The form's texts as the file holds them, in the form's order.
fn texts_of(file: &FeedbackFile) -> Vec<String> {
    match file.form {
        Some(FeedbackForm::Experience) => vec![
            file.enjoyed.clone(),
            file.frustrated.clone(),
            file.details.clone(),
            file.wanted.clone(),
        ],
        _ => vec![file.details.clone(), file.wanted.clone()],
    }
}

/// Decodes a percent-encoded value, for checking what an address holds.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = std::str::from_utf8(&bytes[at + 1..at + 3]).unwrap();
            out.push(u8::from_str_radix(hex, 16).unwrap());
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// The title and the body an address holds.
fn parts_of(address: &str) -> (String, String) {
    let query = address
        .strip_prefix(&format!("{REPOSITORY}/issues/new?"))
        .expect("a new issue of the repository");
    let (title, body) = query.split_once('&').expect("two values");
    (
        decode(title.strip_prefix("title=").unwrap()),
        decode(body.strip_prefix("body=").unwrap()),
    )
}

#[test]
fn section_13_10_the_repository_is_a_constant_of_game() {
    assert_eq!(REPOSITORY, "https://github.com/Sun-flow/mech-game-ddev");
}

/// "percent-encoded as UTF-8 (every byte but the unreserved characters of
/// RFC 3986)".
#[test]
fn section_13_10_percent_encoding_keeps_only_the_unreserved_characters() {
    let unreserved = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    assert_eq!(percent_encode(unreserved), unreserved);
    assert_eq!(percent_encode(" "), "%20");
    assert_eq!(percent_encode("[BUG] a, b"), "%5BBUG%5D%20a%2C%20b");
    assert_eq!(percent_encode("|\n#&=?/+%"), "%7C%0A%23%26%3D%3F%2F%2B%25");
    assert_eq!(percent_encode("é"), "%C3%A9");
    assert_eq!(percent_encode("😀"), "%F0%9F%98%80");
    for byte in 0..=127u8 {
        let text = char::from(byte).to_string();
        let encoded = percent_encode(&text);
        if unreserved.contains(&text) {
            assert_eq!(encoded, text);
        } else {
            assert_eq!(encoded, format!("%{byte:02X}"));
        }
    }
}

/// "TITLE is `[KIND] SCREEN, version VERSION`, for example `[EXP]
/// main_menu, version 0.7.0` or `[BUG] build, version 0.7.0`."
#[test]
fn section_13_10_the_issue_title() {
    assert_eq!(issue_title(&experience()), "[EXP] main_menu, version 0.7.0");
    assert_eq!(issue_title(&bug_report()), "[BUG] build, version 0.7.0");
    assert_eq!(issue_title(&balance_feedback()), "[BAL] all, version 0.7.0");
}

/// The table of the body: one row each, in the order of the section,
/// `form` first, `-` for `null`, the match by its first 8 digits; then the
/// form's texts in its order under their labels on the form, `-` when
/// empty; then the line asking for the file.
#[test]
fn section_13_10_the_issue_body() {
    let report = bug_report();
    let body = issue_body(&report, NAME, &texts_of(&report));
    let expected = format!(
        "| Field | Value |\n\
         | --- | --- |\n\
         | form | problem |\n\
         | kind | BUG |\n\
         | severity | sev2 |\n\
         | screen | build |\n\
         | repeats | sometimes |\n\
         | rating balance | - |\n\
         | rating feel | - |\n\
         | rating interface | - |\n\
         | rating look | - |\n\
         | rating performance | - |\n\
         | rating fun | - |\n\
         | game_version | 0.7.0 |\n\
         | os | windows |\n\
         | graphics_backend | dx12 |\n\
         | match | 0a010203 |\n\
         | round | 3 |\n\
         | after_crash | false |\n\
         | file | {NAME} |\n\
         \n\
         ### What happened\n\
         \n\
         It froze.\nThen it went on.\n\
         \n\
         ### What you expected\n\
         \n\
         -\n\
         \n\
         {ATTACH}\n"
    );
    assert_eq!(body, expected);
}

/// The experience form's body: its ratings, and its four texts in the
/// form's order, each under its label.
#[test]
fn section_13_10_the_issue_body_of_the_experience_form() {
    let file = experience();
    let body = issue_body(&file, NAME, &texts_of(&file));
    for row in [
        "| form | experience |\n",
        "| kind | EXP |\n",
        "| severity | - |\n",
        "| screen | main_menu |\n",
        "| repeats | - |\n",
        "| rating balance | 4 |\n",
        "| rating look | 2 |\n",
        "| rating fun | - |\n",
        "| os | linux |\n",
        "| graphics_backend | vulkan |\n",
        "| match | - |\n",
        "| round | - |\n",
    ] {
        assert!(body.contains(row), "{row}");
    }
    assert!(
        !body.contains("too_strong"),
        "only a balance form lists kinds"
    );
    let texts = format!(
        "\n### What did you enjoy?\n\nThe battles\n\
         \n### What frustrated or confused you?\n\n-\n\
         \n### Anything specific about the game, the interface, balance or bugs?\n\n\
         The shop list is long.\n\
         \n### What would you like added or changed?\n\nA map with water\n\
         \n{ATTACH}\n"
    );
    assert!(body.ends_with(&texts), "{body}");
}

/// The balance form's body: `too_strong` and `too_weak` after the ratings,
/// the kinds' names separated by a comma and a space, `-` for an empty
/// list; its two texts.
#[test]
fn section_13_10_the_issue_body_of_the_balance_form() {
    let file = balance_feedback();
    let body = issue_body(&file, NAME, &texts_of(&file));
    assert!(
        body.contains(
            "| rating fun | - |\n\
             | too_strong | Sniper, Echo |\n\
             | too_weak | - |\n\
             | game_version | 0.7.0 |\n"
        ),
        "{body}"
    );
    assert!(body.contains("| form | balance |\n| kind | BAL |\n"));
    assert!(body.contains("### Why? Which matchups?\n\nSnipers win.\n"));
    assert!(body.contains("### What would you change?\n\nCheaper Chaff\n"));
}

/// The address: the title and the body, encoded; nothing else from the
/// file, no file contents and no settings.
#[test]
fn section_13_10_the_issue_address() {
    let mut report = bug_report();
    report.files = vec![protocol::feedback::Attachment {
        name: "events-20261211-main.jsonl".to_string(),
        kind: protocol::feedback::AttachmentType::Events,
        bytes: 9,
        truncated: false,
        encoding: protocol::feedback::Encoding::Text,
        content: "SECRETLOG".to_string(),
    }];
    report.settings = Some(SettingsTable(vec![(
        "display".to_string(),
        SettingValue::Text("SECRETSETTING".to_string()),
    )]));
    let address = issue_address(&report, NAME);
    assert!(address.starts_with(
        "https://github.com/Sun-flow/mech-game-ddev/issues/new?title=%5BBUG%5D%20build%2C%20version%200.7.0&body="
    ));
    let (title, body) = parts_of(&address);
    assert_eq!(title, "[BUG] build, version 0.7.0");
    assert_eq!(body, issue_body(&report, NAME, &texts_of(&report)));
    assert!(!address.contains("SECRET"));
    assert!(!body.contains("SECRET"));
    assert!(!body.contains("instance"));
    assert!(!body.contains("events-20261211"));
}

/// R18.25: the address is at most 2,000 characters. Over that the texts are
/// shortened from their ends, the longest first, each shortened one ending
/// with the cut line.
#[test]
fn r18_25_a_long_address_shortens_the_longest_text_first() {
    assert_eq!(ADDRESS_LIMIT, 2_000);
    // Short texts: the whole body.
    let mut report = bug_report();
    report.details = "a&".repeat(50);
    report.wanted = "b".repeat(100);
    let whole = issue_body(&report, NAME, &texts_of(&report));
    let address = issue_address(&report, NAME);
    assert!(address.len() <= ADDRESS_LIMIT, "{}", address.len());
    assert_eq!(parts_of(&address).1, whole);

    // Too long: only the longer text is cut. "😀" takes twelve characters
    // encoded: 1,000 of them are 12,000.
    report.details = "😀".repeat(1000);
    report.wanted = "b".repeat(20);
    let address = issue_address(&report, NAME);
    assert!(
        address.chars().count() <= ADDRESS_LIMIT,
        "{}",
        address.len()
    );
    let (_, body) = parts_of(&address);
    let details = text_under(&body, "### What happened");
    let wanted = text_under(&body, "### What you expected");
    assert_eq!(wanted, report.wanted);
    assert!(details.ends_with(CUT), "{details}");
    let kept = details.strip_suffix(CUT).unwrap().trim_end();
    assert!(report.details.starts_with(kept));
    assert!(!kept.is_empty());
    // As much as fits: one more character would not.
    assert!(address.len() + percent_encode("😀").len() > ADDRESS_LIMIT);

    // Both long: both cut, and neither kept longer than the other by more
    // than one.
    report.details = "😀".repeat(1000);
    report.wanted = "😀".repeat(500);
    let address = issue_address(&report, NAME);
    assert!(address.len() <= ADDRESS_LIMIT);
    let (_, body) = parts_of(&address);
    let details = text_under(&body, "### What happened");
    let wanted = text_under(&body, "### What you expected");
    assert!(details.ends_with(CUT) && wanted.ends_with(CUT));
    let kept_of = |text: &str| text.strip_suffix(CUT).unwrap().trim_end().chars().count();
    let (kept_details, kept_wanted) = (kept_of(&details), kept_of(&wanted));
    assert!(kept_details >= kept_wanted);
    assert!(
        kept_details - kept_wanted <= 1,
        "{kept_details} {kept_wanted}"
    );
}

/// R18.25 and AC118's two cases: with every text of a form at its limit,
/// in letters or in characters that take twelve when encoded, and with
/// every kind ticked in both groups, the address is at most 2,000
/// characters and still holds the whole table and every heading.
#[test]
fn r18_25_texts_at_their_limits_still_fit() {
    let mut worst = Vec::new();
    for filler in ["a", " b", "😀"] {
        let long = |limit: usize| -> String { filler.chars().cycle().take(limit).collect() };
        let mut file = experience();
        file.ratings = Ratings {
            balance: Some(5),
            feel: Some(5),
            interface: Some(5),
            look: Some(5),
            performance: Some(5),
            fun: Some(5),
        };
        file.match_id = bug_report().match_id;
        file.round = Some(12);
        file.enjoyed = long(500);
        file.frustrated = long(500);
        file.details = long(1_000);
        file.wanted = long(500);
        worst.push(file);

        let mut file = balance_feedback();
        file.too_strong = UnitKind::ALL.to_vec();
        file.too_weak = UnitKind::ALL.to_vec();
        file.details = long(1_000);
        file.wanted = long(500);
        worst.push(file);

        let mut file = bug_report();
        file.details = long(1_000);
        file.wanted = long(500);
        worst.push(file);
    }
    for file in worst {
        let address = issue_address(&file, NAME);
        assert!(
            address.len() <= ADDRESS_LIMIT,
            "{:?}: {} characters",
            file.form,
            address.len()
        );
        let (title, body) = parts_of(&address);
        assert_eq!(title, issue_title(&file));
        assert!(body.contains(&format!("| file | {NAME} |\n")));
        assert!(body.ends_with(&format!("{ATTACH}\n")));
        assert_eq!(body.matches("\n### ").count(), texts_of(&file).len());
        assert!(body.contains(CUT));
    }
}

/// The text of the body under `heading`.
fn text_under(body: &str, heading: &str) -> String {
    let after = body.split_once(&format!("{heading}\n\n")).unwrap().1;
    after.split_once("\n\n").unwrap().0.to_string()
}

/// "Send it myself": on Windows `explorer` with `/select,PATH` as one
/// argument; on Linux `xdg-open` with the `feedback` folder.
#[test]
fn section_13_10_how_the_file_manager_is_started() {
    let path = PathBuf::from("data").join("feedback").join(NAME);
    let mut select = OsString::from("/select,");
    select.push(path.as_os_str());
    assert_eq!(
        launch_command(&Launch::ShowFile(path.clone()), true),
        ("explorer", vec![select])
    );
    assert_eq!(
        launch_command(&Launch::ShowFile(path), false),
        (
            "xdg-open",
            vec![PathBuf::from("data").join("feedback").into_os_string()]
        )
    );
}

/// R18.25 (P60.2): "Send on GitHub" on Windows starts `rundll32` with the
/// two arguments `url.dll,FileProtocolHandler` and the address, never
/// `explorer`; on Linux `xdg-open` with the address. The address is one
/// argument, whole, with its query.
#[test]
fn r18_25_how_the_issue_page_is_opened() {
    let address = issue_address(&experience(), NAME);
    assert!(address.contains("?title=") && address.contains("&body="));
    assert_eq!(
        launch_command(&Launch::Browser(address.clone()), true),
        (
            "rundll32",
            vec![
                OsString::from("url.dll,FileProtocolHandler"),
                OsString::from(&address)
            ]
        )
    );
    assert_eq!(
        launch_command(&Launch::Browser(address.clone()), false),
        ("xdg-open", vec![OsString::from(&address)])
    );
}

/// "Open data folder" (section 13.1): the file manager with the folder as
/// its one argument.
#[test]
fn section_13_1_how_the_data_folder_is_opened() {
    let folder = PathBuf::from("data");
    for (windows, program) in [(true, "explorer"), (false, "xdg-open")] {
        assert_eq!(
            launch_command(&Launch::Folder(folder.clone()), windows),
            (program, vec![folder.clone().into_os_string()])
        );
    }
}

/// A saved file as the worker hands it back.
fn saved() -> SavedFeedback {
    SavedFeedback {
        name: NAME.to_string(),
        path: PathBuf::from("data").join("feedback").join(NAME),
        bytes: 2_048,
        file: experience(),
    }
}

/// Section 10.14, "States": what the worker answers becomes what the screen
/// is told, and only a form that waits takes an answer.
#[test]
fn section_10_14_the_states_after_send_and_save_only() {
    let outcome = |save: Save, done: FeedbackDone| {
        let mut form = Form {
            save,
            ..Form::default()
        };
        form.take(done);
        form
    };
    let done = |upload: Option<Upload>| FeedbackDone {
        saved: Some(saved()),
        upload,
    };

    // "Save only".
    let form = outcome(Save::Saving, done(None));
    assert_eq!(
        form.status(true).save,
        FeedbackSave::Saved {
            file: NAME,
            bytes: 2_048
        }
    );
    assert!(form.saved().is_some());

    // Send.
    let form = outcome(Save::Sending, done(Some(Upload::Sent)));
    assert_eq!(form.status(true).save, FeedbackSave::Sent { file: NAME });
    assert!(form.saved().is_none(), "a sent file has no other way left");
    let form = outcome(Save::Sending, done(Some(Upload::NotSent)));
    assert_eq!(
        form.status(true).save,
        FeedbackSave::NotSent {
            file: NAME,
            bytes: 2_048
        }
    );
    assert!(form.saved().is_some());
    let form = outcome(Save::Sending, done(Some(Upload::TooLarge)));
    assert_eq!(
        form.status(true).save,
        FeedbackSave::TooLarge {
            file: NAME,
            bytes: 2_048
        }
    );
    assert!(form.saved().is_some());

    // Not saved, whichever was pressed.
    let not_saved = FeedbackDone {
        saved: None,
        upload: None,
    };
    for save in [Save::Saving, Save::Sending] {
        let form = outcome(save, not_saved.clone());
        assert_eq!(form.status(true).save, FeedbackSave::NotSaved);
    }

    // While it works.
    for (save, shown) in [
        (Save::Saving, FeedbackSave::Saving),
        (Save::Sending, FeedbackSave::Sending),
    ] {
        let form = Form {
            save,
            ..Form::default()
        };
        assert_eq!(form.status(true).save, shown);
    }

    // An answer for a form that has since closed is not the new form's.
    let form = outcome(Save::Idle, done(Some(Upload::Sent)));
    assert_eq!(form.status(true).save, FeedbackSave::Idle);

    // R18.16: whether the build can send is passed through.
    assert!(Form::default().status(true).can_send);
    assert!(!Form::default().status(false).can_send);
}

/// `graphics_backend`: `vulkan`, `dx12`, `gl`, or `none`.
#[test]
fn section_13_10_the_graphics_backend_from_the_adapter() {
    assert_eq!(
        graphics_backend_of("Intel(R) UHD Graphics (IntegratedGpu, Vulkan)"),
        GraphicsBackend::Vulkan
    );
    assert_eq!(
        graphics_backend_of("Some Card (DiscreteGpu, Dx12)"),
        GraphicsBackend::Dx12
    );
    assert_eq!(
        graphics_backend_of("llvmpipe (LLVM 15.0.7, 256 bits) (Cpu, Gl)"),
        GraphicsBackend::Gl
    );
    assert_eq!(graphics_backend_of(""), GraphicsBackend::None);
    assert_eq!(
        graphics_backend_of("Card (Other, Metal)"),
        GraphicsBackend::None
    );
}

/// The value of `key` in the group `group`.
fn value_of<'a>(table: &'a SettingsTable, group: &str, key: &str) -> Option<&'a SettingValue> {
    match table.get(group)? {
        SettingValue::Table(keys) => keys.get(key),
        _ => None,
    }
}

/// The keys of the group `group`, in order.
fn keys_of(table: &SettingsTable, group: &str) -> Vec<String> {
    match table.get(group) {
        Some(SettingValue::Table(keys)) => keys.0.iter().map(|(key, _)| key.clone()).collect(),
        _ => panic!("{group} is a table"),
    }
}

/// `settings`: one object of objects, by the sections and keys of the
/// settings file, without `display_name`, `relay` and `log_dir`.
#[test]
fn section_13_10_the_settings_without_name_relay_and_log_folder() {
    let mut settings = Settings::default();
    settings.network.display_name = "SomeoneReal".to_string();
    settings.network.relay = "https://relay.example".to_string();
    settings.logging.log_dir = "/home/someone/logs".to_string();
    settings.display.vsync = false;
    settings.controls.pan_speed = 150;
    let table = settings_table(&settings);
    let groups: Vec<&str> = table.0.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        groups,
        ["display", "controls", "interface", "network", "logging"]
    );
    assert!(keys_of(&table, "network").is_empty());
    assert_eq!(
        keys_of(&table, "logging"),
        ["event_level", "diag_level", "network_diagnostics"]
    );
    let display = keys_of(&table, "display");
    assert_eq!(display.first().map(String::as_str), Some("mode"));
    assert!(display.contains(&"vsync".to_string()));
    assert_eq!(
        value_of(&table, "display", "vsync"),
        Some(&SettingValue::Bool(false))
    );
    assert_eq!(
        value_of(&table, "display", "mode"),
        Some(&SettingValue::Text("windowed".to_string()))
    );
    assert_eq!(
        value_of(&table, "controls", "pan_speed"),
        Some(&SettingValue::Integer(150))
    );
    assert_eq!(
        value_of(&table, "controls", "bindings"),
        Some(&SettingValue::Table(SettingsTable(Vec::new())))
    );
    assert_eq!(
        value_of(&table, "logging", "event_level"),
        Some(&SettingValue::Text("normal".to_string()))
    );
    let text = format!("{table:?}");
    for private in ["SomeoneReal", "relay", "log_dir", "someone", "display_name"] {
        assert!(!text.contains(private), "{private}");
    }
}

/// A changed binding goes in as its two slots.
#[test]
fn section_13_10_the_settings_hold_changed_bindings() {
    let mut settings = Settings::default();
    settings
        .controls
        .bindings
        .set(
            settings::Action::FeedbackOpen,
            0,
            KeyChord::parse("F9"),
            false,
        )
        .unwrap();
    let table = settings_table(&settings);
    let Some(SettingValue::Table(bindings)) = value_of(&table, "controls", "bindings") else {
        panic!("bindings is a table");
    };
    assert_eq!(
        bindings.get("feedback.open"),
        Some(&SettingValue::List(vec![
            SettingValue::Text("F9".to_string()),
            SettingValue::Text(String::new()),
        ]))
    );
}

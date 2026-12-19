//! Tests of the feedback form's part of `game` against SPECS.md sections
//! 10.14 and 13.10.

use std::ffi::OsString;
use std::path::PathBuf;

use protocol::MatchId;
use protocol::event::Os;
use protocol::feedback::{
    FeedbackFile, FeedbackKind, FeedbackScreen, GraphicsBackend, Ratings, Repeats, SettingValue,
    SettingsTable, Severity,
};
use settings::{KeyChord, Settings};

use super::{
    ADDRESS_LIMIT, Launch, REPOSITORY, graphics_backend_of, issue_address, issue_body, issue_title,
    launch_command, percent_encode, settings_table,
};

const NAME: &str = "feedback-20261211-101507.json";
const CUT: &str = "(cut: the whole text is in the file)";
const ATTACH: &str = "Attach feedback-20261211-101507.json here: drag it from the folder the game showed into this box.";

fn bug_report() -> FeedbackFile {
    let mut id = [0x77; 16];
    id[..4].copy_from_slice(&[0x0a, 0x01, 0x02, 0x03]);
    FeedbackFile {
        format: 1,
        game_version: "0.2.0".to_string(),
        created: "2026-12-11T10:15:07.000Z".to_string(),
        os: Os::Windows,
        graphics_backend: GraphicsBackend::Dx12,
        instance: "main".to_string(),
        kind: FeedbackKind::Bug,
        severity: Some(Severity::Sev2),
        screen: FeedbackScreen::Build,
        repeats: Some(Repeats::Sometimes),
        ratings: Ratings {
            balance: Some(4),
            look: Some(2),
            ..Ratings::default()
        },
        match_id: Some(MatchId(id)),
        round: Some(3),
        after_crash: false,
        details: "It froze.\nThen it went on.".to_string(),
        wanted: String::new(),
        settings: None,
        files: Vec::new(),
    }
}

fn balance_feedback() -> FeedbackFile {
    FeedbackFile {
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
        ..bug_report()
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

/// "TITLE is `[KIND] SCREEN, version VERSION`, for example `[BUG] build,
/// version 0.2.0` or `[BAL] all, version 0.2.0`."
#[test]
fn section_13_10_the_issue_title() {
    assert_eq!(issue_title(&bug_report()), "[BUG] build, version 0.2.0");
    assert_eq!(issue_title(&balance_feedback()), "[BAL] all, version 0.2.0");
}

/// The table of the body: one row each, in the order of the section, `-`
/// for `null`, the match by its first 8 digits; then the two texts under
/// their labels on the form, `-` when empty; then the line asking for the
/// file.
#[test]
fn section_13_10_the_issue_body() {
    let report = bug_report();
    let body = issue_body(&report, NAME, &report.details, &report.wanted);
    let expected = format!(
        "| Field | Value |\n\
         | --- | --- |\n\
         | kind | BUG |\n\
         | severity | sev2 |\n\
         | screen | build |\n\
         | repeats | sometimes |\n\
         | rating balance | 4 |\n\
         | rating feel | - |\n\
         | rating interface | - |\n\
         | rating look | 2 |\n\
         | rating performance | - |\n\
         | rating fun | - |\n\
         | game_version | 0.2.0 |\n\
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

    // Feedback rather than a problem: the other labels, and nulls.
    let feedback = balance_feedback();
    let body = issue_body(&feedback, NAME, &feedback.details, &feedback.wanted);
    for row in [
        "| kind | BAL |\n",
        "| severity | - |\n",
        "| screen | all |\n",
        "| repeats | - |\n",
        "| os | linux |\n",
        "| graphics_backend | vulkan |\n",
        "| match | - |\n",
        "| round | - |\n",
    ] {
        assert!(body.contains(row), "{row}");
    }
    assert!(body.contains("### What do you think\n\nSnipers win.\n"));
    assert!(body.contains("### What would make it better\n\nCheaper Chaff\n"));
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
        "https://github.com/Sun-flow/mech-game-ddev/issues/new?title=%5BBUG%5D%20build%2C%20version%200.2.0&body="
    ));
    let (title, body) = parts_of(&address);
    assert_eq!(title, "[BUG] build, version 0.2.0");
    assert_eq!(
        body,
        issue_body(&report, NAME, &report.details, &report.wanted)
    );
    assert!(!address.contains("SECRET"));
    assert!(!body.contains("SECRET"));
    assert!(!body.contains("instance"));
    assert!(!body.contains("events-20261211"));
}

/// Over 8,000 characters the two texts are shortened from their ends, the
/// longer first, each shortened one ending with the cut line.
#[test]
fn section_13_10_a_long_address_shortens_the_longer_text_first() {
    // Each "&" takes three characters encoded.
    let mut report = bug_report();
    report.details = "a&".repeat(500);
    report.wanted = "b".repeat(100);
    let whole = issue_body(&report, NAME, &report.details, &report.wanted);
    assert!(REPOSITORY.len() + percent_encode(&whole).len() < ADDRESS_LIMIT);
    assert_eq!(parts_of(&issue_address(&report, NAME)).1, whole);

    // Too long: only the longer text is cut. "😀" takes twelve characters
    // encoded: 1,000 of them are 12,000.
    report.details = "😀".repeat(1000);
    report.wanted = "b".repeat(100);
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

    // Both long, 1,500 characters of twelve address characters each: both
    // cut, and neither kept longer than the other by more than one.
    report.details = "😀".repeat(1000);
    report.wanted = "😀".repeat(500);
    let address = issue_address(&report, NAME);
    assert!(address.len() <= ADDRESS_LIMIT);
    let (_, body) = parts_of(&address);
    let details = text_under(&body, "### What happened");
    let wanted = text_under(&body, "### What you expected");
    assert!(details.ends_with(CUT) && wanted.ends_with(CUT));
    let kept_details = details
        .strip_suffix(CUT)
        .unwrap()
        .trim_end()
        .chars()
        .count();
    let kept_wanted = wanted.strip_suffix(CUT).unwrap().trim_end().chars().count();
    assert!(kept_details >= kept_wanted);
    assert!(
        kept_details - kept_wanted <= 1,
        "{kept_details} {kept_wanted}"
    );
}

/// The text of the body under `heading`.
fn text_under(body: &str, heading: &str) -> String {
    let after = body.split_once(&format!("{heading}\n\n")).unwrap().1;
    after.split_once("\n\n").unwrap().0.to_string()
}

/// "Send it myself": on Windows `explorer` with `/select,PATH` as one
/// argument; on Linux `xdg-open` with the `feedback` folder. "Send on
/// GitHub": the same programs with the address.
#[test]
fn section_13_10_how_the_browser_and_the_file_manager_are_started() {
    let path = PathBuf::from("data").join("feedback").join(NAME);
    let address = "https://github.com/Sun-flow/mech-game-ddev/issues/new?title=a&body=b";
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
    assert_eq!(
        launch_command(&Launch::Browser(address.to_string()), true),
        ("explorer", vec![OsString::from(address)])
    );
    assert_eq!(
        launch_command(&Launch::Browser(address.to_string()), false),
        ("xdg-open", vec![OsString::from(address)])
    );
}

/// "Open data folder" (section 13.1): the same programs with the folder as
/// their one argument.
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

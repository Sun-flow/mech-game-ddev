//! Tests of the feedback-file type against SPECS.md sections 10.14 and
//! 13.10. Its JSON form is tested in `gamelog`, which writes it.

use super::*;

/// Section 10.14: the codes of About, How bad, Where and How often, in the
/// order of the form.
#[test]
fn section_10_14_the_codes_in_the_order_of_the_form() {
    let kinds: Vec<&str> = FeedbackKind::ALL.iter().map(|kind| kind.code()).collect();
    assert_eq!(
        kinds,
        [
            "BUG", "CRASH", "NET", "PERF", "BAL", "FEEL", "UX", "IDEA", "GEN"
        ]
    );
    let severities: Vec<&str> = Severity::ALL.iter().map(|s| s.code()).collect();
    assert_eq!(severities, ["sev1", "sev2", "sev3", "sev4"]);
    let screens: Vec<&str> = FeedbackScreen::ALL.iter().map(|s| s.code()).collect();
    assert_eq!(
        screens,
        [
            "main_menu",
            "lobby",
            "draft_ban",
            "build",
            "battle",
            "result",
            "game_over",
            "settings",
            "replay",
            "other",
            "all"
        ]
    );
    let repeats: Vec<&str> = Repeats::ALL.iter().map(|r| r.code()).collect();
    assert_eq!(repeats, ["always", "sometimes", "once", "not_tried"]);
}

/// Section 10.14: the four problems are Bug, Crash or freeze, Connection or
/// results, and Slow or stuttering; the rest is feedback.
#[test]
fn section_10_14_the_four_problems() {
    let problems: Vec<FeedbackKind> = FeedbackKind::ALL
        .into_iter()
        .filter(|kind| kind.is_problem())
        .collect();
    assert_eq!(
        problems,
        [
            FeedbackKind::Bug,
            FeedbackKind::Crash,
            FeedbackKind::Net,
            FeedbackKind::Perf
        ]
    );
}

/// Section 13.10: the ratings in the order balance, feel, interface, look,
/// performance, fun.
#[test]
fn section_13_10_the_ratings_in_order() {
    assert_eq!(
        Ratings::NAMES,
        ["balance", "feel", "interface", "look", "performance", "fun"]
    );
    let mut ratings = Ratings::default();
    for index in 0..6 {
        ratings.set(index, u8::try_from(index + 1).ok());
    }
    ratings.set(6, Some(5));
    assert_eq!(
        ratings.values(),
        [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)]
    );
    assert_eq!(ratings.fun, Some(6));
}

/// Section 13.10: the codes of `graphics_backend` and of a file's `type`.
#[test]
fn section_13_10_backend_and_file_type_codes() {
    let backends = [
        GraphicsBackend::Vulkan,
        GraphicsBackend::Dx12,
        GraphicsBackend::Gl,
        GraphicsBackend::None,
    ]
    .map(GraphicsBackend::code);
    assert_eq!(backends, ["vulkan", "dx12", "gl", "none"]);
    let types = [
        AttachmentType::Events,
        AttachmentType::Diagnostics,
        AttachmentType::Match,
        AttachmentType::Report,
    ]
    .map(AttachmentType::code);
    assert_eq!(types, ["events", "diagnostics", "match", "report"]);
}

fn sample() -> FeedbackFile {
    FeedbackFile {
        format: 1,
        game_version: "0.2.0".to_string(),
        created: "2026-12-11T10:15:00.000Z".to_string(),
        os: Os::Linux,
        graphics_backend: GraphicsBackend::Vulkan,
        instance: "main".to_string(),
        kind: FeedbackKind::Bug,
        severity: Some(Severity::Sev2),
        screen: FeedbackScreen::Build,
        repeats: Some(Repeats::Once),
        ratings: Ratings::default(),
        match_id: None,
        round: None,
        after_crash: false,
        details: String::new(),
        wanted: String::new(),
        settings: None,
        files: vec![Attachment {
            name: "match-20261211-101500-0a1b2c3d.mgm".to_string(),
            kind: AttachmentType::Match,
            bytes: 2,
            truncated: false,
            encoding: Encoding::Hex,
            content: "4d47".to_string(),
        }],
    }
}

/// Section 13.10: what a feedback file read back must hold.
#[test]
fn section_13_10_a_sound_file() {
    assert!(sample().is_sound());

    let mut file = sample();
    file.format = 2;
    assert!(!file.is_sound(), "format is 1");

    let mut file = sample();
    file.ratings.look = Some(6);
    assert!(!file.is_sound(), "a rating is 1 to 5");
    file.ratings.look = Some(0);
    assert!(!file.is_sound(), "a rating is 1 to 5");

    let mut file = sample();
    file.kind = FeedbackKind::Balance;
    assert!(
        !file.is_sound(),
        "severity and repeats are null for feedback"
    );
    file.severity = None;
    file.repeats = None;
    assert!(file.is_sound());

    let mut file = sample();
    file.files[0].encoding = Encoding::Text;
    assert!(!file.is_sound(), "a match file is hexadecimal");

    let mut file = sample();
    file.files[0].content = "4d4".to_string();
    assert!(!file.is_sound(), "hexadecimal digits come in pairs");

    let mut file = sample();
    file.files[0].kind = AttachmentType::Events;
    assert!(!file.is_sound(), "only a match file is hexadecimal");
}

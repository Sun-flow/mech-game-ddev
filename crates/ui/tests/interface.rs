//! The shape of the interface of `ui`, fixed against SPECS.md sections 5.1,
//! 5.4, 10, 12.12 and 13.7. These tests call no placeholder: they check the
//! screen list against section 10, build values of the interface's plain
//! types, compare its tables with the numbers the spec gives, and check that
//! the entry point and every screen module have the signatures the frame
//! loop and the router need.

use camera::{Camera, CameraInput, ViewRect};
use protocol::event::PhaseName;
use render::look::Rgb;
use session::view::{
    LobbyView, MatchCheck, MatchView, OnlineView, Place, PlayMode, RoundCheck, View,
};
use session::{Command, PresentationEvent, StartBlocked};
use settings::{Action, Bindings, KeyChord, Settings};
use sim::{PackId, Slot, TechLevels, UnitKind, Vec2, WallLayoutId};
use ui::base::context::ScreenContext;
use ui::base::scale::{
    CHART_SEGMENT_GAP_POINTS, DAMAGE_CHART_ROWS_SHOWN, MATCH_BAR_HEIGHT_POINTS,
    TIER_STRIPE_WIDTH_POINTS,
};
use ui::base::text::{TextEntry, TextOwner, parts};
use ui::base::theme::{COLOURS, Colours};
use ui::debug::{
    DebugRequest, DebugViewChoices, SandboxRequest, SandboxSetup, SandboxSide, SandboxSpeed,
};
use ui::frame::{
    AppRequest, AppStatus, DebugTimings, DragPreview, FeedbackAnswers, FeedbackSave,
    FeedbackStatus, LocalTime, MatchShare, Monitor, OfferedFile, ReplayPlace, ReplayRow,
    ReplaySummary, ReplaysMessage, ReplaysStatus, UiInput, UiOutput, VideoMode, WorldOverlay,
};
use ui::screens::build::{HINT_LINE, Hint, HintEffect, HintKey};
use ui::{Screen, Ui};

// ---------------------------------------------------------------------------
// The screen list (section 10).
// ---------------------------------------------------------------------------

/// Sections 10.2 to 10.10 and 10.14 to 10.16: the twelve screens, in the
/// order of the sections. (10.11 chat is a panel, 10.12 the camera and
/// 10.13 the layout rules.)
#[test]
fn section_10_the_screen_list_is_the_screens_of_sections_10_2_to_10_10_and_10_14_to_10_16() {
    let screens = [
        (Screen::MainMenu, "10.2 Main menu and the Join panel"),
        (Screen::Lobby, "10.3 Lobby"),
        (Screen::DraftBan, "10.4 Draft/ban"),
        (Screen::Build, "10.5 Build"),
        (Screen::Battle, "10.6 Battle"),
        (Screen::RoundResult, "10.7 Round result"),
        (Screen::GameOver, "10.8 Game over"),
        (Screen::Settings, "10.9 Settings and display modes"),
        (Screen::EscapeMenu, "10.10 Escape menu"),
        (Screen::Feedback, "10.14 Feedback"),
        (Screen::Units, "10.15 Units"),
        (Screen::Replays, "10.16 Replays"),
    ];
    assert_eq!(Screen::SECTION_10.len(), 12);
    for (index, (screen, section)) in screens.into_iter().enumerate() {
        assert_eq!(Screen::SECTION_10[index], screen, "{section}");
        assert!(!screen.is_debug(), "{section} is not a debug screen");
    }
}

/// Sections 10.1 and 13.7: with debug tools on the main menu also offers the
/// Sandbox, a debug screen outside the text table and the accessibility
/// checks. It is the only screen besides those of section 10.
#[test]
fn section_13_7_the_sandbox_is_the_one_debug_screen() {
    assert_eq!(Screen::ALL.len(), 13);
    assert_eq!(Screen::ALL[..12], Screen::SECTION_10);
    assert_eq!(Screen::ALL[12], Screen::Sandbox);
    assert!(Screen::Sandbox.is_debug());
    for (index, screen) in Screen::ALL.iter().enumerate() {
        let first = Screen::ALL.iter().position(|other| other == screen);
        assert_eq!(first, Some(index), "{screen:?} is listed twice");
        // Every screen is one of these, with no wildcard: a screen added
        // later must be added to the list too.
        match screen {
            Screen::MainMenu
            | Screen::Lobby
            | Screen::DraftBan
            | Screen::Build
            | Screen::Battle
            | Screen::RoundResult
            | Screen::GameOver
            | Screen::Settings
            | Screen::EscapeMenu
            | Screen::Feedback
            | Screen::Units
            | Screen::Replays
            | Screen::Sandbox => {}
        }
    }
}

/// Section 10.1: "Escape menu: over Ban, Build, Battle and Result";
/// "Settings: from the Main menu, the Lobby, the Escape menu and Game over".
#[test]
fn section_10_1_where_the_escape_menu_and_the_settings_open() {
    assert_eq!(
        Screen::ESCAPE_MENU_OVER,
        [
            Screen::DraftBan,
            Screen::Build,
            Screen::Battle,
            Screen::RoundResult
        ]
    );
    assert_eq!(
        Screen::SETTINGS_FROM,
        [
            Screen::MainMenu,
            Screen::Lobby,
            Screen::EscapeMenu,
            Screen::GameOver
        ]
    );
}

/// Sections 4.1 and 10.1: each state of the match has its screen; the wait
/// for the other player's plan (the Reveal state) keeps the Build screen up.
#[test]
fn section_4_1_each_state_of_the_match_has_its_screen() {
    let table = [
        (PhaseName::Ban, Screen::DraftBan),
        (PhaseName::Build, Screen::Build),
        (PhaseName::Reveal, Screen::Build),
        (PhaseName::Battle, Screen::Battle),
        (PhaseName::Result, Screen::RoundResult),
        (PhaseName::GameOver, Screen::GameOver),
    ];
    for (phase, screen) in table {
        assert_eq!(Screen::for_phase(phase), screen, "{phase:?}");
        assert!(Screen::SECTION_10.contains(&screen));
    }
}

/// Section 10.1: with no lobby and no match the session is at the main
/// menu; in a lobby it is on the Lobby screen.
#[test]
fn section_10_1_the_places_outside_a_match_have_their_screens() {
    assert_eq!(Screen::for_place(&Place::Menu), Screen::MainMenu);

    let lobby = protocol::message::LobbyState {
        layout: 0,
        settings: protocol::message::MatchSettings {
            walls: 0,
            draft_ban: false,
            ..protocol::message::MatchSettings::online_start()
        },
        seats: Vec::new(),
    };
    let place = Place::Lobby(LobbyView {
        mode: PlayMode::Online,
        local_slot: Slot(1),
        lobby: &lobby,
        start: Err(StartBlocked::SeatsNotFilled),
    });
    assert_eq!(Screen::for_place(&place), Screen::Lobby);
}

// ---------------------------------------------------------------------------
// The text table (section 10: "Every piece of player-facing text comes from
// the `ui` text table").
// ---------------------------------------------------------------------------

/// Section 15.6: one module per screen, each with its own part of the text
/// table, and the base with the texts several screens share. The debug
/// screens are not in the text table (section 13.7).
#[test]
fn section_15_6_each_screen_has_its_own_part_of_the_text_table() {
    let parts = parts();
    assert_eq!(
        parts.len(),
        13,
        "the base and the twelve screens of section 10"
    );
    assert_eq!(parts[0].owner, TextOwner::Base);
    for (index, screen) in Screen::SECTION_10.iter().enumerate() {
        assert_eq!(
            parts[index + 1].owner,
            TextOwner::Screen(*screen),
            "the part of {screen:?}"
        );
    }
    assert!(
        parts
            .iter()
            .all(|part| part.owner != TextOwner::Screen(Screen::Sandbox)),
        "section 13.7: the debug screens are not in the text table"
    );
    // A key names one text, in whichever part it is.
    let mut keys: Vec<&str> = parts
        .iter()
        .flat_map(|part| part.entries.iter().map(|entry| entry.key))
        .collect();
    let count = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), count, "two texts share a key");
}

/// An entry is a key and its English text, the quoted texts of section 10.
#[test]
fn a_text_entry_is_a_key_and_its_english_text() {
    let entry = TextEntry {
        key: "lobby.ready",
        english: "READY",
    };
    assert_eq!(entry.english, "READY");
}

// ---------------------------------------------------------------------------
// Every screen module (section 15.6: "a screen package changes only its own
// module").
// ---------------------------------------------------------------------------

/// Checks that a screen module has the three things the router and the text
/// table need: its state between frames, which starts as the screen's
/// default state; its `show` function; and its part of the text table.
macro_rules! assert_screen_module {
    ($module:ident) => {{
        fn starts_in_its_default_state<T: Default>() {}
        starts_in_its_default_state::<ui::screens::$module::State>();
        let _show: for<'a, 'b> fn(&mut ScreenContext<'a, 'b>, &mut ui::screens::$module::State) =
            ui::screens::$module::show;
        let _text: &[TextEntry] = ui::screens::$module::TEXT;
    }};
}

#[test]
fn every_screen_of_section_10_is_a_module_with_the_same_shape() {
    assert_screen_module!(main_menu);
    assert_screen_module!(lobby);
    assert_screen_module!(draft_ban);
    assert_screen_module!(build);
    assert_screen_module!(battle);
    assert_screen_module!(round_result);
    assert_screen_module!(game_over);
    assert_screen_module!(settings);
    assert_screen_module!(escape_menu);
}

/// Section 13.7: the debug screens are built from the same controls, outside
/// the text table.
#[test]
fn the_debug_tools_are_modules_of_the_same_shape_without_texts() {
    fn starts_in_its_default_state<T: Default>() {}
    starts_in_its_default_state::<ui::screens::sandbox::State>();
    let _sandbox: for<'a, 'b> fn(&mut ScreenContext<'a, 'b>, &mut ui::screens::sandbox::State) =
        ui::screens::sandbox::show;
    starts_in_its_default_state::<ui::debug::overlay::State>();
    let _overlay: for<'a, 'b> fn(&mut ScreenContext<'a, 'b>, &mut ui::debug::overlay::State) =
        ui::debug::overlay::show;
    starts_in_its_default_state::<ui::debug::panel::State>();
    let _panel: for<'a, 'b> fn(&mut ScreenContext<'a, 'b>, &mut ui::debug::panel::State) =
        ui::debug::panel::show;
}

// ---------------------------------------------------------------------------
// The entry point `game` calls each frame (section 5.4).
// ---------------------------------------------------------------------------

/// What the interface is given: the session's view, the settings, the
/// camera, the actions and presentation events of the frame, the time, and
/// what only `game` knows. Never called: it passes by compiling.
#[allow(dead_code, reason = "a shape check, never called")]
fn what_the_interface_is_given<'a>(
    view: &'a View<'a>,
    settings: &'a Settings,
    camera: &'a Camera,
    actions: &'a [Action],
    events: &'a [PresentationEvent],
    app: &'a AppStatus<'a>,
) -> UiInput<'a> {
    UiInput {
        view,
        settings,
        camera,
        actions,
        events,
        now_ms: 0,
        app,
    }
}

/// R5.3: the interface never reads a clock, so the time is handed in; the
/// frame is drawn into the interface library's context.
#[test]
fn section_5_4_the_entry_point_of_a_frame() {
    let _new: fn() -> Ui = Ui::new;
    let _frame: for<'a> fn(&mut Ui, &egui::Context, &UiInput<'a>) -> UiOutput = Ui::frame;
}

/// What only `game` knows (sections 10.2, 10.8, 10.9 and 13.7): the version,
/// whether debug tools are on, the clipboard's text when asked for, a key
/// captured for rebinding, the monitors and their modes, the keep-or-revert
/// countdown, whether the log folder is a custom one, the name of a kept
/// match file, and the timings of the debug overlay.
#[test]
fn what_only_game_knows_is_handed_in() {
    let key = KeyChord {
        key: "KeyR".to_string(),
        ctrl: false,
        alt: false,
    };
    let monitors = [Monitor {
        name: "Monitor 1".to_string(),
        modes: vec![VideoMode {
            width: 1920,
            height: 1080,
            refresh_mhz: 60_000,
        }],
    }];
    // Section 10.14: the files the Feedback screen offers, by file name.
    let offered = [OfferedFile {
        kind: protocol::feedback::AttachmentType::Diagnostics,
        name: "diag-20261211-main.log".to_string(),
        bytes: 1_500,
        holds_addresses: true,
    }];
    let rows = [ReplayRow {
        name: "match-20261213-140500-0a1b2c3d.mgm".to_string(),
        place: ReplayPlace::Saved,
        played: Some(LocalTime {
            year: 2026,
            month: 12,
            day: 13,
            hour: 14,
            minute: 5,
        }),
        summary: ReplaySummary::OtherVersion("0.2.0".to_string()),
    }];
    let app = AppStatus {
        game_version: "0.2.0",
        debug_tools: false,
        clipboard: Some("MG1"),
        captured_key: Some(&key),
        monitors: &monitors,
        exclusive_available: true,
        display_confirmation_s: Some(10),
        log_dir_custom: false,
        kept_match_file: Some("Kestrel_duel-vs-ai_2026-12-10_v0.7.0.mgm"),
        match_file_unreadable: false,
        timings: DebugTimings::default(),
        crash_offer: true,
        tutorial: false,
        camera_input: camera::CameraInput::default(),
        match_share: MatchShare::default(),
        feedback: FeedbackStatus {
            offered: &offered,
            save: FeedbackSave::Saved {
                file: "feedback-20261211-101500.json",
                bytes: 2_048,
            },
            browser_failed: false,
            can_send: true,
        },
        replays: ReplaysStatus {
            rows: Some(&rows),
            message: Some(ReplaysMessage::NotSaved),
            from_list: false,
        },
    };
    assert_eq!(app.monitors.len(), 1);
    assert_eq!(app.replays.rows.map(<[ReplayRow]>::len), Some(1));

    // The view of a session at the main menu, as `session` gives it.
    let view = View {
        place: Place::Menu,
        online: OnlineView::default(),
    };
    assert_eq!(Screen::for_place(&view.place), Screen::MainMenu);
}

/// What the interface returns: commands for `session`, requests for `game`,
/// the camera actions it asks for itself, the arena view (section 10.12),
/// whether a menu blocks the game's input (W6), and what the Build screen
/// wants drawn in the world. A frame in which nothing was asked returns
/// nothing.
#[test]
fn section_5_4_what_a_frame_returns() {
    let UiOutput {
        commands,
        requests,
        camera,
        arena_view,
        arena_covers,
        menu_open,
        text_field_focused,
        keys_taken,
        world,
        board_in_view,
        debug_views,
    } = UiOutput::default();
    let _: &Vec<Command> = &commands;
    let _: &Vec<AppRequest> = &requests;
    assert!(commands.is_empty());
    assert!(requests.is_empty());
    assert_eq!(camera, CameraInput::default());
    assert_eq!(arena_view, ViewRect::default());
    // Section 10.12, "Whose the mouse is" (A123): the parts of the arena
    // view the interface covers, where the wheel is not the camera's.
    let _: &Vec<ViewRect> = &arena_covers;
    assert!(arena_covers.is_empty());
    // Section 5.4, step 1: an open menu leaves `display.toggle_fullscreen`
    // working; a focused text field leaves no action at all.
    assert!(!menu_open);
    assert!(!text_field_focused);
    // Section 12.10 (Q153, Q156): the Space and arrow keys a focused
    // control used, which `game` then leaves alone.
    let _: &Vec<settings::KeyChord> = &keys_taken;
    assert!(keys_taken.is_empty());
    assert_eq!(world, WorldOverlay::default());
    // Section 16.8: the board a round robin's Battle or Result screen shows.
    let _: &Option<u8> = &board_in_view;
    assert_eq!(board_in_view, None);
    assert_eq!(debug_views, DebugViewChoices::default());

    // Section 10.5: the selection, a drag and the grid, and the range
    // circles of sections 10.5 and 10.6 (A128). The patterns name every
    // field: there is no placement ghost (Q136).
    let WorldOverlay {
        selection,
        drag,
        beacon,
        grid,
        ranges,
        carded_units,
    } = WorldOverlay::default();
    assert!(selection.is_empty() && drag.is_none() && beacon.is_none() && !grid);
    assert!(ranges.is_empty() && carded_units.is_empty());
    let overlay = WorldOverlay {
        selection: vec![PackId(1)],
        // Section 10.5, "Move": "drag a selected pack; all selected packs
        // move together".
        drag: Some(DragPreview {
            packs: vec![PackId(1), PackId(2)],
            delta: Vec2::ZERO,
            valid: true,
        }),
        beacon: None,
        grid: true,
        ranges: vec![(PackId(1), sim::Fx::from_int(200), sim::Fx::ZERO)],
        carded_units: Vec::new(),
    };
    assert_ne!(overlay, WorldOverlay::default());
}

/// Section 10.5: "while a drag is over such a spot the dragged packs are
/// drawn in the warning colour with a cross" (A93), without a sentence. So
/// a drag says whether it is valid and nothing about why: the pattern below
/// names every field.
#[test]
fn section_10_5_an_invalid_drag_carries_no_reason() {
    let DragPreview {
        packs,
        delta,
        valid,
    } = DragPreview {
        packs: vec![PackId(1)],
        delta: Vec2::ZERO,
        valid: false,
    };
    assert_eq!((packs.len(), delta, valid), (1, Vec2::ZERO, false));
}

/// Section 10.5: the info box is "shown only while a pack is
/// selected; with nothing selected it is hidden and the arena view takes its
/// space". The selection is the Build screen's own, handed out in the
/// overlay: a frame in which nothing is selected has an empty one.
#[test]
fn section_10_5_with_nothing_selected_there_is_no_pack_panel() {
    let nothing_selected = WorldOverlay::default();
    assert!(nothing_selected.selection.is_empty());
}

/// Section 10.5, "Buying": a bought pack "starts turned so that the pack's
/// width runs across the owner's screen at the seat's starting camera
/// direction: for a seat whose direction (section 12.5) is along x, as both
/// seats of `duel` are, it starts rotated". The draft plan turns it when it
/// drops the pack (R8.25), so the Build screen only sends the buy.
#[test]
fn section_10_5_a_bought_pack_is_turned_by_the_seats_camera_direction() {
    for seat in sim::data::layout(sim::LayoutId::Duel).seats {
        assert_ne!(seat.camera_up.x, 0, "a seat of `duel` looks along x");
        assert_eq!(seat.camera_up.y, 0);
        let mut state = sim::rules::new_match(sim::LayoutId::Duel, sim::WallLayoutId::NONE);
        sim::rules::begin_round(&mut state);
        let mut draft = session::DraftPlan::new(seat.slot);
        let buy = session::DraftEdit::Buy {
            kind: UnitKind::Striker,
        };
        assert_eq!(draft.apply(&state, &buy), Ok(()));
        assert!(draft.plan().packs[0].rotated, "{seat:?}");
    }
}

/// Section 10.5, the toolbar: "The hint line ... names the main controls
/// with the keys bound at that moment; with the default keys it reads
/// "Click twice or drag: move · R: rotate · Z: refund · X: sell · G: grid · Ctrl+Z:
/// undo · Right drag: pan · Wheel: zoom" (Q241)." Eight hints in that
/// order; the mouse's three are fixed (section 12.10: the mouse is not
/// rebindable), the other five name the first key of an action.
#[test]
fn section_10_5_the_hint_line_names_the_keys_bound_at_that_moment() {
    let line = [
        (HintKey::Drag, HintEffect::Move, "Click twice or drag: move"),
        (
            HintKey::Bound(Action::BuildRotate),
            HintEffect::Rotate,
            "R: rotate",
        ),
        (
            HintKey::Bound(Action::BuildRefund),
            HintEffect::Refund,
            "Z: refund",
        ),
        (
            HintKey::Bound(Action::BuildSellPack),
            HintEffect::Sell,
            "X: sell",
        ),
        (
            HintKey::Bound(Action::BuildToggleGrid),
            HintEffect::Grid,
            "G: grid",
        ),
        (
            HintKey::Bound(Action::BuildUndo),
            HintEffect::Undo,
            "Ctrl+Z: undo",
        ),
        (HintKey::RightDrag, HintEffect::Pan, "Right drag: pan"),
        (HintKey::Wheel, HintEffect::Zoom, "Wheel: zoom"),
    ];
    assert_eq!(HINT_LINE.len(), 8);
    for (index, (key, effect, reads)) in line.into_iter().enumerate() {
        assert_eq!(HINT_LINE[index], Hint { key, effect }, "{reads}");
    }

    // The default keys of the five bound hints (section 12.10), by their
    // physical names.
    let defaults = Bindings::defaults();
    let first_key = |action| defaults.of(action)[0].as_ref().map(KeyChord::to_text);
    assert_eq!(first_key(Action::BuildRotate).as_deref(), Some("KeyR"));
    assert_eq!(first_key(Action::BuildRefund).as_deref(), Some("KeyZ"));
    assert_eq!(first_key(Action::BuildSellPack).as_deref(), Some("KeyX"));
    assert_eq!(first_key(Action::BuildToggleGrid).as_deref(), Some("KeyG"));
    assert_eq!(first_key(Action::BuildUndo).as_deref(), Some("Ctrl+KeyZ"));

    // The line is built from the bindings in effect, which the frame's input
    // carries in the settings.
    let _hint_line: fn(&Bindings) -> String = ui::screens::build::hint_line;
    fn the_bindings_of_a_frame<'a>(input: &UiInput<'a>) -> &'a Bindings {
        &input.settings.controls.bindings
    }
    let _bindings: for<'a, 'b> fn(&'b UiInput<'a>) -> &'a Bindings = the_bindings_of_a_frame;
}

// ---------------------------------------------------------------------------
// The theme's colours and the layout's fixed measures (sections 10.1, 10.5,
// 10.7 and 12.12).
// ---------------------------------------------------------------------------

/// Section 12.12: the table of the theme's colours, the three backgrounds
/// and the text on the accent fill.
#[test]
fn section_12_12_the_colours_of_the_theme_are_the_table() {
    let Colours {
        background,
        panel,
        raised,
        text,
        muted_text,
        accent,
        focus_ring,
        warning,
        success,
        text_on_accent,
        tier_stripes: _,
    } = COLOURS;
    assert_eq!(background, Rgb::hex(0x14171C), "the background");
    assert_eq!(panel, Rgb::hex(0x1E232B), "a panel");
    assert_eq!(raised, Rgb::hex(0x2A313B), "a raised control");
    assert_eq!(text, Rgb::hex(0xE8ECF1), "Text");
    assert_eq!(muted_text, Rgb::hex(0xA9B4C2), "Muted text");
    assert_eq!(accent, Rgb::hex(0x5AB0FF), "Accent");
    assert_eq!(focus_ring, Rgb::hex(0xFFD23F), "Focus ring");
    assert_eq!(warning, Rgb::hex(0xFF8A80), "Warning and error");
    assert_eq!(success, Rgb::hex(0x7BD88F), "Success");
    assert_eq!(
        text_on_accent,
        Rgb::hex(0x14171C),
        "Text on the accent fill"
    );
}

/// Section 12.12: "The tier stripes of the shop (section 10.5) are the muted
/// text colour for tier 1, the accent colour for tier 2 and `#E8B84A` for
/// tier 3". Every pack's tier (section 12.2) has its stripe.
#[test]
fn section_12_12_the_tier_stripes_of_the_shop() {
    assert_eq!(
        COLOURS.tier_stripes,
        [COLOURS.muted_text, COLOURS.accent, Rgb::hex(0xE8B84A)]
    );
    assert_eq!(COLOURS.tier_stripe(1), Some(Rgb::hex(0xA9B4C2)));
    assert_eq!(COLOURS.tier_stripe(2), Some(Rgb::hex(0x5AB0FF)));
    assert_eq!(COLOURS.tier_stripe(3), Some(Rgb::hex(0xE8B84A)));
    assert_eq!(COLOURS.tier_stripe(0), None);
    assert_eq!(COLOURS.tier_stripe(4), None);
    for row in sim::data::packs() {
        assert!(
            COLOURS.tier_stripe(row.tier).is_some(),
            "the stripe of {:?}, tier {}",
            row.kind,
            row.tier
        );
    }
}

/// Section 10.1, "Bars": "The top bar of a match screen, and its bottom row
/// (the Build toolbar, the Battle status row), are one line high: 40
/// points." Section 10.5: a tier stripe is "4 points wide". Section 10.7:
/// "a gap of 2 points between segments"; "Up to 8 rows show and the list
/// scrolls."
#[test]
fn sections_10_1_10_5_and_10_7_the_fixed_measures_of_the_match_screens() {
    assert_eq!(MATCH_BAR_HEIGHT_POINTS, 40.0);
    assert_eq!(TIER_STRIPE_WIDTH_POINTS, 4.0);
    assert_eq!(CHART_SEGMENT_GAP_POINTS, 2.0);
    assert_eq!(DAMAGE_CHART_ROWS_SHOWN, 8);
}

/// Section 13.7, "Overlay": besides the last digest it shows "the status
/// (verified, not verified, not confirmed) and result code of the last
/// finished round and of the match". The overlay reads them from the view of
/// the match. Never called: it passes by compiling.
#[allow(dead_code, reason = "a shape check, never called")]
fn what_the_debug_overlay_reads(view: &MatchView<'_>) -> (Option<RoundCheck>, Option<MatchCheck>) {
    (view.last_round, view.match_check)
}

/// Sections 10.2, 10.3, 10.8, 10.9, 10.16 and 13.7: everything a screen asks of
/// `game`, which alone touches the window, the clipboard, the settings file
/// and the data folder (R5.3).
#[test]
fn every_request_a_screen_makes_of_game() {
    let requests = [
        (AppRequest::Quit, "10.2 Quit"),
        (AppRequest::CopyToClipboard("MG1".to_string()), "10.3 Copy"),
        (AppRequest::ReadClipboard, "10.2 Paste"),
        (
            AppRequest::SaveDisplayName("Player 1".to_string()),
            "10.2 Display name",
        ),
        (AppRequest::DismissNotice, "10.2 message line"),
        (
            AppRequest::RememberMatchSettings {
                against_ai: false,
                mode: settings::LobbyMode::Duel,
                settings: protocol::message::MatchSettings::online_start(),
            },
            "12.11 remembered match settings",
        ),
        (
            AppRequest::RememberAiLevel(settings::AiLevel::Hard),
            "12.11 the level a new AI seat starts at",
        ),
        (AppRequest::KeepMatchFile, "10.8 Save match file"),
        (AppRequest::KeepDisplay, "10.9 Keep"),
        (AppRequest::RevertDisplay, "10.9 Revert"),
        (AppRequest::CaptureKey, "10.9 Change (rebinding)"),
        (AppRequest::CancelKeyCapture, "10.9 Escape cancels"),
        (AppRequest::OpenDataFolder, "10.9 Open data folder"),
        (
            AppRequest::OpenFeedback { after_crash: false },
            "10.14 opening the Feedback screen",
        ),
        (
            AppRequest::SaveFeedback(Box::new(feedback_answers())),
            "10.14 Save only",
        ),
        (
            AppRequest::SendFeedback(Box::new(feedback_answers())),
            "10.14 Send",
        ),
        (AppRequest::SendFeedbackAgain, "10.14 Try again"),
        (AppRequest::SendFeedbackOnGitHub, "10.14 Send on GitHub"),
        (AppRequest::ShowFeedbackFile, "10.14 Send it myself"),
        (AppRequest::ListReplays, "10.16 the list is read"),
        (
            AppRequest::WatchReplay {
                name: "match-20261213-140500-0a1b2c3d.mgm".to_string(),
                place: ReplayPlace::Recent,
            },
            "10.16 Watch",
        ),
        (
            AppRequest::SaveReplay {
                name: "match-20261213-140500-0a1b2c3d.mgm".to_string(),
            },
            "10.16 Save",
        ),
        (
            AppRequest::StartTutorial {
                name: "Kestrel".to_string(),
            },
            "10.2 Tutorial",
        ),
        (AppRequest::TutorialSeen, "10.2 Not now"),
        (
            AppRequest::AnswerShareMatches { share: true },
            "10.8 Share matches, No thanks (R22.2)",
        ),
        (
            AppRequest::Debug(DebugRequest::Sandbox(SandboxRequest::Step)),
            "13.7 debug tools",
        ),
    ];
    for (request, _named_in) in &requests {
        match request {
            AppRequest::Quit
            | AppRequest::CopyToClipboard(_)
            | AppRequest::ReadClipboard
            | AppRequest::SaveDisplayName(_)
            | AppRequest::DismissNotice
            | AppRequest::RememberMatchSettings { .. }
            | AppRequest::RememberAiLevel(_)
            | AppRequest::StartTutorial { .. }
            | AppRequest::TutorialSeen
            | AppRequest::ApplySettings(_)
            | AppRequest::KeepMatchFile
            | AppRequest::KeepDisplay
            | AppRequest::RevertDisplay
            | AppRequest::CaptureKey
            | AppRequest::CancelKeyCapture
            | AppRequest::OpenDataFolder
            | AppRequest::OpenFeedback { .. }
            | AppRequest::SaveFeedback(_)
            | AppRequest::SendFeedback(_)
            | AppRequest::SendFeedbackAgain
            | AppRequest::SendFeedbackOnGitHub
            | AppRequest::ShowFeedbackFile
            | AppRequest::ListReplays
            | AppRequest::WatchReplay { .. }
            | AppRequest::SaveReplay { .. }
            | AppRequest::AnswerShareMatches { .. }
            | AppRequest::Debug(_) => {}
        }
    }
    // 10.9 Apply carries the whole staged settings.
    let _apply: fn(Box<Settings>) -> AppRequest = AppRequest::ApplySettings;
}

/// Section 13.7, "Sandbox": for each of the two sides a count from 0 to 10
/// for each pack kind and a check box for each tech of each kind; a seed, a
/// wall layout; Run, Pause, Step, Reset; speeds 1x, 2x, 4x, 8x and 16x.
#[test]
fn section_13_7_the_sandbox_requests() {
    let side = SandboxSide {
        packs: [0; UnitKind::COUNT],
        techs: [TechLevels::NONE; UnitKind::COUNT],
    };
    let setup = SandboxSetup {
        sides: [side, side],
        seed: 7,
        wall_layout: WallLayoutId(2),
    };
    let requests = [
        SandboxRequest::Run(Box::new(setup)),
        SandboxRequest::Pause,
        SandboxRequest::Step,
        SandboxRequest::Reset,
        SandboxRequest::Back,
        SandboxRequest::SetSpeed(SandboxSpeed::X16),
    ];
    assert_eq!(requests.len(), 6);
    let speeds = [
        (SandboxSpeed::X1, 1),
        (SandboxSpeed::X2, 2),
        (SandboxSpeed::X4, 4),
        (SandboxSpeed::X8, 8),
        (SandboxSpeed::X16, 16),
    ];
    for (speed, factor) in speeds {
        assert_eq!(speed as u32, factor, "{speed:?}");
    }
    // "Debug panel": a check box for each view.
    let views = DebugViewChoices {
        distance_field: Some(sim::TeamId(0)),
        uniform_grid: true,
        unit_ids: true,
        targets: true,
        hit_discs: true,
    };
    assert_ne!(views, DebugViewChoices::default());
}

/// R5.3: `ui` never reads a clock or a random source of its own. The search
/// covers the code of every source file, comments left out.
#[test]
fn r5_3_ui_reads_no_clock_and_no_random_source_of_its_own() {
    let banned = [
        "Instant",
        "SystemTime",
        "UNIX_EPOCH",
        "getrandom",
        "thread_rng",
        "RandomState",
        "sleep",
    ];
    let mut files = Vec::new();
    rust_files(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 10, "the source files were not found");
    for path in files {
        let text = std::fs::read_to_string(&path).expect("a readable source file");
        for line in text.lines() {
            let code = line.split("//").next().unwrap_or("");
            for word in code.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
                assert!(
                    !banned.contains(&word),
                    "R5.3: `{word}` appears in {path:?}"
                );
            }
        }
    }
}

fn rust_files(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("cannot list {dir:?}: {e}"));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// Section 10.14: the answers of the balance form, as Send and "Save only"
/// hand them over.
fn feedback_answers() -> FeedbackAnswers {
    FeedbackAnswers {
        form: protocol::feedback::FeedbackForm::Balance,
        kind: protocol::feedback::FeedbackKind::Balance,
        severity: None,
        screen: protocol::feedback::FeedbackScreen::All,
        repeats: None,
        ratings: protocol::feedback::Ratings::default(),
        details: String::new(),
        wanted: String::new(),
        enjoyed: String::new(),
        frustrated: String::new(),
        too_strong: vec![sim::UnitKind::Echo],
        too_weak: Vec::new(),
        attach: Vec::new(),
        settings: true,
    }
}

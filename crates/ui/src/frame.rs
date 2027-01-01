//! What the interface is given each frame and what it returns (SPECS.md
//! section 5.4, steps 1, 2 and 5).
//!
//! Plain data, with no behaviour. `game` builds a
//! [`UiInput`] from the session's view, the settings, the camera and what
//! only it knows, calls [`crate::Ui::frame`], and carries out the
//! [`UiOutput`]: commands go to `session`, requests are `game`'s own to
//! answer, the camera input is merged with the keys and the mouse, and the
//! world overlay is handed on to `render` with the rest of the frame.

use camera::{Camera, CameraInput, ViewRect};
use protocol::feedback::{
    AttachmentType, FeedbackForm, FeedbackKind, FeedbackScreen, Ratings, Repeats, Severity,
};
use session::view::View;
use session::{Command, PresentationEvent};
use settings::{Action, KeyChord, Settings};
use sim::{Fx, PackId, UnitId, UnitKind, Vec2};

use crate::debug::{DebugRequest, DebugViewChoices};

/// What the interface is given for one frame. Pointer and text input reach
/// the screens through the interface library's context; what is here is
/// everything else.
#[derive(Clone, Copy, Debug)]
pub struct UiInput<'a> {
    /// The session's view of this frame: where the session is, the match as
    /// it stands, and which player is the local one. In a replay and in the
    /// sandbox `game` builds the view itself (sections 13.3 and 13.7), with
    /// `PlayMode::Replay` or `PlayMode::Sandbox`.
    pub view: &'a View<'a>,
    /// The client settings in effect (ST1). The Settings screen stages its
    /// changes from these and sends them back whole with
    /// [`AppRequest::ApplySettings`] (ST4).
    pub settings: &'a Settings,
    /// The camera as it stands, for turning a pointer position into a world
    /// position (section 10.5) and for the screens that show what it does.
    pub camera: &'a Camera,
    /// The rebindable actions (section 12.10) that began this frame, already
    /// resolved from keys by `game` in the order of section 5.4, step 1. The
    /// fixed keys (Enter, Escape, Tab, arrows) come through the interface
    /// library.
    pub actions: &'a [Action],
    /// The presentation events `session` returned this frame (section 5.4,
    /// step 2): damage numbers and the like are started from them.
    pub events: &'a [PresentationEvent],
    /// Real time in milliseconds on `game`'s clock, the same value it gave
    /// `session`: the interface never reads a clock (R5.3).
    pub now_ms: u64,
    /// What only `game` knows.
    pub app: &'a AppStatus<'a>,
}

/// What only `game` knows and a screen shows or needs (sections 10.2, 10.8,
/// 10.9 and 13.7). None of it is match data.
#[derive(Clone, Copy, Debug)]
pub struct AppStatus<'a> {
    /// The game version, shown in a corner of the main menu (section 10.2).
    pub game_version: &'a str,
    /// Whether the debug tools are on (section 13.7, DV5): with them the
    /// main menu offers the Sandbox, and the overlay and the debug panel
    /// can be opened.
    pub debug_tools: bool,
    /// The clipboard's text, present in the frames after
    /// [`AppRequest::ReadClipboard`] was answered. It is outside input: a
    /// screen treats it as untrusted text (R5.5).
    pub clipboard: Option<&'a str>,
    /// The key pressed while `game` was capturing one for rebinding
    /// (section 10.9, "Waiting for a key"), present for one frame.
    pub captured_key: Option<&'a KeyChord>,
    /// The monitors and their modes, read again when monitors change
    /// (section 10.9, ST2).
    pub monitors: &'a [Monitor],
    /// Whether exclusive fullscreen exists on this display system; where it
    /// does not, the option is not offered (section 10.9).
    pub exclusive_available: bool,
    /// The seconds left of "Keep these settings?" after an Apply changed the
    /// display (section 10.9); `None` when no such change waits for an
    /// answer. `game` counts it down and reverts at zero.
    pub display_confirmation_s: Option<u32>,
    /// Whether the log folder is a custom one: the Logging page says "Log
    /// folder: default" or "Log folder: custom" and never shows the path
    /// (section 10.9).
    pub log_dir_custom: bool,
    /// The file name, never the full path, of this match's kept file, once
    /// [`AppRequest::KeepMatchFile`] was carried out (section 10.8).
    pub kept_match_file: Option<&'a str>,
    /// Whether the player was just brought back to the main menu because a
    /// match file could not be read (section 10.2); cleared by
    /// [`AppRequest::DismissNotice`].
    pub match_file_unreadable: bool,
    /// The timings of the debug overlay (section 13.7).
    pub timings: DebugTimings,
    /// Section 10.2 (Q230): the start found that the game had not closed
    /// cleanly. The main menu shows "The game closed unexpectedly last
    /// time." and its "Send feedback" while this is set; `game` clears it
    /// when the player leaves the main menu.
    pub crash_offer: bool,
    /// Section 10.17: the match on screen is the one `game` started as the
    /// tutorial, so the coach shows and Game over has its tutorial line and
    /// button. Never set for a replay, whatever its match ID.
    pub tutorial: bool,
    /// What `game` gave the camera in this frame (section 10.12): the
    /// held actions, the wheel and the drag, none of it while a menu, a
    /// dialog or a text field has the input. The tutorial's coach ticks
    /// the rows of its camera checklist by it (section 10.17).
    pub camera_input: CameraInput,
    /// What the Game over screen's footer shows of sharing this match
    /// (section 22.6): the question, or whether the match was shared.
    pub match_share: MatchShare,
    /// What the Feedback screen shows of `game`'s work (section 10.14).
    pub feedback: FeedbackStatus<'a>,
    /// What the Replays screen shows of `game`'s work (section 10.16).
    pub replays: ReplaysStatus<'a>,
}

/// Section 22.6: what the Game over screen's footer shows of sharing the
/// match on screen with the game's developers (R22.2, R22.7).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MatchShare {
    /// Neither the question nor a line: the player shares no matches, or
    /// this match cannot be sent (R22.3).
    #[default]
    Nothing,
    /// The question, asked once: "Share matches" or "No thanks" (R22.2).
    Ask,
    /// "Sharing this match...".
    Sending,
    /// "This match was shared with the developers."
    Sent,
    /// "This match could not be shared."
    NotSent,
}

/// What `game` tells the Replays screen (section 10.16) and a replay's Game
/// over screen (section 13.3).
#[derive(Clone, Copy, Debug, Default)]
pub struct ReplaysStatus<'a> {
    /// The match files listed, those of `matches/kept/` (saved) first and
    /// then those of `matches/`, each group newest first by file name;
    /// `None` until they are read, after [`AppRequest::ListReplays`].
    pub rows: Option<&'a [ReplayRow]>,
    /// The message line under the list, empty unless an action failed.
    pub message: Option<ReplaysMessage>,
    /// Whether the replay on screen was started from the Replays screen,
    /// to which it returns: its Game over button is then "Back to replays"
    /// (section 13.3).
    pub from_list: bool,
}

/// The message line of the Replays screen (section 10.16, "States").
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReplaysMessage {
    /// Watch failed, or the replay stopped on an unreadable part: "That
    /// match file could not be read."
    Unreadable,
    /// Save failed: "That match could not be saved."
    NotSaved,
}

/// One match file of the Replays screen's list (section 10.16).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReplayRow {
    /// Its file name, never its path.
    pub name: String,
    /// Which part of the list it is in.
    pub place: ReplayPlace,
    /// The start time in its name, in the computer's local time.
    pub played: Option<LocalTime>,
    /// What the file holds.
    pub summary: ReplaySummary,
}

/// Where a listed match file is, which is the part of the list it stands in
/// (section 10.16).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ReplayPlace {
    /// In `matches/kept/`: the group Saved.
    Saved,
    /// In the folder of this name that the player made in `matches/kept/`:
    /// the group Saved, under the folder's name.
    SavedFolder(String),
    /// In `matches/`: the group Recent.
    Recent,
}

impl ReplayPlace {
    /// Whether it is a part of the group Saved.
    pub fn is_saved(&self) -> bool {
        *self != ReplayPlace::Recent
    }

    /// The name of the player's folder, if the file is in one.
    pub fn folder(&self) -> Option<&str> {
        match self {
            ReplayPlace::SavedFolder(name) => Some(name),
            ReplayPlace::Saved | ReplayPlace::Recent => None,
        }
    }
}

/// A date and time on the computer's clock, to the minute: `game` reads the
/// clock and the time zone, which the interface never does (R5.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LocalTime {
    /// The year.
    pub year: i32,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month, 1 to 31.
    pub day: u8,
    /// The hour, 0 to 23.
    pub hour: u8,
    /// The minute, 0 to 59.
    pub minute: u8,
}

/// What a listed match file holds, as its row shows it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ReplaySummary {
    /// A file of this version that can be watched.
    Match {
        /// The column Mode.
        mode: ReplayMode,
        /// The column Players.
        players: ReplayPlayers,
        /// How many rounds the file holds.
        rounds: u32,
        /// The number of the first of them: 1, or the round of the situation
        /// the match started from (section 13.11).
        first_round: u32,
        /// The column Result.
        result: ReplayResult,
    },
    /// A file whose `game_version` is not this game's, which it names: a
    /// disabled row.
    OtherVersion(String),
    /// A file that cannot be read at all: a disabled row.
    Unreadable,
}

/// The column Mode, from the file's `layout` and seats.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReplayMode {
    /// "Duel".
    Duel,
    /// "Duel against the AI": a duel with an AI seat.
    DuelAgainstAi,
    /// "Free-for-all".
    FreeForAll,
    /// "Round robin".
    RoundRobin,
}

/// A seat's name as the file holds it, with its slot: an empty name reads
/// "Player" and the slot number plus 1 (section 10.1).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ReplayName {
    /// The seat's slot.
    pub slot: u8,
    /// The name, as the file holds it.
    pub name: String,
}

/// The column Players.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum ReplayPlayers {
    /// A duel: the two seats in slot order, "Kestrel vs Halcyon".
    Duel([ReplayName; 2]),
    /// A larger match: "4 players".
    Count(u8),
}

/// The column Result.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum ReplayResult {
    /// "NAME won": in a duel the player of the winning team; in a larger
    /// match the player placed first.
    Won(ReplayName),
    /// "Draw".
    Draw,
    /// "Not finished": `outcome` 0.
    NotFinished,
    /// "Could not be completed": `outcome` 3.
    NotCompleted,
}

/// What `game` tells the Feedback screen (section 10.14): the files it
/// offers, how the save and the upload went, whether the browser could be
/// started and whether the build can send.
#[derive(Clone, Copy, Debug, Default)]
pub struct FeedbackStatus<'a> {
    /// The files offered, in the order the form lists them: gathered when
    /// the screen opened ([`AppRequest::OpenFeedback`]).
    pub offered: &'a [OfferedFile],
    /// The save and the upload, once Send or "Save only" was pressed.
    pub save: FeedbackSave<'a>,
    /// "Send on GitHub" could not start the browser: "Could not open the
    /// browser."
    pub browser_failed: bool,
    /// Whether the build has a service address (R18.16). Without one the
    /// screen shows no Send, and its other button reads Save.
    pub can_send: bool,
}

/// One file the Feedback screen offers: a check box labelled with its
/// kind, its file name and its size (section 10.14).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct OfferedFile {
    /// What kind of file it is.
    pub kind: AttachmentType,
    /// Its file name only, never its path.
    pub name: String,
    /// Its size on disk.
    pub bytes: u64,
    /// A diagnostics log that holds network addresses (section 13.2): it is
    /// offered unticked and marked "Holds network addresses" (Q227).
    pub holds_addresses: bool,
}

/// How the save of a feedback file stands (section 10.14, "States").
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FeedbackSave<'a> {
    /// Neither Send nor "Save only" was pressed since the screen opened.
    #[default]
    Idle,
    /// "Save only": the files are gathered and written on the worker
    /// thread.
    Saving,
    /// Send, or "Try again": the file is written and uploaded on the worker
    /// thread (R18.15).
    Sending,
    /// Written by "Save only".
    Saved {
        /// The file name only.
        file: &'a str,
        /// Its size on disk.
        bytes: u64,
    },
    /// Written and uploaded: "Sent. Thank you."
    Sent {
        /// The file name only.
        file: &'a str,
    },
    /// Written, but the upload failed: "Could not send it."
    NotSent {
        /// The file name only.
        file: &'a str,
        /// Its size on disk.
        bytes: u64,
    },
    /// Written, but larger than the upload limit once packed, so not uploaded.
    TooLarge {
        /// The file name only.
        file: &'a str,
        /// Its size on disk.
        bytes: u64,
    },
    /// "The file could not be saved."
    NotSaved,
}

/// The answers of the form shown on the Feedback screen, as Send and "Save
/// only" hand them to `game` (section 10.14). `game` adds what only it
/// knows and has `gamelog` build and write the file (section 13.10), which
/// holds of them what its form writes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FeedbackAnswers {
    /// The form shown.
    pub form: FeedbackForm,
    /// `kind`: About on the problem form, `EXP` and `BAL` on the others.
    pub kind: FeedbackKind,
    /// How bad, as chosen: `None` is "Not sure". The file holds it only for
    /// a problem.
    pub severity: Option<Severity>,
    /// Where.
    pub screen: FeedbackScreen,
    /// How often, as chosen. The file holds it only for a problem.
    pub repeats: Option<Repeats>,
    /// The six ratings.
    pub ratings: Ratings,
    /// The text the form writes as `details`, as typed.
    pub details: String,
    /// The text the form writes as `wanted`, as typed.
    pub wanted: String,
    /// The experience form's "What did you enjoy?"; empty on the others.
    pub enjoyed: String,
    /// The experience form's "What frustrated or confused you?"; empty on
    /// the others.
    pub frustrated: String,
    /// The balance form's kinds ticked as too strong, in the order of
    /// section 12.1; empty on the others.
    pub too_strong: Vec<UnitKind>,
    /// The balance form's kinds ticked as too weak; likewise.
    pub too_weak: Vec<UnitKind>,
    /// One box per offered file, in the order of
    /// [`FeedbackStatus::offered`]: whether it is ticked.
    pub attach: Vec<bool>,
    /// Whether "Settings (without your name)" is ticked.
    pub settings: bool,
}

/// A monitor as the system reports it (section 10.9, "Display").
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Monitor {
    /// The monitor's name, the value of the `display.monitor` setting.
    pub name: String,
    /// The modes it offers for exclusive fullscreen.
    pub modes: Vec<VideoMode>,
}

/// The keys [`UiOutput::keys_taken`] can list, as the settings file names
/// them: Space and the arrow keys (section 12.10, Q153, Q156 and Q216).
/// `game` holds an action bound to one of them back until the interface's
/// pass of the frame has said whether a focused control used the key.
pub const TAKEABLE_KEYS: [&str; 5] = {
    let keys = crate::base::focus::TAKEABLE;
    [keys[0].1, keys[1].1, keys[2].1, keys[3].1, keys[4].1]
};

/// A resolution and refresh rate of a monitor.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoMode {
    /// Width in physical pixels.
    pub width: u32,
    /// Height in physical pixels.
    pub height: u32,
    /// Refresh rate in millihertz, as `display.exclusive_refresh_mhz`.
    pub refresh_mhz: u32,
}

/// The times only `game` can measure, for the debug overlay (section 13.7):
/// the rest of the overlay comes from the session's view.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DebugTimings {
    /// The time the last tick took, in microseconds.
    pub tick_last_us: u32,
    /// The average tick time, in microseconds.
    pub tick_average_us: u32,
    /// The time the last frame took, in microseconds.
    pub frame_us: u32,
}

/// What a frame of the interface returns. The default is a frame in which
/// nothing was asked.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct UiOutput {
    /// The commands for `session`, in the order they were given (section
    /// 5.4, step 1). A command the session refuses is not reported back:
    /// every refusal can be told beforehand from the view and from
    /// `session::draft::check_edit`, which is how a screen disables a
    /// control and says why.
    pub commands: Vec<Command>,
    /// What the screens ask of `game`, in the order they were asked.
    pub requests: Vec<AppRequest>,
    /// The camera actions the interface asks for itself. No screen asks for
    /// any now: the field of the Build screen does not use the arrow keys
    /// itself, and the camera pans only through the bindings of the pan
    /// actions (section 10.5; Q222). `game` adds the keys and the mouse
    /// (section 10.12).
    pub camera: CameraInput,
    /// The arena view: the space the docked panels leave, in logical pixels
    /// (section 10.13): on a match screen, everything between the top bar
    /// and the bottom row that a docked panel does not take (section 10.1).
    /// The info box of the Build screen floats over the field and
    /// never changes the arena view (section 10.5; A107).
    pub arena_view: ViewRect,
    /// The parts of the arena view that the interface covers although it
    /// draws them in the screen's own layer, in logical pixels: the Build
    /// screen's info box while it shows. There, as over anything
    /// that floats over the arena, the wheel and the middle and right
    /// buttons are the interface's, not the camera's (section 10.12,
    /// "Whose the mouse is"; A123).
    pub arena_covers: Vec<ViewRect>,
    /// Whether a menu or a dialog is open: it swallows every action but
    /// `display.toggle_fullscreen` (section 5.4, step 1; W6).
    pub menu_open: bool,
    /// Whether a text field has focus: then no action at all is produced,
    /// `display.toggle_fullscreen` included, and every key belongs to the
    /// field (section 5.4, step 1; section 10.9).
    pub text_field_focused: bool,
    /// The keys that a focused control used this frame, pressed or held:
    /// Space, which presses a focused button or toggles or steps any other
    /// control it activates, and the arrow keys, which belong to a focused
    /// group that uses them, such as the shop, and to the field of the
    /// Build screen while they move packs (section 12.10, Q153 and Q156;
    /// section 10.5). Space is never listed on the Build, Battle and
    /// Result screens with nothing open over them, where it activates
    /// nothing, unless the setting "Arrow keys move packs" is on (Q216).
    /// The interface sees a key before the actions do
    /// (section 5.4), so `game` fires no action on these keys' presses
    /// this frame and does not pan by them while they are listed. Each key
    /// is listed once, without Ctrl or Alt, as the settings file names it
    /// (`Space`, `ArrowUp`); W, A, S and D, where they stand for the arrow
    /// keys in a menu (Q171), are listed as the arrows they stand for.
    /// Empty while a text field has focus or a menu is open, when no
    /// action is produced anyway.
    pub keys_taken: Vec<KeyChord>,
    /// What the Build screen wants drawn in the world.
    pub world: WorldOverlay,
    /// The board a round robin's Battle or Result screen shows (section
    /// 16.8), chosen with its tabs or with `battle.next_board` and
    /// `battle.previous_board`: `game` draws that board's battle and turns
    /// the camera as section 16.8 says. `None` on every other screen and in
    /// every other mode.
    pub board_in_view: Option<u8>,
    /// The debug views that are switched on (section 13.7).
    pub debug_views: DebugViewChoices,
}

/// What the Build screen holds and the world's drawing shows (section 10.5):
/// the selection, a drag under way and the grid. There is no placement
/// ghost: a bought pack is in the draft plan at once (R8.25). `game` hands
/// it on to `render`, with the two colours of the theme that part of the
/// world is drawn in (`base::theme::COLOURS`: success and warning).
///
/// The labels above the packs' boxes ("Strikers") are not here: they
/// are text, which this crate draws itself, from the view.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct WorldOverlay {
    /// The selected packs: any pack on the field can be selected (section
    /// 10.5, "Select"). While it is empty the info box is hidden.
    pub selection: Vec<PackId>,
    /// The packs being dragged with the mouse, if a drag is under way.
    pub drag: Option<DragPreview>,
    /// The beacon being drawn, if one is (section 20.10).
    pub beacon: Option<BeaconDrawing>,
    /// Whether the placement grid is shown.
    pub grid: bool,
    /// The Build screen's range circles (section 10.5, A128): every
    /// selected pack and the pack under the pointer, each once, with its
    /// units' attack range and minimum range counting the techs the
    /// info box counts for it.
    pub ranges: Vec<(PackId, Fx, Fx)>,
    /// The Battle screen's range circles (section 10.6, A128): each unit
    /// whose card shows: the one selected with a click, then the one
    /// hovered or asked for by key.
    pub carded_units: Vec<UnitId>,
}

/// Placed packs of this round that are being dragged with the mouse and
/// have not moved yet (section 10.5, "Move"). The Build screen holds the
/// drag and sends one `DraftEdit::Move` when the button is released, so a
/// drag is one step of the undo history (R8.25); until then the world's
/// drawing shows the packs at their place plus the offset.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DragPreview {
    /// The packs that move together.
    pub packs: Vec<PackId>,
    /// The offset so far, in whole world units; a multiple of 10 while the
    /// grid is shown.
    pub delta: Vec2,
    /// Whether the move would be accepted if the button were released now
    /// (R8.24). A refused move is not applied; while the drag is over such a
    /// spot the dragged packs are drawn in the warning colour with a cross,
    /// without a sentence (A93).
    pub valid: bool,
}

/// A beacon that the player is drawing on the Build screen, which the draft
/// does not hold yet (section 20.10; R20.25): the points set so far, and as
/// the last of them the one that follows the pointer or the keys.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BeaconDrawing {
    /// The circle's centre.
    pub centre: Vec2,
    /// The bend, once the centre is set.
    pub bend: Option<Vec2>,
    /// The end, once the bend is set.
    pub end: Option<Vec2>,
    /// Whether the last of the points could be set where it is; its leg is
    /// drawn in the warning colour where it could not.
    pub valid: bool,
}

/// What a screen asks of `game`, which alone touches the window, the
/// clipboard, the settings file and the data folder (R5.3).
#[derive(Clone, PartialEq, Debug)]
pub enum AppRequest {
    /// Section 10.2, Quit: close the game.
    Quit,
    /// Section 10.3, Copy: put this text, an invite, on the clipboard.
    CopyToClipboard(String),
    /// Section 10.2, Paste, and the opening of the Join panel: read the
    /// clipboard; the text arrives in [`AppStatus::clipboard`].
    ReadClipboard,
    /// Section 10.2, Display name: save the name in the settings file at
    /// once.
    SaveDisplayName(String),
    /// Section 12.11 (A142): the local player, as host or against the AI,
    /// started a match: write these settings to the table of that kind of
    /// lobby and mode.
    RememberMatchSettings {
        /// A lobby against the AI, not an online one.
        against_ai: bool,
        /// The lobby's mode.
        mode: settings::LobbyMode,
        /// The settings the match started with.
        settings: protocol::message::MatchSettings,
    },
    /// Section 12.11 (R19.2): the local player, as host or against the AI,
    /// gave an AI seat this level: write it to the settings file as
    /// `ai_level`, at once.
    RememberAiLevel(settings::AiLevel),
    /// Sections 10.2 and 10.17, Tutorial and "Play the tutorial": start the
    /// tutorial, a match against the AI at Easy with the fixed match ID,
    /// from the main menu and with no lobby. `game` starts it, because the
    /// level, the settings and the match ID are its own to give.
    StartTutorial {
        /// The display name, shown in the local player's seat, as for
        /// `Command::PlayAgainstAi`.
        name: String,
    },
    /// Sections 10.2 and 10.17: "Not now" on the main menu's offer line, or
    /// step 12 of the tutorial reached: set `tutorial_seen` in the settings
    /// file, at once. `game` sets it itself when the tutorial's match is
    /// left for the main menu.
    TutorialSeen,
    /// Section 10.2: the next key press or click clears the main menu's
    /// message line. `game` forgets its own notice; the session's is
    /// cleared with `Command::DismissNotice`.
    DismissNotice,
    /// Section 10.9, Apply: put every staged change into effect and write
    /// the settings file (ST4). It carries the whole staged settings.
    ApplySettings(Box<Settings>),
    /// Section 10.8, Save match file: keep this match's file (section 13.3).
    KeepMatchFile,
    /// Section 22.1 (R22.2): the answer to the Game over screen's question.
    /// With `share`, "Share matches": turn `share_matches` and
    /// `share_asked` on, write the settings file at once and send this
    /// match. Without, "No thanks": turn `share_asked` on and write it.
    AnswerShareMatches {
        /// "Share matches", not "No thanks".
        share: bool,
    },
    /// Section 10.9, Keep: keep the display settings just applied.
    KeepDisplay,
    /// Section 10.9, Revert: go back to the display settings from before
    /// the Apply.
    RevertDisplay,
    /// Section 10.9, Change: capture the next key for a key slot; it
    /// arrives in [`AppStatus::captured_key`].
    CaptureKey,
    /// Section 10.9: Escape cancels the wait for a key.
    CancelKeyCapture,
    /// Section 10.9, Open data folder: open the folder that holds `logs`,
    /// `matches` and `reports`.
    OpenDataFolder,
    /// Section 10.14: the Feedback screen opened. `game` gathers the files
    /// it offers ([`FeedbackStatus::offered`]) and forgets the last save.
    /// `after_crash` when it opened from the crash offer of the main menu
    /// (section 10.2): the files of the run that did not close are offered.
    OpenFeedback {
        /// Opened from the crash offer.
        after_crash: bool,
    },
    /// Section 10.14, "Save only" (Save in a build with no service
    /// address): gather the ticked files and write the feedback file, on
    /// the worker thread. Nothing is sent.
    SaveFeedback(Box<FeedbackAnswers>),
    /// Section 10.14, Send: write the feedback file the same way, then
    /// upload it to the game's service (R18.15).
    SendFeedback(Box<FeedbackAnswers>),
    /// Section 10.14, "Try again": upload the file that was not sent again.
    SendFeedbackAgain,
    /// Section 10.14, "Send on GitHub": open the system's browser on a new
    /// issue filled in from the saved file (section 13.10).
    SendFeedbackOnGitHub,
    /// Section 10.14, "Send it myself": show the saved file in the system's
    /// file manager (section 13.10).
    ShowFeedbackFile,
    /// Section 10.16: the Replays screen opened, or asks again: read the
    /// match files on the worker thread; they arrive in
    /// [`ReplaysStatus::rows`].
    ListReplays,
    /// Section 10.16, Watch: start the replay of a listed file, returning
    /// to the Replays screen after it.
    WatchReplay {
        /// Its file name, as listed.
        name: String,
        /// Which part of the list it is in.
        place: ReplayPlace,
    },
    /// Section 10.16, Save: move a Recent file to `matches/kept/` under the
    /// same name, then read the list again.
    SaveReplay {
        /// Its file name, as listed.
        name: String,
    },
    /// Section 13.7: a request of the debug tools.
    Debug(DebugRequest),
}

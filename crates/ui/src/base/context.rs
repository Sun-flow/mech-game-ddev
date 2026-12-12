//! What a screen is handed each frame.
//!
//! Owned by package 12, which may add to [`ScreenContext`] what its theme,
//! scale, focus and text lookup need a screen to reach. The three fields
//! `egui`, `input` and `out` are the interface package 2 fixed: the
//! screens' `show` functions take this type. Package 12 added `ui`, where a
//! screen draws; `opened`, which says that the screen has just opened;
//! `screen_requests`, by which a screen asks the router for another screen;
//! and `looks`, where team swatches and kind icons come from.
//!
//! # Asking for another screen
//!
//! Which screen is up follows the session's place (`Screen::for_place`): a
//! screen never asks for the Lobby or the Build screen, it sends the command
//! that gets the session there. What only the interface decides is what is
//! open over that screen, and a screen asks for it with
//! [`ScreenContext::open`] and [`ScreenContext::close`]:
//!
//! - `open(Screen::Settings)` from the main menu, the Lobby, the Escape menu
//!   and Game over (section 10.1, `Screen::SETTINGS_FROM`);
//! - `open(Screen::EscapeMenu)` over Ban, Build, Battle and Result
//!   (`Screen::ESCAPE_MENU_OVER`). A press of Escape that no screen took
//!   opens it too, so a screen asks for it only from a button;
//! - `open(Screen::Sandbox)` from the main menu with the debug tools on
//!   (section 13.7);
//! - `open(Screen::Feedback)` from the main menu, the Escape menu and Game
//!   over (section 10.14), and [`ScreenContext::open_feedback_after_crash`]
//!   from the main menu's crash offer (section 10.2). `feedback.open` opens
//!   it on every screen, which the router does itself;
//! - `close()` from the screen that is open over another: Settings' Back,
//!   the Escape menu's Resume, the Sandbox's Back. A press of Escape that the
//!   open screen did not take closes it too.
//!
//! The request takes effect from the next frame. A request the flow of
//! section 10.1 does not allow is ignored. The router also sends
//! `Command::SetPaused` when the escape menu opens and closes in a match
//! against the AI (section 4.1), so the Escape menu does not.

use crate::Screen;
use crate::frame::{UiInput, UiOutput};

use super::pieces::Looks;
use super::text::TextEntry;

/// What a screen draws into, reads and writes for one frame. A screen
/// shows what [`UiInput`] says and pushes what the player asks onto
/// [`UiOutput`]; it keeps its own state (what is open, staged or typed)
/// in its module's `State`.
pub struct ScreenContext<'a, 'b> {
    /// The interface library's context for this frame.
    pub egui: &'a egui::Context,
    /// What the interface was given for this frame.
    pub input: &'a UiInput<'b>,
    /// What the frame returns, as far as it is gathered.
    pub out: &'a mut UiOutput,
    /// Where the screen draws: a region as large as the window, in points.
    /// A screen docks its bars and panels in it with the library's panels
    /// (`egui::Panel::top("…").show(context.ui, …)`) and opens a dialog
    /// over it with the context (`egui::Modal`, or
    /// [`crate::base::pieces::confirmation_dialog`]).
    pub ui: &'a mut egui::Ui,
    /// Whether this is the first frame since the screen opened, or since it
    /// came back on top when what was open over it closed. The router has
    /// put focus on the first control the screen adds (section 10.1,
    /// "Focus"); a screen that starts elsewhere moves it in this frame, with
    /// `Response::request_focus` or [`crate::base::focus::start_on_nothing`].
    pub opened: bool,
    /// What the screen asked of the router this frame, in order. Pushed by
    /// [`ScreenContext::open`] and [`ScreenContext::close`].
    pub screen_requests: &'a mut Vec<ScreenRequest>,
    /// Where the pieces paint team swatches and kind icons from:
    /// `Looks::RENDER`, `render`'s tables, in the game; rows made by hand
    /// in a test.
    pub looks: Looks,
}

/// What a screen asks of the router: which screen is open over the one the
/// session's place shows (section 10.1).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScreenRequest {
    /// Open a screen over the present one: Settings, the Escape menu, the
    /// Feedback screen or the Sandbox.
    Open(Screen),
    /// Open the Feedback screen from the crash offer of the main menu, with
    /// About set to "Crash or freeze" and the files of the run that did not
    /// close offered (section 10.2, Q230).
    OpenFeedbackAfterCrash,
    /// Close the screen that is open over another, returning to the one
    /// under it with focus where it was: Settings' Back, the Escape menu's
    /// Resume, the Sandbox's Back.
    Close,
}

impl ScreenContext<'_, '_> {
    /// Asks the router to open `screen` over the present screen, from the
    /// next frame (see the module's documentation for which).
    pub fn open(&mut self, screen: Screen) {
        self.screen_requests.push(ScreenRequest::Open(screen));
    }

    /// Asks the router to open the Feedback screen from the crash offer
    /// (section 10.2), from the next frame.
    pub fn open_feedback_after_crash(&mut self) {
        self.screen_requests
            .push(ScreenRequest::OpenFeedbackAfterCrash);
    }

    /// Asks the router to close the screen that is open over another, from
    /// the next frame.
    pub fn close(&mut self) {
        self.screen_requests.push(ScreenRequest::Close);
    }

    /// The words of a text of the table in the language shown: in the first
    /// milestone its English (section 2.3). Every piece of player-facing
    /// text a screen draws comes through here or [`text`].
    pub fn text(&self, entry: &TextEntry) -> &'static str {
        text(entry)
    }
}

/// The words of a text of the table in the language shown. English is the
/// only language of the first milestone, so this is the entry's English;
/// another language would look the entry up by its key here.
pub fn text(entry: &TextEntry) -> &'static str {
    entry.english
}

impl std::fmt::Debug for ScreenContext<'_, '_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ScreenContext")
            .field("egui", &self.egui)
            .field("input", &self.input)
            .field("out", &self.out)
            .field("ui", &self.ui.max_rect())
            .field("opened", &self.opened)
            .field("screen_requests", &self.screen_requests)
            .field("looks", &self.looks)
            .finish()
    }
}

//! The screen list (SPECS.md sections 10.1 to 10.10, 10.14, 10.15 and
//! 13.7).
//!
//! Written by package 2 and complete: no later package changes this file.

use protocol::event::PhaseName;
use session::view::Place;

/// A screen of the interface. The first eleven are the screens of sections
/// 10.2 to 10.10, 10.14 and 10.15, in the order of the sections; the Join panel is
/// part of the main menu (10.2), chat is a panel (10.11) and the camera has
/// no screen (10.12). The last is the debug tools' screen.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    /// Section 10.2: the main menu and its Join panel.
    MainMenu,
    /// Section 10.3.
    Lobby,
    /// Section 10.4.
    DraftBan,
    /// Section 10.5.
    Build,
    /// Section 10.6.
    Battle,
    /// Section 10.7.
    RoundResult,
    /// Section 10.8.
    GameOver,
    /// Section 10.9: settings and display modes.
    Settings,
    /// Section 10.10.
    EscapeMenu,
    /// Section 10.14: the feedback form.
    Feedback,
    /// Section 10.15: the Units guide, a panel over the main menu, the
    /// Escape menu or the Build screen.
    Units,
    /// Section 13.7: the sandbox, reached from the main menu with debug
    /// tools on. English only, outside the text table and the accessibility
    /// checks.
    Sandbox,
}

impl Screen {
    /// The screens of sections 10.2 to 10.10, 10.14 and 10.15, in the order
    /// of the sections.
    pub const SECTION_10: [Screen; 11] = [
        Screen::MainMenu,
        Screen::Lobby,
        Screen::DraftBan,
        Screen::Build,
        Screen::Battle,
        Screen::RoundResult,
        Screen::GameOver,
        Screen::Settings,
        Screen::EscapeMenu,
        Screen::Feedback,
        Screen::Units,
    ];

    /// Every screen: those of section 10, then the debug screen.
    pub const ALL: [Screen; 12] = [
        Screen::MainMenu,
        Screen::Lobby,
        Screen::DraftBan,
        Screen::Build,
        Screen::Battle,
        Screen::RoundResult,
        Screen::GameOver,
        Screen::Settings,
        Screen::EscapeMenu,
        Screen::Feedback,
        Screen::Units,
        Screen::Sandbox,
    ];

    /// Section 10.1: the Escape menu opens over Ban, Build, Battle and
    /// Result.
    pub const ESCAPE_MENU_OVER: [Screen; 4] = [
        Screen::DraftBan,
        Screen::Build,
        Screen::Battle,
        Screen::RoundResult,
    ];

    /// Section 10.1: Settings opens from the Main menu, the Lobby, the
    /// Escape menu and Game over.
    pub const SETTINGS_FROM: [Screen; 4] = [
        Screen::MainMenu,
        Screen::Lobby,
        Screen::EscapeMenu,
        Screen::GameOver,
    ];

    /// Section 10.14 (Q229): the Feedback screen opens with "Send feedback"
    /// from the Main menu, the Escape menu and Game over; `feedback.open`
    /// opens it on every screen.
    pub const FEEDBACK_BUTTON_ON: [Screen; 3] =
        [Screen::MainMenu, Screen::EscapeMenu, Screen::GameOver];

    /// Section 10.15 (Q233): the Units icon, which opens the Units guide, is
    /// on the Main menu, the Escape menu and the Build screen's top bar.
    pub const UNITS_FROM: [Screen; 3] = [Screen::MainMenu, Screen::EscapeMenu, Screen::Build];

    /// Whether this is a debug screen (section 13.7): not in the text table
    /// and outside the accessibility checks of section 11.
    pub const fn is_debug(self) -> bool {
        matches!(self, Screen::Sandbox)
    }

    /// The screen a state of the match shows (sections 4.1 and 10.1). The
    /// wait for the other player's plan (Reveal) keeps the Build screen up.
    pub const fn for_phase(phase: PhaseName) -> Screen {
        match phase {
            PhaseName::Ban => Screen::DraftBan,
            PhaseName::Build | PhaseName::Reveal => Screen::Build,
            PhaseName::Battle => Screen::Battle,
            PhaseName::Result => Screen::RoundResult,
            PhaseName::GameOver => Screen::GameOver,
        }
    }

    /// The screen the session's place shows when nothing is open over it
    /// (section 10.1): the main menu with no lobby and no match, the Lobby
    /// in a lobby, and in a match the screen of its state.
    pub fn for_place(place: &Place<'_>) -> Screen {
        match place {
            Place::Menu => Screen::MainMenu,
            Place::Lobby(_) => Screen::Lobby,
            Place::Match(in_match) => Screen::for_phase(in_match.phase.name()),
        }
    }
}

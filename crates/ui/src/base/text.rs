//! The text table (SPECS.md section 10: "Every piece of player-facing text
//! comes from the `ui` text table").
//!
//! Written by package 2 and complete: no later package changes this file.
//! The table is in parts, so that a screen package adds its texts in its
//! own file: the base's part is `TEXT` in `base/pieces.rs`, and each screen
//! of section 10 has a `TEXT` in its own module. The debug screens are not
//! in the table (section 13.7).

use crate::Screen;
use crate::screens;

/// One text: its key and its English wording. English is the only language
/// of the first milestone; the key is what another language would be looked
/// up by.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextEntry {
    /// The key, unique in the whole table: the owner's name, a dot, and the
    /// text's name, such as `lobby.ready`.
    pub key: &'static str,
    /// The English text, as section 10 quotes it. Where a text names a
    /// player or a number it holds the placeholder section 10 writes, such
    /// as NAME.
    pub english: &'static str,
}

/// A text of the table: its key and its English. Every part of the table
/// writes its texts with this.
pub const fn entry(key: &'static str, english: &'static str) -> TextEntry {
    TextEntry { key, english }
}

/// Whose part of the table a text is in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextOwner {
    /// The base: the texts several screens share.
    Base,
    /// One screen of section 10.
    Screen(Screen),
}

/// One part of the table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TextPart {
    /// Whose part it is.
    pub owner: TextOwner,
    /// Its texts.
    pub entries: &'static [TextEntry],
}

/// The whole text table: the base's part, then the part of each screen of
/// section 10 in the order of [`Screen::SECTION_10`].
pub fn parts() -> [TextPart; 12] {
    let screen = |screen: Screen, entries: &'static [TextEntry]| TextPart {
        owner: TextOwner::Screen(screen),
        entries,
    };
    [
        TextPart {
            owner: TextOwner::Base,
            entries: super::pieces::TEXT,
        },
        screen(Screen::MainMenu, screens::main_menu::TEXT),
        screen(Screen::Lobby, screens::lobby::TEXT),
        screen(Screen::DraftBan, screens::draft_ban::TEXT),
        screen(Screen::Build, screens::build::TEXT),
        screen(Screen::Battle, screens::battle::TEXT),
        screen(Screen::RoundResult, screens::round_result::TEXT),
        screen(Screen::GameOver, screens::game_over::TEXT),
        screen(Screen::Settings, screens::settings::TEXT),
        screen(Screen::EscapeMenu, screens::escape_menu::TEXT),
        screen(Screen::Feedback, screens::feedback::TEXT),
        screen(Screen::Units, screens::units::TEXT),
    ]
}

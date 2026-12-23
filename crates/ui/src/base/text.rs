//! The text table (SPECS.md section 10: "Every piece of player-facing text
//! comes from the `ui` text table").
//!
//! Every part writes its texts with [`entry`] and `texts!`. The table is in
//! parts, so that a screen adds its texts in its own file: the base's part is `TEXT` in
//! `base/pieces.rs`, and each screen of section 10 has a `TEXT` in its own
//! module. The debug screens are not in the table (section 13.7).

use super::{card_texts, pieces};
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
pub(crate) const fn entry(key: &'static str, english: &'static str) -> TextEntry {
    TextEntry { key, english }
}

/// Declares the texts of one part of the table and makes the part's list
/// from them, so that a text cannot be declared and left out of the table.
/// The first line names the list; the lines after it are the texts, written
/// as the constants they are. The list holds every text in the order
/// written, an array's texts in the array's order.
///
/// ```text
/// texts! {
///     /// The screen's part of the text table.
///     pub const TEXT;
///
///     /// The heading.
///     pub const HEADING: TextEntry = entry("lobby.title", "Lobby");
///     /// The layouts' names.
///     pub const WALL_LAYOUTS: [TextEntry; 5] = [entry("lobby.walls.1", "Layout 1"), ...];
/// }
/// ```
macro_rules! texts {
    (
        $(#[$list_meta:meta])*
        $list_vis:vis const $list:ident;
        $(
            $(#[$meta:meta])*
            $vis:vis const $name:ident: $kind:ty = $value:expr;
        )*
    ) => {
        $(
            $(#[$meta])*
            $vis const $name: $kind = $value;
        )*

        $(#[$list_meta])*
        $list_vis const $list: &[$crate::base::text::TextEntry] = &{
            use $crate::base::text::{Declared, entry};
            let mut list = [entry("", ""); 0 $(+ Declared(&$name).count())*];
            let mut at = 0;
            $(
                let declared = Declared(&$name);
                let mut index = 0;
                while index < declared.count() {
                    list[at] = declared.text(index);
                    at += 1;
                    index += 1;
                }
            )*
            list
        };
    };
}
pub(crate) use texts;

/// One declaration of [`texts!`], which reads the texts out of it: a text,
/// an array of texts, or an array of pairs that hold texts.
pub(crate) struct Declared<T: 'static>(pub(crate) &'static T);

impl Declared<TextEntry> {
    pub(crate) const fn count(&self) -> usize {
        1
    }

    pub(crate) const fn text(&self, _index: usize) -> TextEntry {
        *self.0
    }
}

impl<const N: usize> Declared<[TextEntry; N]> {
    pub(crate) const fn count(&self) -> usize {
        N
    }

    pub(crate) const fn text(&self, index: usize) -> TextEntry {
        self.0[index]
    }
}

/// A name that is not a text, with its text: the keys' names.
impl<const N: usize> Declared<[(&'static str, TextEntry); N]> {
    pub(crate) const fn count(&self) -> usize {
        N
    }

    pub(crate) const fn text(&self, index: usize) -> TextEntry {
        self.0[index].1
    }
}

/// A tech and a kind it applies to, with the tech's text for that kind.
impl<const N: usize> Declared<[((sim::Tech, sim::UnitKind), TextEntry); N]> {
    pub(crate) const fn count(&self) -> usize {
        N
    }

    pub(crate) const fn text(&self, index: usize) -> TextEntry {
        self.0[index].1
    }
}

/// Pairs of texts: both texts of the first pair, then of the second.
impl<const N: usize> Declared<[(TextEntry, TextEntry); N]> {
    pub(crate) const fn count(&self) -> usize {
        2 * N
    }

    pub(crate) const fn text(&self, index: usize) -> TextEntry {
        let pair = &self.0[index / 2];
        if index.is_multiple_of(2) {
            pair.0
        } else {
            pair.1
        }
    }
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

/// The base's part: the texts several screens share, then the cards'.
const BASE: [TextEntry; pieces::TEXT.len() + card_texts::TEXT.len()] = {
    let mut all = [entry("", ""); pieces::TEXT.len() + card_texts::TEXT.len()];
    let mut at = 0;
    while at < all.len() {
        all[at] = if at < pieces::TEXT.len() {
            pieces::TEXT[at]
        } else {
            card_texts::TEXT[at - pieces::TEXT.len()]
        };
        at += 1;
    }
    all
};

/// The whole text table: the base's part, then the part of each screen of
/// section 10 in the order of [`Screen::SECTION_10`].
pub fn parts() -> [TextPart; 13] {
    let screen = |screen: Screen, entries: &'static [TextEntry]| TextPart {
        owner: TextOwner::Screen(screen),
        entries,
    };
    [
        TextPart {
            owner: TextOwner::Base,
            entries: &BASE,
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
        screen(Screen::Replays, screens::replays::TEXT),
    ]
}

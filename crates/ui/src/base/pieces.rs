//! The pieces several screens share (SPECS.md sections 7.6, 10.1, 10.11,
//! 12.6 and 12.9): the team swatch, the kind icon, the LP strip, the banner
//! line, the confirmation dialog and the chat panel, with the base's part
//! of the text table.
//!
//! The swatch and the icon are painted from `render`'s team and look tables
//! (UI8, UI9).
//!
//! # Using the pieces
//!
//! - A team is always a swatch next to the player's name in normal text
//!   (section 12.6): [`team_swatch`] then a label.
//! - A kind is its shape: [`kind_icon`], filled with the colour asked for
//!   (the local player's team colour in the shop, the text colour where no
//!   team is meant).
//! - Every match screen starts with [`match_top_bar`]: the screen's own items
//!   at the left, the banner line of section 10.1 at the top centre, the LP
//!   strip at the right. It is one line high (section 10.1, "Bars").
//! - A question that guards an action is [`confirmation_dialog`], with focus
//!   on Cancel (section 10.10).
//! - Chat (section 10.11) is drawn by the router over every screen where the
//!   view has it; a screen does nothing for it.
//! - Texts: [`fill`] puts a name or a number in place of a placeholder,
//!   [`clock`] writes a time as M:SS, [`thousands`] a number as "2,602",
//!   [`display_name`] a player's name or "Player 2", and [`key_label`] a
//!   key.
//!
//! Where the swatches and icons come from is [`Looks`], handed to every
//! screen in its context: `render`'s tables in the game, rows built by hand
//! in the tests.

mod boards;
mod chat;
pub(crate) mod coach;
mod held;
mod standings;
mod timer_alert;

#[cfg(test)]
mod tests;

pub use boards::BoardTabs;
pub use boards::board_tabs;
pub use boards::boards_in_tab_order;
pub use boards::shown_board;
pub use boards::step_boards;
pub(crate) use chat::ChatState;
#[cfg(test)]
use chat::chat_players;
pub(crate) use chat::closed_chat_top;
pub(crate) use chat::set_chat_corner;
pub(crate) use chat::show_chat;
pub(crate) use chat::show_docked_chat;
pub(crate) use held::Style as HeldStyle;
pub(crate) use held::TILE_HEIGHT as HELD_TILE_HEIGHT;
pub(crate) use held::cost_of;
pub(crate) use held::variant_tile;
pub(crate) use held::{held_icon_of, held_icon_width};
pub use standings::copy_of;
pub use standings::is_larger;
pub use standings::standings;
pub(crate) use timer_alert::timer_alert;
pub(crate) use timer_alert::timer_alert_shows;

use egui::epaint::Mesh;
use egui::{
    Align, Color32, Id, Layout, Painter, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    TextStyle, Ui, UiBuilder, Vec2,
};
use render::look::{Rgb, Triangle};
use render::team::{Pattern, TeamRow};
use session::view::{Banner, MatchView, Place, View};
use settings::{KeyChord, TeamPatterns};
use sim::{Fx, HeldCard, Slot, UnitKind};

use super::context::{ScreenContext, text};
use super::focus;
use super::scale::MATCH_BAR_HEIGHT_POINTS;
use super::text::{TextEntry, entry, texts};
use super::theme::{
    BODY_POINTS, COLOURS, DIVIDER, ITEM_SPACING_POINTS, colour, font, outline_stroke,
    paint_control_box,
};

// ---------------------------------------------------------------------------
// The base's texts.
// ---------------------------------------------------------------------------

/// The placeholder of a player's name in a text: "NAME disconnected".
pub(crate) const NAME: &str = "NAME";

/// The placeholder of a number in a text: "N LP".
pub(crate) const NUMBER: &str = "N";

/// The placeholder of a time in minutes and seconds: "Waiting for NAME
/// (M:SS)". Section 10 writes an example time, such as "0:43", where the
/// table writes this.
pub(crate) const TIME: &str = "M:SS";

texts! {
    /// The base's part of the text table: the texts several screens share.
    pub(crate) const TEXT;

    /// Section 10.1, "Names": "Before a name is known the seat shows "Player"
    /// and the slot number plus 1."
    pub(crate) const PLAYER_FALLBACK: TextEntry = entry("base.player_fallback", "Player N");

    /// The LP strip: a player's life points, "2,602 LP".
    pub(crate) const LIFE_POINTS: TextEntry = entry("base.life_points", "N LP");

    /// Section 16.8: after every player's points in a free-for-all's top
    /// bar, the points that win (R16.3).
    pub const OF_POINTS: TextEntry = entry("base.of_points", "of N");

    /// Section 20.10: the heading of the list of a player's cards, and of
    /// their column in the standings list.
    pub(crate) const REINFORCEMENTS: TextEntry = entry("base.reinforcements", "Reinforcements");
    /// Section 20.10: the name of the control that opens a player's cards,
    /// N of them.
    pub(crate) const HELD_LIST: TextEntry = entry("base.held.list", "Reinforcements of NAME: N");
    /// Section 20.10: before a player's newest cards, how many more they
    /// hold.
    pub(crate) const HELD_COUNT: TextEntry = entry("base.held.count", "+N");
    /// Section 20.10: a tile of a held card, for a screen reader.
    pub(crate) const HELD_TILE: TextEntry = entry("base.held.tile", "NAME, round N");
    /// Section 20.10: on the info box's tile of a variant.
    pub(crate) const HELD_CARD: TextEntry = entry("base.held.card", "Card");
    /// Section 20.10, "Statistics": the gold skips and cards gave a player.
    pub(crate) const FROM_REINFORCEMENTS: TextEntry =
        entry("base.from_reinforcements", "From reinforcements: +N");
    /// Section 20.10: in the list, the round a card was taken in.
    pub(crate) const HELD_ROUND: TextEntry = entry("base.held.round", "round N");
    /// Section 20.10: on a held card, the round it was taken in.
    pub(crate) const HELD_TAKEN: TextEntry = entry("base.held.taken", "Taken in round N");

    /// Section 16.8: the heading of the standings list, which folds it.
    pub const STANDINGS: TextEntry = entry("base.standings", "Standings");

    /// Section 16.8 (the mockups): after the local player's name in the
    /// standings list.
    pub const YOU: TextEntry = entry("base.standings.you", "you");

    /// Section 16.8 (Q321): a person who has locked in, in the Build
    /// screen's standings list.
    pub const LOCKED_IN: TextEntry = entry("base.standings.locked_in", "locked in");

    /// Section 16.8: a player who is out, in the standings list.
    pub const OUT: TextEntry = entry("base.standings.out", "out");

    /// Section 16.8: a round robin's board, in the standings list and the
    /// Result screen's blocks.
    pub const BOARD: TextEntry = entry("base.board", "Board N");

    /// Section 16.8: what an unpaired player fights in a round robin
    /// (R16.5), in the standings list and the board tabs.
    pub const COPY_OF: TextEntry = entry("base.copy_of", "copy of NAME");

    /// Section 16.8 (Q277): a round robin's board tab, its number and both
    /// names: "2 Kestrel v Halcyon", "4 Anvil v copy of Osprey".
    pub const BOARD_TAB: TextEntry = entry("base.board_tab", "N NAME v OTHER");

    /// Section 10.1, "Banner".
    pub(crate) const BANNER_WAITING_FOR_OTHERS: TextEntry = entry(
        "base.banner.waiting_for_others",
        "Waiting for the other player",
    );

    /// Section 10.1, "Banner" (Q321): the waiting line of a larger match,
    /// for one person.
    pub(crate) const BANNER_WAITING_FOR_ONE: TextEntry =
        entry("base.banner.waiting_for_one", "Waiting for NAME");

    /// Section 10.1, "Banner" (Q321): the waiting line of a larger match,
    /// for two people.
    pub(crate) const BANNER_WAITING_FOR_TWO: TextEntry =
        entry("base.banner.waiting_for_two", "Waiting for NAME and OTHER");

    /// Section 10.1, "Banner" (Q321): the waiting line of a larger match,
    /// for three people or more.
    pub(crate) const BANNER_WAITING_FOR_MANY: TextEntry =
        entry("base.banner.waiting_for_many", "Waiting for N players");

    /// Section 10.1, "Banner": a player late for 2 s, with the seconds of their
    /// allowance left (R7.14).
    pub(crate) const BANNER_WAITING_FOR: TextEntry =
        entry("base.banner.waiting_for", "Waiting for NAME (M:SS)");

    /// Section 10.1, "Banner".
    pub(crate) const BANNER_DISCONNECTED: TextEntry =
        entry("base.banner.disconnected", "NAME disconnected");

    /// Section 10.1, "Banner".
    pub(crate) const BANNER_CONNECTION_LOST: TextEntry =
        entry("base.banner.connection_lost", "Connection lost");

    /// Section 10.1, "The timer alert": its words, beside the warning sign
    /// and over or beside the time left.
    pub(crate) const TIMER_ALERT_WORDS: TextEntry =
        entry("base.timer_alert", "Time is running out");

    /// Section 10.17: the coach panel's first line, with the step's number
    /// and how many steps there are.
    pub(crate) const COACH_STEP_OF: TextEntry =
        entry("base.coach.step_of", "Tutorial · step K of N");

    /// Section 10.17, "The steps": the fourteen texts, in order. `N` in the
    /// third is how many packs a round allows.
    pub(crate) const COACH_STEPS: [TextEntry; 14] = [
        entry(
            "base.coach.step.1",
            "Two armies fight on their own. You choose what to field and where it stands. The first to run out of life points loses.",
        ),
        entry("base.coach.step.2", "Try the camera."),
        entry(
            "base.coach.step.3",
            "Buy N packs of Chaff. You can deploy N packs each round, and a deployment you do not use is lost, so aim to use them all.",
        ),
        entry("base.coach.step.4", "Handle your packs."),
        entry("base.coach.step.5", "Handle several, and turn them."),
        entry(
            "base.coach.step.6",
            "Select a pack. The box shows its stats; point at one to see what it means. The dashed circle is its range.",
        ),
        entry(
            "base.coach.step.7",
            "Lock in when you are ready. The battle starts when both sides have.",
        ),
        entry(
            "base.coach.step.8",
            "The battle runs by itself. The buttons at the lower right set its speed.",
        ),
        entry(
            "base.coach.step.9",
            "The loser pays life points for the enemy units left standing, by their value. Units you bought stay for the whole match.",
        ),
        entry(
            "base.coach.step.10",
            "You can now see what the enemy fielded. Click one of their packs to inspect it. The book in the corner explains every unit.",
        ),
        entry(
            "base.coach.step.11",
            "Select one of your packs. The arrow points at the enemy it will head for when the battle starts.",
        ),
        entry(
            "base.coach.step.12",
            "Techs improve every unit of one kind. Select one of your packs and buy a tech from its box.",
        ),
        entry(
            "base.coach.step.13",
            "Units earn experience from kills. When a pack shows a green arrow, it can level up: its HP, damage and armour rise by the kind's own again.",
        ),
        entry(
            "base.coach.step.14",
            "That is everything. Play the match out, or leave when you like.",
        ),
    ];

    /// Section 10.17, "Checklists": the rows of step 2. `KEY` is the keys
    /// bound to the row's actions.
    pub(crate) const COACH_ROWS_CAMERA: [TextEntry; 5] = [
        entry("base.coach.row.pan_keys", "Move: KEY"),
        entry("base.coach.row.pan_drag", "Move: drag with the right button"),
        entry("base.coach.row.zoom", "Zoom: mouse wheel"),
        entry("base.coach.row.turn_camera", "Turn: KEY"),
        entry("base.coach.row.whole_field", "Whole field: KEY"),
    ];

    /// Section 10.17, "Checklists": the rows of step 4.
    pub(crate) const COACH_ROWS_PACKS: [TextEntry; 6] = [
        entry("base.coach.row.select", "Click a pack: select it"),
        entry("base.coach.row.deselect", "Right click: deselect"),
        entry("base.coach.row.grab", "Click a selected pack: grab it"),
        entry("base.coach.row.place", "Click again: place it"),
        entry(
            "base.coach.row.put_back",
            "Right click while grabbing: put it back",
        ),
        entry(
            "base.coach.row.drag_drop",
            "Hold and drag a pack: drop it elsewhere",
        ),
    ];

    /// Section 10.17, "Checklists": the rows of step 5. `KEY` is the key
    /// bound to `build.rotate`.
    pub(crate) const COACH_ROWS_SEVERAL: [TextEntry; 2] = [
        entry(
            "base.coach.row.turn_pack",
            "While grabbing or dragging a pack, press KEY or middle click: turn it",
        ),
        entry(
            "base.coach.row.box_grab",
            "Drag a box around packs: grab them all",
        ),
    ];

    /// Section 10.17: the row of turning packs while `build.rotate` has no
    /// key.
    pub(crate) const COACH_ROW_TURN_NO_KEY: TextEntry = entry(
        "base.coach.row.turn_pack.no_key",
        "While grabbing or dragging a pack, middle click: turn it",
    );

    /// Section 10.17: what follows the text of a row that does not hold
    /// its step.
    pub(crate) const COACH_OPTIONAL: TextEntry = entry("base.coach.row.optional", "(optional)");

    /// Section 10.17: where a row's keys would be, while its actions have
    /// none.
    pub(crate) const COACH_UNBOUND: TextEntry = entry("base.coach.row.unbound", "unbound");

    /// Section 10.17: two keys of one row, as "Q and E".
    pub(crate) const COACH_KEYS_TWO: TextEntry = entry("base.coach.row.keys_two", "KEY and OTHER");

    /// Section 10.17: the coach's first button.
    pub(crate) const COACH_SKIP: TextEntry = entry("base.coach.skip", "Skip step");

    /// Section 10.17: the first button on a step that only it ends.
    pub(crate) const COACH_NEXT: TextEntry = entry("base.coach.next", "Next");

    /// Section 10.17: the coach's second button.
    pub(crate) const COACH_LEAVE: TextEntry = entry("base.coach.leave", "Leave tutorial");

    /// Section 10.17: the question of "Leave tutorial".
    pub(crate) const COACH_LEAVE_QUESTION: TextEntry =
        entry("base.coach.leave.question", "Leave the tutorial?");

    /// Section 10.17: the question's button that leaves.
    pub(crate) const COACH_LEAVE_CONFIRM: TextEntry = entry("base.coach.leave.confirm", "Leave");

    /// Section 10.17: the question's button that stays.
    pub(crate) const COACH_LEAVE_STAY: TextEntry =
        entry("base.coach.leave.stay", "Keep playing");

    /// Section 10.10: a confirmation's second button.
    pub(crate) const CANCEL: TextEntry = entry("base.cancel", "Cancel");

    /// Section 10.11: the open chat panel's heading.
    pub(crate) const CHAT_TITLE: TextEntry = entry("base.chat.title", "Chat");

    /// Section 10.11: the name of the list of messages, a stop of its own.
    pub(crate) const CHAT_MESSAGES: TextEntry = entry("base.chat.messages", "Messages");

    /// Section 10.11: the name of the input field, shown in it while it is
    /// empty.
    pub(crate) const CHAT_FIELD: TextEntry = entry("base.chat.field", "Message");

    /// Section 10.11: "The field accepts 200 characters and shows the count
    /// from 180 on."
    pub(crate) const CHAT_COUNT: TextEntry = entry("base.chat.count", "N / 200");

    /// Section 10.11: the Mute button's tooltip.
    pub(crate) const CHAT_MUTE: TextEntry = entry("base.chat.mute", "Mute NAME");

    /// Section 10.11: the Mute button's tooltip while that player is muted.
    pub(crate) const CHAT_UNMUTE: TextEntry = entry("base.chat.unmute", "Unmute NAME");

    /// Section 10.11: "their name is marked "muted"".
    pub(crate) const CHAT_MUTED: TextEntry = entry("base.chat.muted", "muted");

    /// Section 10.15: the name of the Units icon, its tooltip.
    pub(crate) const UNITS_ICON: TextEntry = entry("base.units_icon", "Units");

    /// The names of the team entries of section 12.6, in the order of the
    /// table: `TEAM_NAMES[n - 1]` names entry n. They are text, so they live
    /// here and not in `render`'s team table (section 5.5).
    pub(crate) const TEAM_NAMES: [TextEntry; 8] = [
        entry("base.team.1", "Orange"),
        entry("base.team.2", "Sky blue"),
        entry("base.team.3", "Green"),
        entry("base.team.4", "Yellow"),
        entry("base.team.5", "Blue"),
        entry("base.team.6", "Vermilion"),
        entry("base.team.7", "Purple"),
        entry("base.team.8", "Grey"),
    ];

    /// The words for the keys that are named by a word, for [`key_label`]:
    /// each a physical key name (section 12.10) and its text. Letters, digits,
    /// marks and function keys are written as they are printed on the key.
    pub(crate) const KEY_NAMES: [(&str, TextEntry); 15] = [
        ("Delete", entry("base.key.delete", "Delete")),
        ("Insert", entry("base.key.insert", "Insert")),
        ("Home", entry("base.key.home", "Home")),
        ("End", entry("base.key.end", "End")),
        ("PageUp", entry("base.key.page_up", "Page Up")),
        ("PageDown", entry("base.key.page_down", "Page Down")),
        ("Enter", entry("base.key.enter", "Enter")),
        ("Space", entry("base.key.space", "Space")),
        ("Escape", entry("base.key.escape", "Escape")),
        ("Tab", entry("base.key.tab", "Tab")),
        ("Backspace", entry("base.key.backspace", "Backspace")),
        ("ArrowUp", entry("base.key.up", "Up")),
        ("ArrowDown", entry("base.key.down", "Down")),
        ("ArrowLeft", entry("base.key.left", "Left")),
        ("ArrowRight", entry("base.key.right", "Right")),
    ];

    /// "Ctrl", in front of a key held with Ctrl.
    pub(crate) const KEY_CTRL: TextEntry = entry("base.key.ctrl", "Ctrl");

    /// "Alt", in front of a key held with Alt.
    pub(crate) const KEY_ALT: TextEntry = entry("base.key.alt", "Alt");

    /// A key of the number pad: "Numpad 5", "Numpad +".
    pub(crate) const KEY_NUMPAD: TextEntry = entry("base.key.numpad", "Numpad N");

    /// The kind names of section 12.1, in the order of the kinds (`kind as
    /// usize`): what every screen calls a kind. The last is the Thrall, a
    /// spawned kind, which a unit in a battle can be (R21.13).
    pub(crate) const KIND_NAMES: [TextEntry; UnitKind::TOTAL] = [
        entry("base.kind.striker", "Striker"),
        entry("base.kind.sentinel", "Sentinel"),
        entry("base.kind.ranger", "Ranger"),
        entry("base.kind.scout", "Scout"),
        entry("base.kind.bruiser", "Bruiser"),
        entry("base.kind.artillery", "Artillery"),
        entry("base.kind.chaff", "Chaff"),
        entry("base.kind.sniper", "Sniper"),
        entry("base.kind.skirmisher", "Skirmisher"),
        entry("base.kind.dragoon", "Dragoon"),
        entry("base.kind.berserker", "Berserker"),
        entry("base.kind.shield", "Shield"),
        entry("base.kind.interceptor", "Interceptor"),
        entry("base.kind.echo", "Echo"),
        entry("base.kind.seeder", "Seeder"),
        entry("base.kind.summoner", "Summoner"),
        entry("base.kind.thrall", "Thrall"),
    ];

    /// The pack names of section 12.2, in the order of the kinds (`kind as
    /// usize`): what every screen calls a pack.
    pub(crate) const PACK_NAMES: [TextEntry; UnitKind::COUNT] = [
        entry("base.pack.striker", "Strikers"),
        entry("base.pack.sentinel", "Sentinels"),
        entry("base.pack.ranger", "Rangers"),
        entry("base.pack.scout", "Scouts"),
        entry("base.pack.bruiser", "Bruisers"),
        entry("base.pack.artillery", "Artillery"),
        entry("base.pack.chaff", "Chaff"),
        entry("base.pack.sniper", "Sniper"),
        entry("base.pack.skirmisher", "Skirmishers"),
        entry("base.pack.dragoon", "Dragoons"),
        entry("base.pack.berserker", "Berserkers"),
        entry("base.pack.shield", "Shields"),
        entry("base.pack.interceptor", "Interceptors"),
        entry("base.pack.echo", "Echo"),
        entry("base.pack.seeder", "Seeders"),
        entry("base.pack.summoner", "Summoner"),
    ];

    /// Section 13.1 (Q296): the message box when the window or the graphics
    /// cannot be opened at start. `game` shows it, outside the interface.
    pub const CANNOT_START: TextEntry = entry(
        "base.cannot_start",
        "The game could not start: the window or the graphics could not be opened. \
         Updating the graphics driver may help.",
    );

    /// Section 13.1 (Q296): the message box's last sentence, left out when the
    /// log could not be started. FOLDER is the log's folder, as section 13.1
    /// writes it.
    pub const CANNOT_START_LOG: TextEntry = entry("base.cannot_start.log", "The log is in FOLDER.");
}

/// How many kinds the screens offer: the fifteen of sections 10.4, 10.5,
/// 10.14 and 10.15 as they stand.
///
/// A stand-in of package 76, for package 78 to remove: the Summoner, the
/// sixteenth kind that can be bought, is not yet on the Draft/ban screen,
/// in the shop, in the Units guide or on the feedback form, whose layouts
/// and texts for it are package 78's (section 21.12). A Summoner or a
/// Thrall in a battle is drawn and named all the same.
pub(crate) const OFFERED_KINDS: usize = 15;

/// The kinds the screens offer, in the order of section 12.1 (see
/// [`OFFERED_KINDS`]).
pub(crate) fn offered_kinds() -> [UnitKind; OFFERED_KINDS] {
    let mut kinds = UnitKind::ALL.into_iter().filter(|kind| is_offered(*kind));
    std::array::from_fn(|_| kinds.next().unwrap_or(UnitKind::Striker))
}

/// The kinds the screens offer, in the order of their packs in section
/// 12.2 (see [`OFFERED_KINDS`]).
pub(crate) fn offered_pack_kinds() -> [UnitKind; OFFERED_KINDS] {
    let mut kinds = sim::data::packs()
        .iter()
        .map(|row| row.kind)
        .filter(|kind| is_offered(*kind));
    std::array::from_fn(|_| kinds.next().unwrap_or(UnitKind::Striker))
}

/// Whether the screens offer `kind` (see [`OFFERED_KINDS`]).
pub(crate) fn is_offered(kind: UnitKind) -> bool {
    kind != UnitKind::Summoner && !kind.is_spawned_kind()
}

/// The name of a kind, as the interface shows it: "Striker" (section
/// 12.1).
pub(crate) fn kind_name(kind: UnitKind) -> &'static str {
    text(&KIND_NAMES[kind as usize])
}

/// The name of a kind's pack, as the interface shows it: "Strikers"
/// (section 12.2).
pub(crate) fn pack_name(kind: UnitKind) -> &'static str {
    // The Thrall, a spawned kind, has no pack (R21.13): its own name.
    PACK_NAMES
        .get(kind as usize)
        .map_or_else(|| kind_name(kind), text)
}

// ---------------------------------------------------------------------------
// Words and numbers.
// ---------------------------------------------------------------------------

/// A text of the table with its placeholders filled in: each
/// `(placeholder, value)` replaces the placeholder wherever it stands as a
/// word of its own, so "N" fills "N LP" but not the N of "Numpad".
/// `fill(&BANNER_DISCONNECTED, &[(NAME, "Halcyon")])` is "Halcyon
/// disconnected". A value is put in as it is, and never searched for
/// placeholders itself.
pub(crate) fn fill(entry: &TextEntry, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = text(entry);
    while let Some((at, placeholder, value)) = next_placeholder(rest, values) {
        out.push_str(&rest[..at]);
        out.push_str(value);
        rest = &rest[at + placeholder.len()..];
    }
    out.push_str(rest);
    out
}

/// The first placeholder of `values` that stands as a word of its own in
/// `text`: where, which and its value. Of two at the same place the longer
/// wins.
fn next_placeholder<'v>(
    text: &str,
    values: &[(&'v str, &'v str)],
) -> Option<(usize, &'v str, &'v str)> {
    let is_word = |c: char| c.is_alphanumeric();
    values
        .iter()
        .filter(|(placeholder, _)| !placeholder.is_empty())
        .filter_map(|&(placeholder, value)| {
            text.match_indices(placeholder)
                .find(|(at, _)| {
                    let before = text[..*at].chars().next_back();
                    let after = text[at + placeholder.len()..].chars().next();
                    !before.is_some_and(is_word) && !after.is_some_and(is_word)
                })
                .map(|(at, _)| (at, placeholder, value))
        })
        .min_by_key(|(at, placeholder, _)| (*at, usize::MAX - placeholder.len()))
}

/// A whole number with a comma between each group of three digits, as the
/// mockups write life points and gold: 2602 is "2,602", -1250 is "-1,250".
pub(crate) fn thousands(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    if value < 0 {
        out.insert(0, '-');
    }
    out
}

/// A whole number of the data, as the interface writes it: "2,200". The
/// tables hold whole numbers where the interface shows them; a fraction is
/// cut off.
pub(crate) fn whole(value: Fx) -> String {
    thousands(i64::from(value.floor()))
}

/// Attacks per second as every screen writes it (section 10.1, "Numbers";
/// Q294): as [`number`] does, with one decimal at least, "1.0", "1.5",
/// "0.75". The Draft/ban detail line, the info box, the shop's
/// stat block and the Units guide all write it with this.
pub(crate) fn attack_rate(value: Fx) -> String {
    let words = number(value);
    if words.contains('.') {
        words
    } else {
        format!("{words}.0")
    }
}

/// A summed statistic, a raw `Fx` sum, as a whole number cut down: "2,930".
pub(crate) fn raw_sum(raw: i64) -> String {
    thousands(raw >> Fx::FRACTION_BITS)
}

/// HP as the card shows it: rounded up, so a living unit never shows 0.
pub(crate) fn hp(value: Fx) -> String {
    thousands(i64::from(value.ceil()))
}

/// A number of the game as the panel shows it: whole numbers with commas
/// ("1,500"), others with up to two decimals ("1.5").
pub(crate) fn number(value: Fx) -> String {
    let raw = i64::from(value.raw());
    let one = 1_i64 << Fx::FRACTION_BITS;
    if raw % one == 0 {
        return thousands(raw / one);
    }
    // Hundredths, rounded half away from zero, in whole numbers.
    let hundredths = (raw * 100 + raw.signum() * one / 2) / one;
    let whole = hundredths / 100;
    let part = (hundredths % 100).abs();
    let sign = if hundredths < 0 && whole == 0 {
        "-"
    } else {
        ""
    };
    let mut words = format!("{sign}{}.{part:02}", thousands(whole));
    while words.ends_with('0') {
        words.pop();
    }
    if words.ends_with('.') {
        words.pop();
    }
    words
}

/// A number of the simulation as a float, for drawing only: a position or
/// a length in world units.
pub(crate) fn world_units(value: Fx) -> f32 {
    // An `Fx` is exact in an `f64`; the drawing needs no more than an `f32`.
    (f64::from(value.raw()) / f64::from(Fx::ONE.raw())) as f32
}

/// A time as minutes and seconds, "0:43", from milliseconds. A part second
/// counts as a whole one, so the time shows 0:00 only when nothing is left.
pub(crate) fn clock(ms: u64) -> String {
    let seconds = shown_seconds(ms);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The whole seconds a time left shows (section 10.1, "Times"): a part
/// second counts as a whole one.
fn shown_seconds(ms: u64) -> u64 {
    ms.div_ceil(1000)
}

/// Section 10.1, "Times" (Q300, A198): a timer that ends a phase by itself
/// warns for this many seconds before it ends.
pub(crate) const TIMER_WARNING_SECONDS: u64 = 15;

/// Whether a timer that ends a phase by itself, with `ms` left, warns: from
/// the moment it shows 0:15 until it shows 0:00 (section 10.1, "Times";
/// Q300, A198). It goes by the seconds [`clock`] shows, so the warning
/// starts exactly when the timer reads 0:15.
pub(crate) fn timer_warns(ms: u64) -> bool {
    shown_seconds(ms) <= TIMER_WARNING_SECONDS
}

/// A player's name as it is shown (section 10.1, "Names"): as received,
/// with control characters removed and at most 24 characters; an empty one
/// is "Player" and the slot number plus 1.
pub(crate) fn display_name(name: &str, slot: Slot) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME_CHARS)
        .collect();
    if cleaned.trim().is_empty() {
        fill(
            &PLAYER_FALLBACK,
            &[(NUMBER, &(u32::from(slot.0) + 1).to_string())],
        )
    } else {
        cleaned
    }
}

/// R7.3: a display name is never longer than 24 characters. The fields a
/// player types a name into take no more.
pub(crate) const MAX_NAME_CHARS: usize = protocol::message::MAX_NAME_CHARS;

/// Small muted text: what a panel says beside its numbers.
pub(crate) fn small_muted(words: impl Into<String>) -> RichText {
    RichText::new(words)
        .text_style(TextStyle::Small)
        .color(colour(COLOURS.muted_text))
}

/// A thin line between the parts of a panel, with half an item's spacing
/// above and below.
pub(crate) fn divider(ui: &mut Ui) {
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, colour(DIVIDER));
    ui.add_space(ITEM_SPACING_POINTS / 2.0);
}

/// The label of a key chord as a player reads it, for the Build screen's hint
/// line and tooltips (section 10.5) and the Controls page (section 10.9):
/// "R" for `KeyR`, "Ctrl+Z" for `Ctrl+KeyZ`. One function, so every screen
/// names a key the same way.
pub(crate) fn key_label(chord: &KeyChord) -> String {
    let mut label = String::new();
    if chord.ctrl {
        label.push_str(text(&KEY_CTRL));
        label.push('+');
    }
    if chord.alt {
        label.push_str(text(&KEY_ALT));
        label.push('+');
    }
    label.push_str(&key_name(&chord.key));
    label
}

/// The label of one physical key name.
fn key_name(key: &str) -> String {
    if let Some((_, entry)) = KEY_NAMES.iter().find(|(name, _)| *name == key) {
        return text(entry).to_string();
    }
    if let Some(letter) = key.strip_prefix("Key").filter(|rest| rest.len() == 1) {
        return letter.to_string();
    }
    if let Some(digit) = key.strip_prefix("Digit").filter(|rest| rest.len() == 1) {
        return digit.to_string();
    }
    if let Some(symbol) = mark(key) {
        return symbol.to_string();
    }
    if let Some(rest) = key.strip_prefix("Numpad") {
        let on_pad = match rest {
            "Add" => "+".to_string(),
            "Subtract" => "-".to_string(),
            "Multiply" => "*".to_string(),
            "Divide" => "/".to_string(),
            "Decimal" => ".".to_string(),
            "Enter" => key_name("Enter"),
            other => other.to_string(),
        };
        return fill(&KEY_NUMPAD, &[(NUMBER, &on_pad)]);
    }
    key.to_string()
}

/// The mark printed on a punctuation key, by its physical name.
fn mark(key: &str) -> Option<&'static str> {
    Some(match key {
        "Equal" => "=",
        "Minus" => "-",
        "Period" => ".",
        "Comma" => ",",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Semicolon" => ";",
        "Quote" => "'",
        "Backquote" => "`",
        "Backslash" | "IntlBackslash" => "\\",
        "Slash" => "/",
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Swatches and icons.
// ---------------------------------------------------------------------------

/// Where the swatches and the kind icons come from. The interface paints a
/// team and a kind from the same rows the world is drawn from (UI8, UI9):
/// [`Looks::RENDER`] in the game. A test builds its own, so a screen can be
/// tested on rows made by hand.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    /// The row of a team entry 1 to 8; `None` for any other number.
    pub team: fn(u8) -> Option<&'static TeamRow>,
    /// The ink of a pattern, in the square from (-1, -1) to (1, 1), in the
    /// frame of a unit facing +x, for a square whose half side is the last
    /// argument in pixels (so a line is at least one pixel wide, 12.6).
    pub pattern: fn(Pattern, TeamPatterns, f32) -> Vec<Triangle>,
    /// The shape of a kind inside the circle of radius 1, facing +x.
    pub kind: fn(UnitKind) -> Vec<Triangle>,
}

impl Looks {
    /// `render`'s team and look tables.
    pub(crate) const RENDER: Looks = Looks {
        team: render::team::team,
        pattern: render::team::pattern_mesh,
        kind: render::look::kind_mesh,
    };
}

impl Default for Looks {
    /// `render`'s tables, [`Looks::RENDER`].
    fn default() -> Looks {
        Looks::RENDER
    }
}

/// The size of a swatch beside body text, in points: one body line.
pub(crate) const SWATCH_POINTS: f32 = BODY_POINTS;

/// A point of a unit's own frame (facing +x, y down) turned so the unit
/// faces up the screen, scaled by `half` about `centre`: +x becomes up and
/// -y, the unit's left, becomes the screen's left (section 12.6: "In a
/// swatch the same patterns are drawn in that position").
fn facing_up(point: [f32; 2], centre: Pos2, half: f32) -> Pos2 {
    let [x, y] = point;
    centre + egui::vec2(y, -x) * half
}

/// Triangles in a unit's frame as a mesh of one colour, turned to face up
/// and scaled into `rect`.
fn mesh_in(triangles: &[Triangle], rect: Rect, fill: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    let half = rect.width().min(rect.height()) / 2.0;
    for triangle in triangles {
        let first = u32::try_from(mesh.vertices.len()).unwrap_or(u32::MAX);
        for corner in triangle {
            mesh.colored_vertex(facing_up(*corner, rect.center(), half), fill);
        }
        mesh.add_triangle(first, first + 1, first + 2);
    }
    mesh
}

/// Paints a team swatch into `rect` (section 12.6): the team's colour,
/// its pattern in the ink colour turned as on a unit facing up, clipped to
/// the swatch, and a one-pixel outline in the text colour.
pub(crate) fn paint_swatch(painter: &Painter, rect: Rect, team: &TeamRow, ink: &[Triangle]) {
    let painter = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    painter.rect_filled(rect, 0, colour(team.colour));
    painter.add(mesh_in(ink, rect, colour(PATTERN_INK)));
    painter.rect_stroke(rect, 0, outline_stroke(COLOURS.text), StrokeKind::Inside);
}

/// The ink colour of section 12.6, `#14171C`: the colour of a team
/// pattern's ink on a unit and a swatch. The same as `render`'s
/// `WorldColours::pattern_ink`, which a test checks.
pub(crate) const PATTERN_INK: Rgb = Rgb::hex(0x14171C);

/// Paints an empty seat's swatch: the outline alone.
fn paint_empty_swatch(painter: &Painter, rect: Rect) {
    painter.rect_stroke(
        rect,
        0,
        outline_stroke(COLOURS.muted_text),
        StrokeKind::Inside,
    );
}

/// Paints the swatch of team entry `entry` into the square `rect`, its
/// pattern with the weight of the Team patterns setting and sized to the
/// swatch in pixels. Returns `false`, having painted nothing, when the
/// entry is no team's. For a control that paints itself: a board tab, the
/// lobby's colour entries, a row of the damage chart, an entry of the Game
/// over screen's chooser; [`team_swatch`] adds one as a widget.
pub(crate) fn paint_entry_swatch(
    painter: &Painter,
    rect: Rect,
    looks: &Looks,
    entry: u8,
    weight: TeamPatterns,
) -> bool {
    let Some(team) = (looks.team)(entry) else {
        return false;
    };
    let ink = (looks.pattern)(
        team.pattern,
        weight,
        rect.width() / 2.0 * painter.ctx().pixels_per_point(),
    );
    paint_swatch(painter, rect, team, &ink);
    true
}

/// Adds the swatch of team entry `entry` (1 to 8; any other number is an
/// empty seat's outline), one body line high, with the weight of the Team
/// patterns setting. It takes no input.
pub(crate) fn team_swatch(ui: &mut Ui, looks: &Looks, entry: u8, weight: TeamPatterns) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SWATCH_POINTS), Sense::hover());
    if ui.is_rect_visible(rect) && !paint_entry_swatch(ui.painter(), rect, looks, entry, weight) {
        paint_empty_swatch(ui.painter(), rect);
    }
    response
}

/// Adds the swatch of the player in `slot` of a match, as [`team_swatch`]
/// does: before a player's name or a line that names them, on the Result
/// and Game over screens.
pub(crate) fn player_swatch(
    ui: &mut Ui,
    looks: &Looks,
    view: &MatchView<'_>,
    slot: Slot,
    weight: TeamPatterns,
) -> Response {
    team_swatch(ui, looks, match_entry(view, slot), weight)
}

/// The width of `words` on one line in `font`, in points: what a screen
/// measures to choose a layout before it adds or paints the words.
pub(crate) fn text_width(ui: &Ui, words: &str, font: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(words.to_string(), font, Color32::WHITE)
        .size()
        .x
}

/// Paints a kind's shape into `rect`, filled with `fill`, turned to face up
/// the screen and as large as the rectangle allows (section 12.9: every
/// shape is drawn inside the circle of its radius).
pub(crate) fn paint_kind_icon(painter: &Painter, rect: Rect, shape: &[Triangle], fill: Color32) {
    painter.add(mesh_in(shape, rect, fill));
}

/// Adds the icon of a kind, one body line high, filled with `fill`. It
/// takes no input.
pub(crate) fn kind_icon(ui: &mut Ui, looks: &Looks, kind: UnitKind, fill: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(BODY_POINTS), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_kind_icon(ui.painter(), rect, &(looks.kind)(kind), fill);
    }
    response
}

/// A painter in `ui`, clipped to `rect`: faded to the theme's disabled
/// opacity (50%) when `faded` (section 10.1, "Disabled controls"; Q129).
/// For a control a screen paints itself: a ban card once the bans are
/// locked, and a shop item or a tech card that cannot be bought, for which
/// egui's own disabled state is not used, because a disabled widget senses
/// no click and it must take one to say why. A Ui that egui has disabled
/// is already faded by that opacity, so there nothing is faded again: it is
/// faded exactly once either way.
pub(crate) fn faded_painter(ui: &Ui, rect: Rect, faded: bool) -> Painter {
    let mut painter = ui.painter_at(rect);
    if faded && ui.is_enabled() {
        painter.multiply_opacity(ui.visuals().disabled_alpha());
    }
    painter
}

// ---------------------------------------------------------------------------
// The top bar of a match screen: the banner line and the LP strip.
// ---------------------------------------------------------------------------

/// The placeholder of a second player's name in a text: "Waiting for NAME
/// and OTHER".
const OTHER: &str = "OTHER";

/// Section 10.1, "Banner": the words of a banner, with the names of the
/// players it names from `name_of`. In a match of more than two `players`
/// the waiting line names the people it waits for, `waiting` (Q321); in a
/// duel, or while nobody in particular is waited for, it is "Waiting for
/// the other player".
pub(crate) fn banner_text(
    banner: &Banner,
    waiting: &[bool; Slot::COUNT],
    players: usize,
    name_of: impl Fn(Slot) -> String,
) -> String {
    match *banner {
        Banner::WaitingForOthers => {
            let names: Vec<Slot> = (0..Slot::COUNT)
                .filter(|&index| waiting[index])
                .filter_map(|index| u8::try_from(index).ok().map(Slot))
                .collect();
            match names[..] {
                _ if players <= 2 => text(&BANNER_WAITING_FOR_OTHERS).to_string(),
                [] => text(&BANNER_WAITING_FOR_OTHERS).to_string(),
                [one] => fill(&BANNER_WAITING_FOR_ONE, &[(NAME, &name_of(one))]),
                [one, two] => fill(
                    &BANNER_WAITING_FOR_TWO,
                    &[(NAME, &name_of(one)), (OTHER, &name_of(two))],
                ),
                _ => fill(
                    &BANNER_WAITING_FOR_MANY,
                    &[(NUMBER, &names.len().to_string())],
                ),
            }
        }
        Banner::WaitingFor {
            slot,
            allowance_left_ms,
        } => fill(
            &BANNER_WAITING_FOR,
            &[
                (NAME, &name_of(slot)),
                (TIME, &clock(u64::from(allowance_left_ms))),
            ],
        ),
        Banner::Disconnected { slot } => fill(&BANNER_DISCONNECTED, &[(NAME, &name_of(slot))]),
        Banner::ConnectionLost => text(&BANNER_CONNECTION_LOST).to_string(),
    }
}

/// Whether a banner is an alert: a player gone or the connection lost.
/// R11.4: "Alerts carry an icon and words", so these are drawn in the
/// warning colour with a warning sign.
pub(crate) fn banner_is_alert(banner: &Banner) -> bool {
    matches!(banner, Banner::Disconnected { .. } | Banner::ConnectionLost)
}

/// The name of the player in `slot` of a match, as it is shown.
pub(crate) fn match_name(view: &MatchView<'_>, slot: Slot) -> String {
    let name = view.player(slot).map_or("", |player| player.name);
    display_name(name, slot)
}

/// The team entry (colour and pattern) of the player in `slot` of a
/// match; 0, no entry, for a slot with no player.
pub(crate) fn match_entry(view: &MatchView<'_>, slot: Slot) -> u8 {
    view.player(slot).map_or(0, |player| player.colour)
}

/// The team colour of the player in `slot` of a match, which a kind's icon
/// or a chart's line is drawn in; the text colour for a slot with no player
/// or no entry.
pub(crate) fn team_colour(looks: &Looks, view: &MatchView<'_>, slot: Slot) -> Color32 {
    (looks.team)(match_entry(view, slot)).map_or(colour(COLOURS.text), |team| colour(team.colour))
}

/// The players of a match in the order the heads-up display shows them:
/// the local player first, then the others in slot order (section 5.4,
/// "The local player").
pub(crate) fn hud_order<'v>(view: &'v MatchView<'v>) -> Vec<&'v session::view::PlayerView<'v>> {
    let mut players: Vec<_> = view.players.iter().collect();
    players.sort_by_key(|player| (player.slot != view.local_slot, player.slot));
    players
}

/// How the top bar shows the players' reinforcement cards (section 20.10,
/// "Held cards"; P71.14).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HeldShown {
    /// A duel's: a row of tiles for each player.
    Rows,
    /// The Reinforcements icon for each player.
    Icons,
    /// Nothing: a larger match without the room, whose standings list has
    /// them.
    Nothing,
}

/// How the cards show in a bar `width` wide whose own items need `left`,
/// and whether that leaves those items the room: a duel shows rows where it
/// can and the icons where it cannot; a larger match icons where it can.
fn held_shown(
    ui: &Ui,
    view: &MatchView<'_>,
    own: Option<&[HeldCard]>,
    width: f32,
    left: f32,
) -> (HeldShown, bool) {
    let players = hud_order(view);
    let shown = if view.is_round_robin() {
        1
    } else {
        players.len()
    };
    let players = &players[..shown.min(players.len())];
    let names: Vec<(String, String)> = players
        .iter()
        .map(|player| {
            let standing = thousands(view.standing(player.slot));
            let words = if view.scores_points() {
                standing
            } else {
                fill(&LIFE_POINTS, &[(NUMBER, &standing)])
            };
            (display_name(player.name, player.slot), words)
        })
        .collect();
    let cards = || {
        players
            .iter()
            .map(|player| held::cards_of(view, player.slot, own))
    };
    let gap = ITEM_SPACING_POINTS;
    let rows: f32 = cards()
        .filter(|cards| !cards.is_empty())
        .map(|cards| held::row_width(cards) + gap)
        .sum();
    let icons: f32 = cards()
        .filter(|cards| !cards.is_empty())
        .map(|_| held::ICON_WIDTH + gap)
        .sum();
    let free = width - left - held::strip_width(ui, &names);
    if is_larger(view) {
        if icons <= free {
            (HeldShown::Icons, free >= 0.0)
        } else {
            (HeldShown::Nothing, false)
        }
    } else if rows <= free {
        (HeldShown::Rows, free >= 0.0)
    } else {
        (HeldShown::Icons, false)
    }
}

/// Adds the LP strip: for each player, local first, the swatch, the name
/// and the life points ("Kestrel 2,602 LP"), laid out in the direction of
/// `ui`'s layout. Section 16.8: in a round robin the local player's LP
/// only; in a free-for-all every player's points, local first and the
/// others in slot order, then "of 3,000". After each player's LP come their
/// reinforcement cards, as `held` says (section 20.10).
fn lp_strip(
    ui: &mut Ui,
    looks: &Looks,
    view: &MatchView<'_>,
    weight: TeamPatterns,
    held: (HeldShown, Option<&[HeldCard]>),
) -> Response {
    let (held_shown, own_cards) = held;
    let mut players = hud_order(view);
    if view.is_round_robin() {
        players.truncate(1);
    }
    let points = view.scores_points();
    let of_points = fill(
        &OF_POINTS,
        &[(
            NUMBER,
            &thousands(i64::from(view.state.rules.points_to_win)),
        )],
    );
    let right_to_left = !ui.layout().prefer_right_to_left();
    let order: Vec<_> = if right_to_left {
        players
    } else {
        players.into_iter().rev().collect()
    };
    let small_of_points = |ui: &mut Ui| {
        ui.label(small_muted(of_points.as_str()));
    };
    let strip = ui
        .scope(|ui| {
            if points && ui.layout().prefer_right_to_left() {
                small_of_points(ui);
                ui.add_space(ITEM_SPACING_POINTS);
            }
            for player in order {
                let standing = thousands(view.standing(player.slot));
                let lp_text = if points {
                    standing
                } else {
                    fill(&LIFE_POINTS, &[(NUMBER, &standing)])
                };
                let name = display_name(player.name, player.slot);
                let style = HeldStyle { looks, weight };
                let cards = held::cards_of(view, player.slot, own_cards);
                let salt = Id::unique("top_bar_held").with(player.slot.0);
                let add_cards = |ui: &mut Ui| {
                    let holder = held::Holder {
                        name: &name,
                        entry: player.colour,
                        cards,
                    };
                    match held_shown {
                        HeldShown::Rows => held::held_row(ui, style, holder, salt),
                        HeldShown::Icons => held::held_icon(ui, style, holder),
                        HeldShown::Nothing => {}
                    }
                };
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.x = ITEM_SPACING_POINTS;
                    if ui.layout().prefer_right_to_left() {
                        add_cards(ui);
                        ui.label(lp_text);
                        ui.label(name.as_str());
                        team_swatch(ui, looks, player.colour, weight);
                    } else {
                        team_swatch(ui, looks, player.colour, weight);
                        ui.label(name.as_str());
                        ui.label(lp_text);
                        add_cards(ui);
                    }
                });
                ui.add_space(ITEM_SPACING_POINTS * 3.0);
            }
            if points && !ui.layout().prefer_right_to_left() {
                small_of_points(ui);
            }
        })
        .response;
    // Section 10.17: the tutorial's first step points here.
    coach::mark(ui, coach::Target::LifePoints, strip.rect);
    strip
}

/// Section 20.10, "Statistics": "From reinforcements: +N", left out at 0 and
/// in a match without reinforcement cards (P71.15).
pub(crate) fn from_reinforcements(with_cards: bool, gold: u32) -> Option<String> {
    let shown = with_cards && gold > 0;
    shown.then(|| fill(&FROM_REINFORCEMENTS, &[(NUMBER, &thousands(gold.into()))]))
}

/// Paints the warning sign that goes with an alert (R11.4): a triangle
/// with an exclamation mark, in the warning colour, one body line high. It
/// takes no input.
pub(crate) fn warning_sign(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(BODY_POINTS), Sense::hover());
    let warning = colour(COLOURS.warning);
    let stroke = Stroke::new(1.5, warning);
    let top = egui::pos2(rect.center().x, rect.top() + 1.0);
    let left = egui::pos2(rect.left() + 1.0, rect.bottom() - 1.0);
    let right = egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0);
    let painter = ui.painter();
    painter.add(egui::Shape::closed_line(vec![top, right, left], stroke));
    let x = rect.center().x;
    painter.line_segment(
        [
            egui::pos2(x, rect.top() + 5.0),
            egui::pos2(x, rect.bottom() - 6.0),
        ],
        stroke,
    );
    painter.circle_filled(egui::pos2(x, rect.bottom() - 3.5), 1.0, warning);
    response
}

/// A timer that ends a phase by itself, the ban or the build timer, with
/// `ms` left: its time as [`clock`] writes it, drawn as `look` makes it. For
/// its last 15 seconds ([`timer_warns`]) the time is drawn in the warning
/// colour instead, with the warning sign beside it, so the warning does not
/// rest on colour (section 10.1, "Times"; Q300). The sign and the time are
/// one row, placed as the layout places one item, so a centred timer stays
/// centred. Returns the time's label.
pub(crate) fn phase_timer(
    ui: &mut Ui,
    ms: u64,
    look: impl FnOnce(RichText) -> RichText,
) -> Response {
    let time = look(RichText::new(clock(ms)));
    if !timer_warns(ms) {
        return ui.label(time);
    }
    let time = egui::WidgetText::from(time.color(colour(COLOURS.warning))).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let spacing = ui.spacing().item_spacing.x;
    let size = Vec2::new(
        BODY_POINTS + spacing + time.size().x,
        time.size().y.max(BODY_POINTS),
    );
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        let _ = warning_sign(ui);
        ui.label(time)
    })
    .inner
}

/// An alert in the line being laid out (R11.4: "Alerts carry an icon and
/// words"): the warning sign, then the words in the warning colour.
pub(crate) fn alert_words(ui: &mut Ui, words: &str) -> Response {
    let _ = warning_sign(ui);
    ui.label(RichText::new(words).color(colour(COLOURS.warning)))
}

/// Section 10.1 (Q321): where the top bar is too narrow for everything, the
/// width the banner keeps before the screen's own items are cut.
const BANNER_KEPT_POINTS: f32 = 240.0;

/// The top bar of a match screen (section 10.1, "Bars" and "Banner"), one
/// line high: `left` adds the screen's own items from the left edge (the
/// round, the timer, gold ...); the banner line, when the view has one, is
/// at the top centre, and the LP strip at the right. The banner takes only
/// the space the left items and the LP strip leave, moving off the centre
/// and then cut with an ellipsis where that is narrow, so nothing overlaps
/// (Q321).
pub(crate) fn match_top_bar(
    context: &mut ScreenContext<'_, '_>,
    left: impl FnOnce(&mut Ui),
) -> Response {
    let extras = TopBar {
        units_icon: false,
        own_cards: None,
        left_width: LEFT_POINTS,
    };
    match_top_bar_with(context, extras, |ui, _| left(ui)).0
}

/// The room the Battle and Round result screens' own items take in the top
/// bar, in points: the round and the battle clock.
const LEFT_POINTS: f32 = 280.0;

/// What a screen adds to the match top bar.
#[derive(Clone, Copy)]
pub(crate) struct TopBar<'a> {
    /// Whether the Units icon stands at the bar's right end (section 10.5,
    /// the Build screen; section 10.15).
    pub(crate) units_icon: bool,
    /// The cards of the local player, where the match state's are not what
    /// the screen shows (section 20.10, P71.14).
    pub(crate) own_cards: Option<&'a [HeldCard]>,
    /// The width the screen's own items need at the left.
    pub(crate) left_width: f32,
}

/// The same top bar with what `extras` adds. `left` is told whether the
/// screen's items have the room they need, beside the players and their
/// cards. Returns the bar and whether the Units icon was pressed.
pub(crate) fn match_top_bar_with(
    context: &mut ScreenContext<'_, '_>,
    extras: TopBar<'_>,
    left: impl FnOnce(&mut Ui, bool),
) -> (Response, bool) {
    let units_icon = extras.units_icon;
    let mut roomy = true;
    let mut icon_pressed = false;
    let view = context.input.view;
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    let frame = egui::Frame::new()
        .fill(colour(COLOURS.panel))
        .inner_margin(egui::Margin::symmetric(16, 0));
    let bar = egui::Panel::top("match_top_bar")
        .exact_size(MATCH_BAR_HEIGHT_POINTS)
        .resizable(false)
        .show_separator_line(false)
        .frame(frame)
        .show(context.ui, |ui| {
            let bar = ui.max_rect();
            let mut free_right = bar.right();
            if let Place::Match(in_match) = &view.place {
                let strip = ui
                    .scope_builder(
                        UiBuilder::new()
                            .max_rect(bar)
                            .layout(Layout::right_to_left(Align::Center)),
                        |ui| {
                            if units_icon {
                                icon_pressed = units_icon_button(ui, false).clicked();
                                ui.add_space(ITEM_SPACING_POINTS);
                            }
                            let width = ui.available_width();
                            let (shown, room) = held_shown(
                                ui,
                                in_match,
                                extras.own_cards,
                                width,
                                extras.left_width,
                            );
                            roomy = room;
                            let held = (shown, extras.own_cards);
                            lp_strip(ui, &looks, in_match, weight, held);
                        },
                    )
                    .response;
                free_right = strip.rect.left() - ITEM_SPACING_POINTS;
            }
            // Section 10.1, "Banner" (Q321): the right group, then the
            // left group are laid out first, and the banner takes the space
            // between them, centred in the bar where it fits and cut with an
            // ellipsis where it does not, so it never covers either group.
            // Where the bar is too narrow for all of it, the banner keeps up
            // to BANNER_KEPT_POINTS and the left group is cut first.
            let banner = top_bar_banner(view);
            let banner_width = banner
                .as_ref()
                .map(|(words, alert)| banner_full_width(ui, words, *alert));
            let kept = banner_width.map_or(0.0, |width| {
                width.min(BANNER_KEPT_POINTS) + ITEM_SPACING_POINTS
            });
            let left_rect = Rect::from_min_max(
                bar.min,
                egui::pos2((free_right - kept).max(bar.left()), bar.bottom()),
            );
            let left_used = ui
                .scope_builder(
                    UiBuilder::new()
                        .max_rect(left_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| {
                        ui.set_clip_rect(left_rect);
                        left(ui, roomy);
                    },
                )
                .response
                .rect;
            let free_left = left_used.right().min(left_rect.right()) + ITEM_SPACING_POINTS;
            if let (Some((words, alert)), Some(full_width)) = (banner, banner_width)
                && let Some(banner_rect) = banner_place(bar, free_left, free_right, full_width)
            {
                show_banner(ui, banner_rect, words, alert);
            }
        })
        .response;
    (bar, icon_pressed)
}

/// The top bar's banner in a match (section 10.1, "Banner"): its words and
/// whether it is an alert. `None` outside a match and with no banner.
fn top_bar_banner(view: &View<'_>) -> Option<(String, bool)> {
    match (&view.place, &view.online.banner) {
        (Place::Match(in_match), Some(banner)) => Some((
            banner_text(
                banner,
                &view.online.waiting_for,
                in_match.players.len(),
                |slot| match_name(in_match, slot),
            ),
            banner_is_alert(banner),
        )),
        _ => None,
    }
}

/// The width the whole banner takes: its words on one line, and its
/// warning sign when it is an alert.
fn banner_full_width(ui: &Ui, words: &str, alert: bool) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        words.to_string(),
        font(&TextStyle::Body),
        colour(COLOURS.text),
    );
    let sign = if alert {
        BODY_POINTS + ITEM_SPACING_POINTS
    } else {
        0.0
    };
    galley.size().x + sign
}

/// Where the banner stands in `bar` (Q321): between the end of the left
/// group, `free_left`, and the start of the right group, `free_right`;
/// centred in the bar where it fits, and no wider than the gap, so it never
/// covers either group. `None` when there is no gap.
fn banner_place(bar: Rect, free_left: f32, free_right: f32, full_width: f32) -> Option<Rect> {
    let gap = free_right - free_left;
    if gap <= 0.0 {
        return None;
    }
    let width = full_width.min(gap);
    let banner_left = (bar.center().x - width / 2.0)
        .min(free_right - width)
        .max(free_left);
    Some(Rect::from_min_max(
        egui::pos2(banner_left, bar.top()),
        egui::pos2(banner_left + width, bar.bottom()),
    ))
}

/// Draws the banner in `rect`, cut with an ellipsis where it does not fit:
/// an alert behind its warning sign and in the warning colour.
fn show_banner(ui: &mut Ui, rect: Rect, words: String, alert: bool) {
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.set_clip_rect(rect);
            let colour_of_words = if alert {
                let _ = warning_sign(ui);
                colour(COLOURS.warning)
            } else {
                colour(COLOURS.text)
            };
            ui.add(egui::Label::new(RichText::new(words).color(colour_of_words)).truncate());
        },
    );
}

// ---------------------------------------------------------------------------
// The confirmation dialog.
// ---------------------------------------------------------------------------

/// What the player answered a confirmation.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Answer {
    /// Not yet: show the dialog again next frame.
    Waiting,
    /// The action's button.
    Confirmed,
    /// Cancel, or Escape.
    Cancelled,
}

/// What a dialog remembers between frames: what had focus when it opened,
/// and the last frame it was shown in.
#[derive(Clone, Copy, Debug)]
struct DialogMemory {
    opener: Option<Id>,
    last_frame: u64,
}

/// Whether the dialog or panel `id` is opening this frame (it was not shown
/// in the frame before), remembering what had focus when it did, and the
/// opener it remembers.
pub(crate) fn opening(ctx: &egui::Context, id: Id) -> (bool, Option<Id>) {
    let frame = ctx.cumulative_frame_nr();
    let memory = ctx.data(|data| data.get_temp::<DialogMemory>(id));
    let continuing = memory.is_some_and(|memory| memory.last_frame + 1 >= frame);
    let opener = match memory {
        Some(memory) if continuing => memory.opener,
        _ => focus::focused(ctx),
    };
    ctx.data_mut(|data| {
        data.insert_temp(
            id,
            DialogMemory {
                opener,
                last_frame: frame,
            },
        );
    });
    (!continuing, opener)
}

/// Forgets a dialog or panel that has closed and gives focus back to what
/// opened it (R11.6).
pub(crate) fn closed(ctx: &egui::Context, id: Id, opener: Option<Id>) {
    ctx.data_mut(|data| {
        data.remove::<DialogMemory>(id);
        data.remove::<bool>(id.with("first focus held"));
    });
    focus::restore(ctx, opener);
}

/// Puts keyboard focus on `first`, a dialog's safe control, when the dialog
/// `id` opens, and keeps asking each frame until `first` has held it once.
/// A dialog opened by a mouse click needs the second ask: the library drops
/// focus on a click elsewhere in the frame the dialog opens. Once `first`
/// has held focus, Tab and the mouse move it freely.
pub(crate) fn hold_first_focus(ctx: &egui::Context, id: Id, opens: bool, first: &Response) {
    let held_id = id.with("first focus held");
    if opens {
        ctx.data_mut(|data| data.remove::<bool>(held_id));
    }
    let held = ctx.data(|data| data.get_temp::<bool>(held_id).unwrap_or(false));
    if held {
        return;
    }
    if first.has_focus() {
        ctx.data_mut(|data| data.insert_temp(held_id, true));
    } else {
        first.request_focus();
        ctx.request_repaint();
    }
}

/// The shell of a question over the screen, which the two dialogs share
/// ([`confirmation_dialog`] and the screens' own
/// [`dialog`](super::controls::dialog)): the screen behind is dimmed and
/// takes no input, and Tab stays inside (W6). Both put [`dialog_buttons`]
/// in it. It shows `message` and, under
/// it, what `buttons` adds, which is told whether the dialog opens this
/// frame and returns the answer a button gave; Escape answers `on_escape`.
/// It sets the frame's `menu_open`, so no action reaches the game. Once
/// there is an answer the dialog is forgotten and focus goes back to what
/// opened it (R11.6).
pub(crate) fn question_over_screen<T>(
    context: &mut ScreenContext<'_, '_>,
    id: Id,
    message: &str,
    on_escape: T,
    buttons: impl FnOnce(&mut Ui, bool) -> Option<T>,
) -> Option<T> {
    let ctx = context.egui.clone();
    let (opens, opener) = opening(&ctx, id);
    context.out.menu_open = true;
    let escape = focus::take_escape(&ctx);
    let modal = egui::Modal::new(id).show(&ctx, |ui| {
        ui.set_max_width(480.0);
        ui.label(message);
        ui.add_space(ITEM_SPACING_POINTS);
        buttons(ui, opens)
    });
    let answer = modal.inner.or(escape.then_some(on_escape));
    if answer.is_some() {
        closed(&ctx, id, opener);
    }
    answer
}

/// A confirmation over the screen (section 10.10, "Confirming"): the
/// question, the action's button and Cancel, with focus on Cancel when it
/// opens ([`dialog_buttons`]). Tab stays inside it, the screen behind is dimmed and takes no
/// input, and Escape cancels (W6). A screen calls it every frame while its
/// confirmation is open, with an `id_salt` of its own, and stops when the
/// answer is not [`Answer::Waiting`]; focus then goes back to what opened
/// it. It sets the frame's `menu_open`, so no action reaches the game.
pub(crate) fn confirmation_dialog(
    context: &mut ScreenContext<'_, '_>,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    question: &str,
    action: &str,
) -> Answer {
    let id = Id::unique(("confirmation_dialog", id_salt));
    let buttons = [action, text(&CANCEL)];
    let answer = question_over_screen(context, id, question, 1, |ui, opens| {
        dialog_buttons(ui, id, opens, &buttons, 1)
    });
    match answer {
        None => Answer::Waiting,
        Some(0) => Answer::Confirmed,
        Some(_) => Answer::Cancelled,
    }
}

/// The button row of every dialog (section 10.1, "Dialogs"; A179): the
/// `buttons` on one line that wraps where the dialog is too narrow, with
/// focus held on button `safe` from the frame the dialog `id` opens
/// ([`hold_first_focus`]). It returns the index of the button pressed.
pub(crate) fn dialog_buttons(
    ui: &mut Ui,
    id: Id,
    opens: bool,
    buttons: &[&str],
    safe: usize,
) -> Option<usize> {
    ui.horizontal_wrapped(|ui| {
        let mut pressed = None;
        for (index, words) in buttons.iter().enumerate() {
            let button = ui.button(*words);
            if index == safe {
                hold_first_focus(ui.ctx(), id, opens, &button);
            }
            if button.clicked() {
                pressed = Some(index);
            }
        }
        pressed
    })
    .inner
}

/// The size of an icon button, such as Mute, in points: square, as high as
/// a control.
pub(crate) const ICON_BUTTON_POINTS: f32 = super::theme::CONTROL_HEIGHT_POINTS;

/// Section 10.11: the Mute button, an icon button showing a speaker. While
/// `muted` it is drawn pressed in (sunk to the background colour, outlined
/// in the text colour), its speaker in the warning colour and slashed, so the state does not rest on
/// colour (W4); otherwise raised, with the speaker's sound waves in the
/// text colour. `tooltip` names it ("Mute NAME" or "Unmute NAME") on hover
/// and on keyboard focus.
pub(crate) fn mute_button(ui: &mut Ui, sense: Sense, muted: bool, tooltip: &str) -> Response {
    icon_button(ui, sense, tooltip, muted, |painter, rect| {
        paint_speaker(painter, rect, muted)
    })
}

/// An icon button: a square one control high that is named by `name`, its
/// tooltip on hover and on keyboard focus (R11.7) and its accessibility
/// label. It is drawn raised with the controls' outline, or, `pressed`,
/// pressed in (section 10.1, "Icon buttons"; A181): sunk to the background
/// colour under a full outline in the text colour, and reported as
/// selected. `paint` draws the
/// icon over the box. [`mute_button`] and [`units_icon_button`] are the
/// two.
fn icon_button(
    ui: &mut Ui,
    sense: Sense,
    name: &str,
    pressed: bool,
    paint: impl FnOnce(&Painter, Rect),
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(ICON_BUTTON_POINTS), sense);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::accesskit::Role::Button, true, pressed, name)
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (fill, outline) = icon_button_box(pressed);
        paint_control_box(painter, rect, colour(fill), outline_stroke(outline));
        paint(painter, rect);
    }
    focus::tooltip(response, name)
}

/// The fill and the outline of an icon button's box (section 10.1, "Icon
/// buttons"; A181): pressed in, the background colour under the text
/// colour; raised, the raised colour under the controls' outline.
fn icon_button_box(pressed: bool) -> (Rgb, Rgb) {
    if pressed {
        (COLOURS.background, COLOURS.text)
    } else {
        (COLOURS.raised, super::theme::CONTROL_OUTLINE)
    }
}

/// The speaker of the Mute button: a box and a cone; with sound waves when
/// not muted, slashed and in the warning colour when muted.
fn paint_speaker(painter: &Painter, rect: Rect, muted: bool) {
    let c = rect.center();
    let s = rect.height() / 32.0;
    let ink = if muted {
        colour(COLOURS.warning)
    } else {
        colour(COLOURS.text)
    };
    let body = vec![
        c + egui::vec2(-9.0, -4.0) * s,
        c + egui::vec2(-5.0, -4.0) * s,
        c + egui::vec2(1.0, -9.0) * s,
        c + egui::vec2(1.0, 9.0) * s,
        c + egui::vec2(-5.0, 4.0) * s,
        c + egui::vec2(-9.0, 4.0) * s,
    ];
    painter.add(egui::Shape::convex_polygon(body, ink, Stroke::NONE));
    let stroke = Stroke::new(1.5 * s, ink);
    if muted {
        painter.line_segment(
            [
                c + egui::vec2(-10.0, 10.0) * s,
                c + egui::vec2(10.0, -10.0) * s,
            ],
            Stroke::new(2.0 * s, ink),
        );
    } else {
        for radius in [5.0, 9.0] {
            let points: Vec<Pos2> = (-3..=3)
                .map(|step| {
                    let angle = step as f32 * 0.25;
                    c + egui::vec2(2.0 + radius * angle.cos(), radius * angle.sin()) * s
                })
                .collect();
            painter.add(egui::Shape::line(points, stroke));
        }
    }
}

/// The Units icon (section 10.15): an open book on a button one control
/// high and as wide, named "Units" by its tooltip, also on keyboard focus
/// (R11.7). `pressed` draws it pressed in, as the guide's own icon is while
/// the guide is open: the background colour with a full outline in the
/// text colour, so it does not rely on colour (W4).
pub(crate) fn units_icon_button(ui: &mut Ui, pressed: bool) -> Response {
    icon_button(
        ui,
        Sense::click(),
        text(&UNITS_ICON),
        pressed,
        |painter, rect| paint_book(painter, rect, colour(COLOURS.text)),
    )
}

/// An open book, two pages meeting at the spine, in `rect`.
fn paint_book(painter: &Painter, rect: Rect, ink: Color32) {
    let s = rect.height() / 32.0;
    let c = rect.center();
    let p = |x: f32, y: f32| egui::pos2(c.x + x * s, c.y + y * s);
    let stroke = Stroke::new(1.5 * s.max(1.0), ink);
    for side in [-1.0, 1.0] {
        let page = vec![
            p(0.0, -6.0),
            p(10.0 * side, -9.0),
            p(10.0 * side, 7.0),
            p(0.0, 10.0),
        ];
        painter.add(egui::Shape::closed_line(page, stroke));
    }
}

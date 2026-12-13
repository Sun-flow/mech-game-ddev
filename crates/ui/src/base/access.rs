//! The accessibility checks of SPECS.md section 11, as a harness every
//! screen's tests plug into.
//!
//! Owned by package 12, which writes this file. It has two halves:
//!
//! - Here, plain functions over tables, used by `cargo test` (R11.8): the
//!   contrast of every colour pair of section 12.12 by the WCAG formula
//!   ([`theme_pairs`], [`team_pairs`], [`world_pairs`]), and the text
//!   table's keys and words ([`text_table_problems`]).
//! - In the private module `harness`, compiled for tests only because it
//!   drives the interface library's test harness (`egui_kittest`), the
//!   checks of a screen as it is drawn: every control named (R11.8 c),
//!   Tab visiting every stop once and coming back (R11.8 b), every stop in
//!   view when it has focus and every control at least
//!   [`MIN_TARGET_POINTS`] in size, at every interface scale from 75% to
//!   200% in the smallest window (section 10.13, W10).
//!
//! # How a screen plugs in
//!
//! A screen's tests, in its own module, build a value of the view (section
//! 15.6: "Screens are built and tested against values of the view types")
//! and call `crate::base::access::harness::check_screen(&view, State::default,
//! show)`, which runs every check above and panics with what failed. The
//! smaller pieces (`screen_harness`, `tab_cycle`, `unnamed_controls`,
//! `small_targets`, `press`) are there for tests of a screen's own
//! behaviour. The second half of R11.8 (b), "inside every group the arrow
//! keys reach every item", is `arrow_walk` (and `arrow_walk_showing` for a
//! chart that keeps focus): each screen with a group calls it from a test
//! of that group, since only the screen knows where its groups are.

use render::look::{Rgb, WorldColours};
use render::team::TeamRow;

use super::text::{TextOwner, TextPart};
use super::theme::{CONTROL_OUTLINE, Colours};
use crate::Screen;

#[cfg(test)]
pub(crate) mod harness;

#[cfg(test)]
mod tests;

/// R11.3: text needs a contrast of at least 4.5 : 1 against its background.
pub(crate) const TEXT_CONTRAST: f64 = 4.5;

/// R11.3: text of 24 pixels or more needs 3 : 1; R11.2 and section 12.12:
/// the focus ring, team colours, walls and the deploy-zone line need 3 : 1,
/// as does anything else that is not text but must be seen.
pub(crate) const NON_TEXT_CONTRAST: f64 = 3.0;

/// The smallest a control may be in each direction, in points. Section 11
/// gives no size; this is the minimum target of WCAG 2.2 (success criterion
/// 2.5.8, 24 x 24 CSS pixels), so every control can be hit with the mouse at
/// every scale.
pub(crate) const MIN_TARGET_POINTS: f32 = 24.0;

/// The relative luminance of a colour by the WCAG 2 formula: each channel
/// as a fraction of 255, made linear, then weighted 0.2126, 0.7152 and
/// 0.0722.
pub(crate) fn relative_luminance(colour: Rgb) -> f64 {
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b)
}

/// The contrast ratio of two colours by the WCAG 2 formula: (L1 + 0.05) /
/// (L2 + 0.05), the lighter over the darker; from 1 to 21.
pub(crate) fn contrast_ratio(first: Rgb, second: Rgb) -> f64 {
    let (a, b) = (relative_luminance(first), relative_luminance(second));
    let (lighter, darker) = if a >= b { (a, b) } else { (b, a) };
    (lighter + 0.05) / (darker + 0.05)
}

/// One pair of colours the automated check computes (R11.8 a): a colour on
/// a background and the ratio it needs.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct ContrastPair {
    /// What the pair is, for the message of a failure: "Text on a panel".
    pub what: String,
    /// The colour drawn.
    pub foreground: Rgb,
    /// What it is drawn on.
    pub background: Rgb,
    /// The ratio it needs.
    pub minimum: f64,
}

impl ContrastPair {
    /// The pair's contrast ratio.
    pub(crate) fn ratio(&self) -> f64 {
        contrast_ratio(self.foreground, self.background)
    }

    /// Whether it meets its minimum.
    pub(crate) fn passes(&self) -> bool {
        self.ratio() >= self.minimum
    }
}

/// A pair, named.
fn pair(what: String, foreground: Rgb, background: Rgb, minimum: f64) -> ContrastPair {
    ContrastPair {
        what,
        foreground,
        background,
        minimum,
    }
}

/// The three backgrounds of section 12.12, named.
fn backgrounds(colours: &Colours) -> [(&'static str, Rgb); 3] {
    [
        ("the background", colours.background),
        ("a panel", colours.panel),
        ("a raised control", colours.raised),
    ]
}

/// The pairs of section 12.12 that belong to the interface's theme, with
/// the two colours the mockups add:
///
/// - each of the six roles (text, muted text, accent, focus ring, warning,
///   success) on each of the three backgrounds, at 4.5 : 1;
/// - the text on the accent fill, at 4.5 : 1;
/// - the focus ring on each of the three backgrounds, at 3 : 1 (R11.2);
/// - each tier stripe on a raised control, at 3 : 1 ("a stripe needs 3 :
///   1");
/// - the control outline on the background and on a panel, at 3 : 1.
pub(crate) fn theme_pairs(colours: &Colours) -> Vec<ContrastPair> {
    let roles = [
        ("Text", colours.text),
        ("Muted text", colours.muted_text),
        ("Accent", colours.accent),
        ("Focus ring", colours.focus_ring),
        ("Warning and error", colours.warning),
        ("Success", colours.success),
    ];
    let mut pairs = Vec::new();
    for (role, foreground) in roles {
        for (surface, background) in backgrounds(colours) {
            pairs.push(pair(
                format!("{role} on {surface}"),
                foreground,
                background,
                TEXT_CONTRAST,
            ));
        }
    }
    pairs.push(pair(
        "Text on the accent fill".to_string(),
        colours.text_on_accent,
        colours.accent,
        TEXT_CONTRAST,
    ));
    for (surface, background) in backgrounds(colours) {
        pairs.push(pair(
            format!("The focus ring around a control on {surface}"),
            colours.focus_ring,
            background,
            NON_TEXT_CONTRAST,
        ));
    }
    for (index, stripe) in colours.tier_stripes.iter().enumerate() {
        pairs.push(pair(
            format!("The stripe of tier {} on a raised control", index + 1),
            *stripe,
            colours.raised,
            NON_TEXT_CONTRAST,
        ));
    }
    for (surface, background) in backgrounds(colours).into_iter().take(2) {
        pairs.push(pair(
            format!("A control's outline on {surface}"),
            CONTROL_OUTLINE,
            background,
            NON_TEXT_CONTRAST,
        ));
    }
    pairs
}

/// Section 12.12: "each team colour of section 12.6 on the arena ground
/// and on each of the three backgrounds, at 3 : 1". The rows are `render`'s
/// team table, or rows built by hand in a test.
pub(crate) fn team_pairs(teams: &[TeamRow], ground: Rgb, colours: &Colours) -> Vec<ContrastPair> {
    let mut pairs = Vec::new();
    for team in teams {
        pairs.push(pair(
            format!("Team entry {} on the arena ground", team.number),
            team.colour,
            ground,
            NON_TEXT_CONTRAST,
        ));
        for (surface, background) in backgrounds(colours) {
            pairs.push(pair(
                format!("Team entry {} on {surface}", team.number),
                team.colour,
                background,
                NON_TEXT_CONTRAST,
            ));
        }
    }
    pairs
}

/// Section 12.12: "walls and the deploy-zone line on the arena ground, at 3
/// : 1". The colours are `render`'s look table, or built by hand in a test.
pub(crate) fn world_pairs(world: &WorldColours) -> Vec<ContrastPair> {
    vec![
        pair(
            "Walls on the arena ground".to_string(),
            world.wall,
            world.ground,
            NON_TEXT_CONTRAST,
        ),
        pair(
            "The deploy-zone line on the arena ground".to_string(),
            world.deploy_zone_line,
            world.ground,
            NON_TEXT_CONTRAST,
        ),
    ]
}

/// The pairs that fail, each as a sentence with its ratio: empty when every
/// pair passes.
pub(crate) fn failing_pairs(pairs: &[ContrastPair]) -> Vec<String> {
    pairs
        .iter()
        .filter(|pair| !pair.passes())
        .map(|pair| {
            format!(
                "{}: {:.2} : 1, needs {} : 1",
                pair.what,
                pair.ratio(),
                pair.minimum
            )
        })
        .collect()
}

/// The owner's name that begins every key of its part of the text table
/// (`base/text.rs`: "the owner's name, a dot, and the text's name"): `base`
/// for the base, and for a screen the name of its module, such as `lobby`
/// or `draft_ban`.
pub(crate) fn key_prefix(owner: TextOwner) -> &'static str {
    match owner {
        TextOwner::Base => "base",
        TextOwner::Screen(screen) => match screen {
            Screen::MainMenu => "main_menu",
            Screen::Lobby => "lobby",
            Screen::DraftBan => "draft_ban",
            Screen::Build => "build",
            Screen::Battle => "battle",
            Screen::RoundResult => "round_result",
            Screen::GameOver => "game_over",
            Screen::Settings => "settings",
            Screen::EscapeMenu => "escape_menu",
            Screen::Feedback => "feedback",
            Screen::Units => "units",
            Screen::Replays => "replays",
            Screen::Sandbox => "sandbox",
        },
    }
}

/// What is wrong with the text table, one sentence each: empty when it is
/// sound. A key is unique in the whole table and is its owner's name, a dot
/// and a name of lower-case letters, digits, underscores and dots; the
/// English is not empty, has no space at either end and no control
/// character (section 10: every piece of player-facing text is in the
/// table, so a hole in it is a missing text on screen).
pub(crate) fn text_table_problems(parts: &[TextPart]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for part in parts {
        let prefix = key_prefix(part.owner);
        for entry in part.entries {
            let key = entry.key;
            if seen.contains(&key) {
                problems.push(format!("the key `{key}` is used twice"));
            }
            seen.push(key);
            let name = key
                .strip_prefix(prefix)
                .and_then(|rest| rest.strip_prefix('.'));
            match name {
                None => problems.push(format!(
                    "the key `{key}` does not begin with its owner's name `{prefix}.`"
                )),
                Some(name) => {
                    let well_formed = !name.is_empty()
                        && !name.starts_with('.')
                        && !name.ends_with('.')
                        && name.chars().all(|c| {
                            c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.'
                        });
                    if !well_formed {
                        problems.push(format!(
                            "the key `{key}` is not `{prefix}.` and a name of a-z, 0-9, _ and ."
                        ));
                    }
                }
            }
            let english = entry.english;
            if english.trim().is_empty() {
                problems.push(format!("the text `{key}` is empty"));
            } else if english.trim() != english {
                problems.push(format!("the text `{key}` has a space at one end"));
            }
            if english.chars().any(char::is_control) {
                problems.push(format!("the text `{key}` holds a control character"));
            }
        }
    }
    problems
}

//! The Round result screen (SPECS.md sections 10.7, 7.5 and 7.7).
//!
//! A panel in the centre of the screen over the final state of the field,
//! with the Battle screen's top bar and unit counts around it, and the
//! arena view reported so the camera still works. The panel never says that
//! a round was verified (A94); a round that does not count carries a
//! warning icon and a sentence (HR3, R11.4). Whether the clients' results
//! agree shows only while the debug tools are on (section 10.1, Q203): the
//! sync line, "Checking with the other player...", the pending marks, the
//! sentences about different results or confirming, and the report line.
//! Without them the panel shows the round's numbers at once, and a round
//! that does not count says so in plain words.

use egui::accesskit::Role;
use egui::{
    Align, Align2, EventFilter, Id, Key, Layout, Modifiers, Order, Pos2, Rect, Response, RichText,
    Sense, Stroke, StrokeKind, TextStyle, Ui, UiBuilder, Vec2, WidgetInfo,
};
use protocol::event::PairingBoard;
use session::Command;
use session::view::{
    Confirmation, DamageRow, MatchView, PhaseView, Place, PlayMode, ResultClock, ResultView,
    RoundBoard, StandingChange, SyncLine,
};
use sim::{RoundOutcome, Slot, TeamId};

use super::battle::{report_arena, shown_round_board, sync_words, top_bar, unit_counts};
use crate::base::context::{ScreenContext, text};
use crate::base::pieces::{
    BOARD, BoardTabs, Looks, NAME, NUMBER, TIME, alert_words, clock, fill, from_reinforcements,
    kind_name, match_entry, match_name, paint_entry_swatch, paint_kind_icon, player_swatch,
    small_muted, standings, text_width, thousands, warning_sign,
};
use crate::base::scale::{CHART_SEGMENT_GAP_POINTS, DAMAGE_CHART_ROWS_SHOWN};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS,
    choice_outline, colour, font, outline_stroke, panel_frame,
};

pub(crate) mod measure;
#[cfg(test)]
mod tests;

use measure::{Measure, MeasureSwitch, ranked};

/// What the screen keeps from one frame to the next: where focus is in
/// the damage chart, the chosen measure, and whether Continue was pressed.
#[derive(Debug, Default)]
pub struct State {
    /// The row and segment of the damage chart that the keys are on, and
    /// its first row shown.
    chart: ChartCursor,
    /// The measure switch above the damage chart (R18.14): "It starts on
    /// "Dealt" each time the screen opens, and the choice is not kept." In
    /// a round robin the one choice holds for every board's chart (P59.3).
    measure: MeasureSwitch,
    /// The round and attempt whose result the switch's choice belongs to:
    /// the screen has opened anew when it shows another, or when the router
    /// says so ([`State::opens`]). A menu closing over the screen is not an
    /// opening, so `ScreenContext::opened` is not what resets the switch.
    measure_for: Option<(u32, u8)>,
    /// The round and attempt Continue was pressed for: it is not sent twice.
    continued: Option<(u32, u8)>,
    /// Whether Continue could be pressed in the last frame: focus goes to it
    /// when it can be pressed again after the checking (section 12.10: the
    /// Result screen opens with focus on Continue).
    continue_was_enabled: bool,
    /// A round robin's board tabs, which stay in the top bar (section
    /// 16.8).
    tabs: BoardTabs,
    /// Focus was asked onto Continue for this frame
    /// ([`State::focus_continue`]).
    focus_asked: bool,
}

impl State {
    /// The router shows the Result screen after another of the session's
    /// screens: the next result shown is a new opening, also when it has
    /// the round and attempt of the last one shown (another match's, or
    /// the same replay watched again), so the measure switch starts on
    /// "Dealt" (R18.14).
    pub(crate) fn opens(&mut self) {
        self.measure_for = None;
    }

    /// Section 10.17, "Keyboard": the tutorial's coach panel went away
    /// while it had focus, and on this screen focus goes to Continue. While
    /// Continue cannot be pressed nothing takes it, and Continue does when
    /// it can be pressed again, as after the checking.
    pub(crate) fn focus_continue(&mut self) {
        self.focus_asked = true;
    }
}

/// Where the keys are in the damage chart (UI10).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct ChartCursor {
    /// The row the keys are on.
    pub row: usize,
    /// The segment of that row.
    pub segment: usize,
    /// The first row shown: the list scrolls.
    pub first_row: usize,
}

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// Section 10.7: the panel's title.
    pub(crate) const TITLE: TextEntry = entry("round_result.title", "Round N result");

    /// Section 10.7: the headline when a team won the round.
    pub(crate) const WINS: TextEntry = entry("round_result.wins", "NAME wins the round");

    /// Section 10.7: the headline of a draw.
    pub(crate) const DRAW: TextEntry = entry("round_result.draw", "Draw");

    /// Section 10.7: the headline when the time ran out.
    pub(crate) const TIMEOUT: TextEntry = entry("round_result.timeout", "Time ran out: draw");

    /// Section 10.7, "Not verified": the headline.
    pub(crate) const NOT_COUNTED: TextEntry = entry("round_result.not_counted", "Round not counted");

    /// The heading of the column of life points before the round (the mockup's).
    pub(crate) const BEFORE: TextEntry = entry("round_result.before", "Before");

    /// The heading of the column of the change.
    pub(crate) const CHANGE: TextEntry = entry("round_result.change", "Change");

    /// The heading of the column of life points after the round.
    pub(crate) const AFTER: TextEntry = entry("round_result.after", "After");

    /// Section 10.7: a line whose life points do not change.
    pub(crate) const NO_CHANGE: TextEntry = entry("round_result.no_change", "no change");

    /// Section 10.7, "Checking", with the debug tools on: a change not yet
    /// applied.
    pub(crate) const PENDING_CHANGE: TextEntry = entry("round_result.pending_change", "N (pending)");

    /// Section 10.7, "Checking", with the debug tools on: the life points after
    /// the round, not yet known.
    pub(crate) const PENDING: TextEntry = entry("round_result.pending", "pending");

    /// Section 10.7: under the loser's line.
    pub(crate) const SURVIVORS_WORTH: TextEntry =
        entry("round_result.survivors_worth", "survivors worth N");

    /// Section 10.7: under each line on a timeout.
    pub(crate) const ENEMY_UNITS_ALIVE: TextEntry =
        entry("round_result.enemy_units_alive", "N enemy units alive: -N");

    /// Section 10.7, "Checking" (R7.22), with the debug tools on.
    pub(crate) const CHECKING: TextEntry =
        entry("round_result.checking", "Checking with the other player...");

    /// Section 10.7, "Not verified" on attempt 0 (R7.12), with the debug tools
    /// on.
    pub(crate) const NOT_VERIFIED: TextEntry = entry(
        "round_result.not_verified",
        "The two games computed different results. This round does not count and will be replayed.",
    );

    /// Section 10.7, "Not verified" on attempt 1 (R7.12), with the debug tools
    /// on.
    pub(crate) const NOT_VERIFIED_AGAIN: TextEntry = entry(
        "round_result.not_verified_again",
        "The two games computed different results again. This match cannot be completed.",
    );

    /// Section 10.7, "Not verified", with the debug tools on: where the report
    /// is.
    pub(crate) const REPORT_SAVED: TextEntry = entry(
        "round_result.report_saved",
        "A report was saved in the reports folder.",
    );

    /// Section 10.7, "Not confirmed" (R7.13), with the debug tools on.
    pub(crate) const NOT_CONFIRMED: TextEntry = entry(
        "round_result.not_confirmed",
        "The other player disconnected before confirming.",
    );

    /// Section 10.7, "Not verified" on attempt 0, without the debug tools
    /// (Q203).
    pub(crate) const NOT_COUNTED_REPLAYED: TextEntry = entry(
        "round_result.not_counted_replayed",
        "This round does not count and will be replayed.",
    );

    /// Section 10.7, "Not verified" on attempt 1, without the debug tools
    /// (Q203).
    pub(crate) const REPLAY_NOT_COUNTED: TextEntry = entry(
        "round_result.replay_not_counted",
        "The replay does not count either. The match cannot be completed.",
    );

    /// Section 10.7, "Not confirmed", without the debug tools (Q203).
    pub(crate) const DISCONNECTED_NOT_COUNTED: TextEntry = entry(
        "round_result.disconnected_not_counted",
        "The other player disconnected. This round does not count.",
    );

    /// Section 10.7, "Spent this round" (R18.13): under each player's line.
    pub(crate) const SPENT: TextEntry = entry(
        "round_result.spent",
        "Spent: units UNITS · techs TECHS · levels LEVELS",
    );
    /// Section 20.10, "Statistics": the same in a match with cards.
    pub(crate) const SPENT_WITH_CARDS: TextEntry = entry(
        "round_result.spent_with_cards",
        "Spent: units UNITS · techs TECHS · levels LEVELS · reinforcements CARDS",
    );

    /// Section 10.7, the measure switch (R18.14): its three choices, in
    /// order. Game over's switch shows the same (section 10.8).
    pub(crate) const MEASURES: [TextEntry; 3] = [
        entry("round_result.measure.dealt", "Dealt"),
        entry("round_result.measure.soaked", "Soaked"),
        entry("round_result.measure.kills", "Kills"),
    ];

    /// Section 10.7: the chart's heading, which names the measure (P59.1),
    /// in the switch's order.
    pub(crate) const MEASURE_HEADINGS: [TextEntry; 3] = [
        entry("round_result.heading.dealt", "Damage dealt"),
        entry("round_result.heading.soaked", "Damage soaked"),
        entry("round_result.heading.kills", "Kills"),
    ];

    /// Section 10.7: after the chart's heading, in small muted text (P59.1).
    pub(crate) const THIS_ROUND: TextEntry = entry("round_result.this_round", "this round");

    /// Section 10.7: the chart's name as a stop, its heading with "this
    /// round", in the switch's order.
    pub(crate) const CHART_NAMES: [TextEntry; 3] = [
        entry("round_result.chart.dealt", "Damage dealt this round"),
        entry("round_result.chart.soaked", "Damage soaked this round"),
        entry("round_result.chart.kills", "Kills this round"),
    ];

    /// Section 10.7, UI10: a hovered or focused segment.
    pub(crate) const PACK_DAMAGE: TextEntry = entry("round_result.pack_damage", "Pack K: N");

    /// Section 16.8 (the mockup): the heading of the column of points gained
    /// in a free-for-all.
    pub const GAINED: TextEntry = entry("round_result.gained", "Gained");

    /// Section 16.8 (Q318): a free-for-all's headline when the time ran out.
    pub const FFA_TIMEOUT: TextEntry = entry("round_result.ffa_timeout", "Time ran out");

    /// Section 16.8 (Q318): under a free-for-all's headline when the time
    /// ran out.
    pub const SURVIVORS_SCORE: TextEntry =
        entry("round_result.survivors_score", "Survivors give points to their owner");

    /// Section 16.8: under a free-for-all's lines when the round decides the
    /// match (R16.3).
    pub const REACHED: TextEntry = entry("round_result.reached", "NAME reached N points");

    /// Section 16.8: a round robin's block, the headline when a team won the
    /// board.
    pub const BOARD_WINS: TextEntry = entry("round_result.board_wins", "NAME wins the board");

    /// Section 16.8: the copy on a copy's board (R16.5).
    pub const COPY: TextEntry = entry("round_result.copy", "Copy of NAME");

    /// Section 16.8: the copy has no LP line.
    pub const NO_LP: TextEntry = entry("round_result.no_lp", "no LP");

    /// Section 16.8 (the mockup): the label of the local player's own board's
    /// block.
    pub const OWN_BOARD: TextEntry = entry("round_result.own_board", "Board N · yours");

    /// Section 16.8 (the mockup): under the damage chart of a round robin,
    /// whose board it is.
    pub const CHART_BOARD: TextEntry =
        entry("round_result.chart_board", "Board N, the board in view");

    /// Section 10.7: Continue.
    pub(crate) const CONTINUE: TextEntry = entry("round_result.continue", "Continue");

    /// Section 10.7: the countdown beside Continue (the words of section
    /// 10.10's status line and of the mockup).
    pub(crate) const COUNTDOWN: TextEntry = entry("round_result.countdown", "Next round in M:SS");

    /// Section 10.7, "Done" (R7.22).
    pub(crate) const WAITING_FOR_HOST: TextEntry =
        entry("round_result.waiting_for_host", "Waiting for the host...");
}

/// The widest the panel is, in points.
const PANEL_WIDTH_POINTS: f32 = 640.0;

/// The widest a round robin's panel is, with its column of blocks and the
/// chart beside it, in points (the mockup).
const ROUND_ROBIN_PANEL_POINTS: f32 = 1060.0;

/// The narrowest a panel is beside the standings list; with less room it
/// stands over the arena's centre.
const PANEL_BESIDE_POINTS: f32 = 560.0;

/// The width of a round robin's column of blocks, in points.
const BLOCKS_POINTS: f32 = 380.0;

/// The narrowest the chart is beside the blocks; with less room it is
/// below them.
const CHART_BESIDE_POINTS: f32 = 360.0;

/// The height of a row of the damage chart, in points.
const CHART_ROW_POINTS: f32 = 24.0;

/// The width of a kind's name in the damage chart, in points.
const CHART_NAME_POINTS: f32 = 104.0;

/// The width of the number beside a bar, in points.
const CHART_NUMBER_POINTS: f32 = 72.0;

/// The ink of a team pattern (section 12.6).
const INK: egui::Color32 = colour(crate::base::pieces::PATTERN_INK);

// ---------------------------------------------------------------------------
// Words.
// ---------------------------------------------------------------------------

/// A change of life points: "-730", "+5", and "-0" for none (A182): a
/// round takes life points, so a change of zero reads as a loss of none.
fn signed(change: i64) -> String {
    if change > 0 {
        format!("+{}", thousands(change))
    } else if change == 0 {
        "-0".to_string()
    } else {
        thousands(change)
    }
}

/// Whether the round counts and its changes are applied: verified, or
/// against the AI (section 7.5).
fn counted(confirmation: Confirmation) -> bool {
    matches!(
        confirmation,
        Confirmation::Verified | Confirmation::ComputedLocally
    )
}

/// Section 10.7: the round's headline, and the player whose swatch goes
/// with it: "NAME wins the round", "Draw", "Time ran out: draw", in a
/// free-for-all "Time ran out" (Q318), or, for a round that was not
/// verified, "Round not counted". A round that was not confirmed shows the
/// result this client computed.
pub(crate) fn headline(
    in_match: &MatchView<'_>,
    result: &ResultView<'_>,
) -> (String, Option<Slot>) {
    headline_of(in_match, None, result)
}

/// The headline of a round's battle, and the winner whose swatch goes with
/// it: the round's own (section 10.7) with no `pair`, and with one that of
/// a round robin's board (section 16.8), whose winner is one of the pair's
/// two sides and reads "NAME wins the board".
fn headline_of(
    in_match: &MatchView<'_>,
    pair: Option<&PairingBoard>,
    result: &ResultView<'_>,
) -> (String, Option<Slot>) {
    if result.confirmation == Confirmation::NotVerified {
        return (text(&NOT_COUNTED).to_string(), None);
    }
    let words = match result.result.outcome {
        RoundOutcome::Win => {
            let winner = result.result.winner_team.and_then(|team| match pair {
                Some(pair) => [pair.seat0, pair.seat1]
                    .into_iter()
                    .find(|slot| result_team_is(result, *slot, team)),
                None => in_match.player_of_team(team).map(|player| player.slot),
            });
            match (winner, pair) {
                (Some(slot), Some(pair)) => {
                    let name = side_name(in_match, pair, slot);
                    return (fill(&BOARD_WINS, &[(NAME, &name)]), Some(slot));
                }
                (Some(slot), None) => {
                    let name = match_name(in_match, slot);
                    return (fill(&WINS, &[(NAME, &name)]), Some(slot));
                }
                (None, _) => &DRAW,
            }
        }
        RoundOutcome::Draw => &DRAW,
        // Section 16.8 (Q318): survivors score in a free-for-all, so its
        // timeout is no draw.
        RoundOutcome::Timeout if pair.is_none() && result.scores_points() => &FFA_TIMEOUT,
        RoundOutcome::Timeout => &TIMEOUT,
    };
    (text(words).to_string(), None)
}

/// Section 16.8 (Q318): "Survivors give points to their owner" under a
/// free-for-all's "Time ran out"; `None` for any other headline.
pub fn survivors_line(result: &ResultView<'_>) -> Option<&'static str> {
    let timed_out = result.result.outcome == RoundOutcome::Timeout
        && result.confirmation != Confirmation::NotVerified;
    (timed_out && result.points.is_some()).then(|| text(&SURVIVORS_SCORE))
}

/// One player's line of the panel: where they stood before the round, the
/// change, where they stand after, and the line under it; in life points
/// or, in a free-for-all, in points.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct PlayerLine {
    /// The player.
    pub slot: Slot,
    /// Life points or points before the round.
    pub before: String,
    /// The change: "-730" or "-0" of life points, "+930" or "+0" of
    /// points, "no change" for a round that does not count; with the debug
    /// tools on while the round is checked, "-730 (pending)".
    pub change: String,
    /// Life points or points after the round, or, with the debug tools on
    /// while the round is checked, "pending".
    pub after: String,
    /// Under a line of life points: "survivors worth X" for the loser, "N
    /// enemy units alive: -N" on a timeout; empty otherwise.
    pub under: String,
}

/// Sections 10.7 and 16.8: each player's line. While checking, the change
/// is the one this client computed from its own final state (R8.16, R16.3),
/// shown as pending with the debug tools on, and without them with no mark
/// (Q203); a round that is not verified or not confirmed changes nothing; a
/// counted round shows the change applied. Lines of life points are in
/// slot order; a free-for-all's are "highest first" by the points after
/// (the mockup), the lower slot on a tie.
pub(crate) fn player_lines(result: &ResultView<'_>, debug_tools: bool) -> Vec<PlayerLine> {
    let mut lines: Vec<(i64, PlayerLine)> = result
        .standing_changes()
        .iter()
        .map(|change| player_line(result, change, debug_tools))
        .collect();
    if result.scores_points() {
        lines.sort_by_key(|(after, line)| (std::cmp::Reverse(*after), line.slot));
    }
    lines.into_iter().map(|(_, line)| line).collect()
}

/// One player's line, and the number its "After" stands for, which a
/// free-for-all's lines are ordered by.
fn player_line(
    result: &ResultView<'_>,
    change: &StandingChange,
    debug_tools: bool,
) -> (i64, PlayerLine) {
    let points = result.scores_points();
    // A change always reads as a number (A182): "+0" of points, "-0" of
    // life points.
    let words = |delta: i64| {
        if points { gained(delta) } else { signed(delta) }
    };
    let (change_words, after_words, after) = match result.confirmation {
        Confirmation::Checking if debug_tools && change.computed != 0 => (
            fill(&PENDING_CHANGE, &[(NUMBER, &words(change.computed))]),
            text(&PENDING).to_string(),
            change.before,
        ),
        Confirmation::Checking => {
            // LP may fall below 0 (R8.17): the change is only added.
            let after = change.before + change.computed;
            (words(change.computed), thousands(after), after)
        }
        Confirmation::NotVerified | Confirmation::NotConfirmed => (
            text(&NO_CHANGE).to_string(),
            thousands(change.before),
            change.before,
        ),
        Confirmation::Verified | Confirmation::ComputedLocally => (
            words(change.after - change.before),
            thousands(change.after),
            change.after,
        ),
    };
    let line = PlayerLine {
        slot: change.player,
        before: thousands(change.before),
        change: change_words,
        after: after_words,
        under: under_line(result, change.player),
    };
    (after, line)
}

/// Section 10.7: the words under a player's line of life points: "survivors
/// worth X" for the loser, "N enemy units alive: -N" on a timeout. Empty
/// otherwise, for a round that was not verified, and under a line of
/// points.
fn under_line(result: &ResultView<'_>, slot: Slot) -> String {
    if result.scores_points() || result.confirmation == Confirmation::NotVerified {
        return String::new();
    }
    let loss = thousands(i64::from(result.lp_loss(slot)));
    match result.result.outcome {
        RoundOutcome::Win => {
            let lost = result
                .result
                .winner_team
                .is_some_and(|winner| !result_team_is(result, slot, winner));
            if lost {
                fill(&SURVIVORS_WORTH, &[(NUMBER, &loss)])
            } else {
                String::new()
            }
        }
        RoundOutcome::Timeout => fill(&ENEMY_UNITS_ALIVE, &[(NUMBER, &loss)]),
        RoundOutcome::Draw => String::new(),
    }
}

/// Whether the player in `slot` was in `team` in the battle.
fn result_team_is(result: &ResultView<'_>, slot: Slot, team: TeamId) -> bool {
    result
        .battle
        .players
        .iter()
        .find(|player| player.slot == slot)
        .map_or(TeamId(slot.0) == team, |player| player.team == team)
}

/// Section 10.7: the status line: its sentences, and whether it carries the
/// warning icon. Empty for a verified round and against the AI (A94).
/// Without the debug tools it is also empty while the round is checked, and
/// a round that does not count says so in plain words (Q203).
pub(crate) fn status_sentences(
    result: &ResultView<'_>,
    debug_tools: bool,
) -> (Vec<&'static str>, bool) {
    match (result.confirmation, debug_tools) {
        (Confirmation::Checking, true) => (vec![text(&CHECKING)], false),
        (Confirmation::Checking, false)
        | (Confirmation::Verified | Confirmation::ComputedLocally, _) => (Vec::new(), false),
        (Confirmation::NotVerified, true) => {
            let first = if result.attempt == 0 {
                text(&NOT_VERIFIED)
            } else {
                text(&NOT_VERIFIED_AGAIN)
            };
            (vec![first, text(&REPORT_SAVED)], true)
        }
        (Confirmation::NotVerified, false) => {
            let sentence = if result.attempt == 0 {
                text(&NOT_COUNTED_REPLAYED)
            } else {
                text(&REPLAY_NOT_COUNTED)
            };
            (vec![sentence], true)
        }
        (Confirmation::NotConfirmed, true) => (vec![text(&NOT_CONFIRMED)], true),
        (Confirmation::NotConfirmed, false) => (vec![text(&DISCONNECTED_NOT_COUNTED)], true),
    }
}

/// What stands between two parts of the "Spent" line.
const SEPARATOR: &str = " · ";

/// Section 10.7, "Spent this round" (R18.13): the line under the line of
/// the player in `slot`: "Spent: units N · techs N · levels N". `None` for
/// a player who made no plan in the round: one who was out when the battle
/// started (P59.2). In a match with reinforcement cards (`with_cards`) it
/// names what the card cost, and ends in the gold skips and cards gave
/// (section 20.10; P71.15).
pub(crate) fn spent_words(result: &ResultView<'_>, slot: Slot, with_cards: bool) -> Option<String> {
    let spent = result.spent.iter().find(|spent| spent.slot == slot)?;
    let gold = |gold: u32| thousands(i64::from(gold));
    let entry = if with_cards {
        &SPENT_WITH_CARDS
    } else {
        &SPENT
    };
    let mut words = fill(
        entry,
        &[
            ("UNITS", &gold(spent.units)),
            ("TECHS", &gold(spent.techs)),
            ("LEVELS", &gold(spent.levels)),
            ("CARDS", &gold(spent.cards)),
        ],
    );
    if let Some(given) = from_reinforcements(with_cards, spent.from_cards) {
        words.push_str(SEPARATOR);
        words.push_str(&given);
    }
    Some(words)
}

/// Section 10.7 (P59.1): the chart's heading for a measure: "Damage dealt",
/// "Damage soaked" or "Kills".
pub(crate) fn chart_heading(measure: Measure) -> &'static str {
    text(&MEASURE_HEADINGS[measure.index()])
}

/// The chart's name as a stop: "Damage dealt this round", "Damage soaked
/// this round" or "Kills this round".
pub(crate) fn chart_name(measure: Measure) -> &'static str {
    text(&CHART_NAMES[measure.index()])
}

/// Section 10.7, UI10: the words of one segment, "Pack k: N", k counted from
/// 1 in purchase order, N the pack's value of the measure.
pub(crate) fn pack_words(row: &DamageRow, segment: usize, measure: Measure) -> Option<String> {
    let part = row.packs.get(segment)?;
    Some(fill(
        &PACK_DAMAGE,
        &[
            ("K", &(segment + 1).to_string()),
            (NUMBER, &measure.words(measure.of_pack(part))),
        ],
    ))
}

/// Section 10.7, UI10: the segments of a bar `length` points long, one per
/// pack in purchase order, each as long as its pack's share of the measure,
/// with a gap of 2 points between two segments. Returns each segment's
/// start and length.
pub(crate) fn segments(row: &DamageRow, length: f32, measure: Measure) -> Vec<(f32, f32)> {
    let count = row.packs.len();
    let total = measure.of_row(row);
    let gaps = CHART_SEGMENT_GAP_POINTS * count.saturating_sub(1) as f32;
    let room = (length - gaps).max(0.0);
    let mut start = 0.0;
    row.packs
        .iter()
        .map(|part| {
            let share = if total > 0 {
                measure.of_pack(part).max(0) as f32 / total as f32
            } else {
                0.0
            };
            let segment = (start, room * share);
            start += room * share + CHART_SEGMENT_GAP_POINTS;
            segment
        })
        .collect()
}

/// Section 10.7, UI10: the length of each row's bar as a fraction of the
/// longest, which belongs to the highest row by the measure.
pub(crate) fn bar_fractions(rows: &[DamageRow], measure: Measure) -> Vec<f32> {
    let longest = rows
        .iter()
        .map(|row| measure.of_row(row))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|row| {
            if longest > 0 {
                measure.of_row(row).max(0) as f32 / longest as f32
            } else {
                0.0
            }
        })
        .collect()
}

/// A gain of points: "+930", "+0".
fn gained(points: i64) -> String {
    format!("+{}", thousands(points))
}

/// Section 16.8: "NAME reached 3,000 points" when the round counted and
/// decided the match: one player has the most points, and 3,000 or more
/// (R16.3). `None` otherwise, a draw on points included.
pub fn reached_line(in_match: &MatchView<'_>, result: &ResultView<'_>) -> Option<String> {
    let points = result.points?;
    if !counted(result.confirmation) {
        return None;
    }
    let winning = in_match.state.rules.points_to_win;
    let most = points.iter().map(|change| change.after).max()?;
    let mut leaders = points.iter().filter(|change| change.after == most);
    let leader = leaders.next()?;
    if most < winning || leaders.next().is_some() {
        return None;
    }
    Some(fill(
        &REACHED,
        &[
            (NAME, &match_name(in_match, leader.player)),
            (NUMBER, &thousands(i64::from(winning))),
        ],
    ))
}

/// The result of one board, read as the Result view of that board: its
/// battle, its result and its damage, with the round's status and life
/// points (section 16.8). `None` while the board has no result.
fn board_result<'v>(result: &ResultView<'v>, board: &RoundBoard<'v>) -> Option<ResultView<'v>> {
    Some(ResultView {
        battle: board.battle,
        result: board.result?,
        damage: board.damage,
        ..*result
    })
}

/// The name of the side of `pair` in `slot`: "Copy of NAME" for a copy
/// (section 16.8).
fn side_name(in_match: &MatchView<'_>, pair: &PairingBoard, slot: Slot) -> String {
    if pair.has_copy_of(slot) {
        fill(&COPY, &[(NAME, &match_name(in_match, slot))])
    } else {
        match_name(in_match, slot)
    }
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let view = context.input.view;
    let Place::Match(in_match) = &view.place else {
        return;
    };
    let PhaseView::Result(result) = &in_match.phase else {
        return;
    };
    top_bar(
        context,
        result.round,
        result.attempt,
        result.battle.tick,
        &mut state.tabs,
    );
    let arena = context.ui.available_rect_before_wrap();
    report_arena(context, arena);
    let board = shown_round_board(
        context,
        in_match,
        result.round,
        result.attempt,
        result.into(),
    );
    unit_counts(context, board.battle, arena, board.pair);
    let list = standings(context, arena, false, None);

    // Section 10.7 (R18.14): the switch "starts on "Dealt" each time the
    // screen opens": for each round's and each attempt's result, not when
    // a menu closes over the screen.
    let key = (result.round, result.attempt);
    if state.measure_for != Some(key) {
        state.measure = MeasureSwitch::default();
        state.measure_for = Some(key);
    }
    let can_continue =
        matches!(result.clock, ResultClock::Running { .. }) && state.continued != Some(key);
    let focus_asked = std::mem::take(&mut state.focus_asked);
    let focus_continue = can_continue
        && (focus_asked
            || ((context.opened || !state.continue_was_enabled)
                && crate::base::focus::focused(context.egui).is_none()));
    state.continue_was_enabled = can_continue;

    // Section 16.8: the panel stands beside the standings list when there is
    // room, over the arena's centre otherwise.
    let wanted = if board.pair.is_some() {
        ROUND_ROBIN_PANEL_POINTS
    } else {
        PANEL_WIDTH_POINTS
    };
    let room = list
        .map(|list| Rect::from_min_max(egui::pos2(list.right(), arena.top()), arena.max))
        .filter(|room| room.width() - 2.0 * PANEL_MARGIN_POINTS >= PANEL_BESIDE_POINTS)
        .unwrap_or(arena);
    let width = wanted.min(room.width() - 2.0 * PANEL_MARGIN_POINTS);
    let height = arena.height() - 2.0 * PANEL_MARGIN_POINTS;
    let footer = CONTROL_HEIGHT_POINTS + ITEM_SPACING_POINTS;
    let content_height = (height - 2.0 * PANEL_MARGIN_POINTS - footer).max(CHART_ROW_POINTS);
    let debug_tools = context.input.app.debug_tools;
    // Section 7.5 (Q180, Q203): the sync line, online and only with the
    // debug tools on.
    let sync = match in_match.mode {
        PlayMode::Online if debug_tools => view.online.sync,
        _ => None,
    };
    let parts = Parts {
        in_match,
        looks: context.looks,
        weight: context.input.settings.interface.team_patterns,
        debug_tools,
        sync,
    };
    let ctx = context.egui.clone();
    let continued = egui::Area::new(Id::unique("round_result_panel"))
        .order(Order::Middle)
        .pivot(Align2::CENTER_CENTER)
        .fixed_pos(egui::pos2(room.center().x, arena.center().y))
        .constrain_to(arena)
        .show(&ctx, |ui| {
            panel_frame()
                .stroke(outline_stroke(CONTROL_OUTLINE))
                .show(ui, |ui| {
                    ui.set_width(width - 2.0 * PANEL_MARGIN_POINTS);
                    egui::ScrollArea::vertical()
                        .id_salt("round_result_contents")
                        .max_height(content_height)
                        .show(ui, |ui| match board.pair {
                            Some(pair) => round_robin_contents(
                                ui,
                                parts,
                                result,
                                (&pair, &board),
                                content_height,
                                (&mut state.chart, &mut state.measure),
                            ),
                            None => {
                                contents(
                                    ui,
                                    parts,
                                    result,
                                    content_height,
                                    (&mut state.chart, &mut state.measure),
                                );
                            }
                        });
                    ui.add_space(ITEM_SPACING_POINTS);
                    footer_row(ui, result.clock, can_continue, focus_continue)
                })
                .inner
        })
        .inner;
    if continued {
        context.out.commands.push(Command::Continue);
        state.continued = Some(key);
    }
}

/// What the panel needs from the context.
#[derive(Clone, Copy)]
struct Parts<'c, 'v> {
    in_match: &'c MatchView<'v>,
    looks: Looks,
    weight: settings::TeamPatterns,
    /// Whether the debug tools are on: the verification texts show only
    /// then (section 10.1, Q203).
    debug_tools: bool,
    /// The sync line to show, if any (section 7.5).
    sync: Option<SyncLine>,
}

impl Parts<'_, '_> {
    /// Adds the swatch of the player in `slot`, before their name or a
    /// headline that names them.
    fn swatch(&self, ui: &mut Ui, slot: Slot) {
        player_swatch(ui, &self.looks, self.in_match, slot, self.weight);
    }
}

/// A headline's row: the winner's swatch, when a player won, and the
/// words; the round's (section 10.7) and each board's (section 16.8).
fn headline_row(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    winner: Option<Slot>,
    words: impl Into<egui::WidgetText>,
) {
    ui.horizontal(|ui| {
        if let Some(slot) = winner {
            parts.swatch(ui, slot);
        }
        ui.label(words);
    });
}

/// The damage chart's state: where its keys are, and its measure switch.
type Chart<'s> = (&'s mut ChartCursor, &'s mut MeasureSwitch);

/// The panel's contents above Continue: the title, the headline, each
/// player's line with what the player spent under it, the status line and
/// the damage chart with its measure switch.
fn contents(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    result: &ResultView<'_>,
    room: f32,
    chart: Chart<'_>,
) {
    ui.heading(fill(&TITLE, &[(NUMBER, &result.round.to_string())]));
    let (words, winner) = headline(parts.in_match, result);
    headline_row(ui, parts, winner, RichText::new(words).heading());
    if let Some(words) = survivors_line(result) {
        ui.label(words);
    }
    ui.add_space(ITEM_SPACING_POINTS);
    let lines = ui.scope(|ui| lines_grid(ui, parts, result)).response.rect;
    // Section 10.17: the tutorial's eighth step points here.
    crate::base::pieces::coach::mark(
        ui,
        crate::base::pieces::coach::Target::LifePointLines,
        lines,
    );
    if let Some(words) = reached_line(parts.in_match, result) {
        ui.add_space(ITEM_SPACING_POINTS);
        ui.label(RichText::new(words).strong());
    }
    status_lines(ui, parts, result);
    let Some(rows) = chart_rows(result.confirmation, result.damage) else {
        return;
    };
    ui.add_space(ITEM_SPACING_POINTS);
    headed_chart(ui, parts, rows, room, 3.5, chart);
}

/// Lines of small muted words in the first column of a grid that do not widen
/// the column: the words run on under the columns beside it, up to `right`.
/// Where they do not fit they go on in a line below from one of their " · "
/// on, and a part too long for a line of its own is cut short with an
/// ellipsis. Each line ends its row of the grid.
fn under_rows(ui: &mut Ui, words: &str, right: f32) {
    let small = crate::base::theme::font(&TextStyle::Small);
    let room = right - ui.next_widget_position().x;
    let mut lines: Vec<String> = Vec::new();
    for part in words.split(SEPARATOR) {
        if let Some(line) = lines.last_mut() {
            let longer = format!("{line}{SEPARATOR}{part}");
            if text_width(ui, &longer, small.clone()) <= room {
                *line = longer;
                continue;
            }
        }
        lines.push(part.to_string());
    }
    let height = ui.text_style_height(&TextStyle::Small);
    for line in lines {
        let (cell, _) = ui.allocate_exact_size(Vec2::new(0.0, height), Sense::hover());
        let room = Rect::from_min_max(cell.min, Pos2::new(right.max(cell.left()), cell.bottom()));
        let mut wide = ui.new_child(
            UiBuilder::new()
                .max_rect(room)
                .layout(Layout::left_to_right(Align::Center)),
        );
        wide.add(egui::Label::new(small_muted(line)).truncate());
        ui.end_row();
    }
}

/// Sections 10.7 and 16.8: each player's line under the headings "Before",
/// "Change" and "After", and under each line what the player spent in the
/// round (R18.13); a free-for-all's lines are of points, and their middle
/// heading is "Gained".
fn lines_grid(ui: &mut Ui, parts: Parts<'_, '_>, result: &ResultView<'_>) {
    let right = ui.max_rect().right();
    let (id, change) = if result.scores_points() {
        ("round_result_points", &GAINED)
    } else {
        ("round_result_lines", &CHANGE)
    };
    egui::Grid::new(id)
        .num_columns(4)
        .spacing(egui::vec2(
            ITEM_SPACING_POINTS * 3.0,
            ITEM_SPACING_POINTS / 2.0,
        ))
        .show(ui, |ui| {
            ui.label("");
            for heading in [&BEFORE, change, &AFTER] {
                ui.label(RichText::new(text(heading)).color(colour(COLOURS.muted_text)));
            }
            ui.end_row();
            for line in player_lines(result, parts.debug_tools) {
                ui.horizontal(|ui| {
                    parts.swatch(ui, line.slot);
                    ui.label(match_name(parts.in_match, line.slot));
                });
                ui.label(line.before);
                ui.label(line.change);
                ui.label(line.after);
                ui.end_row();
                if !line.under.is_empty() {
                    ui.label(small_muted(line.under));
                    ui.end_row();
                }
                if let Some(words) =
                    spent_words(result, line.slot, parts.in_match.state.rules.cards)
                {
                    under_rows(ui, &words, right);
                }
            }
        });
}

/// The sync line (section 7.5) and the status line (section 10.7).
fn status_lines(ui: &mut Ui, parts: Parts<'_, '_>, result: &ResultView<'_>) {
    if let Some(line) = parts.sync {
        ui.add_space(ITEM_SPACING_POINTS);
        ui.horizontal(|ui| {
            let (words, alert) = sync_words(line);
            if alert {
                alert_words(ui, &words);
            } else {
                ui.label(RichText::new(words).color(colour(COLOURS.muted_text)));
            }
        });
    }
    let (sentences, alert) = status_sentences(result, parts.debug_tools);
    if !sentences.is_empty() {
        ui.add_space(ITEM_SPACING_POINTS);
        ui.horizontal_top(|ui| {
            if alert {
                warning_sign(ui);
            }
            ui.vertical(|ui| {
                for sentence in sentences {
                    let words = RichText::new(sentence);
                    let words = if alert {
                        words.color(colour(COLOURS.warning))
                    } else {
                        words
                    };
                    ui.add(egui::Label::new(words).wrap());
                }
            });
        });
    }
}

/// Section 16.8 (Q278): a round robin's panel: the title, the status line,
/// one block per board in a column, the local player's first, and beside
/// the column the damage chart of the board in view, `board`; below the
/// column when the panel is too narrow.
fn round_robin_contents(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    result: &ResultView<'_>,
    board: (&PairingBoard, &RoundBoard<'_>),
    room: f32,
    chart: Chart<'_>,
) {
    ui.heading(fill(&TITLE, &[(NUMBER, &result.round.to_string())]));
    status_lines(ui, parts, result);
    ui.add_space(ITEM_SPACING_POINTS);
    let in_match = parts.in_match;
    let own = in_match.own_board();
    let boards = crate::base::pieces::boards_in_tab_order(in_match);
    let column = |ui: &mut Ui| {
        for (pair, each) in &boards {
            board_block(ui, parts, result, (pair, each), Some(pair.board) == own);
            ui.add_space(ITEM_SPACING_POINTS);
        }
    };
    let gap = ITEM_SPACING_POINTS * 3.0;
    if ui.available_width() >= BLOCKS_POINTS + gap + CHART_BESIDE_POINTS {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(BLOCKS_POINTS);
                column(ui);
            });
            ui.add_space(gap);
            ui.vertical(|ui| board_chart(ui, parts, result, board, room, chart));
        });
    } else {
        column(ui);
        board_chart(ui, parts, result, board, room, chart);
    }
}

/// Section 16.8: one board's block: "Board b", its headline, and its two
/// players' lines, each with what the player spent in the round under it
/// (R18.13; a copy has none, P59.2); the own board's marked "yours" with a
/// heavier frame.
fn board_block(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    result: &ResultView<'_>,
    (pair, board): (&PairingBoard, &RoundBoard<'_>),
    own: bool,
) {
    egui::Frame::new()
        .stroke(choice_outline(own, false))
        .corner_radius(crate::base::theme::CORNER_RADIUS_POINTS)
        .inner_margin(egui::Margin::same(ITEM_SPACING_POINTS as i8 + 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let number = pair.board.to_string();
            let label = if own {
                fill(&OWN_BOARD, &[(NUMBER, &number)])
            } else {
                fill(&BOARD, &[(NUMBER, &number)])
            };
            ui.label(small_muted(label));
            let Some(over) = board_result(result, board) else {
                return;
            };
            let (words, winner) = headline_of(parts.in_match, Some(pair), &over);
            headline_row(ui, parts, winner, words);
            let changes = over.standing_changes();
            let right = ui.max_rect().right();
            egui::Grid::new(("round_result_board", pair.board))
                .num_columns(4)
                .spacing(egui::vec2(ITEM_SPACING_POINTS * 2.0, 2.0))
                .show(ui, |ui| {
                    for slot in [pair.seat0, pair.seat1] {
                        ui.horizontal(|ui| {
                            parts.swatch(ui, slot);
                            ui.label(side_name(parts.in_match, pair, slot));
                        });
                        let change = changes.iter().find(|change| change.player == slot);
                        match change {
                            Some(change) if !pair.has_copy_of(slot) => {
                                let (_, line) = player_line(&over, change, parts.debug_tools);
                                ui.label(small_muted(line.before));
                                ui.label(line.change);
                                ui.label(line.after);
                            }
                            _ => {
                                ui.label("");
                                ui.label("");
                                ui.label(small_muted(text(&NO_LP)));
                            }
                        }
                        ui.end_row();
                        let spent =
                            Some(slot)
                                .filter(|slot| !pair.has_copy_of(*slot))
                                .and_then(|slot| {
                                    spent_words(&over, slot, parts.in_match.state.rules.cards)
                                });
                        if let Some(words) = spent {
                            under_rows(ui, &words, right);
                        }
                    }
                });
        });
}

/// Section 16.8: the damage chart of the board in view, with whose board it
/// is under it.
fn board_chart(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    result: &ResultView<'_>,
    (pair, board): (&PairingBoard, &RoundBoard<'_>),
    room: f32,
    chart: Chart<'_>,
) {
    let Some(rows) = chart_rows(result.confirmation, board.damage) else {
        return;
    };
    headed_chart(ui, parts, rows, room, 4.5, chart);
    ui.label(small_muted(fill(
        &CHART_BOARD,
        &[(NUMBER, &pair.board.to_string())],
    )));
}

/// The chart is shown while checking and for a counted round; a round that
/// was not verified or not confirmed has no statistics (UI10).
fn counted_or_checking(confirmation: Confirmation) -> bool {
    counted(confirmation) || confirmation == Confirmation::Checking
}

/// The rows of a battle's damage that the chart shows: none for a round
/// that has no statistics, and none when no kind was fielded (UI10).
fn chart_rows(confirmation: Confirmation, damage: Option<&[DamageRow]>) -> Option<&[DamageRow]> {
    damage.filter(|rows| counted_or_checking(confirmation) && !rows.is_empty())
}

/// "Damage this round": the heading that names the measure, "Damage
/// dealt", "Damage soaked" or "Kills", "followed by "this round" in small
/// muted text" (P59.1), with the measure switch beside it (R18.14), over
/// the chart of `rows` ranked by the measure: as many rows as fit in `room`
/// points once `around` rows' height is left for what stands with the
/// chart, at least one and at most the scale's count (UI10). The round's
/// chart and a round robin's (section 16.8).
fn headed_chart(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    rows: &[DamageRow],
    room: f32,
    around: f32,
    (cursor, switch): Chart<'_>,
) {
    let before = switch.chosen();
    let mut measure = before;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(chart_heading(before)).strong());
        ui.label(small_muted(text(&THIS_ROUND)));
        ui.add_space(ITEM_SPACING_POINTS);
        measure = switch.show(ui);
    });
    // The rows change places with the measure: the keys start at the top.
    if measure != before {
        *cursor = ChartCursor::default();
    }
    let rows = ranked(rows, measure);
    let fits = ((room - around * CHART_ROW_POINTS) / CHART_ROW_POINTS).floor();
    let shown = rows
        .len()
        .min(DAMAGE_CHART_ROWS_SHOWN)
        .min(fits.max(1.0) as usize);
    damage_chart(ui, parts, &rows, shown, cursor, measure);
}

/// Continue with the countdown, or "Waiting for the host...". Returns
/// whether Continue was pressed.
fn footer_row(ui: &mut Ui, clock_now: ResultClock, enabled: bool, focus: bool) -> bool {
    ui.horizontal(|ui| {
        let button = ui.add_enabled(enabled, egui::Button::new(text(&CONTINUE)));
        if focus {
            button.request_focus();
        }
        match clock_now {
            ResultClock::Running { left_ms } => {
                ui.label(fill(&COUNTDOWN, &[(TIME, &clock(u64::from(left_ms)))]));
            }
            ResultClock::WaitingForHost => {
                ui.label(text(&WAITING_FOR_HOST));
            }
            ResultClock::NotStarted => {}
        }
        button.clicked()
    })
    .inner
}

/// Section 10.7, UI10: the damage chart, one stop. One row per kind each
/// player fielded, as ranked by `measure`; a row holds the owner's swatch,
/// the kind's shape and name, a bar divided by pack, and the number, all of
/// the measure. Up and Down move between rows, Left and Right between a
/// row's segments; the list shows `shown` rows and scrolls. The hovered or
/// focused segment reads "Pack k: N" under the chart.
fn damage_chart(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    rows: &[DamageRow],
    shown: usize,
    cursor: &mut ChartCursor,
    measure: Measure,
) -> Response {
    let width = ui.available_width();
    let height = CHART_ROW_POINTS * shown as f32;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Group, true, chart_name(measure)));
    crate::base::focus::scroll_into_view(&response);
    cursor.row = cursor.row.min(rows.len().saturating_sub(1));
    if response.has_focus() {
        chart_keys(ui, &response, rows, cursor);
    }
    if response.hovered() {
        chart_wheel(ui, rows.len(), shown, cursor);
    }
    keep_in_view(cursor, shown);

    let fractions = bar_fractions(rows, measure);
    let bar_left =
        rect.left() + 2.0 * crate::base::pieces::SWATCH_POINTS + 16.0 + CHART_NAME_POINTS;
    let bar_room = (rect.right() - CHART_NUMBER_POINTS - ITEM_SPACING_POINTS - bar_left).max(0.0);
    let hover = response.hover_pos();
    let mut hovered = None;
    let painter = ui.painter_at(rect.expand(2.0));
    for (place, index) in (cursor.first_row..rows.len()).take(shown).enumerate() {
        let row = &rows[index];
        let top = rect.top() + place as f32 * CHART_ROW_POINTS;
        let line = Rect::from_min_size(
            egui::pos2(rect.left(), top),
            Vec2::new(width, CHART_ROW_POINTS),
        );
        let middle = line.center().y;
        let swatch = Rect::from_center_size(
            egui::pos2(
                rect.left() + crate::base::pieces::SWATCH_POINTS / 2.0,
                middle,
            ),
            Vec2::splat(crate::base::pieces::SWATCH_POINTS),
        );
        let entry = match_entry(parts.in_match, row.owner);
        let team = (parts.looks.team)(entry);
        paint_entry_swatch(&painter, swatch, &parts.looks, entry, parts.weight);
        let icon = swatch.translate(Vec2::new(crate::base::pieces::SWATCH_POINTS + 8.0, 0.0));
        paint_kind_icon(
            &painter,
            icon,
            &(parts.looks.kind)(row.kind),
            colour(COLOURS.text),
        );
        painter.text(
            egui::pos2(icon.right() + 8.0, middle),
            Align2::LEFT_CENTER,
            kind_name(row.kind),
            font(&TextStyle::Body),
            colour(COLOURS.text),
        );
        let length = bar_room * fractions.get(index).copied().unwrap_or(0.0);
        let bar_height = CHART_ROW_POINTS - 8.0;
        for (segment, (start, span)) in segments(row, length, measure).into_iter().enumerate() {
            let piece = Rect::from_min_size(
                egui::pos2(bar_left + start, middle - bar_height / 2.0),
                Vec2::new(span, bar_height),
            );
            if let Some(team) = team {
                paint_bar(
                    &painter,
                    piece,
                    team,
                    &(parts.looks.pattern)(
                        team.pattern,
                        parts.weight,
                        bar_height / 2.0 * ui.ctx().pixels_per_point(),
                    ),
                );
            }
            if hover.is_some_and(|at| piece.expand2(Vec2::new(1.0, 0.0)).contains(at)) {
                hovered = Some((index, segment));
            }
            if response.has_focus()
                && crate::base::focus::ring_shown(ui.ctx())
                && index == cursor.row
                && segment == cursor.segment
            {
                painter.rect_stroke(
                    piece.expand(2.0),
                    0,
                    Stroke::new(2.0, colour(COLOURS.focus_ring)),
                    StrokeKind::Outside,
                );
            }
        }
        painter.text(
            egui::pos2(rect.right(), middle),
            Align2::RIGHT_CENTER,
            measure.words(measure.of_row(row)),
            font(&TextStyle::Body),
            colour(COLOURS.text),
        );
    }
    let caption = hovered
        .or_else(|| {
            (response.has_focus() && crate::base::focus::ring_shown(ui.ctx()))
                .then_some((cursor.row, cursor.segment))
        })
        .and_then(|(index, segment)| {
            rows.get(index)
                .and_then(|row| pack_words(row, segment, measure))
        });
    ui.label(small_muted(caption.unwrap_or_default()));
    response
}

/// Paints one segment of a bar: filled like a swatch, with the owner's
/// colour and pattern and a one-pixel outline in the text colour (UI10).
/// The pattern repeats along the segment in squares as high as the bar.
fn paint_bar(
    painter: &egui::Painter,
    rect: Rect,
    team: &render::team::TeamRow,
    ink: &[render::look::Triangle],
) {
    if rect.width() <= 0.0 {
        return;
    }
    let clipped = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    clipped.rect_filled(rect, 0, colour(team.colour));
    let side = rect.height();
    let mut left = rect.left();
    while left < rect.right() && side > 0.0 {
        let tile = Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::splat(side));
        paint_kind_icon(&clipped, tile, ink, INK);
        left += side;
    }
    painter.rect_stroke(rect, 0, outline_stroke(COLOURS.text), StrokeKind::Inside);
}

/// Up and Down between rows, Left and Right between a row's segments, while
/// the chart has focus.
fn chart_keys(ui: &Ui, response: &Response, rows: &[DamageRow], cursor: &mut ChartCursor) {
    let ctx = ui.ctx();
    ctx.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            response.id,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..EventFilter::default()
            },
        );
    });
    let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    let last_row = rows.len().saturating_sub(1);
    if take(Key::ArrowUp) {
        cursor.row = cursor.row.saturating_sub(1);
        cursor.segment = 0;
    }
    if take(Key::ArrowDown) {
        cursor.row = (cursor.row + 1).min(last_row);
        cursor.segment = 0;
    }
    let last_segment = rows
        .get(cursor.row)
        .map_or(0, |row| row.packs.len().saturating_sub(1));
    if take(Key::ArrowLeft) {
        cursor.segment = cursor.segment.saturating_sub(1);
    }
    if take(Key::ArrowRight) {
        cursor.segment = (cursor.segment + 1).min(last_segment);
    }
    cursor.segment = cursor.segment.min(last_segment);
}

/// The wheel over the chart scrolls its rows (section 10.13).
fn chart_wheel(ui: &Ui, count: usize, shown: usize, cursor: &mut ChartCursor) {
    if count <= shown {
        return;
    }
    let delta = ui.ctx().input_mut(|input| {
        let delta = input.smooth_scroll_delta.y;
        input.smooth_scroll_delta.y = 0.0;
        delta
    });
    let steps = (delta / CHART_ROW_POINTS).round() as i64;
    let first = cursor.first_row as i64 - steps;
    cursor.first_row = first.clamp(0, (count - shown) as i64) as usize;
    if cursor.row < cursor.first_row {
        cursor.row = cursor.first_row;
    }
    if cursor.row >= cursor.first_row + shown {
        cursor.row = cursor.first_row + shown - 1;
    }
}

/// Keeps the row the keys are on among the rows shown.
fn keep_in_view(cursor: &mut ChartCursor, shown: usize) {
    if cursor.row < cursor.first_row {
        cursor.first_row = cursor.row;
    }
    if shown > 0 && cursor.row >= cursor.first_row + shown {
        cursor.first_row = cursor.row + 1 - shown;
    }
}

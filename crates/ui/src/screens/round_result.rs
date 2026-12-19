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
    Align2, EventFilter, Id, Key, Modifiers, Order, Pos2, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, TextStyle, Ui, Vec2, WidgetInfo,
};
use protocol::event::{LpChange, PairingBoard, PointsChange};
use session::Command;
use session::view::{
    BoardView, Confirmation, DamageRow, MatchView, PhaseView, Place, PlayMode, ResultClock,
    ResultView, SyncLine,
};
use sim::{RoundOutcome, Slot, TeamId};

use super::battle::{report_arena, shown_round_board, sync_words, top_bar, unit_counts};
use crate::base::context::{ScreenContext, text};
use crate::base::pieces::{
    BOARD, BoardTabs, Looks, NAME, NUMBER, TIME, alert_words, clock, fill, kind_name, match_entry,
    match_name, own_board, paint_kind_icon, raw_sum, standings, team_swatch, thousands,
    warning_sign,
};
use crate::base::scale::{CHART_SEGMENT_GAP_POINTS, DAMAGE_CHART_ROWS_SHOWN};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, ITEM_SPACING_POINTS, OUTLINE_POINTS,
    PANEL_MARGIN_POINTS, colour, font, panel_frame,
};

#[cfg(test)]
mod tests;

/// What the screen keeps from one frame to the next: where focus is in
/// the damage chart, and whether Continue was pressed.
#[derive(Debug, Default)]
pub struct State {
    /// The row and segment of the damage chart that the keys are on, and
    /// its first row shown.
    chart: ChartCursor,
    /// The round and attempt Continue was pressed for: it is not sent twice.
    continued: Option<(u32, u8)>,
    /// Whether Continue could be pressed in the last frame: focus goes to it
    /// when it can be pressed again after the checking (section 12.10: the
    /// Result screen opens with focus on Continue).
    continue_was_enabled: bool,
    /// A round robin's board tabs, which stay in the top bar (section
    /// 16.8).
    tabs: BoardTabs,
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

    /// Section 10.7: the chart's heading, also its name as a stop.
    pub(crate) const DAMAGE: TextEntry = entry("round_result.damage", "Damage this round");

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

/// A change of life points: "-730", "+5".
fn signed(change: i64) -> String {
    if change > 0 {
        format!("+{}", thousands(change))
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

/// The player of a team: in a duel, the one player in it.
fn player_of_team(in_match: &MatchView<'_>, team: TeamId) -> Option<Slot> {
    in_match
        .players
        .iter()
        .find(|player| player.team == team)
        .map(|player| player.slot)
}

/// Section 10.7: the headline's words, and the player whose swatch goes
/// with them: "NAME wins the round", "Draw", "Time ran out: draw", or, for
/// a round that was not verified, "Round not counted". A round that was not
/// confirmed shows the result this client computed.
pub(crate) fn headline(
    in_match: &MatchView<'_>,
    result: &ResultView<'_>,
) -> (String, Option<Slot>) {
    if result.confirmation == Confirmation::NotVerified {
        return (text(&NOT_COUNTED).to_string(), None);
    }
    match result.result.outcome {
        RoundOutcome::Win => {
            let winner = result
                .result
                .winner_team
                .and_then(|team| player_of_team(in_match, team));
            match winner {
                Some(slot) => (
                    fill(&WINS, &[(NAME, &match_name(in_match, slot))]),
                    Some(slot),
                ),
                None => (text(&DRAW).to_string(), None),
            }
        }
        RoundOutcome::Draw => (text(&DRAW).to_string(), None),
        // Section 16.8 (Q318): survivors score in a free-for-all, so its
        // timeout is no draw.
        RoundOutcome::Timeout if result.points.is_some() => (text(&FFA_TIMEOUT).to_string(), None),
        RoundOutcome::Timeout => (text(&TIMEOUT).to_string(), None),
    }
}

/// Section 16.8 (Q318): "Survivors give points to their owner" under a
/// free-for-all's "Time ran out"; `None` for any other headline.
pub fn survivors_line(result: &ResultView<'_>) -> Option<&'static str> {
    let timed_out = result.result.outcome == RoundOutcome::Timeout
        && result.confirmation != Confirmation::NotVerified;
    (timed_out && result.points.is_some()).then(|| text(&SURVIVORS_SCORE))
}

/// One player's line of the panel: life points before, the change, after,
/// and the line under it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct PlayerLine {
    /// The player.
    pub slot: Slot,
    /// Life points before the round.
    pub before: String,
    /// The change: "-730", "no change", or, with the debug tools on while
    /// the round is checked, "-730 (pending)".
    pub change: String,
    /// Life points after the round, or, with the debug tools on while the
    /// round is checked, "pending".
    pub after: String,
    /// Under the line: "survivors worth X" for the loser, "N enemy units
    /// alive: -N" on a timeout; empty otherwise.
    pub under: String,
}

/// Section 10.7: each player's line. While checking, the change is shown
/// as pending with the debug tools on, and without them as this client
/// computed it, with no mark (Q203); a round that is not verified or not
/// confirmed changes nothing; a counted round shows the change applied.
pub(crate) fn player_lines(result: &ResultView<'_>, debug_tools: bool) -> Vec<PlayerLine> {
    result
        .lp
        .iter()
        .map(|lp| player_line(result, lp, debug_tools))
        .collect()
}

fn player_line(result: &ResultView<'_>, lp: &LpChange, debug_tools: bool) -> PlayerLine {
    let loss = result
        .result
        .lp_losses
        .iter()
        .find(|loss| loss.slot == lp.player)
        .map_or(0, |loss| loss.loss);
    let before = thousands(i64::from(lp.before));
    let no_change = text(&NO_CHANGE).to_string();
    let (change, after) = match result.confirmation {
        Confirmation::Checking => {
            let change = signed(-i64::from(loss));
            if loss == 0 {
                (no_change, before.clone())
            } else if debug_tools {
                (
                    fill(&PENDING_CHANGE, &[(NUMBER, &change)]),
                    text(&PENDING).to_string(),
                )
            } else {
                // LP may fall below 0 (R8.17): the change is only subtracted.
                let after = i64::from(lp.before) - i64::from(loss);
                (change, thousands(after))
            }
        }
        Confirmation::NotVerified | Confirmation::NotConfirmed => (no_change, before.clone()),
        Confirmation::Verified | Confirmation::ComputedLocally => {
            let delta = i64::from(lp.after) - i64::from(lp.before);
            let change = if delta == 0 { no_change } else { signed(delta) };
            (change, thousands(i64::from(lp.after)))
        }
    };
    let under = if result.confirmation == Confirmation::NotVerified {
        String::new()
    } else {
        match result.result.outcome {
            RoundOutcome::Win => {
                let lost = result
                    .result
                    .winner_team
                    .is_some_and(|winner| !result_team_is(result, lp.player, winner));
                if lost {
                    fill(&SURVIVORS_WORTH, &[(NUMBER, &thousands(i64::from(loss)))])
                } else {
                    String::new()
                }
            }
            RoundOutcome::Timeout => {
                fill(&ENEMY_UNITS_ALIVE, &[(NUMBER, &thousands(i64::from(loss)))])
            }
            RoundOutcome::Draw => String::new(),
        }
    };
    PlayerLine {
        slot: lp.player,
        before,
        change,
        after,
        under,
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

/// Section 10.7, UI10: the words of one segment, "Pack k: N", k counted from
/// 1 in purchase order.
pub(crate) fn pack_words(row: &DamageRow, segment: usize) -> Option<String> {
    let part = row.packs.get(segment)?;
    Some(fill(
        &PACK_DAMAGE,
        &[
            ("K", &(segment + 1).to_string()),
            (NUMBER, &raw_sum(part.damage_dealt)),
        ],
    ))
}

/// Section 10.7, UI10: the segments of a bar `length` points long, one per
/// pack in purchase order, each as long as its pack's share, with a gap of
/// 2 points between two segments. Returns each segment's start and length.
pub(crate) fn segments(row: &DamageRow, length: f32) -> Vec<(f32, f32)> {
    let count = row.packs.len();
    let total = row.total();
    let gaps = CHART_SEGMENT_GAP_POINTS * count.saturating_sub(1) as f32;
    let room = (length - gaps).max(0.0);
    let mut start = 0.0;
    row.packs
        .iter()
        .map(|part| {
            let share = if total > 0 {
                part.damage_dealt.max(0) as f32 / total as f32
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
/// longest, which belongs to the highest row.
pub(crate) fn bar_fractions(rows: &[DamageRow]) -> Vec<f32> {
    let longest = rows.iter().map(DamageRow::total).max().unwrap_or(0);
    rows.iter()
        .map(|row| {
            if longest > 0 {
                row.total().max(0) as f32 / longest as f32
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

/// One player's line of a free-for-all's panel (section 16.8): points
/// before, gained and after.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PointsLine {
    /// The player.
    pub slot: Slot,
    /// Points before the round.
    pub before: String,
    /// "+930"; "no change" for a round that does not count; with the debug
    /// tools on while the round is checked, "+930 (pending)".
    pub gained: String,
    /// Points after the round, or "pending".
    pub after: String,
    /// The points after, as a number, which the lines are ordered by.
    after_points: i64,
}

/// Section 16.8: a free-for-all's lines, one per player, "highest first"
/// by the points after (the mockup), the lower slot on a tie. While the
/// round is checked, the points are those this client works out from its
/// own final state (R16.3), pending with the debug tools on (Q203); a round
/// that does not count gains nothing.
pub fn points_lines(
    result: &ResultView<'_>,
    points: &[PointsChange],
    debug_tools: bool,
) -> Vec<PointsLine> {
    let gains = session::match_flow::points_gained(result.battle);
    let mut lines: Vec<PointsLine> = points
        .iter()
        .map(|change| {
            let before = i64::from(change.before);
            let (gain_words, after, after_points) = match result.confirmation {
                Confirmation::Checking => {
                    let gain = gains
                        .iter()
                        .find(|gain| gain.player == change.player)
                        .map_or(0, |gain| i64::from(gain.points));
                    if debug_tools && gain > 0 {
                        (
                            fill(&PENDING_CHANGE, &[(NUMBER, &gained(gain))]),
                            text(&PENDING).to_string(),
                            before,
                        )
                    } else {
                        (gained(gain), thousands(before + gain), before + gain)
                    }
                }
                Confirmation::NotVerified | Confirmation::NotConfirmed => {
                    (text(&NO_CHANGE).to_string(), thousands(before), before)
                }
                Confirmation::Verified | Confirmation::ComputedLocally => {
                    let after = i64::from(change.after);
                    (gained(after - before), thousands(after), after)
                }
            };
            PointsLine {
                slot: change.player,
                before: thousands(before),
                gained: gain_words,
                after,
                after_points,
            }
        })
        .collect();
    lines.sort_by_key(|line| (std::cmp::Reverse(line.after_points), line.slot));
    lines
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

/// The result of one board of a round robin, read as the Result view of
/// that board: its battle, its result and its damage, with the round's
/// status and life points (section 16.8). `None` while the board has no
/// result.
fn board_result<'v>(result: &ResultView<'v>, board: &BoardView<'v>) -> Option<ResultView<'v>> {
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
    if pair.copy && slot == pair.seat1 {
        fill(&COPY, &[(NAME, &match_name(in_match, slot))])
    } else {
        match_name(in_match, slot)
    }
}

/// Section 16.8: a board's headline, "NAME wins the board", "Draw" or
/// "Time ran out: draw", and the winner whose swatch goes with it; "Round
/// not counted" when the round was not verified.
pub fn board_headline(
    in_match: &MatchView<'_>,
    pair: &PairingBoard,
    result: &ResultView<'_>,
) -> (String, Option<Slot>) {
    if result.confirmation == Confirmation::NotVerified {
        return (text(&NOT_COUNTED).to_string(), None);
    }
    match result.result.outcome {
        RoundOutcome::Win => {
            let winner = result.result.winner_team.and_then(|team| {
                [pair.seat0, pair.seat1]
                    .into_iter()
                    .find(|slot| result_team_is(result, *slot, team))
            });
            match winner {
                Some(slot) => (
                    fill(&BOARD_WINS, &[(NAME, &side_name(in_match, pair, slot))]),
                    Some(slot),
                ),
                None => (text(&DRAW).to_string(), None),
            }
        }
        RoundOutcome::Draw => (text(&DRAW).to_string(), None),
        RoundOutcome::Timeout => (text(&TIMEOUT).to_string(), None),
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
    let board = shown_round_board(context, in_match, result.round, result.attempt);
    let shown_battle = board.map_or(result.battle, |board| board.battle);
    unit_counts(context, shown_battle, arena, board.map(|board| board.pair));
    let list = standings(context, arena, false);

    let key = (result.round, result.attempt);
    let can_continue =
        matches!(result.clock, ResultClock::Running { .. }) && state.continued != Some(key);
    let focus_continue = can_continue
        && (context.opened || !state.continue_was_enabled)
        && crate::base::focus::focused(context.egui).is_none();
    state.continue_was_enabled = can_continue;

    // Section 16.8: the panel stands beside the standings list when there is
    // room, over the arena's centre otherwise.
    let wanted = if board.is_some() {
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
                .stroke(Stroke::new(OUTLINE_POINTS, colour(CONTROL_OUTLINE)))
                .show(ui, |ui| {
                    ui.set_width(width - 2.0 * PANEL_MARGIN_POINTS);
                    egui::ScrollArea::vertical()
                        .id_salt("round_result_contents")
                        .max_height(content_height)
                        .show(ui, |ui| match board {
                            Some(board) => round_robin_contents(
                                ui,
                                parts,
                                result,
                                &board,
                                content_height,
                                &mut state.chart,
                            ),
                            None => {
                                contents(ui, parts, result, content_height, &mut state.chart);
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

/// The panel's contents above Continue: the title, the headline, each
/// player's line, the status line and the damage chart.
fn contents(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    result: &ResultView<'_>,
    room: f32,
    cursor: &mut ChartCursor,
) {
    ui.label(RichText::new(fill(&TITLE, &[(NUMBER, &result.round.to_string())])).heading());
    let (words, winner) = headline(parts.in_match, result);
    ui.horizontal(|ui| {
        if let Some(slot) = winner {
            team_swatch(
                ui,
                &parts.looks,
                match_entry(parts.in_match, slot),
                parts.weight,
            );
        }
        ui.label(RichText::new(words).heading());
    });
    if let Some(words) = survivors_line(result) {
        ui.label(words);
    }
    ui.add_space(ITEM_SPACING_POINTS);
    match result.points {
        Some(points) => {
            points_grid(ui, parts, result, points);
            if let Some(words) = reached_line(parts.in_match, result) {
                ui.add_space(ITEM_SPACING_POINTS);
                ui.label(RichText::new(words).strong());
            }
        }
        None => lp_grid(ui, parts, result),
    }
    status_lines(ui, parts, result);
    let rows = match result.damage {
        Some(rows) if counted_or_checking(result.confirmation) && !rows.is_empty() => rows,
        _ => return,
    };
    ui.add_space(ITEM_SPACING_POINTS);
    ui.label(RichText::new(text(&DAMAGE)).strong());
    let fits = ((room - 3.0 * CHART_ROW_POINTS) / CHART_ROW_POINTS).floor();
    let shown = rows
        .len()
        .min(DAMAGE_CHART_ROWS_SHOWN)
        .min(fits.max(1.0) as usize);
    damage_chart(ui, parts, rows, shown, cursor);
}

/// Section 10.7: each player's line of life points, under the headings.
fn lp_grid(ui: &mut Ui, parts: Parts<'_, '_>, result: &ResultView<'_>) {
    egui::Grid::new("round_result_lines")
        .num_columns(4)
        .spacing(egui::vec2(
            ITEM_SPACING_POINTS * 3.0,
            ITEM_SPACING_POINTS / 2.0,
        ))
        .show(ui, |ui| {
            ui.label("");
            for heading in [&BEFORE, &CHANGE, &AFTER] {
                ui.label(RichText::new(text(heading)).color(colour(COLOURS.muted_text)));
            }
            ui.end_row();
            for line in player_lines(result, parts.debug_tools) {
                ui.horizontal(|ui| {
                    team_swatch(
                        ui,
                        &parts.looks,
                        match_entry(parts.in_match, line.slot),
                        parts.weight,
                    );
                    ui.label(match_name(parts.in_match, line.slot));
                });
                ui.label(line.before);
                ui.label(line.change);
                ui.label(line.after);
                ui.end_row();
                if !line.under.is_empty() {
                    ui.label(
                        RichText::new(line.under)
                            .small()
                            .color(colour(COLOURS.muted_text)),
                    );
                    ui.end_row();
                }
            }
        });
}

/// Section 16.8: a free-for-all's lines of points, under the headings
/// "Before", "Gained" and "After".
fn points_grid(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    result: &ResultView<'_>,
    points: &[PointsChange],
) {
    egui::Grid::new("round_result_points")
        .num_columns(4)
        .spacing(egui::vec2(
            ITEM_SPACING_POINTS * 3.0,
            ITEM_SPACING_POINTS / 2.0,
        ))
        .show(ui, |ui| {
            ui.label("");
            for heading in [&BEFORE, &GAINED, &AFTER] {
                ui.label(RichText::new(text(heading)).color(colour(COLOURS.muted_text)));
            }
            ui.end_row();
            for line in points_lines(result, points, parts.debug_tools) {
                ui.horizontal(|ui| {
                    team_swatch(
                        ui,
                        &parts.looks,
                        match_entry(parts.in_match, line.slot),
                        parts.weight,
                    );
                    ui.label(match_name(parts.in_match, line.slot));
                });
                ui.label(line.before);
                ui.label(line.gained);
                ui.label(line.after);
                ui.end_row();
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
    board: &BoardView<'_>,
    room: f32,
    cursor: &mut ChartCursor,
) {
    ui.label(RichText::new(fill(&TITLE, &[(NUMBER, &result.round.to_string())])).heading());
    status_lines(ui, parts, result);
    ui.add_space(ITEM_SPACING_POINTS);
    let in_match = parts.in_match;
    let own = own_board(in_match);
    let boards: Vec<BoardView<'_>> = crate::base::pieces::tab_order(in_match)
        .iter()
        .filter_map(|pair| crate::base::pieces::shown_board_view(in_match, pair.board))
        .collect();
    let column = |ui: &mut Ui| {
        for each in &boards {
            board_block(ui, parts, result, each, Some(each.pair.board) == own);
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
            ui.vertical(|ui| board_chart(ui, parts, result, board, room, cursor));
        });
    } else {
        column(ui);
        board_chart(ui, parts, result, board, room, cursor);
    }
}

/// Section 16.8: one board's block: "Board b", its headline, and its two
/// players' lines; the own board's marked "yours" with a heavier frame.
fn board_block(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    result: &ResultView<'_>,
    board: &BoardView<'_>,
    own: bool,
) {
    let pair = board.pair;
    let stroke = if own {
        Stroke::new(2.0, colour(COLOURS.text))
    } else {
        Stroke::new(OUTLINE_POINTS, colour(CONTROL_OUTLINE))
    };
    egui::Frame::new()
        .stroke(stroke)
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
            ui.label(
                RichText::new(label)
                    .small()
                    .color(colour(COLOURS.muted_text)),
            );
            let Some(over) = board_result(result, board) else {
                return;
            };
            let (words, winner) = board_headline(parts.in_match, &pair, &over);
            ui.horizontal(|ui| {
                if let Some(slot) = winner {
                    team_swatch(
                        ui,
                        &parts.looks,
                        match_entry(parts.in_match, slot),
                        parts.weight,
                    );
                }
                ui.label(words);
            });
            egui::Grid::new(("round_result_board", pair.board))
                .num_columns(4)
                .spacing(egui::vec2(ITEM_SPACING_POINTS * 2.0, 2.0))
                .show(ui, |ui| {
                    for slot in [pair.seat0, pair.seat1] {
                        ui.horizontal(|ui| {
                            team_swatch(
                                ui,
                                &parts.looks,
                                match_entry(parts.in_match, slot),
                                parts.weight,
                            );
                            ui.label(side_name(parts.in_match, &pair, slot));
                        });
                        let lp = result.lp.iter().find(|lp| lp.player == slot);
                        match lp {
                            Some(lp) if !(pair.copy && slot == pair.seat1) => {
                                let line = player_line(&over, lp, parts.debug_tools);
                                ui.label(
                                    RichText::new(line.before)
                                        .small()
                                        .color(colour(COLOURS.muted_text)),
                                );
                                ui.label(line.change);
                                ui.label(line.after);
                            }
                            _ => {
                                ui.label("");
                                ui.label("");
                                ui.label(
                                    RichText::new(text(&NO_LP))
                                        .small()
                                        .color(colour(COLOURS.muted_text)),
                                );
                            }
                        }
                        ui.end_row();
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
    board: &BoardView<'_>,
    room: f32,
    cursor: &mut ChartCursor,
) {
    let rows = match board.damage {
        Some(rows) if counted_or_checking(result.confirmation) && !rows.is_empty() => rows,
        _ => return,
    };
    ui.label(RichText::new(text(&DAMAGE)).strong());
    let fits = ((room - 4.0 * CHART_ROW_POINTS) / CHART_ROW_POINTS).floor();
    let shown = rows
        .len()
        .min(DAMAGE_CHART_ROWS_SHOWN)
        .min(fits.max(1.0) as usize);
    damage_chart(ui, parts, rows, shown, cursor);
    ui.label(
        RichText::new(fill(
            &CHART_BOARD,
            &[(NUMBER, &board.pair.board.to_string())],
        ))
        .small()
        .color(colour(COLOURS.muted_text)),
    );
}

/// The chart is shown while checking and for a counted round; a round that
/// was not verified or not confirmed has no statistics (UI10).
fn counted_or_checking(confirmation: Confirmation) -> bool {
    counted(confirmation) || confirmation == Confirmation::Checking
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
/// player fielded, as ranked by the session; a row holds the owner's
/// swatch, the kind's shape and name, a bar divided by pack, and the number.
/// Up and Down move between rows, Left and Right between a row's segments;
/// the list shows `shown` rows and scrolls. The hovered or focused segment
/// reads "Pack k: N" under the chart.
fn damage_chart(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    rows: &[DamageRow],
    shown: usize,
    cursor: &mut ChartCursor,
) -> Response {
    let width = ui.available_width();
    let height = CHART_ROW_POINTS * shown as f32;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Group, true, text(&DAMAGE)));
    crate::base::focus::scroll_into_view(&response);
    cursor.row = cursor.row.min(rows.len().saturating_sub(1));
    if response.has_focus() {
        chart_keys(ui, &response, rows, cursor);
    }
    if response.hovered() {
        chart_wheel(ui, rows.len(), shown, cursor);
    }
    keep_in_view(cursor, shown);

    let fractions = bar_fractions(rows);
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
        if let Some(team) = team {
            crate::base::pieces::paint_swatch(
                &painter,
                swatch,
                team,
                &(parts.looks.pattern)(
                    team.pattern,
                    parts.weight,
                    swatch.width() / 2.0 * ui.ctx().pixels_per_point(),
                ),
            );
        }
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
        for (segment, (start, span)) in segments(row, length).into_iter().enumerate() {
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
            raw_sum(row.total()),
            font(&TextStyle::Body),
            colour(COLOURS.text),
        );
    }
    let caption = hovered
        .or_else(|| {
            (response.has_focus() && crate::base::focus::ring_shown(ui.ctx()))
                .then_some((cursor.row, cursor.segment))
        })
        .and_then(|(index, segment)| rows.get(index).and_then(|row| pack_words(row, segment)));
    ui.label(
        RichText::new(caption.unwrap_or_default())
            .small()
            .color(colour(COLOURS.muted_text)),
    );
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
    painter.rect_stroke(
        rect,
        0,
        Stroke::new(OUTLINE_POINTS, colour(COLOURS.text)),
        StrokeKind::Inside,
    );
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

//! The Game over screen (SPECS.md section 10.8).
//!
//! No match top bar (section 10.1, Q194): at the top centre the banner and
//! a line for each other player who asked for a rematch; "Match over", the headline and the reason; a warning line naming
//! the rounds that did not count; then the table of rounds, the best packs
//! of the match and the match statistics (UI11) in panels that scroll; and a
//! fixed row of buttons at the bottom: Rematch, Save match file, Settings,
//! Main menu. A replay shows one button: "Back to replays" for a replay
//! started from the Replays screen, otherwise Main menu (section 13.3). The
//! screen never
//! says that the match was verified (A94).

use egui::accesskit::Role;
use egui::{
    Align, Align2, Color32, EventFilter, Id, Key, Layout, Modifiers, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, UiBuilder, Vec2, WidgetInfo,
};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use session::Command;
use session::view::{
    BoardOutcome, GameOverView, MatchView, OutHow, PhaseView, Place, PlayMode,
    PlayerRoundStatistics, PlayerView, RoundBoards, RoundStatistics, RoundSummary,
};
use settings::Action;
use sim::{MatchState, PackId, RoundOutcome, Slot, TeamId, UnitId, UnitKind};

use super::draft_ban::top_centre_lines;
use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    Looks, NAME, NUMBER, SWATCH_POINTS, YOU, alert_words, copy_of, fill, is_free_for_all,
    is_larger, kind_name, match_entry, match_name, pack_name, paint_kind_icon, paint_swatch,
    raw_sum, team_colour, team_swatch, thousands, warning_sign,
};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, HEADING_POINTS,
    ITEM_SPACING_POINTS, OUTLINE_POINTS, PANEL_MARGIN_POINTS, colour, font, panel_frame,
};
use crate::frame::AppRequest;

#[cfg(test)]
mod tests;

/// What the screen keeps from one frame to the next: where the keys are in
/// each chart, the player chosen for "Damage by unit kind", and whether
/// Settings was opened from here.
#[derive(Debug, Default)]
pub struct State {
    /// The round (an index into the statistics) the keys are on, in the
    /// three charts: army value, tech share, damage by unit kind.
    charts: [usize; 3],
    /// The chooser of "Damage by unit kind"; `None` until it is put on the
    /// local player, where it starts (UI11).
    chooser: Option<Group>,
    /// The button that opened Settings or the Feedback screen from here:
    /// focus goes back to it when the screen comes back on top (W6).
    back_from: Option<Button>,
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// Section 10.8: the heading.
    pub(crate) const HEADING: TextEntry = entry("game_over.heading", "Match over");

    /// Section 10.8: the headline when the local player's team won.
    pub(crate) const YOU_WIN: TextEntry = entry("game_over.you_win", "You win");

    /// Section 10.8: the headline when another team won.
    pub(crate) const WINS: TextEntry = entry("game_over.wins", "NAME wins the match");

    /// Section 10.8: the headline of a draw.
    pub(crate) const DRAW: TextEntry = entry("game_over.draw", "Draw");

    /// Section 10.8: the headline when the results could not be verified, as
    /// the debug tools show it (Q214).
    pub(crate) const NOT_VERIFIED: TextEntry = entry(
        "game_over.not_verified",
        "Match ended: results could not be verified",
    );

    /// Section 10.8: the same headline without the debug tools, which says
    /// nothing about verification (Q214).
    pub(crate) const NOT_COMPLETED: TextEntry = entry(
        "game_over.not_completed",
        "Match ended: it could not be completed",
    );

    /// Section 10.8: the reason, on life points.
    pub(crate) const REACHED_ZERO: TextEntry =
        entry("game_over.reached_zero", "NAME reached 0 LP in round N");

    /// Section 10.8: the reason, a surrender.
    pub(crate) const SURRENDERED: TextEntry = entry("game_over.surrendered", "NAME surrendered");

    /// Section 10.8: the reason, a forfeit for a lost connection.
    pub(crate) const DISCONNECTED: TextEntry = entry("game_over.disconnected", "NAME disconnected");

    /// Section 10.8: the reason, a forfeit for using up the waiting allowance.
    pub(crate) const OVERDUE: TextEntry = entry("game_over.overdue", "NAME ran out of waiting time");

    /// Section 10.8: the reason, a forfeit for leaving.
    pub(crate) const LEFT: TextEntry = entry("game_over.left", "NAME left the match");

    /// Section 10.8: the reason, a forfeit for a protocol error.
    pub(crate) const PROTOCOL_ERROR: TextEntry = entry(
        "game_over.protocol_error",
        "NAME was disconnected: protocol error",
    );

    /// Section 10.8: the reason, a forfeit for an invalid plan.
    pub(crate) const INVALID_PLAN: TextEntry = entry(
        "game_over.invalid_plan",
        "NAME sent a plan that breaks the rules",
    );

    /// Section 10.8: the reason when both players reached 0 LP.
    pub(crate) const BOTH_OUT: TextEntry =
        entry("game_over.both_out", "Both players reached 0 LP in round N");

    /// Section 10.8: the reason when both plans were invalid.
    pub(crate) const BOTH_INVALID: TextEntry = entry(
        "game_over.both_invalid",
        "Both players sent a plan that breaks the rules",
    );

    /// Section 10.8: the warning line naming one round that did not count.
    pub(crate) const DID_NOT_COUNT_ONE: TextEntry =
        entry("game_over.did_not_count_one", "Did not count: round N");

    /// Section 10.8: the warning line naming several rounds that did not count.
    pub(crate) const DID_NOT_COUNT_MANY: TextEntry =
        entry("game_over.did_not_count_many", "Did not count: rounds N");

    /// A round named in the warning line that was not verified.
    pub(crate) const ROUND_NOT_VERIFIED: TextEntry =
        entry("game_over.round_not_verified", "N (not verified)");

    /// A round named in the warning line that was not confirmed.
    pub(crate) const ROUND_NOT_CONFIRMED: TextEntry =
        entry("game_over.round_not_confirmed", "N (not confirmed)");

    /// The heading of the table of rounds (the mockup's).
    pub(crate) const ROUNDS: TextEntry = entry("game_over.rounds", "Rounds");

    /// The table's column of round numbers.
    pub(crate) const ROUND: TextEntry = entry("game_over.round", "Round");

    /// The table's column of winners.
    pub(crate) const WINNER: TextEntry = entry("game_over.winner", "Winner");

    /// A round that ended in a draw.
    pub(crate) const ROUND_DRAW: TextEntry = entry("game_over.round_draw", "Draw");

    /// A round whose time ran out (the words of section 10.7).
    pub(crate) const ROUND_TIMEOUT: TextEntry = entry("game_over.round_timeout", "Time ran out: draw");

    /// A round whose battle did not finish.
    pub(crate) const ROUND_NOT_FINISHED: TextEntry = entry("game_over.round_not_finished", "Not finished");

    /// A round in the table that did not count, without the debug tools
    /// (Q214).
    pub(crate) const STATUS_DID_NOT_COUNT: TextEntry =
        entry("game_over.status_did_not_count", "Did not count");

    /// A round in the table that was not verified, as the debug tools show it.
    pub(crate) const STATUS_NOT_VERIFIED: TextEntry = entry(
        "game_over.status_not_verified",
        "Did not count (not verified)",
    );

    /// A round in the table that was not confirmed, as the debug tools show it.
    pub(crate) const STATUS_NOT_CONFIRMED: TextEntry = entry(
        "game_over.status_not_confirmed",
        "Did not count (not confirmed)",
    );

    /// When no round reached a battle: the match ended in the ban phase or in
    /// the first build phase.
    pub(crate) const NO_ROUNDS: TextEntry = entry("game_over.no_rounds", "No round reached a battle.");

    /// Section 10.8: the heading of the best packs.
    pub(crate) const BEST_PACKS: TextEntry = entry("game_over.best_packs", "Best packs of the match");

    /// The best pack by damage dealt (the mockup's words).
    pub(crate) const MOST_DEALT: TextEntry = entry("game_over.most_dealt", "Most damage dealt");

    /// The best pack by damage soaked.
    pub(crate) const MOST_SOAKED: TextEntry = entry("game_over.most_soaked", "Most damage soaked");

    /// The best pack by kills.
    pub(crate) const MOST_KILLS: TextEntry = entry("game_over.most_kills", "Most kills");

    /// When no pack has a value for a measure.
    pub(crate) const NONE: TextEntry = entry("game_over.none", "None");

    /// UI11: the heading of the statistics (the mockup's).
    pub(crate) const STATISTICS: TextEntry = entry("game_over.statistics", "Match statistics");

    /// UI11: the first chart, also its name as a stop.
    pub(crate) const ARMY_VALUE: TextEntry = entry("game_over.army_value", "Army value");

    /// UI11: the second chart, also its name as a stop.
    pub(crate) const TECH_SHARE: TextEntry = entry("game_over.tech_share", "Tech share");

    /// A tech share.
    pub(crate) const PERCENT: TextEntry = entry("game_over.percent", "N%");

    /// UI11: the third chart, also its name as a stop.
    pub(crate) const DAMAGE_BY_KIND: TextEntry = entry("game_over.damage_by_kind", "Damage by unit kind");

    /// Beside the third chart's heading (the mockup's).
    pub(crate) const BY_ROUND: TextEntry = entry("game_over.by_round", "by round");

    /// UI11: the start of the values of the focused or hovered round.
    pub(crate) const CAPTION_ROUND: TextEntry = entry("game_over.caption_round", "Round N:");

    /// UI11: one value of the focused or hovered round.
    pub(crate) const CAPTION_VALUE: TextEntry = entry("game_over.caption_value", "NAME N");

    /// UI11: the values of a round that did not count: a gap.
    pub(crate) const CAPTION_GAP: TextEntry = entry("game_over.caption_gap", "did not count");

    /// Section 10.8: the rematch banner.
    pub(crate) const WANTS_REMATCH: TextEntry = entry("game_over.wants_rematch", "NAME wants a rematch");

    /// Section 10.8: Rematch.
    pub(crate) const REMATCH: TextEntry = entry("game_over.rematch", "Rematch");

    /// Rematch once asked for: takes the request back (R7.16).
    pub(crate) const CANCEL_REMATCH: TextEntry = entry("game_over.cancel_rematch", "Cancel rematch");

    /// Section 10.8: Save match file.
    pub(crate) const SAVE: TextEntry = entry("game_over.save", "Save match file");

    /// Section 10.8: the kept file's name, never its path.
    pub(crate) const SAVED_AS: TextEntry = entry("game_over.saved_as", "Saved as FILE");

    /// Section 10.8: Send feedback (section 10.14).
    pub(crate) const SEND_FEEDBACK: TextEntry = entry("game_over.send_feedback", "Send feedback");

    /// Section 10.8: Settings.
    pub(crate) const SETTINGS: TextEntry = entry("game_over.settings", "Settings");

    /// Section 10.8: Main menu.
    pub const MAIN_MENU: TextEntry = entry("game_over.main_menu", "Main menu");
    /// Section 13.3: the one button of a replay started from the Replays
    /// screen.
    pub const BACK_TO_REPLAYS: TextEntry = entry("game_over.back_to_replays", "Back to replays");

    /// Section 16.8: the reason of a free-for-all decided on points (R16.3;
    /// the mockup).
    pub const REACHED_POINTS: TextEntry = entry(
        "game_over.reached_points",
        "NAME reached POINTS points in round N",
    );

    /// Section 16.8: the heading of the placings table (R16.11).
    pub const PLACINGS: TextEntry = entry("game_over.placings", "Placings");

    /// The placings table's columns (the mockup): the place.
    pub const PLACE: TextEntry = entry("game_over.place", "Place");

    /// The placings table's column of players.
    pub const PLAYER: TextEntry = entry("game_over.player", "Player");

    /// The placings table's column of how each player finished.
    pub const HOW: TextEntry = entry("game_over.how", "How");

    /// The placings table's column of life points at the end.
    pub const LP_AT_END: TextEntry = entry("game_over.lp_at_end", "LP at the end");

    /// The placings table's column of points, in a free-for-all.
    pub const POINTS: TextEntry = entry("game_over.points", "Points");

    /// The placings table: how the winner finished.
    pub const HOW_WINNER: TextEntry = entry("game_over.how.winner", "winner");

    /// The placings table: how a player went out (R16.11), on life points.
    pub const HOW_LP: TextEntry = entry("game_over.how.lp", "0 LP in round N");

    /// The placings table: a player who surrendered.
    pub const HOW_SURRENDERED: TextEntry =
        entry("game_over.how.surrendered", "surrendered in round N");

    /// The placings table: a player who forfeited.
    pub const HOW_FORFEITED: TextEntry = entry("game_over.how.forfeited", "forfeited in round N");

    /// Section 16.8: a round robin's Rounds panel, the column of a board.
    pub const BOARD_WINNER: TextEntry = entry("game_over.board_winner", "Board N winner");
}

/// The placeholder of the kept file's name.
const FILE: &str = "FILE";

// ---------------------------------------------------------------------------
// What the screen says, worked out from the view.
// ---------------------------------------------------------------------------

/// The player of a team: in the first milestone a team has one player.
fn team_player<'v>(in_match: &'v MatchView<'v>, team: TeamId) -> Option<&'v PlayerView<'v>> {
    in_match.players.iter().find(|player| player.team == team)
}

/// Section 10.8: the headline's words, the player whose swatch goes with
/// them, and whether it carries the warning icon: "You win", "NAME wins the
/// match", "Draw", or "Match ended: it could not be completed" ("Match
/// ended: results could not be verified" with the debug tools on, Q214). A
/// replay is seen from no one's side, so it always names the winner.
pub(crate) fn headline(
    in_match: &MatchView<'_>,
    over: &GameOverView<'_>,
    debug_tools: bool,
) -> (String, Option<Slot>, bool) {
    let entry = if debug_tools {
        &NOT_VERIFIED
    } else {
        &NOT_COMPLETED
    };
    let not_verified = (text(entry).to_string(), None, true);
    match over.end.outcome {
        MatchOutcome::Won => {
            let Some(winner) = over
                .end
                .winner_team
                .and_then(|team| team_player(in_match, team))
            else {
                return not_verified;
            };
            let local_team = in_match
                .players
                .iter()
                .find(|player| player.slot == in_match.local_slot)
                .map(|player| player.team);
            if in_match.mode != PlayMode::Replay && local_team == Some(winner.team) {
                (text(&YOU_WIN).to_string(), None, false)
            } else {
                (
                    fill(&WINS, &[(NAME, &match_name(in_match, winner.slot))]),
                    Some(winner.slot),
                    false,
                )
            }
        }
        MatchOutcome::Draw => (text(&DRAW).to_string(), None, false),
        MatchOutcome::NotVerified | MatchOutcome::NotFinished => not_verified,
    }
}

/// Section 10.8: the reason line, and the player it names; `None` when the
/// results could not be verified (no reason is recorded).
pub(crate) fn reason(
    in_match: &MatchView<'_>,
    over: &GameOverView<'_>,
) -> Option<(String, Option<Slot>)> {
    let end = &over.end;
    let round = end.round.to_string();
    let named = |entry: &TextEntry, slot: Slot| {
        let mut values = vec![(NAME, match_name(in_match, slot))];
        values.push((NUMBER, round.clone()));
        let values: Vec<(&str, &str)> = values.iter().map(|(k, v)| (*k, v.as_str())).collect();
        Some((fill(entry, &values), Some(slot)))
    };
    match end.reason {
        FileEndReason::None => None,
        // R16.3: a free-for-all decided on points has the reason `lp`, "the
        // round's score decided it": the winner reached 3,000 points.
        FileEndReason::LifePoints if is_free_for_all(in_match) => {
            let winner = end
                .winner_team
                .and_then(|team| team_player(in_match, team))?;
            let points = thousands(i64::from(in_match.state.rules.points_to_win));
            Some((
                fill(
                    &REACHED_POINTS,
                    &[
                        (NAME, &match_name(in_match, winner.slot)),
                        ("POINTS", &points),
                        (NUMBER, &round),
                    ],
                ),
                Some(winner.slot),
            ))
        }
        // A round robin's placings say who went out on LP, and when.
        FileEndReason::LifePoints if is_larger(in_match) => None,
        FileEndReason::LifePoints => {
            // The player out on life points is the one not on the winning
            // team; the file names no one for this reason.
            let loser = in_match
                .players
                .iter()
                .find(|player| Some(player.team) != end.winner_team)?;
            named(&REACHED_ZERO, loser.slot)
        }
        FileEndReason::Surrender => named(&SURRENDERED, end.out_slot?),
        FileEndReason::Forfeit => {
            let entry = match end.out_reason {
                OutReason::Left => &LEFT,
                OutReason::ConnectionLost => &DISCONNECTED,
                OutReason::Overdue => &OVERDUE,
                OutReason::ProtocolError => &PROTOCOL_ERROR,
                OutReason::InvalidPlan => &INVALID_PLAN,
                OutReason::None => return None,
            };
            named(entry, end.out_slot?)
        }
        FileEndReason::BothOut => Some((fill(&BOTH_OUT, &[(NUMBER, &round)]), None)),
        FileEndReason::BothInvalid => Some((text(&BOTH_INVALID).to_string(), None)),
    }
}

/// Section 10.8: the warning line naming the rounds that were not verified
/// or not confirmed; `None` when every round counted, so the screen says
/// nothing about it (A94). Without the debug tools it names the rounds
/// alone; with them, each with its verification words (Q214).
pub(crate) fn did_not_count(rounds: &[RoundSummary], debug_tools: bool) -> Option<String> {
    let items: Vec<String> = rounds
        .iter()
        .filter_map(|summary| {
            let entry = match summary.status {
                AttemptStatus::NotVerified => &ROUND_NOT_VERIFIED,
                AttemptStatus::NotConfirmed => &ROUND_NOT_CONFIRMED,
                AttemptStatus::Verified | AttemptStatus::NotFinished => return None,
            };
            let number = summary.round.to_string();
            Some(if debug_tools {
                fill(entry, &[(NUMBER, &number)])
            } else {
                number
            })
        })
        .collect();
    let entry = match items.len() {
        0 => return None,
        1 => &DID_NOT_COUNT_ONE,
        _ => &DID_NOT_COUNT_MANY,
    };
    Some(fill(entry, &[(NUMBER, &items.join(", "))]))
}

/// Section 10.8: a round's winner in the table, and the player whose swatch
/// goes with it.
pub(crate) fn round_winner(
    in_match: &MatchView<'_>,
    summary: &RoundSummary,
) -> (String, Option<Slot>) {
    match summary.outcome {
        Some(RoundOutcome::Win) => {
            match summary
                .winner_team
                .and_then(|team| team_player(in_match, team))
            {
                Some(player) => (match_name(in_match, player.slot), Some(player.slot)),
                None => (text(&ROUND_DRAW).to_string(), None),
            }
        }
        Some(RoundOutcome::Draw) => (text(&ROUND_DRAW).to_string(), None),
        Some(RoundOutcome::Timeout) => (text(&ROUND_TIMEOUT).to_string(), None),
        None => (text(&ROUND_NOT_FINISHED).to_string(), None),
    }
}

/// The table's words for a round that did not count, "Did not count", with
/// the debug tools on followed by why in brackets (Q214); nothing for the
/// others.
pub(crate) fn round_status(summary: &RoundSummary, debug_tools: bool) -> Option<&'static str> {
    let entry = match summary.status {
        AttemptStatus::NotVerified if debug_tools => &STATUS_NOT_VERIFIED,
        AttemptStatus::NotConfirmed if debug_tools => &STATUS_NOT_CONFIRMED,
        AttemptStatus::NotVerified | AttemptStatus::NotConfirmed => &STATUS_DID_NOT_COUNT,
        AttemptStatus::Verified | AttemptStatus::NotFinished => return None,
    };
    Some(text(entry))
}

/// Section 16.8: how a player finished, in the placings table: "winner",
/// "0 LP in round n", "surrendered in round n", "forfeited in round n", or
/// nothing for a player still in at the end who did not win.
pub fn placing_how(in_match: &MatchView<'_>, over: &GameOverView<'_>, slot: Slot) -> String {
    let player = in_match.players.iter().find(|player| player.slot == slot);
    if let Some(out) = player.and_then(|player| player.went_out) {
        let entry = match out.how {
            OutHow::LifePoints => &HOW_LP,
            OutHow::Surrender => &HOW_SURRENDERED,
            OutHow::Forfeit(_) => &HOW_FORFEITED,
        };
        return fill(entry, &[(NUMBER, &out.round.to_string())]);
    }
    let won = over.end.outcome == MatchOutcome::Won
        && player.is_some_and(|player| Some(player.team) == over.end.winner_team);
    if won {
        text(&HOW_WINNER).to_string()
    } else {
        String::new()
    }
}

/// Section 16.8: a board's winner in a round robin's Rounds panel, and the
/// player whose swatch goes with it: the winner's name, "copy of NAME" when
/// the copy won, or "Draw".
pub fn board_winner(in_match: &MatchView<'_>, board: &BoardOutcome) -> (String, Option<Slot>) {
    let pair = &board.pair;
    match board.outcome {
        Some(RoundOutcome::Win) => {
            let winner = board.winner_team.and_then(|team| {
                [pair.seat0, pair.seat1]
                    .into_iter()
                    .find(|slot| team_player(in_match, team).is_some_and(|p| p.slot == *slot))
            });
            match winner {
                Some(slot) if pair.copy && slot == pair.seat1 => {
                    (copy_of(in_match, slot), Some(slot))
                }
                Some(slot) => (match_name(in_match, slot), Some(slot)),
                None => (text(&ROUND_DRAW).to_string(), None),
            }
        }
        Some(RoundOutcome::Draw | RoundOutcome::Timeout) => (text(&ROUND_DRAW).to_string(), None),
        None => (text(&ROUND_NOT_FINISHED).to_string(), None),
    }
}

/// What a best pack is best at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Measure {
    /// Damage dealt over the match.
    Dealt,
    /// Damage soaked over the match.
    Soaked,
    /// Kills over the match.
    Kills,
}

/// One best pack of the match.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Best {
    /// The pack.
    pub pack: PackId,
    /// Its kind, from its owner's placed packs.
    pub kind: Option<UnitKind>,
    /// Its owner, from its ID (R6.20).
    pub owner: Slot,
    /// The value, as shown: damage rounded down to whole points.
    pub value: String,
}

/// Section 10.8: the best pack of the match by `measure`, from the match
/// totals (R8.16). A tie goes to the lower pack ID; a pack with nothing to
/// show is never best.
pub(crate) fn best_pack(state: &MatchState, measure: Measure) -> Option<Best> {
    let value = |totals: &sim::StatTotals| match measure {
        Measure::Dealt => totals.damage_dealt,
        Measure::Soaked => totals.damage_soaked,
        Measure::Kills => i64::from(totals.kills),
    };
    let best = state
        .pack_totals
        .iter()
        .filter(|pack| value(&pack.whole_match) > 0)
        .min_by_key(|pack| (std::cmp::Reverse(value(&pack.whole_match)), pack.pack))?;
    let owner = UnitId(best.pack.0).owner();
    let kind = state
        .players
        .iter()
        .find(|player| player.slot == owner)
        .and_then(|player| {
            player
                .packs
                .iter()
                .find(|placed| placed.first_unit_id.0 == best.pack.0)
        })
        .map(|placed| placed.kind);
    let amount = value(&best.whole_match);
    Some(Best {
        pack: best.pack,
        kind,
        owner,
        value: match measure {
            Measure::Kills => thousands(amount),
            Measure::Dealt | Measure::Soaked => raw_sum(amount),
        },
    })
}

/// The two line charts of UI11.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Line {
    /// "Army value".
    Army,
    /// "Tech share".
    Tech,
}

impl Line {
    fn name(self) -> &'static str {
        match self {
            Line::Army => text(&ARMY_VALUE),
            Line::Tech => text(&TECH_SHARE),
        }
    }

    /// The chart's value of one player in one round.
    fn value(self, point: &PlayerRoundStatistics) -> u64 {
        match self {
            Line::Army => u64::from(point.army_value),
            Line::Tech => u64::from(tech_share(point)),
        }
    }

    /// A value as the chart writes it.
    fn words(self, value: u64) -> String {
        match self {
            Line::Army => thousands(value as i64),
            Line::Tech => fill(&PERCENT, &[(NUMBER, &value.to_string())]),
        }
    }
}

/// UI11: the tech share in whole percent, rounded to the nearest (a half
/// up): the gold spent on techs as a share of that gold plus the army value.
/// 0 when both are 0.
pub(crate) fn tech_share(point: &PlayerRoundStatistics) -> u32 {
    let techs = u64::from(point.tech_gold);
    let whole = techs + u64::from(point.army_value);
    if whole == 0 {
        return 0;
    }
    ((200 * techs + whole) / (2 * whole)) as u32
}

/// The top of a chart's scale and the step between its lines: three steps of
/// 1, 2 or 5 times a power of ten (at least 100) for the army value; steps
/// of 20% for the tech share, up to 100%.
pub(crate) fn axis(line: Line, largest: u64) -> (u64, u64) {
    match line {
        Line::Army => {
            let rough = largest.div_ceil(3).max(100);
            let mut power = 1;
            while power * 10 <= rough {
                power *= 10;
            }
            let step = [1, 2, 5, 10]
                .into_iter()
                .map(|factor| factor * power)
                .find(|step| *step >= rough)
                .unwrap_or(10 * power);
            (3 * step, step)
        }
        Line::Tech => (largest.div_ceil(20).clamp(1, 5) * 20, 20),
    }
}

/// Whether a round counted: a round that did not count has no statistics
/// and shows as a gap in every chart (UI11).
fn counted(round: &RoundStatistics) -> bool {
    round.damage.is_some()
}

/// UI11: the values of round `index` of a line chart, as text: "Round 3:
/// Kestrel 1,500 · Halcyon 1,200", or "Round 3: did not count".
pub(crate) fn line_caption(
    in_match: &MatchView<'_>,
    line: Line,
    statistics: &[RoundStatistics],
    index: usize,
) -> String {
    let Some(round) = statistics.get(index) else {
        return String::new();
    };
    let start = fill(&CAPTION_ROUND, &[(NUMBER, &round.round.to_string())]);
    if !counted(round) {
        return format!("{start} {}", text(&CAPTION_GAP));
    }
    let values: Vec<String> = in_match
        .players
        .iter()
        .filter_map(|player| {
            let point = round
                .players
                .iter()
                .find(|point| point.slot == player.slot)?;
            Some(fill(
                &CAPTION_VALUE,
                &[
                    (NAME, &match_name(in_match, player.slot)),
                    (NUMBER, &line.words(line.value(point))),
                ],
            ))
        })
        .collect();
    format!("{start} {}", values.join(" · "))
}

/// UI11: the kinds the player in `slot` fielded, in the order of section
/// 12.1: every kind of a pack they placed, and every kind with damage in
/// some round.
pub(crate) fn kinds_fielded(
    state: &MatchState,
    slot: Slot,
    statistics: &[RoundStatistics],
) -> Vec<UnitKind> {
    let placed = |kind: UnitKind| {
        state
            .players
            .iter()
            .filter(|player| player.slot == slot)
            .any(|player| player.packs.iter().any(|pack| pack.kind == kind))
    };
    let dealt = |kind: UnitKind| {
        statistics.iter().any(|round| {
            round
                .damage
                .as_ref()
                .is_some_and(|rows| rows.iter().any(|row| row.owner == slot && row.kind == kind))
        })
    };
    UnitKind::ALL
        .into_iter()
        .filter(|kind| placed(*kind) || dealt(*kind))
        .collect()
}

/// UI11: the damage the kind of the player in `slot` dealt in a round, a raw
/// `Fx` sum; `None` for a round that did not count.
pub(crate) fn kind_damage(round: &RoundStatistics, slot: Slot, kind: UnitKind) -> Option<i64> {
    let rows = round.damage.as_ref()?;
    Some(
        rows.iter()
            .filter(|row| row.owner == slot && row.kind == kind)
            .map(session::view::DamageRow::total)
            .sum(),
    )
}

/// UI11: the values of round `index` of "Damage by unit kind", as text:
/// "Round 3: Striker 1,200 · Sentinel 450", or "Round 3: did not count".
pub(crate) fn damage_caption(
    slot: Slot,
    kinds: &[UnitKind],
    statistics: &[RoundStatistics],
    index: usize,
) -> String {
    let Some(round) = statistics.get(index) else {
        return String::new();
    };
    let start = fill(&CAPTION_ROUND, &[(NUMBER, &round.round.to_string())]);
    if !counted(round) {
        return format!("{start} {}", text(&CAPTION_GAP));
    }
    let values: Vec<String> = kinds
        .iter()
        .map(|kind| {
            fill(
                &CAPTION_VALUE,
                &[
                    (NAME, kind_name(*kind)),
                    (
                        NUMBER,
                        &raw_sum(kind_damage(round, slot, *kind).unwrap_or(0)),
                    ),
                ],
            )
        })
        .collect();
    format!("{start} {}", values.join(" · "))
}

/// Whether the local player asked for a rematch.
fn local_wants(in_match: &MatchView<'_>) -> bool {
    in_match
        .players
        .iter()
        .any(|player| player.slot == in_match.local_slot && player.wants_rematch)
}

/// Section 10.8: the banner "NAME wants a rematch", once for each other
/// player who asked and is still here.
pub(crate) fn rematch_banners(in_match: &MatchView<'_>) -> Vec<String> {
    in_match
        .players
        .iter()
        .filter(|player| player.slot != in_match.local_slot)
        .filter(|player| player.wants_rematch && !player.gone)
        .map(|player| {
            fill(
                &WANTS_REMATCH,
                &[(NAME, &match_name(in_match, player.slot))],
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// The height of a line chart, without its caption.
const LINE_CHART_POINTS: f32 = 150.0;
/// The room at the left of a line chart for the values of its scale.
const SCALE_POINTS: f32 = 52.0;
/// The room under a chart for the round numbers.
const ROUND_LABELS_POINTS: f32 = 18.0;
/// The tallest row of "Damage by unit kind".
const GRID_ROW_POINTS: f32 = 28.0;
/// The shortest row of "Damage by unit kind", when many kinds must fit.
const GRID_ROW_MIN_POINTS: f32 = 16.0;
/// The column of kind names of "Damage by unit kind".
const GRID_NAMES_POINTS: f32 = 124.0;
/// The widest button of the bottom row.
const BUTTON_POINTS: f32 = 240.0;
/// Where the window is at least this wide, the three panels stand side by
/// side, as in the mockup.
const THREE_COLUMNS_POINTS: f32 = 1180.0;
/// Where the screen of a round robin is at least this wide, its Rounds
/// panel, a column per board, and the damage by unit kind stand side by
/// side (the mockup).
const ROUND_ROBIN_ROUNDS_BESIDE_POINTS: f32 = 1600.0;
/// Where it is at least this wide, the rounds and the best packs stand side
/// by side above the statistics.
const TWO_COLUMNS_POINTS: f32 = 600.0;

/// The buttons of the bottom row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Button {
    Rematch,
    Save,
    Feedback,
    Settings,
    MainMenu,
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let view = context.input.view;
    let Place::Match(in_match) = &view.place else {
        return;
    };
    let PhaseView::GameOver(over) = &in_match.phase else {
        return;
    };
    let replay = in_match.mode == PlayMode::Replay;
    let wants = local_wants(in_match);
    let can_rematch = over.rematch_available && !replay;
    let buttons: &[Button] = if replay {
        &[Button::MainMenu]
    } else {
        &[
            Button::Rematch,
            Button::Save,
            Button::Feedback,
            Button::Settings,
            Button::MainMenu,
        ]
    };
    let mut pressed = Vec::new();
    // `gameover.rematch` sends the request; taking it back is the button's.
    if can_rematch && !wants && context.input.actions.contains(&Action::GameoverRematch) {
        pressed.push(Button::Rematch);
    }
    if focus::take_escape(context.egui) {
        pressed.push(Button::MainMenu);
    }
    // Focus starts on the first control, where the router put it (section
    // 10.1, Q198); back from Settings or the Feedback screen it returns to
    // the button that opened it (W6).
    let back_from = std::mem::take(&mut state.back_from).filter(|_| context.opened);
    let focus_on = if let Some(button) = back_from.filter(|button| buttons.contains(button)) {
        focus::start_on_nothing(context.egui);
        Some(button)
    } else {
        None
    };

    let parts = Parts {
        in_match,
        looks: context.looks,
        weight: context.input.settings.interface.team_patterns,
        debug_tools: context.input.app.debug_tools,
    };
    let kept = context.input.app.kept_match_file.filter(|_| !replay);
    let ui = &mut *context.ui;
    // Section 10.8 (Q194): no match top bar; the banner and "NAME wants a
    // rematch" at the top centre, where the banner goes.
    top_centre_lines(
        ui,
        in_match,
        view.online.banner.as_ref(),
        &view.online.waiting_for,
        &rematch_banners(in_match),
    );
    let whole = ui.available_rect_before_wrap();
    let line_height = ui.text_style_height(&TextStyle::Body);
    let words_of = |button: Button| match button {
        Button::Rematch if wants => text(&CANCEL_REMATCH),
        Button::Rematch => text(&REMATCH),
        Button::Save => text(&SAVE),
        Button::Feedback => text(&SEND_FEEDBACK),
        Button::Settings => text(&SETTINGS),
        // Section 13.3: a replay started from the Replays screen returns
        // there.
        Button::MainMenu if replay && context.input.app.replays.from_list => text(&BACK_TO_REPLAYS),
        Button::MainMenu => text(&MAIN_MENU),
    };
    // The buttons share the row; where their words do not fit side by side
    // (a narrow window at a large interface scale) they wrap onto a second
    // row, and the footer grows to hold it (section 10.13).
    let room = whole.width() - 2.0 * PANEL_MARGIN_POINTS;
    let count = buttons.len() as f32;
    // Whole points, so that buttons that just fill the row are not pushed
    // onto a second one by rounding.
    let width = ((room - ITEM_SPACING_POINTS * (count - 1.0)) / count)
        .min(BUTTON_POINTS)
        .floor();
    let needed: f32 = buttons
        .iter()
        .map(|button| crate::base::controls::button_width(ui, words_of(*button)).max(width))
        .sum::<f32>()
        + ITEM_SPACING_POINTS * (count - 1.0);
    let rows = if needed.ceil() > room.floor() {
        2.0
    } else {
        1.0
    };
    let footer_height = rows * CONTROL_HEIGHT_POINTS
        + (rows - 1.0) * ui.spacing().item_spacing.y
        + 2.0 * ITEM_SPACING_POINTS
        + if kept.is_some() {
            line_height + ITEM_SPACING_POINTS
        } else {
            0.0
        };
    let split = (whole.bottom() - footer_height).max(whole.top());
    let content = Rect::from_min_max(whole.min, Pos2::new(whole.right(), split));
    let footer = Rect::from_min_max(Pos2::new(whole.left(), split), whole.max);
    // Section 10.8 (vs-8): the panels keep the outer margin the footer and
    // the other screens have, as the mockup draws them.
    let inset = content.shrink2(Vec2::new(PANEL_MARGIN_POINTS, 0.0));
    ui.scope_builder(UiBuilder::new().max_rect(inset), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("game_over_contents")
            .auto_shrink([false, false])
            .max_height(content.height())
            .show(ui, |ui| {
                contents(ui, parts, over, state, content.height());
            });
    });
    ui.painter().rect_filled(footer, 0, colour(COLOURS.panel));
    let inner = footer.shrink2(Vec2::new(PANEL_MARGIN_POINTS, ITEM_SPACING_POINTS));
    let saved_height = if kept.is_some() {
        line_height + ITEM_SPACING_POINTS
    } else {
        0.0
    };
    let buttons_rect = Rect::from_min_max(
        Pos2::new(
            inner.left(),
            (inner.top() + saved_height).min(inner.bottom()),
        ),
        inner.max,
    );
    // Section 10.8 (A155): the buttons are added before the "Saved as" line
    // above them, so their ids do not change when it appears and Save match
    // file keeps focus after it is pressed.
    ui.scope_builder(UiBuilder::new().max_rect(buttons_rect), |ui| {
        ui.horizontal_wrapped(|ui| {
            for button in buttons {
                let words = words_of(*button);
                let enabled = *button != Button::Rematch || can_rematch;
                let response = ui.add_enabled(
                    enabled,
                    egui::Button::new(words).min_size(Vec2::new(width, CONTROL_HEIGHT_POINTS)),
                );
                if focus_on == Some(*button) {
                    response.request_focus();
                }
                if response.clicked() {
                    pressed.push(*button);
                }
            }
        });
    });
    if let Some(file) = kept {
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.label(fill(&SAVED_AS, &[(FILE, file)]));
        });
    }

    let mut asked_rematch = false;
    let mut left = false;
    for button in pressed {
        match button {
            Button::Rematch if can_rematch && !asked_rematch => {
                asked_rematch = true;
                context.out.commands.push(Command::SetRematch(!wants));
            }
            Button::Rematch => {}
            Button::Save => context.out.requests.push(AppRequest::KeepMatchFile),
            Button::Feedback => {
                state.back_from = Some(Button::Feedback);
                context.open(Screen::Feedback);
            }
            Button::Settings => {
                state.back_from = Some(Button::Settings);
                context.open(Screen::Settings);
            }
            Button::MainMenu if !left => {
                left = true;
                context.out.commands.push(Command::Leave);
            }
            Button::MainMenu => {}
        }
    }
}

/// What the panels need from the context.
#[derive(Clone, Copy)]
struct Parts<'c, 'v> {
    in_match: &'c MatchView<'v>,
    looks: Looks,
    weight: settings::TeamPatterns,
    /// Whether the debug tools are on, which show the verification words
    /// (section 10.1, Q214).
    debug_tools: bool,
}

impl Parts<'_, '_> {
    /// A player's team colour.
    fn team_colour(&self, slot: Slot) -> Color32 {
        team_colour(&self.looks, self.in_match, slot)
    }

    /// A player's swatch and name.
    fn player(&self, ui: &mut Ui, slot: Slot, words: RichText) {
        ui.horizontal(|ui| {
            team_swatch(
                ui,
                &self.looks,
                match_entry(self.in_match, slot),
                self.weight,
            );
            ui.label(words);
        });
    }
}

/// Everything above the buttons: the heading, the headline, the reason, the
/// warning line, and the three panels.
fn contents(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    over: &GameOverView<'_>,
    state: &mut State,
    room: f32,
) {
    let in_match = parts.in_match;
    ui.add_space(ITEM_SPACING_POINTS);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(text(&HEADING))
                .size(HEADING_POINTS)
                .color(colour(COLOURS.muted_text)),
        );
    });
    let (words, winner, alert) = headline(in_match, over, parts.debug_tools);
    let style = RichText::new(words).size(HEADING_POINTS * 1.5).strong();
    centred_line(ui, parts, winner, alert, style);
    if let Some((words, slot)) = reason(in_match, over) {
        centred_line(ui, parts, slot, false, RichText::new(words));
    }
    if let Some(words) = did_not_count(over.rounds, parts.debug_tools) {
        centred_line(
            ui,
            parts,
            None,
            true,
            RichText::new(words).color(colour(COLOURS.warning)),
        );
    }
    ui.add_space(ITEM_SPACING_POINTS * 2.0);

    if is_larger(in_match) {
        larger_contents(ui, parts, over, state, room);
        ui.add_space(ITEM_SPACING_POINTS);
        return;
    }
    if over.rounds.is_empty() && over.statistics.is_empty() {
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(text(&NO_ROUNDS)).color(colour(COLOURS.muted_text)));
        });
        return;
    }
    let width = ui.available_width();
    let gap = ITEM_SPACING_POINTS * 2.0;
    if width >= THREE_COLUMNS_POINTS {
        ui.horizontal_top(|ui| {
            panel(ui, 240.0, |ui| rounds_table(ui, parts, over.rounds));
            panel(ui, 320.0, |ui| best_packs(ui, parts));
            let rest = ui.available_width();
            panel(ui, rest, |ui| statistics(ui, parts, over, state, room));
        });
    } else if width >= TWO_COLUMNS_POINTS {
        let half = (width - gap) / 2.0;
        ui.horizontal_top(|ui| {
            panel(ui, half, |ui| rounds_table(ui, parts, over.rounds));
            panel(ui, half, |ui| best_packs(ui, parts));
        });
        ui.add_space(gap);
        panel(ui, width, |ui| statistics(ui, parts, over, state, room));
    } else {
        panel(ui, width, |ui| rounds_table(ui, parts, over.rounds));
        ui.add_space(gap);
        panel(ui, width, |ui| best_packs(ui, parts));
        ui.add_space(gap);
        panel(ui, width, |ui| statistics(ui, parts, over, state, room));
    }
    ui.add_space(ITEM_SPACING_POINTS);
}

/// Section 16.8 (Q279, Q284, Q286): the panels of a match of more than two
/// players: at the top the placings table with the best packs beside it,
/// the match statistics' army value and tech share below them, and below
/// those, reached by scrolling, the Rounds panel and the damage by unit
/// kind.
fn larger_contents(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    over: &GameOverView<'_>,
    state: &mut State,
    room: f32,
) {
    let width = ui.available_width();
    let gap = ITEM_SPACING_POINTS * 2.0;
    // The placings and the best packs side by side only where both fit, as
    // the three panels of a duel do; a round robin's Rounds panel, a column
    // per board, needs more room still.
    let side_by_side = width >= THREE_COLUMNS_POINTS;
    let bottom_side_by_side = if parts.in_match.round_robin.is_some() {
        width >= ROUND_ROBIN_ROUNDS_BESIDE_POINTS
    } else {
        side_by_side
    };
    let wide = ((width - gap) * 0.55).floor();
    if side_by_side {
        ui.horizontal_top(|ui| {
            panel(ui, wide, |ui| placings_table(ui, parts, over));
            let rest = ui.available_width();
            panel(ui, rest, |ui| best_packs(ui, parts));
        });
    } else {
        panel(ui, width, |ui| placings_table(ui, parts, over));
        ui.add_space(gap);
        panel(ui, width, |ui| best_packs(ui, parts));
    }
    if over.rounds.is_empty() && over.statistics.is_empty() {
        return;
    }
    ui.add_space(gap);
    panel(ui, width, |ui| line_charts(ui, parts, over, state));
    ui.add_space(gap);
    let rounds = |ui: &mut Ui| match parts.in_match.round_robin.as_deref() {
        Some(robin) => board_rounds_table(ui, parts, robin.rounds, over.rounds),
        None => rounds_table(ui, parts, over.rounds),
    };
    if bottom_side_by_side {
        let half = ((width - gap) / 2.0).floor();
        ui.horizontal_top(|ui| {
            panel(ui, half, rounds);
            let rest = ui.available_width();
            panel(ui, rest, |ui| {
                kind_damage_panel(ui, parts, over, state, room)
            });
        });
    } else {
        panel(ui, width, rounds);
        ui.add_space(gap);
        panel(ui, width, |ui| {
            kind_damage_panel(ui, parts, over, state, room)
        });
    }
}

/// Section 16.8 with R16.11: the placings table: each player's place,
/// swatch and name ("you" after the local player's, whose row is
/// marked); in a free-for-all their points; otherwise how they finished
/// and their LP at the end.
fn placings_table(ui: &mut Ui, parts: Parts<'_, '_>, over: &GameOverView<'_>) {
    let in_match = parts.in_match;
    let points = is_free_for_all(in_match);
    heading(ui, &PLACINGS);
    let rows: Vec<(u8, Slot)> = if over.placings.is_empty() {
        // Before the placings are known (a match file that ended without
        // them): every player, in slot order, with no place.
        in_match
            .players
            .iter()
            .map(|player| (0, player.slot))
            .collect()
    } else {
        over.placings
            .iter()
            .map(|placing| (placing.place, placing.player))
            .collect()
    };
    egui::Grid::new("game_over_placings")
        .num_columns(if points { 3 } else { 4 })
        .striped(false)
        .spacing(Vec2::new(
            ITEM_SPACING_POINTS * 3.0,
            ITEM_SPACING_POINTS / 2.0,
        ))
        .show(ui, |ui| {
            ui.label(muted(text(&PLACE)).small());
            ui.label(muted(text(&PLAYER)).small());
            if points {
                ui.label(muted(text(&POINTS)).small());
            } else {
                ui.label(muted(text(&HOW)).small());
                ui.label(muted(text(&LP_AT_END)).small());
            }
            ui.end_row();
            for (place, slot) in rows {
                let local = slot == in_match.local_slot;
                let words = |words: String| {
                    let words = RichText::new(words);
                    if local { words.strong() } else { words }
                };
                ui.label(words(if place == 0 {
                    String::new()
                } else {
                    place.to_string()
                }));
                ui.horizontal(|ui| {
                    team_swatch(ui, &parts.looks, match_entry(in_match, slot), parts.weight);
                    ui.label(words(match_name(in_match, slot)));
                    if local {
                        ui.label(muted(text(&YOU)).small());
                    }
                });
                let player = in_match.players.iter().find(|player| player.slot == slot);
                if points {
                    let value = player.map_or(0, |player| player.points);
                    ui.label(words(thousands(i64::from(value))));
                } else {
                    let how = placing_how(in_match, over, slot);
                    if how == text(&HOW_WINNER) {
                        ui.label(RichText::new(how).color(colour(COLOURS.success)));
                    } else {
                        ui.label(words(how));
                    }
                    let lp = in_match.state.player(slot).map_or(0, |player| player.lp);
                    ui.label(words(thousands(i64::from(lp))));
                }
                ui.end_row();
            }
        });
}

/// Section 16.8: a round robin's Rounds panel: for each round, the winner
/// of each board, or "Draw"; and the words for a round that did not count.
fn board_rounds_table(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    rounds: &[RoundBoards],
    summaries: &[RoundSummary],
) {
    heading(ui, &ROUNDS);
    let boards = rounds
        .iter()
        .map(|round| round.boards.len())
        .max()
        .unwrap_or(0);
    egui::Grid::new("game_over_board_rounds")
        .num_columns(boards + 2)
        .spacing(Vec2::new(ITEM_SPACING_POINTS * 2.0, ITEM_SPACING_POINTS))
        .show(ui, |ui| {
            ui.label(muted(text(&ROUND)).small());
            for board in 1..=boards {
                ui.label(muted(&fill(&BOARD_WINNER, &[(NUMBER, &board.to_string())])).small());
            }
            ui.label("");
            ui.end_row();
            for round in rounds {
                ui.label(round.round.to_string());
                for index in 0..boards {
                    match round.boards.get(index) {
                        Some(board) => {
                            let (words, slot) = board_winner(parts.in_match, board);
                            match slot {
                                Some(slot) => parts.player(ui, slot, RichText::new(words)),
                                None => {
                                    ui.label(muted(&words));
                                }
                            }
                        }
                        None => {
                            ui.label("");
                        }
                    }
                }
                let summary = summaries
                    .iter()
                    .find(|summary| summary.round == round.round)
                    .copied()
                    .unwrap_or(RoundSummary {
                        round: round.round,
                        outcome: None,
                        winner_team: None,
                        status: round.status,
                    });
                match round_status(&summary, parts.debug_tools) {
                    Some(status) => {
                        ui.horizontal(|ui| alert_words(ui, status));
                    }
                    None => {
                        ui.label("");
                    }
                }
                ui.end_row();
            }
        });
}

/// A line centred across the screen, with a swatch or the warning sign in
/// front of its words.
fn centred_line(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    slot: Option<Slot>,
    alert: bool,
    words: RichText,
) {
    let galley = egui::WidgetText::from(words.clone()).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let front = if slot.is_some() || alert {
        SWATCH_POINTS + ITEM_SPACING_POINTS
    } else {
        0.0
    };
    let room = ui.available_width();
    let indent = ((room - galley.size().x - front) / 2.0).max(0.0);
    ui.horizontal_wrapped(|ui| {
        ui.add_space(indent);
        if let Some(slot) = slot {
            team_swatch(
                ui,
                &parts.looks,
                match_entry(parts.in_match, slot),
                parts.weight,
            );
        } else if alert {
            warning_sign(ui);
        }
        ui.label(words);
    });
}

/// A panel `width` points wide, as in the mockup.
fn panel(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    panel_frame().show(ui, |ui| {
        let inner = (width - 2.0 * PANEL_MARGIN_POINTS).max(0.0);
        // A panel inside a row of panels stacks its own contents.
        ui.vertical(|ui| {
            ui.set_width(inner);
            add(ui);
        });
    });
}

/// A panel's heading.
fn heading(ui: &mut Ui, entry: &TextEntry) {
    ui.label(RichText::new(text(entry)).size(HEADING_POINTS));
}

/// Words in the muted colour.
fn muted(words: &str) -> RichText {
    RichText::new(words).color(colour(COLOURS.muted_text))
}

/// Section 10.8: the table of rounds with each round's winner, and the word
/// for a round that did not count.
fn rounds_table(ui: &mut Ui, parts: Parts<'_, '_>, rounds: &[RoundSummary]) {
    heading(ui, &ROUNDS);
    egui::Grid::new("game_over_rounds")
        .num_columns(3)
        .spacing(Vec2::new(ITEM_SPACING_POINTS * 2.0, ITEM_SPACING_POINTS))
        .show(ui, |ui| {
            ui.label(muted(text(&ROUND)).small());
            ui.label(muted(text(&WINNER)).small());
            ui.label("");
            ui.end_row();
            for summary in rounds {
                ui.label(summary.round.to_string());
                let (words, slot) = round_winner(parts.in_match, summary);
                match slot {
                    Some(slot) => parts.player(ui, slot, RichText::new(words)),
                    None => {
                        ui.label(muted(&words));
                    }
                }
                match round_status(summary, parts.debug_tools) {
                    Some(status) => {
                        ui.horizontal(|ui| alert_words(ui, status));
                    }
                    None => {
                        ui.label("");
                    }
                }
                ui.end_row();
            }
        });
}

/// Section 10.8: the best packs of the match by damage dealt, damage soaked
/// and kills.
fn best_packs(ui: &mut Ui, parts: Parts<'_, '_>) {
    heading(ui, &BEST_PACKS);
    for (entry, measure) in [
        (&MOST_DEALT, Measure::Dealt),
        (&MOST_SOAKED, Measure::Soaked),
        (&MOST_KILLS, Measure::Kills),
    ] {
        ui.add_space(ITEM_SPACING_POINTS);
        ui.label(muted(text(entry)).small());
        let Some(best) = best_pack(parts.in_match.state, measure) else {
            ui.label(muted(text(&NONE)));
            continue;
        };
        ui.horizontal(|ui| {
            if let Some(kind) = best.kind {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(SWATCH_POINTS), Sense::hover());
                paint_kind_icon(
                    ui.painter(),
                    rect,
                    &(parts.looks.kind)(kind),
                    parts.team_colour(best.owner),
                );
                ui.label(RichText::new(pack_name(kind)).strong());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(&best.value).size(HEADING_POINTS));
            });
        });
        parts.player(
            ui,
            best.owner,
            muted(&match_name(parts.in_match, best.owner)).small(),
        );
    }
}

/// UI11: the legend, the two line charts, and "Damage by unit kind" with its
/// chooser.
fn statistics(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    over: &GameOverView<'_>,
    state: &mut State,
    room: f32,
) {
    line_charts(ui, parts, over, state);
    ui.add_space(ITEM_SPACING_POINTS);
    kind_damage_panel(ui, parts, over, state, room);
}

/// UI11: "Match statistics": the legend and the two line charts.
fn line_charts(ui: &mut Ui, parts: Parts<'_, '_>, over: &GameOverView<'_>, state: &mut State) {
    let in_match = parts.in_match;
    heading(ui, &STATISTICS);
    // The legend: one entry per player, in as many columns as fit (a match
    // of more than two players has up to eight, section 16.8).
    let body = font(&TextStyle::Body);
    let spacing = ui.spacing().item_spacing.x;
    let entry_width = in_match
        .players
        .iter()
        .map(|player| {
            ui.painter()
                .layout_no_wrap(
                    match_name(in_match, player.slot),
                    body.clone(),
                    Color32::WHITE,
                )
                .size()
                .x
        })
        .fold(0.0, f32::max)
        + 36.0
        + SWATCH_POINTS
        + 3.0 * spacing
        + ITEM_SPACING_POINTS;
    let columns = ((ui.available_width() / (entry_width + ITEM_SPACING_POINTS)).floor() as usize)
        .clamp(1, in_match.players.len().max(1));
    egui::Grid::new("game_over_legend")
        .num_columns(columns)
        .spacing(Vec2::new(ITEM_SPACING_POINTS, ITEM_SPACING_POINTS / 2.0))
        .show(ui, |ui| {
            for (index, player) in in_match.players.iter().enumerate() {
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(36.0, SWATCH_POINTS), Sense::hover());
                    let painter = ui.painter();
                    let y = rect.center().y;
                    let stroke = Stroke::new(2.0, parts.team_colour(player.slot));
                    paint_line(
                        painter,
                        &[Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                        stroke,
                        player.slot,
                    );
                    paint_marker(painter, rect.center(), stroke.color, player.slot);
                    parts.player(
                        ui,
                        player.slot,
                        RichText::new(match_name(in_match, player.slot)),
                    );
                });
                if (index + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
    ui.add_space(ITEM_SPACING_POINTS);
    let width = ui.available_width();
    let gap = ITEM_SPACING_POINTS * 2.0;
    let [army, tech, _] = &mut state.charts;
    if width >= 2.0 * 280.0 + gap {
        let half = (width - gap) / 2.0;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(half);
                line_chart(ui, parts, Line::Army, over.statistics, army);
            });
            ui.add_space(gap);
            ui.vertical(|ui| {
                ui.set_width(half);
                line_chart(ui, parts, Line::Tech, over.statistics, tech);
            });
        });
    } else {
        line_chart(ui, parts, Line::Army, over.statistics, army);
        ui.add_space(ITEM_SPACING_POINTS);
        line_chart(ui, parts, Line::Tech, over.statistics, tech);
    }
}

/// UI11: "Damage by unit kind" with its chooser.
fn kind_damage_panel(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    over: &GameOverView<'_>,
    state: &mut State,
    room: f32,
) {
    let in_match = parts.in_match;
    let damage = &mut state.charts[2];
    let chooser = state.chooser.get_or_insert_with(|| {
        Group::starting_at(
            in_match
                .players
                .iter()
                .position(|player| player.slot == in_match.local_slot)
                .unwrap_or(0),
        )
    });
    let mut chosen = in_match.local_slot;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(text(&DAMAGE_BY_KIND)).strong());
        ui.label(muted(text(&BY_ROUND)).small());
        ui.add_space(ITEM_SPACING_POINTS);
        chosen = player_chooser(ui, parts, chooser);
    });
    let kinds = kinds_fielded(in_match.state, chosen, over.statistics);
    damage_grid(ui, parts, chosen, &kinds, over.statistics, damage, room);
}

/// UI11: the chooser of "Damage by unit kind", one stop: a button per
/// player, Left and Right move between them. Returns the chosen player.
fn player_chooser(ui: &mut Ui, parts: Parts<'_, '_>, chooser: &mut Group) -> Slot {
    let players = &parts.in_match.players;
    let count = players.len();
    let current = chooser.current().min(count.saturating_sub(1));
    for (index, player) in players.iter().enumerate() {
        chooser.item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
            chooser_item(ui, sense, parts, index, player.slot, index == current)
        });
    }
    let current = chooser.current().min(count.saturating_sub(1));
    players
        .get(current)
        .map_or(parts.in_match.local_slot, |player| player.slot)
}

/// One button of the chooser: the player's swatch and name, drawn pressed
/// in with a heavier outline while chosen.
fn chooser_item(
    ui: &mut Ui,
    sense: Sense,
    parts: Parts<'_, '_>,
    index: usize,
    slot: Slot,
    chosen: bool,
) -> Response {
    let name = match_name(parts.in_match, slot);
    let galley =
        ui.painter()
            .layout_no_wrap(name.clone(), font(&TextStyle::Body), colour(COLOURS.text));
    let size = Vec2::new(
        SWATCH_POINTS + galley.size().x + 3.0 * ITEM_SPACING_POINTS,
        CONTROL_HEIGHT_POINTS,
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, chooser_id(index), sense);
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, chosen, &name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill_colour = if chosen {
            colour(COLOURS.raised)
        } else {
            colour(COLOURS.panel)
        };
        painter.rect_filled(rect, CORNER_RADIUS_POINTS, fill_colour);
        let (width, outline) = if chosen {
            (2.0, colour(COLOURS.text))
        } else if response.hovered() {
            (OUTLINE_POINTS, colour(COLOURS.text))
        } else {
            (OUTLINE_POINTS, colour(CONTROL_OUTLINE))
        };
        painter.rect_stroke(
            rect,
            CORNER_RADIUS_POINTS,
            Stroke::new(width, outline),
            StrokeKind::Inside,
        );
        let swatch = Rect::from_min_size(
            Pos2::new(
                rect.left() + ITEM_SPACING_POINTS,
                rect.center().y - SWATCH_POINTS / 2.0,
            ),
            Vec2::splat(SWATCH_POINTS),
        );
        if let Some(team) = (parts.looks.team)(match_entry(parts.in_match, slot)) {
            paint_swatch(
                painter,
                swatch,
                team,
                &(parts.looks.pattern)(
                    team.pattern,
                    parts.weight,
                    swatch.width() / 2.0 * painter.ctx().pixels_per_point(),
                ),
            );
        }
        painter.galley(
            Pos2::new(
                swatch.right() + ITEM_SPACING_POINTS,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            colour(COLOURS.text),
        );
    }
    response
}

/// The ID of a chooser button.
fn chooser_id(index: usize) -> Id {
    Id::unique(("game_over_chooser", index))
}

/// Where a chart's keys are, and which round the pointer is over: the round
/// whose values the caption shows.
fn chart_round(ui: &Ui, response: &Response, columns: &[f32], cursor: &mut usize) -> Option<usize> {
    let count = columns.len();
    *cursor = (*cursor).min(count.saturating_sub(1));
    if response.has_focus() {
        let ctx = ui.ctx();
        ctx.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                EventFilter {
                    horizontal_arrows: true,
                    ..EventFilter::default()
                },
            );
        });
        let take = |key| ctx.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        if take(Key::ArrowLeft) {
            *cursor = cursor.saturating_sub(1);
        }
        if take(Key::ArrowRight) {
            *cursor = (*cursor + 1).min(count.saturating_sub(1));
        }
    }
    let hovered = response.hover_pos().and_then(|at| {
        columns
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (*a - at.x).abs().total_cmp(&(*b - at.x).abs()))
            .map(|(index, _)| index)
    });
    // Section 10.1 (A155): the focused chart marks its round only while
    // the keyboard is in use.
    let keyboard = response.has_focus() && crate::base::focus::ring_shown(ui.ctx());
    hovered.or_else(|| (keyboard && count > 0).then_some(*cursor))
}

/// The caption under a chart: the values of the focused or hovered round,
/// or an empty line, so the screen does not move.
fn caption(ui: &mut Ui, words: String) {
    ui.add(egui::Label::new(muted(&words).small()).wrap());
}

/// UI11: a line chart, one stop: one line per player over the rounds, with
/// the seat's marker at every point and the seat's dash pattern, a gap for
/// a round that did not count, the scale at the left and the round numbers
/// along the bottom. Left and Right move from round to round.
fn line_chart(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    line: Line,
    statistics: &[RoundStatistics],
    cursor: &mut usize,
) {
    ui.label(RichText::new(line.name()).strong());
    let width = ui.available_width();
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, LINE_CHART_POINTS), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Group, true, line.name()));
    focus::scroll_into_view(&response);
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + SCALE_POINTS, rect.top() + 8.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - ROUND_LABELS_POINTS),
    );
    let count = statistics.len();
    let columns: Vec<f32> = (0..count)
        .map(|index| {
            if count == 1 {
                plot.center().x
            } else {
                plot.left() + plot.width() * index as f32 / (count - 1) as f32
            }
        })
        .collect();
    let shown = chart_round(ui, &response, &columns, cursor);

    let largest = statistics
        .iter()
        .filter(|round| counted(round))
        .flat_map(|round| round.players.iter().map(|point| line.value(point)))
        .max()
        .unwrap_or(0);
    let (top, step) = axis(line, largest);
    let y_of = |value: u64| plot.bottom() - plot.height() * value.min(top) as f32 / top as f32;
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect.expand(4.0));
        let small = font(&TextStyle::Small);
        let mut value = 0;
        while value <= top {
            let y = y_of(value);
            painter.line_segment(
                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                Stroke::new(OUTLINE_POINTS, colour(COLOURS.raised)),
            );
            painter.text(
                Pos2::new(plot.left() - 6.0, y),
                Align2::RIGHT_CENTER,
                line.words(value),
                small.clone(),
                colour(COLOURS.muted_text),
            );
            value += step;
        }
        round_labels(&painter, statistics, &columns, plot.bottom() + 2.0);
        if let Some(index) = shown {
            let x = columns[index];
            painter.line_segment(
                [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                Stroke::new(2.0, colour(COLOURS.focus_ring)),
            );
        }
        for player in &parts.in_match.players {
            let colour_of = parts.team_colour(player.slot);
            let stroke = Stroke::new(2.0, colour_of);
            let points: Vec<Option<Pos2>> = statistics
                .iter()
                .zip(&columns)
                .map(|(round, x)| {
                    if !counted(round) {
                        return None;
                    }
                    let point = round
                        .players
                        .iter()
                        .find(|point| point.slot == player.slot)?;
                    Some(Pos2::new(*x, y_of(line.value(point))))
                })
                .collect();
            for run in points.split(Option::is_none) {
                let run: Vec<Pos2> = run.iter().flatten().copied().collect();
                if run.len() > 1 {
                    paint_line(&painter, &run, stroke, player.slot);
                }
            }
            for point in points.iter().flatten() {
                paint_marker(&painter, *point, colour_of, player.slot);
            }
        }
    }
    caption(
        ui,
        shown.map_or_else(String::new, |index| {
            line_caption(parts.in_match, line, statistics, index)
        }),
    );
}

/// The round numbers along the bottom of a chart; where they are close,
/// only every second, fifth or tenth.
fn round_labels(painter: &egui::Painter, statistics: &[RoundStatistics], columns: &[f32], y: f32) {
    let spacing = match columns {
        [first, second, ..] => second - first,
        _ => f32::INFINITY,
    };
    let every = [1, 2, 5, 10, 20]
        .into_iter()
        .find(|every| spacing * *every as f32 >= 22.0)
        .unwrap_or(50);
    for (index, (round, x)) in statistics.iter().zip(columns).enumerate() {
        if index % every == 0 {
            painter.text(
                Pos2::new(*x, y),
                Align2::CENTER_TOP,
                round.round.to_string(),
                font(&TextStyle::Small),
                colour(COLOURS.muted_text),
            );
        }
    }
}

/// UI11: each seat's dash pattern, as dash and gap lengths; none is solid.
const DASHES: [Option<(f32, f32)>; 8] = [
    None,
    Some((8.0, 4.0)),
    Some((2.0, 3.0)),
    Some((14.0, 4.0)),
    Some((4.0, 4.0)),
    Some((10.0, 2.0)),
    Some((3.0, 7.0)),
    Some((18.0, 8.0)),
];

/// A player's line in the seat's dash pattern.
fn paint_line(painter: &egui::Painter, points: &[Pos2], stroke: Stroke, slot: Slot) {
    match DASHES[usize::from(slot.0) % DASHES.len()] {
        None => {
            painter.add(Shape::line(points.to_vec(), stroke));
        }
        Some((dash, gap)) => {
            painter.extend(Shape::dashed_line(points, stroke, dash, gap));
        }
    }
}

/// UI11: the seat's marker: circle, square, triangle, diamond, then the same
/// again hollow.
fn paint_marker(painter: &egui::Painter, at: Pos2, colour_of: Color32, slot: Slot) {
    let seat = usize::from(slot.0) % 8;
    let hollow = seat >= 4;
    let r = 4.5;
    let fill_colour = if hollow {
        Color32::TRANSPARENT
    } else {
        colour_of
    };
    let stroke = Stroke::new(if hollow { 2.0 } else { 1.0 }, colour_of);
    match seat % 4 {
        0 => {
            painter.circle(at, r, fill_colour, stroke);
        }
        1 => {
            let square = Rect::from_center_size(at, Vec2::splat(2.0 * r * 0.9));
            painter.rect(square, 0, fill_colour, stroke, StrokeKind::Inside);
        }
        2 => {
            let points = vec![
                at + Vec2::new(0.0, -r - 1.0),
                at + Vec2::new(r + 0.5, r),
                at + Vec2::new(-r - 0.5, r),
            ];
            painter.add(Shape::convex_polygon(points, fill_colour, stroke));
        }
        _ => {
            let points = vec![
                at + Vec2::new(0.0, -r - 1.0),
                at + Vec2::new(r + 1.0, 0.0),
                at + Vec2::new(0.0, r + 1.0),
                at + Vec2::new(-r - 1.0, 0.0),
            ];
            painter.add(Shape::convex_polygon(points, fill_colour, stroke));
        }
    }
}

/// UI11: "Damage by unit kind" for one player, one stop: a row per kind the
/// player fielded, a column per round, and in each cell a bar as high as
/// the kind's damage in that round, on one scale for the whole grid. A round
/// that did not count is an empty column. Left and Right move from round to
/// round. Rows grow shorter where many kinds must fit in `room`.
fn damage_grid(
    ui: &mut Ui,
    parts: Parts<'_, '_>,
    slot: Slot,
    kinds: &[UnitKind],
    statistics: &[RoundStatistics],
    cursor: &mut usize,
    room: f32,
) {
    let width = ui.available_width();
    let rows = kinds.len().max(1) as f32;
    let row_height = ((room - ROUND_LABELS_POINTS - 3.0 * ITEM_SPACING_POINTS) / rows)
        .clamp(GRID_ROW_MIN_POINTS, GRID_ROW_POINTS);
    let height = row_height * rows + ROUND_LABELS_POINTS;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Group, true, text(&DAMAGE_BY_KIND)));
    focus::scroll_into_view(&response);
    let names = GRID_NAMES_POINTS.min(width / 3.0);
    let count = statistics.len();
    let column_width = if count == 0 {
        0.0
    } else {
        (width - names) / count as f32
    };
    let columns: Vec<f32> = (0..count)
        .map(|index| rect.left() + names + column_width * (index as f32 + 0.5))
        .collect();
    let shown = chart_round(ui, &response, &columns, cursor);
    let largest = statistics
        .iter()
        .flat_map(|round| {
            kinds
                .iter()
                .filter_map(move |kind| kind_damage(round, slot, *kind))
        })
        .max()
        .unwrap_or(0);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect.expand(4.0));
        if kinds.is_empty() {
            painter.text(
                Pos2::new(rect.left(), rect.top() + row_height / 2.0),
                Align2::LEFT_CENTER,
                text(&NONE),
                font(&TextStyle::Body),
                colour(COLOURS.muted_text),
            );
        }
        let ink = parts.team_colour(slot);
        for (row, kind) in kinds.iter().enumerate() {
            let top = rect.top() + row as f32 * row_height;
            let middle = top + row_height / 2.0;
            let icon = Rect::from_center_size(
                Pos2::new(rect.left() + SWATCH_POINTS / 2.0, middle),
                Vec2::splat(SWATCH_POINTS.min(row_height - 4.0)),
            );
            paint_kind_icon(&painter, icon, &(parts.looks.kind)(*kind), ink);
            painter.text(
                Pos2::new(icon.right() + 6.0, middle),
                Align2::LEFT_CENTER,
                kind_name(*kind),
                font(&TextStyle::Small),
                colour(COLOURS.text),
            );
            for (round, x) in statistics.iter().zip(&columns) {
                let Some(damage) = kind_damage(round, slot, *kind) else {
                    continue;
                };
                let cell = Rect::from_center_size(
                    Pos2::new(*x, middle),
                    Vec2::new((column_width - 4.0).max(1.0), row_height - 4.0),
                );
                painter.rect_filled(cell, 2, colour(COLOURS.background));
                if damage > 0 && largest > 0 {
                    let tall = (cell.height() * damage as f32 / largest as f32).max(2.0);
                    let inset = (cell.width() * 0.15).min(8.0);
                    let bar = Rect::from_min_max(
                        Pos2::new(cell.left() + inset, cell.bottom() - tall),
                        Pos2::new(cell.right() - inset, cell.bottom()),
                    );
                    painter.rect_filled(bar, 0, colour(COLOURS.text));
                }
            }
        }
        round_labels(
            &painter,
            statistics,
            &columns,
            rect.bottom() - ROUND_LABELS_POINTS + 2.0,
        );
        if let Some(index) = shown {
            let column = Rect::from_center_size(
                Pos2::new(columns[index], rect.top() + row_height * rows / 2.0),
                Vec2::new(column_width.max(4.0), row_height * rows),
            );
            painter.rect_stroke(
                column,
                2,
                Stroke::new(2.0, colour(COLOURS.focus_ring)),
                StrokeKind::Inside,
            );
        }
    }
    caption(
        ui,
        shown.map_or_else(String::new, |index| {
            damage_caption(slot, kinds, statistics, index)
        }),
    );
}

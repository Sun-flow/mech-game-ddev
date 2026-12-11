//! The Game over screen (SPECS.md section 10.8).
//!
//! Owned by package 27, which fills in this file: the fields of [`State`],
//! the body of [`show`] and the entries of [`TEXT`].
//!
//! No match top bar (section 10.1, Q194): at the top centre the banner and
//! a line for each other player who asked for a rematch; "Match over", the headline and the reason; a warning line naming
//! the rounds that did not count; then the table of rounds, the best packs
//! of the match and the match statistics (UI11) in panels that scroll; and a
//! fixed row of buttons at the bottom: Rematch, Save match file, Settings,
//! Main menu. A replay shows Main menu only (section 13.4). The screen never
//! says that the match was verified (A94).

use egui::accesskit::Role;
use egui::{
    Align, Align2, Color32, EventFilter, Id, Key, Layout, Modifiers, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, UiBuilder, Vec2, WidgetInfo,
};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use session::Command;
use session::view::{
    GameOverView, MatchView, PhaseView, Place, PlayMode, PlayerRoundStatistics, PlayerView,
    RoundStatistics, RoundSummary,
};
use settings::Action;
use sim::{MatchState, PackId, RoundOutcome, Slot, TeamId, UnitId, UnitKind};

use super::battle::{raw_sum, warning_sign};
use super::draft_ban::{kind_name, top_centre_lines};
use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    Looks, NAME, NUMBER, SWATCH_POINTS, fill, match_name, paint_kind_icon, paint_swatch,
    team_swatch, thousands,
};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, HEADING_POINTS,
    ITEM_SPACING_POINTS, OUTLINE_POINTS, PANEL_CORNER_RADIUS_POINTS, PANEL_MARGIN_POINTS, colour,
    font,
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
    /// Whether Settings was opened from here: focus goes back to it when
    /// the screen comes back on top (W6).
    from_settings: bool,
}

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

/// Section 10.8: the heading.
pub const HEADING: TextEntry = TextEntry {
    key: "game_over.heading",
    english: "Match over",
};

/// Section 10.8: the headline when the local player's team won.
pub const YOU_WIN: TextEntry = TextEntry {
    key: "game_over.you_win",
    english: "You win",
};

/// Section 10.8: the headline when another team won.
pub const WINS: TextEntry = TextEntry {
    key: "game_over.wins",
    english: "NAME wins the match",
};

/// Section 10.8: the headline of a draw.
pub const DRAW: TextEntry = TextEntry {
    key: "game_over.draw",
    english: "Draw",
};

/// Section 10.8: the headline when the results could not be verified, as
/// the debug tools show it (Q214).
pub const NOT_VERIFIED: TextEntry = TextEntry {
    key: "game_over.not_verified",
    english: "Match ended: results could not be verified",
};

/// Section 10.8: the same headline without the debug tools, which says
/// nothing about verification (Q214).
pub const NOT_COMPLETED: TextEntry = TextEntry {
    key: "game_over.not_completed",
    english: "Match ended: it could not be completed",
};

/// Section 10.8: the reason, on life points.
pub const REACHED_ZERO: TextEntry = TextEntry {
    key: "game_over.reached_zero",
    english: "NAME reached 0 LP in round N",
};

/// Section 10.8: the reason, a surrender.
pub const SURRENDERED: TextEntry = TextEntry {
    key: "game_over.surrendered",
    english: "NAME surrendered",
};

/// Section 10.8: the reason, a forfeit for a lost connection.
pub const DISCONNECTED: TextEntry = TextEntry {
    key: "game_over.disconnected",
    english: "NAME disconnected",
};

/// Section 10.8: the reason, a forfeit for using up the waiting allowance.
pub const OVERDUE: TextEntry = TextEntry {
    key: "game_over.overdue",
    english: "NAME ran out of waiting time",
};

/// Section 10.8: the reason, a forfeit for leaving.
pub const LEFT: TextEntry = TextEntry {
    key: "game_over.left",
    english: "NAME left the match",
};

/// Section 10.8: the reason, a forfeit for a protocol error.
pub const PROTOCOL_ERROR: TextEntry = TextEntry {
    key: "game_over.protocol_error",
    english: "NAME was disconnected: protocol error",
};

/// Section 10.8: the reason, a forfeit for an invalid plan.
pub const INVALID_PLAN: TextEntry = TextEntry {
    key: "game_over.invalid_plan",
    english: "NAME sent a plan that breaks the rules",
};

/// Section 10.8: the reason when both players reached 0 LP.
pub const BOTH_OUT: TextEntry = TextEntry {
    key: "game_over.both_out",
    english: "Both players reached 0 LP in round N",
};

/// Section 10.8: the reason when both plans were invalid.
pub const BOTH_INVALID: TextEntry = TextEntry {
    key: "game_over.both_invalid",
    english: "Both players sent a plan that breaks the rules",
};

/// Section 10.8: the warning line naming one round that did not count.
pub const DID_NOT_COUNT_ONE: TextEntry = TextEntry {
    key: "game_over.did_not_count_one",
    english: "Did not count: round N",
};

/// Section 10.8: the warning line naming several rounds that did not count.
pub const DID_NOT_COUNT_MANY: TextEntry = TextEntry {
    key: "game_over.did_not_count_many",
    english: "Did not count: rounds N",
};

/// A round named in the warning line that was not verified.
pub const ROUND_NOT_VERIFIED: TextEntry = TextEntry {
    key: "game_over.round_not_verified",
    english: "N (not verified)",
};

/// A round named in the warning line that was not confirmed.
pub const ROUND_NOT_CONFIRMED: TextEntry = TextEntry {
    key: "game_over.round_not_confirmed",
    english: "N (not confirmed)",
};

/// The heading of the table of rounds (the mockup's).
pub const ROUNDS: TextEntry = TextEntry {
    key: "game_over.rounds",
    english: "Rounds",
};

/// The table's column of round numbers.
pub const ROUND: TextEntry = TextEntry {
    key: "game_over.round",
    english: "Round",
};

/// The table's column of winners.
pub const WINNER: TextEntry = TextEntry {
    key: "game_over.winner",
    english: "Winner",
};

/// A round that ended in a draw.
pub const ROUND_DRAW: TextEntry = TextEntry {
    key: "game_over.round_draw",
    english: "Draw",
};

/// A round whose time ran out (the words of section 10.7).
pub const ROUND_TIMEOUT: TextEntry = TextEntry {
    key: "game_over.round_timeout",
    english: "Time ran out: draw",
};

/// A round whose battle did not finish.
pub const ROUND_NOT_FINISHED: TextEntry = TextEntry {
    key: "game_over.round_not_finished",
    english: "Not finished",
};

/// A round in the table that did not count, without the debug tools
/// (Q214).
pub const STATUS_DID_NOT_COUNT: TextEntry = TextEntry {
    key: "game_over.status_did_not_count",
    english: "Did not count",
};

/// A round in the table that was not verified, as the debug tools show it.
pub const STATUS_NOT_VERIFIED: TextEntry = TextEntry {
    key: "game_over.status_not_verified",
    english: "Did not count (not verified)",
};

/// A round in the table that was not confirmed, as the debug tools show it.
pub const STATUS_NOT_CONFIRMED: TextEntry = TextEntry {
    key: "game_over.status_not_confirmed",
    english: "Did not count (not confirmed)",
};

/// When no round reached a battle: the match ended in the ban phase or in
/// the first build phase.
pub const NO_ROUNDS: TextEntry = TextEntry {
    key: "game_over.no_rounds",
    english: "No round reached a battle.",
};

/// Section 10.8: the heading of the best packs.
pub const BEST_PACKS: TextEntry = TextEntry {
    key: "game_over.best_packs",
    english: "Best packs of the match",
};

/// The best pack by damage dealt (the mockup's words).
pub const MOST_DEALT: TextEntry = TextEntry {
    key: "game_over.most_dealt",
    english: "Most damage dealt",
};

/// The best pack by damage soaked.
pub const MOST_SOAKED: TextEntry = TextEntry {
    key: "game_over.most_soaked",
    english: "Most damage soaked",
};

/// The best pack by kills.
pub const MOST_KILLS: TextEntry = TextEntry {
    key: "game_over.most_kills",
    english: "Most kills",
};

/// When no pack has a value for a measure.
pub const NONE: TextEntry = TextEntry {
    key: "game_over.none",
    english: "None",
};

/// UI11: the heading of the statistics (the mockup's).
pub const STATISTICS: TextEntry = TextEntry {
    key: "game_over.statistics",
    english: "Match statistics",
};

/// UI11: the first chart, also its name as a stop.
pub const ARMY_VALUE: TextEntry = TextEntry {
    key: "game_over.army_value",
    english: "Army value",
};

/// UI11: the second chart, also its name as a stop.
pub const TECH_SHARE: TextEntry = TextEntry {
    key: "game_over.tech_share",
    english: "Tech share",
};

/// A tech share.
pub const PERCENT: TextEntry = TextEntry {
    key: "game_over.percent",
    english: "N%",
};

/// UI11: the third chart, also its name as a stop.
pub const DAMAGE_BY_KIND: TextEntry = TextEntry {
    key: "game_over.damage_by_kind",
    english: "Damage by unit kind",
};

/// Beside the third chart's heading (the mockup's).
pub const BY_ROUND: TextEntry = TextEntry {
    key: "game_over.by_round",
    english: "by round",
};

/// UI11: the start of the values of the focused or hovered round.
pub const CAPTION_ROUND: TextEntry = TextEntry {
    key: "game_over.caption_round",
    english: "Round N:",
};

/// UI11: one value of the focused or hovered round.
pub const CAPTION_VALUE: TextEntry = TextEntry {
    key: "game_over.caption_value",
    english: "NAME N",
};

/// UI11: the values of a round that did not count: a gap.
pub const CAPTION_GAP: TextEntry = TextEntry {
    key: "game_over.caption_gap",
    english: "did not count",
};

/// Section 10.8: the rematch banner.
pub const WANTS_REMATCH: TextEntry = TextEntry {
    key: "game_over.wants_rematch",
    english: "NAME wants a rematch",
};

/// Section 10.8: Rematch.
pub const REMATCH: TextEntry = TextEntry {
    key: "game_over.rematch",
    english: "Rematch",
};

/// Rematch once asked for: takes the request back (R7.16).
pub const CANCEL_REMATCH: TextEntry = TextEntry {
    key: "game_over.cancel_rematch",
    english: "Cancel rematch",
};

/// Section 10.8: Save match file.
pub const SAVE: TextEntry = TextEntry {
    key: "game_over.save",
    english: "Save match file",
};

/// Section 10.8: the kept file's name, never its path.
pub const SAVED_AS: TextEntry = TextEntry {
    key: "game_over.saved_as",
    english: "Saved as FILE",
};

/// Section 10.8: Settings.
pub const SETTINGS: TextEntry = TextEntry {
    key: "game_over.settings",
    english: "Settings",
};

/// Section 10.8: Main menu.
pub const MAIN_MENU: TextEntry = TextEntry {
    key: "game_over.main_menu",
    english: "Main menu",
};

/// Section 12.2: each pack's name, in kind-number order.
pub const PACK_NAMES: [TextEntry; UnitKind::COUNT] = [
    pack_entry("game_over.pack.striker", "Strikers"),
    pack_entry("game_over.pack.sentinel", "Sentinels"),
    pack_entry("game_over.pack.ranger", "Rangers"),
    pack_entry("game_over.pack.scout", "Scouts"),
    pack_entry("game_over.pack.bruiser", "Bruisers"),
    pack_entry("game_over.pack.artillery", "Artillery"),
    pack_entry("game_over.pack.chaff", "Chaff"),
    pack_entry("game_over.pack.sniper", "Sniper"),
    pack_entry("game_over.pack.skirmisher", "Skirmishers"),
    pack_entry("game_over.pack.dragoon", "Dragoons"),
    pack_entry("game_over.pack.berserker", "Berserkers"),
    pack_entry("game_over.pack.shield", "Shields"),
    pack_entry("game_over.pack.interceptor", "Interceptors"),
];

const fn pack_entry(key: &'static str, english: &'static str) -> TextEntry {
    TextEntry { key, english }
}

/// The placeholder of the kept file's name.
const FILE: &str = "FILE";

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &[
    HEADING,
    YOU_WIN,
    WINS,
    DRAW,
    NOT_VERIFIED,
    NOT_COMPLETED,
    REACHED_ZERO,
    SURRENDERED,
    DISCONNECTED,
    OVERDUE,
    LEFT,
    PROTOCOL_ERROR,
    INVALID_PLAN,
    BOTH_OUT,
    BOTH_INVALID,
    DID_NOT_COUNT_ONE,
    DID_NOT_COUNT_MANY,
    ROUND_NOT_VERIFIED,
    ROUND_NOT_CONFIRMED,
    ROUNDS,
    ROUND,
    WINNER,
    ROUND_DRAW,
    ROUND_TIMEOUT,
    ROUND_NOT_FINISHED,
    STATUS_DID_NOT_COUNT,
    STATUS_NOT_VERIFIED,
    STATUS_NOT_CONFIRMED,
    NO_ROUNDS,
    BEST_PACKS,
    MOST_DEALT,
    MOST_SOAKED,
    MOST_KILLS,
    NONE,
    STATISTICS,
    ARMY_VALUE,
    TECH_SHARE,
    PERCENT,
    DAMAGE_BY_KIND,
    BY_ROUND,
    CAPTION_ROUND,
    CAPTION_VALUE,
    CAPTION_GAP,
    WANTS_REMATCH,
    REMATCH,
    CANCEL_REMATCH,
    SAVE,
    SAVED_AS,
    SETTINGS,
    MAIN_MENU,
    PACK_NAMES[0],
    PACK_NAMES[1],
    PACK_NAMES[2],
    PACK_NAMES[3],
    PACK_NAMES[4],
    PACK_NAMES[5],
    PACK_NAMES[6],
    PACK_NAMES[7],
    PACK_NAMES[8],
    PACK_NAMES[9],
    PACK_NAMES[10],
    PACK_NAMES[11],
    PACK_NAMES[12],
];

// ---------------------------------------------------------------------------
// What the screen says, worked out from the view.
// ---------------------------------------------------------------------------

/// Section 12.2: a pack's name.
pub fn pack_name(kind: UnitKind) -> &'static str {
    text(&PACK_NAMES[kind as usize])
}

/// The player of a team: in the first milestone a team has one player.
fn team_player<'v>(in_match: &'v MatchView<'v>, team: TeamId) -> Option<&'v PlayerView<'v>> {
    in_match.players.iter().find(|player| player.team == team)
}

/// The colour entry of the player in `slot`.
fn entry_of(in_match: &MatchView<'_>, slot: Slot) -> u8 {
    in_match
        .players
        .iter()
        .find(|player| player.slot == slot)
        .map_or(0, |player| player.colour)
}

/// Section 10.8: the headline's words, the player whose swatch goes with
/// them, and whether it carries the warning icon: "You win", "NAME wins the
/// match", "Draw", or "Match ended: it could not be completed" ("Match
/// ended: results could not be verified" with the debug tools on, Q214). A
/// replay is seen from no one's side, so it always names the winner.
pub fn headline(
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
pub fn reason(in_match: &MatchView<'_>, over: &GameOverView<'_>) -> Option<(String, Option<Slot>)> {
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
pub fn did_not_count(rounds: &[RoundSummary], debug_tools: bool) -> Option<String> {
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
pub fn round_winner(in_match: &MatchView<'_>, summary: &RoundSummary) -> (String, Option<Slot>) {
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
pub fn round_status(summary: &RoundSummary, debug_tools: bool) -> Option<&'static str> {
    let entry = match summary.status {
        AttemptStatus::NotVerified if debug_tools => &STATUS_NOT_VERIFIED,
        AttemptStatus::NotConfirmed if debug_tools => &STATUS_NOT_CONFIRMED,
        AttemptStatus::NotVerified | AttemptStatus::NotConfirmed => &STATUS_DID_NOT_COUNT,
        AttemptStatus::Verified | AttemptStatus::NotFinished => return None,
    };
    Some(text(entry))
}

/// What a best pack is best at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Measure {
    /// Damage dealt over the match.
    Dealt,
    /// Damage soaked over the match.
    Soaked,
    /// Kills over the match.
    Kills,
}

/// One best pack of the match.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Best {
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
pub fn best_pack(state: &MatchState, measure: Measure) -> Option<Best> {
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
pub enum Line {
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
pub fn tech_share(point: &PlayerRoundStatistics) -> u32 {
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
pub fn axis(line: Line, largest: u64) -> (u64, u64) {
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
pub fn line_caption(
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
pub fn kinds_fielded(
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
pub fn kind_damage(round: &RoundStatistics, slot: Slot, kind: UnitKind) -> Option<i64> {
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
pub fn damage_caption(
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
pub fn rematch_banners(in_match: &MatchView<'_>) -> Vec<String> {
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
/// Where it is at least this wide, the rounds and the best packs stand side
/// by side above the statistics.
const TWO_COLUMNS_POINTS: f32 = 600.0;

/// The buttons of the bottom row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Button {
    Rematch,
    Save,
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
    // 10.1, Q198); back from Settings it returns to Settings (W6).
    let focus_on = if context.opened
        && std::mem::take(&mut state.from_settings)
        && buttons.contains(&Button::Settings)
    {
        focus::start_on_nothing(context.egui);
        Some(Button::Settings)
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
        &rematch_banners(in_match),
    );
    let whole = ui.available_rect_before_wrap();
    let line_height = ui.text_style_height(&TextStyle::Body);
    let footer_height = CONTROL_HEIGHT_POINTS
        + 2.0 * ITEM_SPACING_POINTS
        + if kept.is_some() {
            line_height + ITEM_SPACING_POINTS
        } else {
            0.0
        };
    let split = (whole.bottom() - footer_height).max(whole.top());
    let content = Rect::from_min_max(whole.min, Pos2::new(whole.right(), split));
    let footer = Rect::from_min_max(Pos2::new(whole.left(), split), whole.max);
    ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
        egui::ScrollArea::vertical()
            .id_salt("game_over_contents")
            .auto_shrink([false, false])
            .max_height(content.height())
            .show(ui, |ui| {
                contents(ui, parts, over, state, content.height());
            });
    });
    ui.painter().rect_filled(footer, 0, colour(COLOURS.panel));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(footer.shrink2(Vec2::new(PANEL_MARGIN_POINTS, ITEM_SPACING_POINTS))),
        |ui| {
            if let Some(file) = kept {
                ui.label(fill(&SAVED_AS, &[(FILE, file)]));
                ui.add_space(ITEM_SPACING_POINTS);
            }
            let room = ui.available_width();
            let count = buttons.len() as f32;
            let width = ((room - ITEM_SPACING_POINTS * (count - 1.0)) / count).min(BUTTON_POINTS);
            ui.horizontal(|ui| {
                for button in buttons {
                    let (words, enabled) = match button {
                        Button::Rematch if wants => (text(&CANCEL_REMATCH), can_rematch),
                        Button::Rematch => (text(&REMATCH), can_rematch),
                        Button::Save => (text(&SAVE), true),
                        Button::Settings => (text(&SETTINGS), true),
                        Button::MainMenu => (text(&MAIN_MENU), true),
                    };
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
        },
    );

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
            Button::Settings => {
                state.from_settings = true;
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
        (self.looks.team)(entry_of(self.in_match, slot))
            .map_or(colour(COLOURS.text), |team| colour(team.colour))
    }

    /// A player's swatch and name.
    fn player(&self, ui: &mut Ui, slot: Slot, words: RichText) {
        ui.horizontal(|ui| {
            team_swatch(ui, &self.looks, entry_of(self.in_match, slot), self.weight);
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
                entry_of(parts.in_match, slot),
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
    egui::Frame::new()
        .fill(colour(COLOURS.panel))
        .corner_radius(PANEL_CORNER_RADIUS_POINTS)
        .inner_margin(egui::Margin::same(PANEL_MARGIN_POINTS as i8))
        .show(ui, |ui| {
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
                        ui.horizontal(|ui| {
                            warning_sign(ui);
                            ui.label(RichText::new(status).color(colour(COLOURS.warning)));
                        });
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
    let in_match = parts.in_match;
    heading(ui, &STATISTICS);
    ui.horizontal_wrapped(|ui| {
        for player in &in_match.players {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(36.0, SWATCH_POINTS), Sense::hover());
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
            ui.add_space(ITEM_SPACING_POINTS);
        }
    });
    ui.add_space(ITEM_SPACING_POINTS);
    let width = ui.available_width();
    let gap = ITEM_SPACING_POINTS * 2.0;
    let [army, tech, damage] = &mut state.charts;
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
    ui.add_space(ITEM_SPACING_POINTS);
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
        if let Some(team) = (parts.looks.team)(entry_of(parts.in_match, slot)) {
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
    hovered.or_else(|| (response.has_focus() && count > 0).then_some(*cursor))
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

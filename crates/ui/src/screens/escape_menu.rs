//! The Escape menu (SPECS.md section 10.10, with R7.21).
//!
//! The router opens the menu over Ban, Build, Battle and Result, closes it
//! when the match leaves them, closes it on a press of Escape the menu did
//! not take, and pauses a match against the AI while it is open (section
//! 4.1). This screen draws the menu as a dialog over the dimmed screen, asks
//! the two questions, and sends `Command::Surrender` and `Command::Leave`.
//! Over a replay (section 13.3) it offers Resume, Settings and Leave replay,
//! which sends `Command::Leave` at once.

use egui::{Id, RichText};
use session::Command;
use session::SurrenderBlocked;
use session::view::{
    BanStage, BuildStage, EscapeOptions, MatchView, PhaseView, Place, PlayMode, ResultClock,
};

use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::focus;
use crate::base::pieces::{
    Answer, ICON_BUTTON_POINTS, TIME, clock, confirmation_dialog, fill, small_muted,
};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{COLOURS, ITEM_SPACING_POINTS, colour};

#[cfg(test)]
mod tests;

/// What the screen keeps from one frame to the next: which confirmation
/// is open.
#[derive(Debug, Default)]
pub struct State {
    confirming: Option<Confirming>,
}

impl State {
    /// Whether one of the menu's questions is open: a dialog over the menu.
    pub(crate) fn is_asking(&self) -> bool {
        self.confirming.is_some()
    }
}

/// The id of the menu's dialog, and of its layer.
pub(crate) fn layer_id() -> Id {
    Id::unique("escape_menu")
}

/// The two questions of section 10.10, "Confirming".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Confirming {
    Surrender,
    Leave,
}

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// The menu's heading (the mockup's).
    pub(crate) const HEADING: TextEntry = entry("escape_menu.heading", "Menu");

    /// Section 10.10: Resume.
    pub(crate) const RESUME: TextEntry = entry("escape_menu.resume", "Resume");

    /// Section 10.10: Settings.
    pub(crate) const SETTINGS: TextEntry = entry("escape_menu.settings", "Settings");

    /// Section 10.10: Send feedback (section 10.14).
    pub(crate) const SEND_FEEDBACK: TextEntry = entry("escape_menu.send_feedback", "Send feedback");

    /// Section 10.10: Surrender, also the action of its confirmation.
    pub(crate) const SURRENDER: TextEntry = entry("escape_menu.surrender", "Surrender");

    /// Section 10.10: Leave match, also the action of its confirmation.
    pub(crate) const LEAVE: TextEntry = entry("escape_menu.leave", "Leave match");

    /// Section 13.3: in a replay, Leave replay takes the place of Leave match.
    pub(crate) const LEAVE_REPLAY: TextEntry = entry("escape_menu.leave_replay", "Leave replay");

    /// Section 10.10: the question before a surrender.
    pub(crate) const SURRENDER_QUESTION: TextEntry = entry(
        "escape_menu.surrender_question",
        "Surrender? You will lose this match.",
    );

    /// Section 10.10: the question before leaving when it costs the match.
    pub(crate) const LEAVE_FORFEITS_QUESTION: TextEntry = entry(
        "escape_menu.leave_forfeits_question",
        "Leave? You will lose this match.",
    );

    /// Section 10.10: the question before leaving when it no longer costs the
    /// match (R7.21).
    pub(crate) const LEAVE_QUESTION: TextEntry = entry("escape_menu.leave_question", "Leave the match?");

    /// Section 10.10 and R7.21: why Surrender is disabled on the Result screen,
    /// with the debug tools on.
    pub(crate) const ROUND_BEING_CONFIRMED: TextEntry = entry(
        "escape_menu.round_being_confirmed",
        "The round is being confirmed",
    );

    /// Section 10.10 and R7.21: why Surrender is disabled on the Result screen,
    /// without the debug tools, which say nothing about verification (Q203).
    pub(crate) const NOT_ON_RESULT_SCREEN: TextEntry = entry(
        "escape_menu.not_on_result_screen",
        "Not available on the Result screen",
    );

    /// R7.21: why Surrender is disabled once the other player of a duel is
    /// gone.
    pub(crate) const OTHER_PLAYER_LEFT: TextEntry =
        entry("escape_menu.other_player_left", "The other player has left");

    /// Section 10.10: the status line, online, in Ban while choosing.
    pub(crate) const BAN_TIMER: TextEntry = entry(
        "escape_menu.status.ban_timer",
        "Ban timer still running: M:SS",
    );

    /// Section 10.10: the status line, online, in Build while planning.
    pub(crate) const BUILD_TIMER: TextEntry = entry(
        "escape_menu.status.build_timer",
        "Build timer still running: M:SS",
    );

    /// Section 10.10: the status line, online, while the match waits on another
    /// player.
    pub(crate) const WAITING: TextEntry =
        entry("escape_menu.status.waiting", "Waiting for the other player");

    /// Section 10.10: the status line, online, in Battle.
    pub(crate) const BATTLE_CONTINUES: TextEntry =
        entry("escape_menu.status.battle", "The battle continues");

    /// Section 10.10: the status line, online, on the Result screen while its
    /// countdown runs.
    pub(crate) const NEXT_ROUND: TextEntry = entry("escape_menu.status.next_round", "Next round in M:SS");

    /// Section 10.10: the status line against the AI, where the menu pauses
    /// the match (section 4.1), and in a replay.
    pub(crate) const PAUSED: TextEntry = entry("escape_menu.status.paused", "Paused");
}

/// The width of the menu, in points.
const MENU_WIDTH_POINTS: f32 = 280.0;

/// Section 10.10: the status line of the menu over the match as it stands.
/// Against the AI and in a replay the menu pauses the match: "Paused".
/// Online it says what keeps running: the ban or build timer, the wait for
/// the other player, the battle, or the Result screen's countdown.
pub(crate) fn status_line(in_match: &MatchView<'_>) -> Option<String> {
    if matches!(in_match.mode, PlayMode::AgainstAi | PlayMode::Replay) {
        return Some(text(&PAUSED).to_string());
    }
    let waiting = || Some(text(&WAITING).to_string());
    match &in_match.phase {
        PhaseView::Ban(ban) => match (ban.stage, ban.timer_left_ms) {
            (BanStage::Choosing, Some(left)) => {
                Some(fill(&BAN_TIMER, &[(TIME, &clock(u64::from(left)))]))
            }
            _ => waiting(),
        },
        PhaseView::Build(build) => match (build.stage, build.timer_left_ms) {
            (BuildStage::Planning, Some(left)) => {
                Some(fill(&BUILD_TIMER, &[(TIME, &clock(u64::from(left)))]))
            }
            _ => waiting(),
        },
        PhaseView::Battle(_) => Some(text(&BATTLE_CONTINUES).to_string()),
        PhaseView::Result(result) => match result.clock {
            ResultClock::Running { left_ms } => {
                Some(fill(&NEXT_ROUND, &[(TIME, &clock(u64::from(left_ms)))]))
            }
            ResultClock::NotStarted | ResultClock::WaitingForHost => waiting(),
        },
        PhaseView::GameOver(_) => None,
    }
}

/// Why Surrender is disabled, if it is (R7.21). On the Result screen the
/// note speaks of confirming only while the debug tools are on (Q203).
fn surrender_note(blocked: SurrenderBlocked, debug_tools: bool) -> &'static str {
    match blocked {
        SurrenderBlocked::RoundBeingConfirmed if debug_tools => text(&ROUND_BEING_CONFIRMED),
        SurrenderBlocked::RoundBeingConfirmed => text(&NOT_ON_RESULT_SCREEN),
        SurrenderBlocked::OtherPlayerLeft => text(&OTHER_PLAYER_LEFT),
    }
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    context.out.menu_open = true;
    let Place::Match(in_match) = &context.input.view.place else {
        return;
    };
    let escape = in_match.escape;
    // Section 13.3: a replay's menu offers Resume, Settings and Leave
    // replay. Nothing is lost by leaving one, so it asks no question.
    let replay = in_match.mode == PlayMode::Replay;
    let debug_tools = context.input.app.debug_tools;
    let status = status_line(in_match);
    let ctx = context.egui.clone();
    let opening = context.opened && focus::focused(&ctx).is_none();
    let mut asked = None;
    let mut resume = false;
    let mut settings = false;
    let mut feedback = false;
    let mut leave_replay = false;
    let mut units = false;
    let mut icon_rect = None;
    egui::Modal::new(layer_id()).show(&ctx, |ui| {
        ui.set_width(MENU_WIDTH_POINTS);
        ui.vertical_centered_justified(|ui| {
            let heading = ui.heading(text(&HEADING));
            // Section 10.10: the Units icon at the menu's top right, beside
            // its heading; it is added last, so it is the last stop.
            icon_rect = Some(egui::Rect::from_min_size(
                egui::pos2(
                    ui.max_rect().right() - ICON_BUTTON_POINTS,
                    heading.rect.center().y - ICON_BUTTON_POINTS / 2.0,
                ),
                egui::Vec2::splat(ICON_BUTTON_POINTS),
            ));
            ui.add_space(ITEM_SPACING_POINTS);
            let resume_button = ui.button(text(&RESUME));
            if opening {
                // Section 10.1: focus on the first control when the menu
                // opens. The router's own start does not reach a dialog in
                // the frame it first appears; focus given back to the
                // control that opened Settings is left alone.
                resume_button.request_focus();
            }
            resume = resume_button.clicked();
            settings = ui.button(text(&SETTINGS)).clicked();
            feedback = ui.button(text(&SEND_FEEDBACK)).clicked();
            if replay {
                leave_replay = ui.button(text(&LEAVE_REPLAY)).clicked();
            } else {
                let surrender = ui.add_enabled(
                    escape.surrender.is_ok(),
                    egui::Button::new(text(&SURRENDER)),
                );
                if let Err(blocked) = escape.surrender {
                    ui.label(small_muted(surrender_note(blocked, debug_tools)));
                }
                if surrender.clicked() {
                    asked = Some(Confirming::Surrender);
                }
                if ui.button(text(&LEAVE)).clicked() {
                    asked = Some(Confirming::Leave);
                }
            }
            if let Some(status) = &status {
                ui.add_space(ITEM_SPACING_POINTS);
                ui.label(RichText::new(status).color(colour(COLOURS.muted_text)));
            }
            if let Some(rect) = icon_rect {
                units = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                        crate::base::pieces::units_icon_button(ui, false)
                    })
                    .inner
                    .clicked();
            }
        });
    });
    if resume {
        context.close();
    }
    if settings {
        context.open(Screen::Settings);
    }
    if feedback {
        context.open(Screen::Feedback);
    }
    if units {
        context.open(Screen::Units);
    }
    if leave_replay {
        context.out.commands.push(Command::Leave);
    }
    let Some(confirming) = state.confirming else {
        // The question opens from the next frame, so that the click that
        // asked for it does not take focus from its Cancel button.
        state.confirming = asked;
        if asked.is_some() {
            ctx.request_repaint();
        }
        return;
    };
    answer_question(context, state, confirming, escape);
}

/// The question that is open over the menu (section 10.10), "Surrender?" or
/// "Leave match?", and what its answer does.
fn answer_question(
    context: &mut ScreenContext<'_, '_>,
    state: &mut State,
    confirming: Confirming,
    escape: EscapeOptions,
) {
    let (question, action, command) = match confirming {
        Confirming::Surrender => (
            text(&SURRENDER_QUESTION),
            text(&SURRENDER),
            Command::Surrender,
        ),
        Confirming::Leave => {
            let question = if escape.leaving_forfeits {
                &LEAVE_FORFEITS_QUESTION
            } else {
                &LEAVE_QUESTION
            };
            (text(question), text(&LEAVE), Command::Leave)
        }
    };
    match confirmation_dialog(context, ("escape_menu", confirming), question, action) {
        Answer::Waiting => {}
        Answer::Confirmed => {
            // A surrender that became impossible while asking is not sent.
            let allowed = confirming == Confirming::Leave || escape.surrender.is_ok();
            if allowed {
                context.out.commands.push(command);
            }
            state.confirming = None;
        }
        Answer::Cancelled => state.confirming = None,
    }
}

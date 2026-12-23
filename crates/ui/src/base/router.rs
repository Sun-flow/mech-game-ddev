//! The screen router and the frame's entry point (SPECS.md sections 5.4 and
//! 10.1).
//!
//! It registers every screen module.
//!
//! # What the router does each frame
//!
//! 1. Puts the theme and the interface scale on the context.
//! 2. Closes what no longer applies: the Escape menu when the session's
//!    place is no longer Ban, Build, Battle or Result (section 10.10: "If
//!    the match reaches Game over while the menu is open, the menu ... close";
//!    an open Settings stays, and its Back then leads to whatever screen the
//!    session is on).
//! 3. Takes the frame's presses of Space where Space activates nothing: on
//!    Build, Battle and Result with nothing open over them, unless the
//!    setting "Arrow keys move packs" is on (section 12.10; Q216). Opens
//!    chat on `chat.open`, or on Enter while no control has focus
//!    (section 10.11); in the lobby, where chat is docked on the right and
//!    always open (section 10.3), these put focus in its field, and the
//!    docked panel is drawn before the lobby so the lobby lays out beside it.
//! 4. Shows the screen on top: Settings alone when it is open; otherwise the
//!    screen of the session's place, then the Escape menu over it when that
//!    is open; then chat. A screen under an open menu, dialog or panel is
//!    drawn without the frame's keys, wheel and actions, so nothing reaches
//!    it (W6).
//! 5. Gives focus to the first control of a screen that has just opened, or
//!    back to the control that opened what has just closed (section 10.1).
//! 6. Opens the Escape menu with a press of Escape that no match screen took,
//!    and closes Settings or the Escape menu with one that they did not
//!    take.
//! 7. Carries out what the screens asked (`ScreenContext::open` and
//!    `close`), from the next frame, and paints the focus ring.

use egui::{Id, Key, Modifiers};
use protocol::feedback::FeedbackScreen;
use session::Command;
use session::view::{Place, PlayMode};
use settings::Action;
use settings::Settings;

use super::context::{ScreenContext, ScreenRequest};
use super::pieces::coach::Coach;
use super::pieces::{ChatState, Looks, show_chat, show_docked_chat};
use super::{focus, scale, theme};
use crate::Screen;
use crate::debug;
use crate::frame::{AppRequest, UiInput, UiOutput};
use crate::screens;

#[cfg(test)]
mod tests;

/// The interface: every screen's state between frames. `game` makes one at
/// start and calls [`Ui::frame`] once a frame. The default is the interface
/// as it is at start, the same as [`Ui::new`].
#[derive(Debug, Default)]
pub struct Ui {
    states: States,
    /// The Feedback screen is open, over whatever screen it was opened from
    /// (section 10.14), Settings included.
    feedback: Option<Opened>,
    /// Settings is open, over whatever screen it was opened from.
    settings: Option<Opened>,
    /// The Escape menu is open, over a match screen.
    escape_menu: Option<Opened>,
    /// The Sandbox is open, from the main menu.
    sandbox: Option<Opened>,
    /// The Replays screen is open, from the main menu (section 10.16). It
    /// stays open while a replay started from it runs, so the replay
    /// returns to it, with its State as it was.
    replays: Option<Opened>,
    /// The Units guide is open (section 10.15), over the screen it was
    /// opened from: the main menu, the Escape menu or the Build screen.
    units: Option<UnitsOpened>,
    /// The debug overlay and the debug panel are shown (section 13.7).
    debug_overlay: bool,
    debug_panel: bool,
    chat: ChatState,
    /// The tutorial's coach (section 10.17).
    coach: Coach,
    /// The screen that was on top in the last frame.
    top: Option<Screen>,
    /// The screen of the session's place in the last frame, whatever was
    /// open over it.
    base: Option<Screen>,
    /// Focus was just given back to what opened a screen that closed, so the
    /// screen now on top does not start on its first control.
    focus_restored: bool,
    looks: Looks,
}

/// The state of every screen module, kept while the screen is not shown.
#[derive(Debug, Default)]
struct States {
    main_menu: screens::main_menu::State,
    lobby: screens::lobby::State,
    draft_ban: screens::draft_ban::State,
    build: screens::build::State,
    battle: screens::battle::State,
    round_result: screens::round_result::State,
    game_over: screens::game_over::State,
    settings: screens::settings::State,
    escape_menu: screens::escape_menu::State,
    feedback: screens::feedback::State,
    units: screens::units::State,
    replays: screens::replays::State,
    sandbox: screens::sandbox::State,
    debug_overlay: debug::overlay::State,
    debug_panel: debug::panel::State,
}

/// A screen open over another, with the control that opened it, to which
/// focus returns when it closes (R11.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Opened {
    opener: Option<Id>,
}

/// The Units guide open over `over`, with the control that opened it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct UnitsOpened {
    opened: Opened,
    over: Screen,
}

impl Ui {
    /// The interface as it is at start: the main menu, with nothing open.
    pub fn new() -> Ui {
        Ui::default()
    }

    /// Section 10.1, "The first frame" (A180): puts the theme and the
    /// interface scale of `settings` on `ctx`. `game` calls it before it
    /// begins each of the library's passes, so the first frame is already
    /// laid out with the theme and at the player's scale; the library takes
    /// a new scale only when a pass begins. It changes nothing when `ctx`
    /// already holds both.
    pub fn prepare(ctx: &egui::Context, settings: &Settings) {
        if !theme::is_applied(ctx) {
            theme::apply(ctx);
        }
        scale::apply(ctx, settings.display.interface_scale);
    }

    /// Section 5.4, step 5: one frame of the interface, drawn into `ctx`
    /// between the caller's begin and end of the library's frame. It shows
    /// the screen of the view's place (`Screen::for_place`), with Settings,
    /// the Escape menu, chat and the debug tools over it as they are open,
    /// and returns what the player asked for. It changes nothing but its own
    /// state: the match changes only through the commands it returns (CA4,
    /// ST5).
    pub fn frame(&mut self, ctx: &egui::Context, input: &UiInput<'_>) -> UiOutput {
        ctx.root_ui(|ui| self.frame_in(ui, input))
    }

    /// The same frame, drawn into `ui`, a region as large as the window: for
    /// a caller that already holds the library's root region, such as the
    /// interface library's test harness.
    pub(crate) fn frame_in(&mut self, ui: &mut egui::Ui, input: &UiInput<'_>) -> UiOutput {
        let ctx = ui.ctx().clone();
        if !theme::is_applied(&ctx) {
            // The caller did not call `prepare`: the pass has begun under
            // the library's own style, which `ui` holds a copy of, so the
            // theme is put on both and this pass is drawn with it (A180).
            theme::apply(&ctx);
            ui.set_style(ctx.global_style());
        }
        scale::apply(&ctx, input.settings.display.interface_scale);

        let focus_at_start = focus::focus_at_start(&ctx);
        let base = Screen::for_place(&input.view.place);
        self.note_base(base);
        self.note_keyboard_use(&ctx, base, input);
        let pauses = escape_menu_pauses(input);
        let mut out = UiOutput::default();
        self.close_what_no_longer_applies(base, pauses, &mut out);
        self.toggle_debug_tools(input);

        let mut requests = Vec::new();
        let top = self.top_screen(base);
        let opened = self.top != Some(top);
        let start_focus = opened && !std::mem::take(&mut self.focus_restored);

        let (chat_shown, docked) = self.place_chat(&ctx, base, top, input);

        // Section 12.10 (Q216): on Build, Battle and Result, with no menu,
        // dialog or panel open over them, Space activates nothing.
        let space_activates = space_activates(top, self.chat.is_open(), &ctx, input);
        if !space_activates {
            focus::drop_space_presses(&ctx);
        }

        let quiet = UiInput {
            actions: &[],
            ..*input
        };
        // Section 10.17: the coach of the tutorial's match says which step
        // shows before the screen is drawn.
        let covered = self.screen_open_over() || self.chat.is_open();
        let leaving_asked = self.coach.begin(&ctx, input, base, covered);
        if self.coach.hands_focus() && !covered {
            // Section 10.17, "Keyboard": the panel went away while it had
            // focus, which goes to the control the screen names (A155).
            match base {
                Screen::Build => screens::build::focus_field(&ctx),
                Screen::Battle => self.states.battle.focus_speed(),
                Screen::RoundResult => self.states.round_result.focus_continue(),
                _ => {}
            }
        }
        let mut frame = Frame {
            ctx: &ctx,
            ui,
            out: &mut out,
            requests: &mut requests,
            looks: self.looks,
        };

        // Section 10.14 (Q229): `feedback.open` opens the Feedback screen on
        // every screen while no text field has focus (`game` then produces
        // no action) and no dialog is showing.
        if self.feedback.is_none()
            && input.actions.contains(&Action::FeedbackOpen)
            && !self.dialog_showing(&ctx)
        {
            frame.requests.push(ScreenRequest::Open(Screen::Feedback));
        }

        if self.feedback.is_some() {
            // The screen takes Escape itself: Cancel, after its question
            // when answers were given, or Done.
            if start_focus {
                focus::start_on_first_control(&ctx);
            }
            frame.show(&mut self.states, Screen::Feedback, input, opened);
        } else if self.settings.is_some() {
            if start_focus {
                focus::start_on_first_control(&ctx);
            }
            frame.show(&mut self.states, Screen::Settings, input, opened);
            frame.close_on_free_escape();
        } else if self.units.is_some() {
            // Section 10.15: the guide is over the screen that opened it,
            // which is drawn as it is but takes no input (W6).
            without_keys(&ctx, || {
                frame.show(&mut self.states, base, &quiet, false);
                if self.escape_menu.is_some() {
                    frame.show(&mut self.states, Screen::EscapeMenu, &quiet, false);
                }
            });
            if start_focus {
                // The guide puts focus on its chosen kind (section 10.15).
                focus::clear(&ctx);
            }
            frame.show(&mut self.states, Screen::Units, input, opened);
            frame.close_on_free_escape();
        } else if self.escape_menu.is_some() {
            without_keys(&ctx, || {
                frame.show(&mut self.states, base, &quiet, false);
            });
            if start_focus {
                focus::start_on_first_control(&ctx);
            }
            frame.show(&mut self.states, Screen::EscapeMenu, input, opened);
            frame.close_on_free_escape();
        } else {
            // The coach's question takes Escape before the screen under it
            // (section 10.17), which is then drawn as under chat.
            if leaving_asked {
                self.coach.ask(&mut frame.context(input, false));
            }
            let under_chat = self.chat.is_open() || leaving_asked;
            if start_focus {
                focus::start_on_first_control(&ctx);
            }
            if docked {
                frame.docked_chat(&mut self.chat, input);
                frame.show(&mut self.states, top, input, opened);
            } else if under_chat {
                without_keys(&ctx, || {
                    frame.show(&mut self.states, top, &quiet, opened);
                });
            } else {
                frame.show(&mut self.states, top, input, opened);
            }
            if chat_shown && !docked {
                frame.chat(&mut self.chat, input);
            }
            if top == base && Screen::ESCAPE_MENU_OVER.contains(&base) && focus::take_escape(&ctx) {
                frame.requests.push(ScreenRequest::Open(Screen::EscapeMenu));
            } else if matches!(top, Screen::Sandbox | Screen::Replays) {
                frame.close_on_free_escape();
            }
        }
        self.coach
            .finish(frame.ui, input, frame.out, self.units.is_some());
        if input.app.debug_tools {
            if self.debug_overlay {
                frame.show_debug_overlay(&mut self.states, input);
            }
            if self.debug_panel {
                frame.show_debug_panel(&mut self.states, input);
            }
        }

        out.menu_open |= self.screen_open_over() || self.chat.is_open();
        self.top = Some(top);
        if !requests.is_empty() {
            // A request takes effect in the next frame: ask for it now.
            ctx.request_repaint();
        }
        for request in requests {
            self.carry_out(&ctx, request, base, top, input, pauses, &mut out);
        }
        focus::end_frame(&ctx);
        out.text_field_focused = ctx.text_edit_focused();
        // Section 12.10 (Q153, Q156): the Space and arrow keys a focused
        // control used, which `game` then leaves alone. While a text field
        // has focus or a menu is open `game` produces no action anyway.
        // Where Space activates nothing no control used it, so its binding
        // fires whatever has focus (Q216).
        let space_owner = focus_at_start.filter(|_| space_activates);
        let keys_taken = focus::keys_taken(&ctx, space_owner);
        if !out.text_field_focused && !out.menu_open {
            out.keys_taken = keys_taken;
        }
        // Section 12.10 (Q171): W, A, S and D move through menus and groups
        // in the next frame, but not on Build, Battle and Result themselves
        // (where they pan), and never while a text field has focus.
        let panning =
            matches!(top, Screen::Build | Screen::Battle | Screen::RoundResult) && !out.menu_open;
        focus::set_wasd_moves(&ctx, !panning && !out.text_field_focused);
        out
    }

    /// Tells the Result and Game over screens when they open: when the
    /// session's place comes to them from another screen. A menu, Settings
    /// or the Feedback screen closing over them is not an opening, though
    /// it sets `ScreenContext::opened`; what they keep only "each time the
    /// screen opens" (the measure switch, R18.14) starts again here.
    fn note_base(&mut self, base: Screen) {
        if self.base != Some(base) {
            match base {
                Screen::RoundResult => self.states.round_result.opens(),
                Screen::GameOver => self.states.game_over.opens(),
                _ => {}
            }
        }
        self.base = Some(base);
    }

    /// Section 10.1, "Focus" (A155): notes whether the keyboard is in use,
    /// so the focus ring shows, and sets how a focused control is outlined.
    /// The first step of a frame.
    fn note_keyboard_use(&self, ctx: &egui::Context, base: Screen, input: &UiInput<'_>) {
        // On Build, Battle and Result with nothing open over them the arrow
        // keys pan, so they do not count there.
        let top = self.top_screen(base);
        let in_game = matches!(top, Screen::Build | Screen::Battle | Screen::RoundResult)
            && !self.chat.is_open();
        focus::note_keyboard_use(ctx, in_game, input.settings.controls.arrows_move_packs);
        // A focused control lights up like a hovered one only while the
        // keyboard is in use, or while the pointer is on it or pressed.
        let pointed = focus::focused(ctx)
            .and_then(|id| ctx.read_response(id))
            .is_some_and(|response| response.hovered());
        let pressed = ctx.input(|input| input.pointer.any_down());
        theme::quiet_focus(ctx, !focus::ring_shown(ctx) && !pointed && !pressed);
    }

    /// Whether a screen is open over the session's own: the Feedback
    /// screen, Settings, the Units guide or the Escape menu.
    fn screen_open_over(&self) -> bool {
        self.feedback.is_some()
            || self.settings.is_some()
            || self.units.is_some()
            || self.escape_menu.is_some()
    }

    /// Decides where chat is this frame and opens or closes its panel for
    /// it: whether chat is shown at all, and whether it is the lobby's
    /// docked panel.
    fn place_chat(
        &mut self,
        ctx: &egui::Context,
        base: Screen,
        top: Screen,
        input: &UiInput<'_>,
    ) -> (bool, bool) {
        // Section 10.14: chat is hidden while the Feedback screen is open.
        let chat_shown = input.view.online.chat.is_some() && !self.screen_open_over();
        // Section 10.11, "In the lobby": chat is docked on the right and always
        // open; elsewhere it is the closed lines and the panel of 10.11.
        let docked = chat_shown && base == Screen::Lobby && top == Screen::Lobby;
        if docked {
            self.chat.close(ctx);
            if self.chat_asked(ctx, input) {
                self.chat.focus_docked_field(ctx);
            }
        } else if chat_shown {
            if !self.chat.is_open() && self.chat_asked(ctx, input) {
                self.chat.open(ctx);
            }
        } else {
            self.chat.close(ctx);
        }
        (chat_shown, docked)
    }

    /// The screen on top: the Feedback screen, Settings, the Units guide,
    /// the Escape menu, the Sandbox, the Replays screen while the session is
    /// at the main menu, or the screen of the session's place.
    fn top_screen(&self, base: Screen) -> Screen {
        if self.feedback.is_some() {
            Screen::Feedback
        } else if self.settings.is_some() {
            Screen::Settings
        } else if self.units.is_some() {
            Screen::Units
        } else if self.escape_menu.is_some() {
            Screen::EscapeMenu
        } else if self.sandbox.is_some() {
            Screen::Sandbox
        } else if self.replays.is_some() && base == Screen::MainMenu {
            Screen::Replays
        } else {
            base
        }
    }

    /// Closes the Escape menu with any confirmation in it, and gives what
    /// opened it. Where the menu paused the match, closing it resumes (the
    /// `SetPaused` command: "closing it resumes them").
    fn close_escape_menu(&mut self, pauses: bool, out: &mut UiOutput) -> Option<Opened> {
        let menu = self.escape_menu.take();
        self.states.escape_menu = screens::escape_menu::State::default();
        if pauses {
            out.commands.push(Command::SetPaused(false));
        }
        menu
    }

    /// Section 10.10: the Escape menu, and any confirmation in it, closes
    /// when the match leaves Ban, Build, Battle and Result; Settings stays.
    fn close_what_no_longer_applies(&mut self, base: Screen, pauses: bool, out: &mut UiOutput) {
        if self.escape_menu.is_some() && !Screen::ESCAPE_MENU_OVER.contains(&base) {
            self.close_escape_menu(pauses, out);
        }
        // Section 10.15, "Closed by the screen": the guide closes with what
        // opened it. Focus goes where the screen now shown puts it.
        if let Some(units) = self.units {
            let still_there = match units.over {
                Screen::EscapeMenu => self.escape_menu.is_some(),
                Screen::Build => base == Screen::Build && self.escape_menu.is_none(),
                over => base == over,
            };
            if !still_there {
                self.units = None;
            }
        }
    }

    /// Section 13.7: `debug.overlay` and `debug.panel` show and hide the
    /// debug tools. `game` produces them only with the debug tools on.
    fn toggle_debug_tools(&mut self, input: &UiInput<'_>) {
        for action in input.actions {
            match action {
                Action::DebugOverlay => self.debug_overlay = !self.debug_overlay,
                Action::DebugPanel => self.debug_panel = !self.debug_panel,
                _ => {}
            }
        }
    }

    /// Whether a dialog showed in the last frame (section 10.14: "no dialog
    /// is showing"): a modal layer other than the Escape menu itself, such
    /// as a question of the Escape menu or of Settings, the Join panel or
    /// the chat panel.
    fn dialog_showing(&self, ctx: &egui::Context) -> bool {
        let menu_alone = self.escape_menu.is_some()
            && self.settings.is_none()
            && !self.states.escape_menu.is_asking();
        ctx.memory(|memory| memory.top_modal_layer())
            .is_some_and(|layer| {
                let menu = menu_alone && layer.id == screens::escape_menu::layer_id();
                // The Units guide is a panel, not a dialog (section 10.15).
                let guide = self.units.is_some() && layer.id == screens::units::layer_id();
                !(menu || guide)
            })
    }

    /// Section 10.11: whether the player asks for chat this frame:
    /// `chat.open`, or the Enter key while no control of the interface has
    /// keyboard focus (the press is taken). It opens the panel, or in the
    /// lobby puts focus in the docked field.
    fn chat_asked(&self, ctx: &egui::Context, input: &UiInput<'_>) -> bool {
        let asked = input.actions.contains(&Action::ChatOpen);
        let enter = focus::focused(ctx).is_none()
            && ctx.input_mut(|keys| keys.consume_key(Modifiers::NONE, Key::Enter));
        asked || enter
    }

    /// Carries out one screen request, where section 10.1's flow allows it.
    #[expect(
        clippy::too_many_arguments,
        reason = "the frame's facts a request is checked against"
    )]
    fn carry_out(
        &mut self,
        ctx: &egui::Context,
        request: ScreenRequest,
        base: Screen,
        top: Screen,
        input: &UiInput<'_>,
        pauses: bool,
        out: &mut UiOutput,
    ) {
        let opener = Opened {
            opener: focus::focused(ctx),
        };
        match request {
            ScreenRequest::Open(Screen::Feedback) if self.feedback.is_none() => {
                let under = match self.units {
                    Some(units) if top == Screen::Units => units.over,
                    _ => top,
                };
                let screen = feedback_screen(under, base, input);
                self.open_feedback(opener, screen, false, out);
            }
            ScreenRequest::OpenFeedbackAfterCrash
                if self.feedback.is_none() && top == Screen::MainMenu =>
            {
                self.open_feedback(opener, FeedbackScreen::Other, true, out);
            }
            ScreenRequest::Open(Screen::Settings)
                if self.settings.is_none() && Screen::SETTINGS_FROM.contains(&top) =>
            {
                self.settings = Some(opener);
            }
            ScreenRequest::Open(Screen::EscapeMenu)
                if self.escape_menu.is_none()
                    && self.settings.is_none()
                    && top == base
                    && Screen::ESCAPE_MENU_OVER.contains(&base) =>
            {
                self.escape_menu = Some(opener);
                if pauses {
                    out.commands.push(Command::SetPaused(true));
                }
            }
            ScreenRequest::Open(Screen::Units)
                if self.units.is_none() && Screen::UNITS_FROM.contains(&top) =>
            {
                self.units = Some(UnitsOpened {
                    opened: opener,
                    over: top,
                });
            }
            ScreenRequest::Open(Screen::Sandbox)
                if self.sandbox.is_none() && top == Screen::MainMenu && input.app.debug_tools =>
            {
                self.sandbox = Some(opener);
            }
            ScreenRequest::Open(Screen::Replays)
                if self.replays.is_none() && top == Screen::MainMenu =>
            {
                self.replays = Some(opener);
                self.states.replays = screens::replays::State::default();
            }
            ScreenRequest::Close => {
                let closed = if let Some(feedback) = self.feedback.take() {
                    self.states.feedback = screens::feedback::State::default();
                    Some(feedback)
                } else if let Some(settings) = self.settings.take() {
                    Some(settings)
                } else if let Some(units) = self.units.take() {
                    Some(units.opened)
                } else if self.escape_menu.is_some() {
                    self.close_escape_menu(pauses, out)
                } else if let Some(replays) = self.replays.take() {
                    Some(replays)
                } else {
                    self.sandbox.take()
                };
                if let Some(closed) = closed {
                    focus::restore(ctx, closed.opener);
                    self.focus_restored = true;
                }
            }
            ScreenRequest::Open(screen) => {
                tracing::debug!(?screen, ?top, "a screen asked for a screen it cannot open");
            }
            ScreenRequest::OpenFeedbackAfterCrash => {
                tracing::debug!(
                    ?top,
                    "the crash offer asked for feedback away from the menu"
                );
            }
        }
    }

    /// Opens the Feedback screen over what is on top, with Where set to
    /// `screen`, and asks `game` for the files it offers (section 10.14).
    fn open_feedback(
        &mut self,
        opener: Opened,
        screen: FeedbackScreen,
        after_crash: bool,
        out: &mut UiOutput,
    ) {
        self.feedback = Some(opener);
        self.states.feedback = screens::feedback::State::opening(screen, after_crash);
        out.requests.push(AppRequest::OpenFeedback { after_crash });
    }
}

/// Section 10.14: Where starts on "the screen it was opened over (under the
/// escape menu, the screen beneath it; the Reveal wait is `build`)"; any
/// screen of a replay is "Replay", and the Sandbox, a debug screen, is
/// "Somewhere else".
fn feedback_screen(top: Screen, base: Screen, input: &UiInput<'_>) -> FeedbackScreen {
    let replay = matches!(
        &input.view.place,
        Place::Match(in_match) if in_match.mode == PlayMode::Replay
    );
    let screen = if top == Screen::EscapeMenu { base } else { top };
    match screen {
        Screen::Settings => FeedbackScreen::Settings,
        // The Replays screen is a screen of replays: "Replay" is the
        // nearest choice of Where.
        Screen::Replays => FeedbackScreen::Replay,
        _ if replay => FeedbackScreen::Replay,
        Screen::MainMenu => FeedbackScreen::MainMenu,
        Screen::Lobby => FeedbackScreen::Lobby,
        Screen::DraftBan => FeedbackScreen::DraftBan,
        Screen::Build => FeedbackScreen::Build,
        Screen::Battle => FeedbackScreen::Battle,
        Screen::RoundResult => FeedbackScreen::Result,
        Screen::GameOver => FeedbackScreen::GameOver,
        Screen::EscapeMenu | Screen::Feedback | Screen::Units | Screen::Sandbox => {
            FeedbackScreen::Other
        }
    }
}

/// Whether the Escape menu pauses the match while it is open: against the AI
/// (section 4.1) and in a replay (section 13.3, "as against the AI"). In an
/// online match time keeps running.
fn escape_menu_pauses(input: &UiInput<'_>) -> bool {
    matches!(
        &input.view.place,
        Place::Match(in_match) if matches!(in_match.mode, PlayMode::AgainstAi | PlayMode::Replay)
    )
}

/// Section 10.1 (W1) and section 12.10 (Q156, Q216): whether Space
/// activates the focused control this frame, as Enter does. It does in
/// menus, the lobby, dialogs and on every screen but Build, Battle and
/// Result; the escape menu, Settings or the chat panel open over one of
/// those three counts as a menu, and `top` is then not that screen or
/// `chat_open` is set. On those three screens themselves it activates only
/// with the setting "Arrow keys move packs" on. A text field keeps every
/// key (section 5.4).
fn space_activates(top: Screen, chat_open: bool, ctx: &egui::Context, input: &UiInput<'_>) -> bool {
    let in_game = matches!(top, Screen::Build | Screen::Battle | Screen::RoundResult);
    !in_game || chat_open || input.settings.controls.arrows_move_packs || ctx.text_edit_focused()
}

/// Runs `draw` with the frame's keys, text and wheel taken away, and puts
/// them back after: a screen under an open menu, dialog or panel gets no
/// input (W6).
fn without_keys(ctx: &egui::Context, draw: impl FnOnce()) {
    let (events, keys_down, scroll) = ctx.input_mut(|input| {
        (
            std::mem::take(&mut input.events),
            std::mem::take(&mut input.keys_down),
            std::mem::take(&mut input.smooth_scroll_delta),
        )
    });
    draw();
    ctx.input_mut(|input| {
        input.events = events;
        input.keys_down = keys_down;
        input.smooth_scroll_delta = scroll;
    });
}

/// What one frame draws with: the context, the region, the output being
/// gathered and the screens' requests.
struct Frame<'f> {
    ctx: &'f egui::Context,
    ui: &'f mut egui::Ui,
    out: &'f mut UiOutput,
    requests: &'f mut Vec<ScreenRequest>,
    looks: Looks,
}

impl Frame<'_> {
    /// A screen's context for this frame.
    fn context<'a, 'b>(
        &'a mut self,
        input: &'a UiInput<'b>,
        opened: bool,
    ) -> ScreenContext<'a, 'b> {
        ScreenContext {
            egui: self.ctx,
            input,
            out: self.out,
            ui: self.ui,
            opened,
            screen_requests: self.requests,
            looks: self.looks,
        }
    }

    /// Shows one screen: every screen module is registered here.
    fn show(&mut self, states: &mut States, screen: Screen, input: &UiInput<'_>, opened: bool) {
        let mut context = self.context(input, opened);
        let context = &mut context;
        match screen {
            Screen::MainMenu => screens::main_menu::show(context, &mut states.main_menu),
            Screen::Lobby => screens::lobby::show(context, &mut states.lobby),
            Screen::DraftBan => screens::draft_ban::show(context, &mut states.draft_ban),
            Screen::Build => screens::build::show(context, &mut states.build),
            Screen::Battle => screens::battle::show(context, &mut states.battle),
            Screen::RoundResult => screens::round_result::show(context, &mut states.round_result),
            Screen::GameOver => screens::game_over::show(context, &mut states.game_over),
            Screen::Settings => screens::settings::show(context, &mut states.settings),
            Screen::EscapeMenu => screens::escape_menu::show(context, &mut states.escape_menu),
            Screen::Feedback => screens::feedback::show(context, &mut states.feedback),
            Screen::Units => screens::units::show(context, &mut states.units),
            Screen::Replays => screens::replays::show(context, &mut states.replays),
            Screen::Sandbox => screens::sandbox::show(context, &mut states.sandbox),
        }
    }

    /// Chat over the screen (section 10.11).
    fn chat(&mut self, chat: &mut ChatState, input: &UiInput<'_>) {
        let mut context = self.context(input, false);
        show_chat(&mut context, chat);
    }

    /// Chat docked in the lobby (section 10.3), drawn before the lobby so
    /// the lobby lays out beside it.
    fn docked_chat(&mut self, chat: &mut ChatState, input: &UiInput<'_>) {
        let mut context = self.context(input, false);
        show_docked_chat(&mut context, chat);
    }

    /// The debug overlay (section 13.7).
    fn show_debug_overlay(&mut self, states: &mut States, input: &UiInput<'_>) {
        let mut context = self.context(input, false);
        debug::overlay::show(&mut context, &mut states.debug_overlay);
    }

    /// The debug panel (section 13.7).
    fn show_debug_panel(&mut self, states: &mut States, input: &UiInput<'_>) {
        let mut context = self.context(input, false);
        debug::panel::show(&mut context, &mut states.debug_panel);
    }

    /// Section 10.1: Escape "goes back": a press the open screen did not
    /// take closes it.
    fn close_on_free_escape(&mut self) {
        if focus::take_escape(self.ctx) {
            self.requests.push(ScreenRequest::Close);
        }
    }
}

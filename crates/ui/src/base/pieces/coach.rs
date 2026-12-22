//! The tutorial's coach (SPECS.md section 10.17; UI26): the panel in the
//! upper left corner of the arena view, its twelve steps and the highlight
//! on what a step is about.
//!
//! The tutorial is a real match that `game` started
//! (`AppStatus::tutorial`); nothing here changes the match. The router
//! keeps one [`Coach`] and calls [`Coach::begin`] before the screen is
//! drawn and [`Coach::finish`] after it. Between the two the screens do
//! three small things:
//!
//! - a screen that shows what a step points at calls [`mark`] with the
//!   control's rectangle, which paints the highlight there when the step
//!   showing names that [`Target`];
//! - the Build screen calls [`reserve`] after the field and [`panel`]
//!   after the info box, so the panel is painted over the field and under
//!   the box, and is a stop after both in the Tab order;
//! - the Game over screen asks [`complete`].
//!
//! On the Battle and Round result screens the router draws the panel
//! itself, after the screen, so it is their last stop.

use egui::layers::ShapeIdx;
use egui::{
    Color32, Context, Id, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui,
    WidgetInfo,
};
use protocol::MatchId;
use session::Command;
use session::draft::gold_left;
use session::view::{BuildStage, MatchView, PhaseView, Place, PlayMode};
use settings::Action;
use sim::{PackId, UnitId, Vec2};

use super::{
    COACH_LEAVE, COACH_LEAVE_CONFIRM, COACH_LEAVE_QUESTION, COACH_LEAVE_STAY, COACH_NEXT,
    COACH_SKIP, COACH_STEP_3_NO_KEY, COACH_STEP_OF, COACH_STEPS, NUMBER, dialog_buttons, fill,
    key_label, question_over_screen,
};
use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::focus::{self, GroupAxis};
use crate::base::scale;
use crate::base::theme::{
    BUTTON_PADDING_POINTS, COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS,
    DIVIDER, ITEM_SPACING_POINTS, PANEL_CORNER_RADIUS_POINTS, PANEL_MARGIN_POINTS, colour, font,
    outline_stroke,
};
use crate::frame::{AppRequest, UiInput, UiOutput};

#[cfg(test)]
mod tests;

/// How many steps the tutorial has.
pub(crate) const STEPS: usize = COACH_STEPS.len();

/// The panel's width, in points.
pub(crate) const PANEL_WIDTH_POINTS: f32 = 320.0;

/// The panel's distance from the arena view's left and top edges, in
/// points.
pub(crate) const PANEL_EDGE_POINTS: f32 = 10.0;

/// The highlight's width, in points.
pub(crate) const HIGHLIGHT_WIDTH_POINTS: f32 = 2.0;

/// How far outside its target the highlight is drawn, in points.
pub(crate) const HIGHLIGHT_GAP_POINTS: f32 = 3.0;

/// Step 4: how long a pack is selected before the step ends, in
/// milliseconds.
pub(crate) const SELECTED_MS: u64 = 3_000;

/// Step 7: how long the step shows before it ends, in milliseconds.
pub(crate) const BATTLE_MS: u64 = 10_000;

/// Step 5: the gold under which the step ends.
pub(crate) const GOLD_SPENT_UNDER: u32 = 100;

/// The placeholder of the step's number in [`COACH_STEP_OF`].
const STEP_NUMBER: &str = "K";

/// The placeholder of the rotate key in the third step's text.
const KEY: &str = "KEY";

/// What a step's highlight is on (section 10.17, "The steps").
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Target {
    /// Every player's life points in the top bar.
    LifePoints,
    /// The shop's Strikers item.
    Strikers,
    /// The local player's deploy zone.
    DeployZone,
    /// The info box.
    InfoBox,
    /// The gold in the Build screen's top bar.
    Gold,
    /// Lock in.
    LockIn,
    /// The players' life point lines of the Round result.
    LifePointLines,
    /// The opponent's deploy zone.
    EnemyZone,
    /// The info box's row of tiles.
    Tiles,
    /// The first of the player's packs that can level.
    LevelPack,
}

/// One row of the step table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Step {
    /// The screen it shows on.
    screen: Screen,
    /// The first round it shows in.
    from_round: u32,
    /// What its highlight is on.
    target: Option<Target>,
    /// Only the button ends it, which then reads "Next".
    next: bool,
    /// It ends when its screen goes after it has shown: the battle's end,
    /// the Round result closing, the build phase over.
    ends_with_screen: bool,
}

const fn step(screen: Screen, from_round: u32, target: Option<Target>) -> Step {
    Step {
        screen,
        from_round,
        target,
        next: false,
        ends_with_screen: false,
    }
}

/// Section 10.17, "The steps", in order.
const TABLE: [Step; STEPS] = [
    Step {
        next: true,
        ..step(Screen::Build, 1, Some(Target::LifePoints))
    },
    step(Screen::Build, 1, Some(Target::Strikers)),
    // Packs of earlier rounds cannot be moved, so in a later round the
    // step could have nothing to drag: it ends with the build phase it
    // showed in (P61.12).
    Step {
        ends_with_screen: true,
        ..step(Screen::Build, 1, Some(Target::DeployZone))
    },
    step(Screen::Build, 1, Some(Target::InfoBox)),
    step(Screen::Build, 1, Some(Target::Gold)),
    Step {
        ends_with_screen: true,
        ..step(Screen::Build, 1, Some(Target::LockIn))
    },
    Step {
        ends_with_screen: true,
        ..step(Screen::Battle, 1, None)
    },
    Step {
        ends_with_screen: true,
        ..step(Screen::RoundResult, 1, Some(Target::LifePointLines))
    },
    step(Screen::Build, 2, Some(Target::EnemyZone)),
    step(Screen::Build, 2, Some(Target::Tiles)),
    Step {
        ends_with_screen: true,
        ..step(Screen::Build, 3, Some(Target::LevelPack))
    },
    Step {
        next: true,
        ..step(Screen::Build, 3, None)
    },
];

/// The coach's state between frames: which step the tutorial's match is
/// at, and what the steps that count time or moves have seen.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Coach {
    /// The match this state is of: another match starts at step 1.
    match_id: Option<MatchId>,
    /// The step reached, from 0; [`STEPS`] once the last has ended.
    step: usize,
    /// The step reached has shown.
    seen: bool,
    /// How long the step has shown with nothing open over the screen.
    shown_ms: u64,
    /// How long a pack has been selected while the step showed.
    selected_ms: u64,
    /// The clock at the last frame the step showed.
    last_ms: Option<u64>,
    /// Step 3: the round whose packs `bought` lists.
    bought_round: u32,
    /// Step 3: where each pack of this round's plan stood, and how it was
    /// turned, when the plan first held it.
    bought: Vec<(UnitId, Vec2, bool)>,
    /// "Leave the tutorial?" is asked.
    asking: bool,
    /// The match was paused for the question, and not yet resumed.
    paused: bool,
    /// `game` has been told that step 12 was reached.
    told_seen: bool,
    /// The panel's two buttons, one stop in the Tab order.
    group: focus::Group,
    /// The screen on which one of the panel's buttons had focus in the
    /// last frame.
    focus_in: Option<Screen>,
    /// The panel has gone from under the focus: the router hands focus to
    /// the screen's named control ([`Coach::hands_focus`]).
    hands_focus: bool,
}

/// What the coach and the screens share during one frame, kept on the
/// context.
#[derive(Clone, PartialEq, Debug, Default)]
struct Shared {
    /// The step whose panel shows this frame, from 0.
    step: Option<usize>,
    /// What this frame's highlight is on.
    target: Option<Target>,
    /// The highlight's opacity.
    opacity: f32,
    /// The step's text.
    words: String,
    /// A menu, a dialog or the guide is open over the screen: the panel is
    /// drawn but is no stop.
    covered: bool,
    /// The panel's buttons.
    group: focus::Group,
    /// One of the panel's buttons has focus this frame.
    focused: bool,
    /// The rectangles marked for `target` this frame.
    marks: Vec<Rect>,
    /// Where the panel was drawn this frame.
    panel: Option<Rect>,
    /// Where the panel was drawn in the last frame, while a step still
    /// shows: where it is until this frame draws it.
    last_panel: Option<Rect>,
    /// Step 3 or 4 shows for the first time: the Build screen deselects.
    deselect: bool,
    /// The button pressed this frame.
    pressed: Option<Press>,
    /// Step 12 was reached or passed (section 10.8).
    complete: bool,
}

/// A press of one of the panel's buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Press {
    /// "Skip step" or "Next".
    Skip,
    /// "Leave tutorial".
    Leave,
}

fn shared_id() -> Id {
    Id::unique("coach::shared")
}

fn read<T>(ctx: &Context, read: impl FnOnce(&Shared) -> T) -> Option<T> {
    ctx.data(|data| data.get_temp::<Shared>(shared_id()))
        .map(|shared| read(&shared))
}

/// Section 10.8: whether the tutorial's match reached or passed step 12,
/// so Game over says "Tutorial complete". False outside the tutorial.
pub(crate) fn complete(ctx: &Context) -> bool {
    read(ctx, |shared| shared.complete).unwrap_or(false)
}

/// Where the frame of the last stat card is kept (section 10.17, step 4).
fn stat_card_note_id() -> Id {
    Id::unique("coach::stat_card_shown")
}

/// The Build screen's info box calls this in a frame in which it shows a
/// stat's card (section 10.5), so step 4 can end on "a stat card of the
/// info box was shown". It counts only while step 4 shows with nothing
/// open over the screen; at any other step, and outside the tutorial, it
/// does nothing.
pub(crate) fn note_stat_card(ctx: &Context) {
    let counts = read(ctx, |shared| shared.step == Some(3) && !shared.covered).unwrap_or(false);
    if counts {
        let frame = ctx.cumulative_frame_nr();
        ctx.data_mut(|data| data.insert_temp(stat_card_note_id(), frame));
    }
}

/// Step 4's second ending, "a stat card was shown" (section 10.17): whether
/// the info box showed a stat's card in this frame or the one before.
fn stat_card_shown(ctx: &Context) -> bool {
    let frame = ctx.cumulative_frame_nr();
    ctx.data(|data| data.get_temp::<u64>(stat_card_note_id()))
        .is_some_and(|shown| shown + 1 >= frame)
}

impl Coach {
    /// The first of a frame's two calls, before the screen is drawn: ends
    /// the steps whose condition the match already meets and says, for the
    /// screens, which step shows and what it points at. `base` is the
    /// screen of the session's place; `covered` says that a menu, a dialog
    /// or the guide is open over it. Returns whether "Leave the tutorial?"
    /// is asked, which the router then shows with [`Coach::ask`].
    pub(crate) fn begin(
        &mut self,
        ctx: &Context,
        input: &UiInput<'_>,
        base: Screen,
        covered: bool,
    ) -> bool {
        let in_match = match &input.view.place {
            Place::Match(in_match) if input.app.tutorial => in_match,
            _ => {
                *self = Coach::default();
                ctx.data_mut(|data| data.remove::<Shared>(shared_id()));
                return false;
            }
        };
        if self.match_id != Some(in_match.match_id) {
            *self = Coach {
                match_id: Some(in_match.match_id),
                ..Coach::default()
            };
        }
        self.follow_plan(in_match);
        while self.step < STEPS && self.met(in_match, base) {
            self.next_step();
        }
        let showing = (self.step < STEPS && shows(self.step, in_match, base)).then_some(self.step);
        if showing.is_none() {
            self.asking = false;
            self.last_ms = None;
        }
        // The panel went away while one of its buttons had focus, on the
        // screen that still shows.
        self.hands_focus = showing.is_none() && self.focus_in.take() == Some(base);
        let covered = covered || self.asking;
        let last_panel = read(ctx, |shared| shared.panel)
            .flatten()
            .filter(|_| showing.is_some());
        let reduced = input.settings.interface.reduced_motion;
        let shared = Shared {
            step: showing,
            target: showing
                .filter(|_| !covered)
                .and_then(|step| TABLE[step].target),
            opacity: highlight_opacity(input.now_ms, reduced),
            words: showing.map(|step| words(step, input)).unwrap_or_default(),
            covered,
            group: self.group,
            focused: false,
            marks: Vec::new(),
            panel: None,
            last_panel,
            deselect: !self.seen && matches!(showing, Some(2 | 3)),
            pressed: None,
            complete: self.step + 1 >= STEPS,
        };
        ctx.data_mut(|data| data.insert_temp(shared_id(), shared));
        self.asking
    }

    /// "Leave the tutorial?" (section 10.17), with focus on "Keep
    /// playing", which Escape answers. The router shows it before the
    /// screen, so its Escape is the dialog's. Leave sends the command the
    /// escape menu's "Leave match" sends, to a match that is then no
    /// more; any other answer lets [`Coach::finish`] resume the match.
    pub(crate) fn ask(&mut self, context: &mut ScreenContext<'_, '_>) {
        let id = Id::unique("coach::leave");
        let buttons = [text(&COACH_LEAVE_CONFIRM), text(&COACH_LEAVE_STAY)];
        let question = text(&COACH_LEAVE_QUESTION);
        let answer = question_over_screen(context, id, question, 1, |ui, opens| {
            dialog_buttons(ui, id, opens, &buttons, 1)
        });
        match answer {
            None => {}
            Some(0) => {
                self.asking = false;
                self.paused = false;
                context.out.commands.push(Command::Leave);
            }
            Some(_) => self.asking = false,
        }
    }

    /// The second call, after the screen and what is over it are drawn:
    /// draws the panel where the screen did not (Battle and Round result,
    /// in `ui`, the window's region), takes the buttons' presses and ends
    /// the step when what the player did this frame meets its condition.
    /// `guide_open` says that the Units guide is open.
    pub(crate) fn finish(
        &mut self,
        ui: &mut Ui,
        input: &UiInput<'_>,
        out: &mut UiOutput,
        guide_open: bool,
    ) {
        let ctx = ui.ctx().clone();
        // Step 12 can be reached while another screen shows, as when step
        // 11 ends with its build phase: `game` is told now.
        self.tell_seen(out);
        self.pause_while_asking(input, out);
        let Some((step, covered)) = read(&ctx, |shared| {
            shared.step.map(|step| (step, shared.covered))
        })
        .flatten() else {
            return;
        };
        if read(&ctx, |shared| shared.panel.is_none()).unwrap_or(false)
            && TABLE[step].screen != Screen::Build
        {
            let zoom = scale::zoom(input.settings.display.interface_scale);
            let arena = points_rect(out.arena_view, zoom);
            let slot = reserve(ui);
            let _ = panel(ui, out, slot, arena, None, zoom);
        }
        let Some((pressed, group, focused)) = read(&ctx, |shared| {
            (shared.pressed, shared.group, shared.focused)
        }) else {
            return;
        };
        self.group = group;
        self.focus_in = focused.then_some(TABLE[step].screen);
        self.seen = true;

        let passed = self
            .last_ms
            .map_or(0, |last| input.now_ms.saturating_sub(last));
        self.last_ms = Some(input.now_ms);
        let selected = !out.world.selection.is_empty();
        if !covered {
            self.shown_ms = self.shown_ms.saturating_add(passed);
            self.selected_ms = if selected {
                self.selected_ms.saturating_add(passed)
            } else {
                0
            };
        }

        let done = match step {
            3 => self.selected_ms >= SELECTED_MS || (!covered && stat_card_shown(&ctx)),
            6 => self.shown_ms >= BATTLE_MS,
            8 => guide_open || selects_enemy_pack(input, &out.world.selection),
            _ => false,
        };
        match pressed {
            Some(Press::Skip) => self.next_step(),
            Some(Press::Leave) => self.asking = true,
            None if done => self.next_step(),
            None => {}
        }
        self.tell_seen(out);
        self.pause_while_asking(input, out);
    }

    /// Section 10.17: "While the question is asked the match is paused, as
    /// it is under the escape menu against the AI", with the command the
    /// escape menu sends; the match is resumed when the question goes
    /// without Leave (P61.14).
    fn pause_while_asking(&mut self, input: &UiInput<'_>, out: &mut UiOutput) {
        let against_ai = matches!(
            &input.view.place,
            Place::Match(in_match) if in_match.mode == PlayMode::AgainstAi
        );
        if against_ai && self.paused != self.asking {
            self.paused = self.asking;
            out.commands.push(Command::SetPaused(self.asking));
        }
    }

    /// Section 10.17, "The setting": once step 12 is reached, whatever
    /// screen shows, `game` is told, one time for a run of the tutorial.
    fn tell_seen(&mut self, out: &mut UiOutput) {
        if self.match_id.is_some() && self.step + 1 >= STEPS && !self.told_seen {
            self.told_seen = true;
            out.requests.push(AppRequest::TutorialSeen);
        }
    }

    /// Section 10.17, "Keyboard": whether the panel went away this frame
    /// while one of its buttons had focus, as after "Skip step" on a step
    /// after which the coach waits, or "Next" on step 12. Focus is then
    /// not left on nothing (section 10.1, A155): the router gives it to
    /// the control the screen names for it. True once for each time.
    pub(crate) fn hands_focus(&mut self) -> bool {
        std::mem::take(&mut self.hands_focus)
    }

    /// The step reached, from 0; [`STEPS`] after the last.
    #[cfg(test)]
    pub(crate) fn step(&self) -> usize {
        self.step
    }

    /// A coach that has reached step `step`, from 0, of the match
    /// `match_id`.
    #[cfg(test)]
    pub(crate) fn at_step(match_id: MatchId, step: usize) -> Coach {
        Coach {
            match_id: Some(match_id),
            step,
            ..Coach::default()
        }
    }

    /// As [`Coach::at_step`], with the step's panel shown before, so the
    /// step does not deselect what the test selected.
    #[cfg(test)]
    pub(crate) fn within_step(match_id: MatchId, step: usize) -> Coach {
        Coach {
            seen: true,
            ..Coach::at_step(match_id, step)
        }
    }

    /// A coach at step `step`, from 0, of the match `match_id`, with
    /// "Leave the tutorial?" asked.
    #[cfg(test)]
    pub(crate) fn asking_at(match_id: MatchId, step: usize) -> Coach {
        Coach {
            asking: true,
            ..Coach::within_step(match_id, step)
        }
    }

    fn next_step(&mut self) {
        self.step += 1;
        self.seen = false;
        self.shown_ms = 0;
        self.selected_ms = 0;
        self.last_ms = None;
    }

    /// Step 3: notes where each pack of this round's plan stood when the
    /// plan first held it, and forgets the packs that left the plan.
    fn follow_plan(&mut self, in_match: &MatchView<'_>) {
        let PhaseView::Build(build) = &in_match.phase else {
            return;
        };
        if self.bought_round != build.round {
            self.bought_round = build.round;
            self.bought.clear();
        }
        let packs = &build.plan.packs;
        self.bought
            .retain(|(id, _, _)| packs.iter().any(|pack| pack.first_unit_id == *id));
        for pack in packs {
            if !self
                .bought
                .iter()
                .any(|(id, _, _)| *id == pack.first_unit_id)
            {
                self.bought
                    .push((pack.first_unit_id, pack.centre, pack.rotated));
            }
        }
    }

    /// Whether the step reached has ended by the state of the match: its
    /// condition is met on its own screen, which also passes over a step
    /// already met when it is reached, or its screen has gone after it
    /// showed.
    fn met(&self, in_match: &MatchView<'_>, base: Screen) -> bool {
        let row = TABLE[self.step];
        if !shows(self.step, in_match, base) {
            return row.ends_with_screen && self.seen && base != row.screen;
        }
        let PhaseView::Build(build) = &in_match.phase else {
            return false;
        };
        let slot = in_match.local_slot;
        let plan = build.plan;
        let player = in_match.state.player(slot);
        let locked = build.stage != BuildStage::Planning;
        match self.step {
            1 => !plan.packs.is_empty(),
            2 => plan.packs.iter().any(|pack| {
                self.bought.iter().any(|(id, centre, rotated)| {
                    *id == pack.first_unit_id
                        && (*centre != pack.centre || *rotated != pack.rotated)
                })
            }),
            4 => {
                let allowed = usize::try_from(in_match.state.rules.packs_per_round);
                gold_left(in_match.state, slot, plan) < GOLD_SPENT_UNDER
                    || allowed.is_ok_and(|allowed| plan.packs.len() >= allowed)
            }
            5 => locked,
            9 => !plan.techs.is_empty() || player.is_some_and(|player| !player.techs.is_empty()),
            10 => {
                locked
                    || !plan.levels.is_empty()
                    || player.is_some_and(|player| player.packs.iter().any(|pack| pack.level > 1))
            }
            _ => false,
        }
    }
}

/// Whether step `step` shows: the match is on its screen, in its first
/// round or a later one.
fn shows(step: usize, in_match: &MatchView<'_>, base: Screen) -> bool {
    let row = TABLE[step];
    let round = match &in_match.phase {
        PhaseView::Build(build) => build.round,
        _ => in_match.state.round,
    };
    base == row.screen && (row.screen != Screen::Build || round >= row.from_round)
}

/// Step 9: whether the selection holds a pack of another player.
fn selects_enemy_pack(input: &UiInput<'_>, selection: &[PackId]) -> bool {
    let Place::Match(in_match) = &input.view.place else {
        return false;
    };
    selection.iter().any(|pack| {
        in_match
            .state
            .players
            .iter()
            .filter(|player| player.slot != in_match.local_slot)
            .any(|player| player.pack_index(UnitId(pack.0)).is_some())
    })
}

/// The text of step `step`. The third names the key bound to
/// `build.rotate` at this moment, or the toolbar's Rotate when it has
/// none.
fn words(step: usize, input: &UiInput<'_>) -> String {
    if step != 2 {
        return text(&COACH_STEPS[step]).to_string();
    }
    let slots = input.settings.controls.bindings.of(Action::BuildRotate);
    match slots.iter().flatten().next() {
        Some(chord) => fill(&COACH_STEPS[step], &[(KEY, &key_label(chord))]),
        None => text(&COACH_STEP_3_NO_KEY).to_string(),
    }
}

/// The highlight's opacity at `now_ms`: between full and half once a
/// second, or full with reduced motion.
pub(crate) fn highlight_opacity(now_ms: u64, reduced_motion: bool) -> f32 {
    if reduced_motion {
        return 1.0;
    }
    let turn = (now_ms % 1_000) as f32 / 1_000.0;
    0.75 + 0.25 * (turn * std::f32::consts::TAU).cos()
}

/// A rectangle of logical pixels, as the frame's output holds the arena
/// view, in points.
fn points_rect(view: camera::ViewRect, zoom: f32) -> Rect {
    let zoom = if zoom > 0.0 { zoom } else { 1.0 };
    Rect::from_min_size(
        egui::pos2(view.x / zoom, view.y / zoom),
        egui::vec2(view.width / zoom, view.height / zoom),
    )
}

/// Marks `rect` as what `target` is on screen: when the step showing
/// points at `target`, the highlight is painted around it at once, on
/// `ui`'s layer and inside `ui`'s clip rectangle, so it lies under
/// whatever the screen draws later. A
/// screen calls it for each control a step can point at, every frame;
/// outside the tutorial it does nothing.
pub(crate) fn mark(ui: &Ui, target: Target, rect: Rect) {
    if !rect.is_positive() {
        return;
    }
    let opacity = ui.ctx().data_mut(|data| {
        let shared = data.get_temp_mut_or_default::<Shared>(shared_id());
        (shared.target == Some(target)).then(|| {
            shared.marks.push(rect);
            shared.opacity
        })
    });
    let Some(opacity) = opacity else {
        return;
    };
    // The outline is 3 points outside the target; where the region the
    // target is drawn in ends sooner (a bar's edge, the arena view's), it
    // is drawn at that edge, so it shows whole.
    let reach = HIGHLIGHT_GAP_POINTS + HIGHLIGHT_WIDTH_POINTS;
    let outer = rect.expand(reach).intersect(ui.clip_rect());
    if !outer.is_positive() {
        return;
    }
    ui.painter().rect_stroke(
        outer,
        CORNER_RADIUS_POINTS + 1,
        Stroke::new(
            HIGHLIGHT_WIDTH_POINTS,
            colour(COLOURS.focus_ring).gamma_multiply(opacity),
        ),
        StrokeKind::Inside,
    );
}

/// Section 10.17, "The selection": whether step 3 or step 4 shows for the
/// first time in this frame, so the Build screen deselects the pack that
/// buying or dragging it left selected.
pub(crate) fn deselects(ctx: &Context) -> bool {
    read(ctx, |shared| shared.deselect).unwrap_or(false)
}

/// Whether the step showing points at `target`, for a screen that must
/// work out the target's rectangle.
pub(crate) fn points_at(ctx: &Context, target: Target) -> bool {
    read(ctx, |shared| shared.target == Some(target)).unwrap_or(false)
}

/// Whether the coach panel is at `at`, a point of the window: the pointer
/// there is the panel's, not the arena's beneath it. On the Battle and
/// Round result screens the panel is drawn after the screen, so until
/// then this is where it was in the last frame. False outside the
/// tutorial and while no step shows.
pub(crate) fn covers(ctx: &Context, at: egui::Pos2) -> bool {
    read(ctx, |shared| shared.panel.or(shared.last_panel))
        .flatten()
        .is_some_and(|panel| panel.contains(at))
}

/// A screen's frame with the coach around it, as the router draws it: the
/// coach begins, asks "Leave the tutorial?" when that is open, `draw` shows
/// the screen `base`, and the coach finishes. For the screens' own tests.
#[cfg(test)]
pub(crate) fn around(
    context: &mut ScreenContext<'_, '_>,
    coach: &mut Coach,
    base: Screen,
    draw: impl FnOnce(&mut ScreenContext<'_, '_>),
) {
    let ctx = context.egui.clone();
    if coach.begin(&ctx, context.input, base, false) {
        coach.ask(context);
    }
    draw(context);
    coach.finish(context.ui, context.input, context.out, false);
}

/// The rectangles marked this frame.
#[cfg(test)]
pub(crate) fn marks(ctx: &Context) -> Vec<Rect> {
    read(ctx, |shared| shared.marks.clone()).unwrap_or_default()
}

/// Where the panel will be painted: a place in `ui`'s layer, over what is
/// drawn so far and under what is drawn after. `None` when no step shows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Slot(Option<ShapeIdx>);

/// Keeps the panel's place in the painting order of `ui`'s layer.
pub(crate) fn reserve(ui: &Ui) -> Slot {
    let shows = read(ui.ctx(), |shared| shared.step.is_some()).unwrap_or(false);
    Slot(shows.then(|| ui.painter().add(Shape::Noop)))
}

/// The part of `rect` that `cover`, a rectangle at the lower right, leaves
/// free: the larger of the part left of it and the part above it.
fn uncovered(rect: Rect, cover: Option<Rect>) -> Option<Rect> {
    let Some(cover) = cover.filter(|cover| cover.intersects(rect)) else {
        return Some(rect);
    };
    let left = Rect::from_min_max(
        rect.min,
        egui::pos2(cover.left().min(rect.right()), rect.bottom()),
    );
    let above = Rect::from_min_max(
        rect.min,
        egui::pos2(rect.right(), cover.top().min(rect.bottom())),
    );
    [left, above]
        .into_iter()
        .filter(|part| part.is_positive())
        .max_by(|a, b| a.area().total_cmp(&b.area()))
}

/// The coach panel (section 10.17, "The coach") in the upper left corner
/// of `arena`, the arena view in points, painted at `slot`. Its controls
/// are added now, so they come in the Tab order after everything `ui` holds
/// so far; `cover` is a rectangle drawn after `slot` that lies over the
/// panel where they meet (the info box), where the pointer is not the
/// panel's. The camera neither zooms nor drags over the panel. Returns
/// where the panel is, or `None` when no step shows.
pub(crate) fn panel(
    ui: &mut Ui,
    out: &mut UiOutput,
    slot: Slot,
    arena: Rect,
    cover: Option<Rect>,
    zoom: f32,
) -> Option<Rect> {
    let index = slot.0?;
    let ctx = ui.ctx().clone();
    let (step, words, covered, mut group) = read(&ctx, |shared| {
        shared
            .step
            .map(|step| (step, shared.words.clone(), shared.covered, shared.group))
    })
    .flatten()?;
    let width = PANEL_WIDTH_POINTS.min(arena.width() - 2.0 * PANEL_EDGE_POINTS);
    let inner = width - 2.0 * PANEL_MARGIN_POINTS;
    if inner <= 0.0 {
        return None;
    }
    let painter = ui.painter().clone();
    let origin = arena.min + egui::vec2(PANEL_EDGE_POINTS, PANEL_EDGE_POINTS);
    let left = origin.x + PANEL_MARGIN_POINTS;
    let mut shapes = Vec::new();

    // The first line: "Tutorial · step 3 of 12".
    let number = (step + 1).to_string();
    let count = STEPS.to_string();
    let heading = fill(&COACH_STEP_OF, &[(STEP_NUMBER, &number), (NUMBER, &count)]);
    let heading_galley = painter.layout(
        heading.clone(),
        font(&TextStyle::Small),
        colour(COLOURS.muted_text),
        inner,
    );
    let mut y = origin.y + PANEL_MARGIN_POINTS;
    let heading_rect = Rect::from_min_size(egui::pos2(left, y), heading_galley.size());
    shapes.push(Shape::galley(
        heading_rect.min,
        heading_galley,
        Color32::PLACEHOLDER,
    ));
    y = heading_rect.bottom() + ITEM_SPACING_POINTS;

    // The step's text, wrapped.
    let words_galley = painter.layout(
        words.clone(),
        font(&TextStyle::Body),
        colour(COLOURS.text),
        inner,
    );
    let lines = words_galley.rows.len();
    let words_rect = Rect::from_min_size(egui::pos2(left, y), words_galley.size());
    shapes.push(Shape::galley(
        words_rect.min,
        words_galley,
        Color32::PLACEHOLDER,
    ));
    y = words_rect.bottom() + ITEM_SPACING_POINTS + ITEM_SPACING_POINTS / 2.0;

    let buttons_top = y;
    let bottom = buttons_top + CONTROL_HEIGHT_POINTS + PANEL_MARGIN_POINTS;
    let rect = Rect::from_min_max(origin, egui::pos2(origin.x + width, bottom));

    // The panel takes the pointer where nothing lies over it, and is no
    // stop itself.
    let id = Id::unique("coach::panel");
    if let Some(free) = uncovered(rect, cover) {
        ui.interact(free, id, Sense::CLICK | Sense::DRAG);
    }
    label(ui, heading_rect, id.with("heading"), &heading);
    label(ui, words_rect, id.with("words"), &words);

    let first = if TABLE[step].next {
        &COACH_NEXT
    } else {
        &COACH_SKIP
    };
    let mut pressed = None;
    let mut focused_button = false;
    let mut x = left;
    for (at, (entry, press)) in [(first, Press::Skip), (&COACH_LEAVE, Press::Leave)]
        .into_iter()
        .enumerate()
    {
        let name = text(entry);
        let galley = painter.layout_no_wrap(
            name.to_string(),
            font(&TextStyle::Button),
            Color32::PLACEHOLDER,
        );
        let size = egui::vec2(
            galley.size().x + 2.0 * BUTTON_PADDING_POINTS[0],
            CONTROL_HEIGHT_POINTS,
        );
        let button = Rect::from_min_size(egui::pos2(x, buttons_top), size);
        x = button.right() + ITEM_SPACING_POINTS;
        let response = uncovered(button, cover).map(|free| {
            let add = |ui: &mut Ui, sense: Sense| {
                // Under a menu or a dialog the buttons are no stops.
                let sense = if covered { Sense::hover() } else { sense };
                let response = ui.interact(free, id.with(at), sense);
                response.widget_info(|| WidgetInfo::labeled(Role::Button, !covered, name));
                response
            };
            group.item(ui, at, 2, GroupAxis::Horizontal, add)
        });
        let hovered = response.as_ref().is_some_and(Response::hovered);
        let focused = response.as_ref().is_some_and(Response::has_focus);
        focused_button |= focused;
        if response.is_some_and(|response| response.clicked()) && !covered {
            pressed = Some(press);
        }
        let outline = if hovered || focused {
            outline_stroke(COLOURS.text)
        } else {
            outline_stroke(CONTROL_OUTLINE)
        };
        shapes.push(Shape::rect_filled(
            button,
            CORNER_RADIUS_POINTS,
            colour(COLOURS.raised),
        ));
        shapes.push(Shape::rect_stroke(
            button,
            CORNER_RADIUS_POINTS,
            outline,
            StrokeKind::Inside,
        ));
        let at_text = button.center() - galley.size() / 2.0;
        shapes.push(Shape::galley(at_text, galley, colour(COLOURS.text)));
    }

    // The panel's box goes under its contents.
    let mut all = vec![
        Shape::rect_filled(rect, PANEL_CORNER_RADIUS_POINTS, colour(COLOURS.panel)),
        Shape::rect_stroke(
            rect,
            PANEL_CORNER_RADIUS_POINTS,
            outline_stroke(DIVIDER),
            StrokeKind::Inside,
        ),
    ];
    all.append(&mut shapes);
    painter.set(index, Shape::Vec(all));

    out.arena_covers.push(scale::view_rect(rect, zoom));
    ctx.data_mut(|data| {
        let shared = data.get_temp_mut_or_default::<Shared>(shared_id());
        shared.panel = Some(rect);
        shared.group = group;
        shared.focused = focused_button;
        shared.pressed = pressed.or(shared.pressed);
    });
    #[cfg(test)]
    ctx.data_mut(|data| data.insert_temp(Id::unique("coach::lines"), lines));
    #[cfg(not(test))]
    let _ = lines;
    Some(rect)
}

/// How many lines the step's text took in the panel last drawn.
#[cfg(test)]
pub(crate) fn text_lines(ctx: &Context) -> Option<usize> {
    ctx.data(|data| data.get_temp::<usize>(Id::unique("coach::lines")))
}

/// Where the panel was drawn this frame.
#[cfg(test)]
pub(crate) fn panel_rect(ctx: &Context) -> Option<Rect> {
    read(ctx, |shared| shared.panel).flatten()
}

/// A painted text made known to the accessibility tree, as a label is.
fn label(ui: &Ui, rect: Rect, id: Id, words: &str) {
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
}

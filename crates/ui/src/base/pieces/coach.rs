//! The tutorial's coach (SPECS.md section 10.17; UI26): the panel in the
//! upper left corner of the arena view, its fifteen steps, the checklists
//! of three of them, the range key of one and the highlight on what a step
//! is about.
//!
//! The tutorial is a real match that `game` started
//! (`AppStatus::tutorial`); nothing here changes the match. The router
//! keeps one [`Coach`] and calls [`Coach::begin`] before the screen is
//! drawn and [`Coach::finish`] after it. Between the two the screens do
//! four small things:
//!
//! - a screen that shows what a step points at calls [`mark`] with the
//!   control's rectangle, which paints the highlight there when the step
//!   showing names that [`Target`];
//! - the Build screen calls [`reserve`] after the field and [`panel`]
//!   after the info box, so the panel is painted over the field and under
//!   the box, and is a stop after both in the Tab order;
//! - the Build screen calls [`note`] with what the player does on the
//!   field, which ticks the rows of a step's checklist;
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
use render::look::{MIN_RANGE_FILL, RANGE_OPACITY, world_colours};
use session::Command;
use session::draft::can_buy;
use session::view::{BuildStage, MatchView, PhaseView, Place, PlayMode};
use settings::Action;
use sim::data::{packs, unit_stats};
use sim::{Fx, PackId, UnitId};

use super::{
    COACH_KEYS_TWO, COACH_LEAVE, COACH_LEAVE_CONFIRM, COACH_LEAVE_QUESTION, COACH_LEAVE_STAY,
    COACH_NEXT, COACH_OPTIONAL, COACH_RANGE_KEY, COACH_ROW_TURN_NO_KEY, COACH_ROWS_CAMERA,
    COACH_ROWS_PACKS, COACH_ROWS_SEVERAL, COACH_SKIP, COACH_STEP_OF, COACH_STEPS, COACH_UNBOUND,
    NUMBER, dialog_buttons, fill, key_label, kind_name, question_over_screen,
};
use crate::Screen;
use crate::base::context::{ScreenContext, text};
use crate::base::controls::{dashed_circle, paint_tick};
use crate::base::focus::{self, GroupAxis};
use crate::base::scale;
use crate::base::text::TextEntry;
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

/// Step 6: how long a pack is selected before the step ends, in
/// milliseconds.
pub(crate) const SELECTED_MS: u64 = 3_000;

/// Step 9: how long the step shows before it ends, in milliseconds.
pub(crate) const BATTLE_MS: u64 = 10_000;

/// Step 12: how long an own pack is selected, with its focus line drawn,
/// before the step ends, in milliseconds.
pub(crate) const ARROW_MS: u64 = 2_000;

/// Step 2, "drag with the right button": how far the cursor goes during a
/// drag of the camera before the row is ticked, in logical pixels, so
/// that a click's small movement does not tick it.
pub(crate) const PAN_DRAG_PIXELS: f32 = 6.0;

/// The side of a row's box, in points, and the space between it and the
/// row's text.
const ROW_BOX_POINTS: f32 = 14.0;
const ROW_BOX_SPACE_POINTS: f32 = 8.0;

/// The width of the lines of the range key's marks, in points.
const RANGE_MARK_POINTS: f32 = 1.5;

/// The space between two rows, in points.
const ROW_SPACE_POINTS: f32 = 4.0;

/// The most rows a step's checklist has.
const ROWS_MOST: usize = 6;

/// The steps with a checklist, from 0: the camera, the packs, several
/// packs.
const STEP_CAMERA: usize = 1;
const STEP_BUY: usize = 2;
const STEP_PACKS: usize = 3;
const STEP_SEVERAL: usize = 4;
const STEP_INFO_BOX: usize = 5;
const STEP_RANGE: usize = 6;
const STEP_LOCK_IN: usize = 7;
const STEP_BATTLE: usize = 8;
const STEP_ENEMY: usize = 10;
const STEP_ARROW: usize = 11;
const STEP_TECHS: usize = 12;
const STEP_LEVELS: usize = 13;

/// The placeholder of the step's number in [`COACH_STEP_OF`].
const STEP_NUMBER: &str = "K";

/// The placeholder of a key, or of several, in a row's text, and of the
/// second key in [`COACH_KEYS_TWO`].
const KEY: &str = "KEY";
const OTHER: &str = "OTHER";

/// The placeholder of the kinds that have a minimum range, in the range
/// key's second text.
const KINDS: &str = "KINDS";

/// What a step's highlight is on (section 10.17, "The steps").
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Target {
    /// Every player's life points in the top bar.
    LifePoints,
    /// The shop's Chaff item, and "Packs k / m" in the Build screen's top
    /// bar.
    Chaff,
    /// The local player's deploy zone.
    DeployZone,
    /// The info box.
    InfoBox,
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
    /// Only the button ends it, which then always reads "Next".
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
    step(Screen::Build, 1, None),
    step(Screen::Build, 1, Some(Target::Chaff)),
    // Packs of earlier rounds cannot be moved, so in a later round these
    // two steps could have nothing to grab: each ends with the build
    // phase it showed in (P61.12).
    Step {
        ends_with_screen: true,
        ..step(Screen::Build, 1, Some(Target::DeployZone))
    },
    Step {
        ends_with_screen: true,
        ..step(Screen::Build, 1, Some(Target::DeployZone))
    },
    step(Screen::Build, 1, Some(Target::InfoBox)),
    Step {
        next: true,
        ..step(Screen::Build, 1, None)
    },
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
    step(Screen::Build, 2, Some(Target::DeployZone)),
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

/// Something the player did that a row of a checklist counts (section
/// 10.17, "Checklists"). The camera's are read from what `game` gave the
/// camera this frame; the Build screen tells the others with [`note`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Deed {
    /// A pan action was held.
    PanKeys,
    /// The camera was dragged with the right or the middle button.
    PanDrag,
    /// The wheel zoomed the camera, or a zoom action did.
    Zoom,
    /// A rotate action was held.
    TurnCamera,
    /// `camera.recentre` was pressed.
    WholeField,
    /// A click selected a pack that was not selected.
    Select,
    /// A right click cleared the selection.
    Deselect,
    /// A click on a selected pack grabbed it.
    Grab,
    /// A click placed what was grabbed.
    Place,
    /// A right click or Escape put grabbed packs back.
    PutBack,
    /// A pack was dragged with the button held and dropped elsewhere.
    DragDrop,
    /// Packs were turned while grabbed or dragged.
    TurnPack,
    /// A drag box grabbed at least one pack.
    BoxGrab,
}

/// One row of a checklist.
#[derive(Clone, Copy, Debug)]
struct Row {
    /// What ticks it.
    deed: Deed,
    /// It does not hold the step, and says "(optional)".
    optional: bool,
}

const fn row(deed: Deed) -> Row {
    Row {
        deed,
        optional: false,
    }
}

const fn optional(deed: Deed) -> Row {
    Row {
        deed,
        optional: true,
    }
}

/// Step 2's rows, with the texts of [`COACH_ROWS_CAMERA`].
const ROWS_CAMERA: [Row; 5] = [
    row(Deed::PanKeys),
    row(Deed::PanDrag),
    row(Deed::Zoom),
    row(Deed::TurnCamera),
    row(Deed::WholeField),
];

/// Step 4's rows, with the texts of [`COACH_ROWS_PACKS`].
const ROWS_PACKS: [Row; 6] = [
    row(Deed::Select),
    row(Deed::Deselect),
    row(Deed::Grab),
    row(Deed::Place),
    optional(Deed::PutBack),
    optional(Deed::DragDrop),
];

/// Step 5's rows, with the texts of [`COACH_ROWS_SEVERAL`].
const ROWS_SEVERAL: [Row; 2] = [row(Deed::TurnPack), row(Deed::BoxGrab)];

/// The checklist of step `step`, from 0, with its rows' texts; empty for a
/// step without one.
fn checklist(step: usize) -> (&'static [Row], &'static [TextEntry]) {
    match step {
        STEP_CAMERA => (&ROWS_CAMERA, &COACH_ROWS_CAMERA),
        STEP_PACKS => (&ROWS_PACKS, &COACH_ROWS_PACKS),
        STEP_SEVERAL => (&ROWS_SEVERAL, &COACH_ROWS_SEVERAL),
        _ => (&[], &[]),
    }
}

/// A row as the panel shows it.
#[derive(Clone, PartialEq, Debug)]
struct RowShown {
    /// Its text, with "(optional)" where it is.
    words: String,
    /// What stands before the text.
    mark: RowMark,
}

/// What stands before a row's text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowMark {
    /// A checklist's box, ticked or not.
    Box { ticked: bool },
    /// The range key's dashed circle, drawn as a range circle is.
    Range,
    /// The range key's disc, drawn as the ground within a minimum range is.
    MinRange,
}

/// Section 10.17, "The range key": step 7's two rows. The kinds named are
/// those with a minimum range, in the packs' order.
fn range_key() -> Vec<RowShown> {
    let kinds: Vec<String> = packs()
        .iter()
        .filter(|pack| unit_stats(pack.kind).min_range > Fx::ZERO)
        .map(|pack| kind_name(pack.kind).to_string())
        .collect();
    let [range, min_range] = &COACH_RANGE_KEY;
    vec![
        RowShown {
            words: text(range).to_string(),
            mark: RowMark::Range,
        },
        RowShown {
            words: fill(min_range, &[(KINDS, &and_list(&kinds))]),
            mark: RowMark::MinRange,
        },
    ]
}

/// `items` as a list in words: "Q", "Q and E", "Q, R and E".
fn and_list(items: &[String]) -> String {
    match items.split_last() {
        None => String::new(),
        Some((only, [])) => only.clone(),
        Some((last, others)) => fill(&COACH_KEYS_TWO, &[(KEY, &others.join(", ")), (OTHER, last)]),
    }
}

/// The labels of the first keys bound to `actions`, in their order,
/// leaving out an action with no key.
fn keys_of(input: &UiInput<'_>, actions: &[Action]) -> Vec<String> {
    let bindings = &input.settings.controls.bindings;
    actions
        .iter()
        .filter_map(|&action| bindings.of(action).iter().flatten().next().map(key_label))
        .collect()
}

/// The text of a row and whether it holds its step. A row names the keys
/// bound at this moment; one whose actions have no key reads "unbound"
/// where the keys would be and does not hold the step, since the player
/// cannot do it. The row of turning packs has the middle click left and
/// holds.
fn row_words(step: usize, at: usize, input: &UiInput<'_>) -> (String, bool) {
    let (rows, texts) = checklist(step);
    let (row, entry) = (rows[at], &texts[at]);
    let (words, bound) = match row.deed {
        Deed::PanKeys => {
            let keys = keys_of(
                input,
                &[
                    Action::CameraPanUp,
                    Action::CameraPanLeft,
                    Action::CameraPanDown,
                    Action::CameraPanRight,
                ],
            );
            keyed(entry, &keys.join(" "))
        }
        Deed::TurnCamera => {
            let keys = keys_of(
                input,
                &[Action::CameraRotateLeft, Action::CameraRotateRight],
            );
            keyed(entry, &and_list(&keys))
        }
        Deed::WholeField => {
            let keys = keys_of(input, &[Action::CameraRecentre]);
            keyed(entry, &keys.join(""))
        }
        Deed::TurnPack => match keys_of(input, &[Action::BuildRotate]).first() {
            Some(key) => (fill(entry, &[(KEY, key)]), true),
            None => (text(&COACH_ROW_TURN_NO_KEY).to_string(), true),
        },
        _ => (text(entry).to_string(), true),
    };
    if row.optional {
        (format!("{words} {}", text(&COACH_OPTIONAL)), false)
    } else {
        (words, bound)
    }
}

/// A row's text with `keys` in place of its placeholder, or "unbound"
/// there when no key is bound, and whether any is.
fn keyed(entry: &TextEntry, keys: &str) -> (String, bool) {
    if keys.is_empty() {
        (fill(entry, &[(KEY, text(&COACH_UNBOUND))]), false)
    } else {
        (fill(entry, &[(KEY, keys)]), true)
    }
}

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
    /// How long a pack has been selected while the step showed: any pack
    /// in step 6, an own pack with its focus line in step 12.
    selected_ms: u64,
    /// The clock at the last frame the step showed.
    last_ms: Option<u64>,
    /// The rows of the step's checklist that are ticked.
    ticks: [bool; ROWS_MOST],
    /// Step 2: where the cursor was when the drag of the camera under way
    /// was first seen.
    drag_from: Option<camera::ScreenPoint>,
    /// "Leave the tutorial?" is asked.
    asking: bool,
    /// The match was paused for the question, and not yet resumed.
    paused: bool,
    /// `game` has been told that the last step was reached.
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
    /// The rows under the step's text: its checklist's, or the range key's.
    rows: Vec<RowShown>,
    /// What the player did on the field this frame.
    deeds: Vec<Deed>,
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
    /// Step 4, 6 or 10 shows for the first time: the Build screen
    /// deselects, and ends a grab.
    deselect: bool,
    /// The first button reads "Next": only it ends the step, or the rows
    /// that hold the step's checklist are all ticked.
    next: bool,
    /// The button pressed this frame.
    pressed: Option<Press>,
    /// The last step was reached or passed (section 10.8).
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

/// Section 10.8: whether the tutorial's match reached or passed step 15,
/// so Game over says "Tutorial complete". False outside the tutorial.
pub(crate) fn complete(ctx: &Context) -> bool {
    read(ctx, |shared| shared.complete).unwrap_or(false)
}

/// Where the frame of the last stat card is kept (section 10.17, step 6).
fn stat_card_note_id() -> Id {
    Id::unique("coach::stat_card_shown")
}

/// The Build screen's info box calls this in a frame in which it shows a
/// stat's card (section 10.5), so step 6 can end on "a stat card of the
/// info box was shown". It counts only while step 6 shows with nothing
/// open over the screen; at any other step, and outside the tutorial, it
/// does nothing.
pub(crate) fn note_stat_card(ctx: &Context) {
    let counts = read(ctx, |shared| {
        shared.step == Some(STEP_INFO_BOX) && !shared.covered
    })
    .unwrap_or(false);
    if counts {
        let frame = ctx.cumulative_frame_nr();
        ctx.data_mut(|data| data.insert_temp(stat_card_note_id(), frame));
    }
}

/// Step 6's second ending, "a stat card was shown" (section 10.17): whether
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
        while self.step < STEPS && self.met(input, in_match, base) {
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
            words: showing
                .map(|step| words(step, in_match))
                .unwrap_or_default(),
            rows: showing
                .map(|step| self.rows_shown(step, input))
                .unwrap_or_default(),
            deeds: Vec::new(),
            covered,
            group: self.group,
            focused: false,
            marks: Vec::new(),
            panel: None,
            last_panel,
            deselect: !self.seen
                && matches!(showing, Some(STEP_PACKS | STEP_INFO_BOX | STEP_ENEMY)),
            next: showing.is_some_and(|step| TABLE[step].next || self.rows_done(step, input)),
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
        // The last step can be reached while another screen shows, as when
        // step 14 ends with its build phase: `game` is told now.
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
        let selected = match step {
            STEP_ARROW => selects_own_pack_with_a_line(input, &out.world.selection),
            _ => !out.world.selection.is_empty(),
        };
        if !covered {
            self.shown_ms = self.shown_ms.saturating_add(passed);
            self.selected_ms = if selected {
                self.selected_ms.saturating_add(passed)
            } else {
                0
            };
            self.tick_rows(&ctx, step, input);
        } else {
            self.drag_from = None;
        }

        let done = match step {
            STEP_INFO_BOX => self.selected_ms >= SELECTED_MS || (!covered && stat_card_shown(&ctx)),
            STEP_BATTLE => self.shown_ms >= BATTLE_MS,
            STEP_ENEMY => guide_open || selects_enemy_pack(input, &out.world.selection),
            STEP_ARROW => self.selected_ms >= ARROW_MS,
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

    /// Section 10.17, "The setting": once the last step is reached, whatever
    /// screen shows, `game` is told, one time for a run of the tutorial.
    fn tell_seen(&mut self, out: &mut UiOutput) {
        if self.match_id.is_some() && self.step + 1 >= STEPS && !self.told_seen {
            self.told_seen = true;
            out.requests.push(AppRequest::TutorialSeen);
        }
    }

    /// Section 10.17, "Keyboard": whether the panel went away this frame
    /// while one of its buttons had focus, as after "Skip step" on a step
    /// after which the coach waits, or "Next" on step 15. Focus is then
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

    /// A coach at step `step`, from 0, of the match `match_id`, which has
    /// shown that step before: nothing is deselected as it shows.
    #[cfg(test)]
    pub(crate) fn shown_at(match_id: MatchId, step: usize) -> Coach {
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
            ..Coach::at_step(match_id, step)
        }
    }

    fn next_step(&mut self) {
        self.step += 1;
        self.seen = false;
        self.shown_ms = 0;
        self.selected_ms = 0;
        self.last_ms = None;
        self.ticks = [false; ROWS_MOST];
        self.drag_from = None;
    }

    /// The rows of step `step` as the panel shows them.
    fn rows_shown(&self, step: usize, input: &UiInput<'_>) -> Vec<RowShown> {
        if step == STEP_RANGE {
            return range_key();
        }
        let (rows, _) = checklist(step);
        (0..rows.len())
            .map(|at| RowShown {
                words: row_words(step, at, input).0,
                mark: RowMark::Box {
                    ticked: self.ticks[at],
                },
            })
            .collect()
    }

    /// Section 10.17, "Checklists": ticks the rows of step `step` for what
    /// the player did this frame, while the step shows with nothing open
    /// over the screen: the camera's rows from what `game` gave the camera,
    /// the others from what the Build screen noted.
    fn tick_rows(&mut self, ctx: &Context, step: usize, input: &UiInput<'_>) {
        let (rows, _) = checklist(step);
        let mut deeds = read(ctx, |shared| shared.deeds.clone()).unwrap_or_default();
        let camera = &input.app.camera_input;
        if camera.pan_up || camera.pan_down || camera.pan_left || camera.pan_right {
            deeds.push(Deed::PanKeys);
        }
        if camera.rotate_left || camera.rotate_right {
            deeds.push(Deed::TurnCamera);
        }
        if camera.zoom_notches != 0.0 || camera.zoom_in || camera.zoom_out {
            deeds.push(Deed::Zoom);
        }
        if camera.recentre {
            deeds.push(Deed::WholeField);
        }
        // A drag of the camera counts once the cursor has gone further
        // than a click lets it.
        match camera.drag {
            Some(at) => {
                let from = *self.drag_from.get_or_insert(at);
                if (at.x - from.x).hypot(at.y - from.y) >= PAN_DRAG_PIXELS {
                    deeds.push(Deed::PanDrag);
                }
            }
            None => self.drag_from = None,
        }
        for (at, row) in rows.iter().enumerate() {
            self.ticks[at] |= deeds.contains(&row.deed);
        }
    }

    /// Whether step `step` has a checklist and every row that holds it is
    /// ticked. The step then offers "Next", and does not end by itself, so
    /// the player can still try the optional rows.
    fn rows_done(&self, step: usize, input: &UiInput<'_>) -> bool {
        let (rows, _) = checklist(step);
        !rows.is_empty()
            && (0..rows.len()).all(|at| self.ticks[at] || !row_words(step, at, input).1)
    }

    /// Whether the step reached has ended by the state of the match: its
    /// condition is met on its own screen, which also passes over a step
    /// already met when it is reached, or its screen has gone after it
    /// showed, for a step that ends so and for a checklist that is done.
    fn met(&self, input: &UiInput<'_>, in_match: &MatchView<'_>, base: Screen) -> bool {
        let row = TABLE[self.step];
        if !shows(self.step, in_match, base) {
            let over = row.ends_with_screen || self.rows_done(self.step, input);
            return over && self.seen && base != row.screen;
        }
        let PhaseView::Build(build) = &in_match.phase else {
            return false;
        };
        let slot = in_match.local_slot;
        let plan = build.plan;
        let player = in_match.state.player(slot);
        let locked = build.stage != BuildStage::Planning;
        match self.step {
            // The round's packs are all bought, or no pack can be bought
            // any more: none is affordable, or none has room.
            STEP_BUY => packs()
                .iter()
                .all(|pack| can_buy(in_match.state, slot, plan, pack.kind).is_err()),
            STEP_LOCK_IN => locked,
            STEP_TECHS => {
                !plan.techs.is_empty() || player.is_some_and(|player| !player.techs.is_empty())
            }
            STEP_LEVELS => {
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

/// Step 11: whether the selection holds a pack of another player.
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

/// Step 12: whether the selection holds one of the local player's own
/// packs while a focus line is drawn from it (section 10.5, "Focus
/// lines"): an enemy pack stands on the field, which every unit of the
/// pack then has a first target in (R17.16).
fn selects_own_pack_with_a_line(input: &UiInput<'_>, selection: &[PackId]) -> bool {
    let Place::Match(in_match) = &input.view.place else {
        return false;
    };
    let PhaseView::Build(build) = &in_match.phase else {
        return false;
    };
    let local = in_match.local_slot;
    let own = selection.iter().any(|pack| {
        let id = UnitId(pack.0);
        let dropped = build.plan.drops.iter().map(|drop| &drop.pack);
        let mut new = build.plan.packs.iter().chain(dropped);
        new.any(|own| own.first_unit_id == id)
            || in_match
                .state
                .player(local)
                .is_some_and(|player| player.pack_index(id).is_some())
    });
    let enemy = in_match
        .state
        .players
        .iter()
        .any(|player| player.slot != local && !player.packs.is_empty());
    own && enemy
}

/// The text of step `step`. The third names how many packs a round
/// allows in this match (section 4.4).
fn words(step: usize, in_match: &MatchView<'_>) -> String {
    if step != STEP_BUY {
        return text(&COACH_STEPS[step]).to_string();
    }
    let allowed = in_match.state.rules.packs_per_round.to_string();
    fill(&COACH_STEPS[step], &[(NUMBER, &allowed)])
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

/// Section 10.17, "The selection": whether step 4, 6 or 10 shows for the
/// first time in this frame, so the Build screen deselects what the step
/// before left selected and ends a grab.
pub(crate) fn deselects(ctx: &Context) -> bool {
    read(ctx, |shared| shared.deselect).unwrap_or(false)
}

/// Section 10.17, "Checklists": the Build screen says what the player did
/// on the field. It counts only while a step shows with nothing open over
/// the screen; outside the tutorial it does nothing.
pub(crate) fn note(ctx: &Context, deed: Deed) {
    let counts = read(ctx, |shared| shared.step.is_some() && !shared.covered).unwrap_or(false);
    if counts {
        ctx.data_mut(|data| {
            data.get_temp_mut_or_default::<Shared>(shared_id())
                .deeds
                .push(deed);
        });
    }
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
    let (step, words, rows, covered, next, mut group) = read(&ctx, |shared| {
        shared.step.map(|step| {
            (
                step,
                shared.words.clone(),
                shared.rows.clone(),
                shared.covered,
                shared.next,
                shared.group,
            )
        })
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

    // The first line: "Tutorial · step 3 of 15".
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
    y = words_rect.bottom();

    // The rows: a mark and the row's text. A checklist's mark is a box,
    // ticked once the row is done.
    let mut row_rects = Vec::new();
    let text_left = left + ROW_BOX_POINTS + ROW_BOX_SPACE_POINTS;
    for (at, row) in rows.iter().enumerate() {
        y += if at == 0 {
            ITEM_SPACING_POINTS
        } else {
            ROW_SPACE_POINTS
        };
        let galley = painter.layout(
            row.words.clone(),
            font(&TextStyle::Body),
            colour(COLOURS.text),
            inner - ROW_BOX_POINTS - ROW_BOX_SPACE_POINTS,
        );
        let line = galley
            .rows
            .first()
            .map_or(galley.size().y, |first| first.height());
        let mark = Rect::from_min_size(
            egui::pos2(left, y + (line - ROW_BOX_POINTS) / 2.0),
            egui::vec2(ROW_BOX_POINTS, ROW_BOX_POINTS),
        );
        let row_rect = Rect::from_min_max(
            egui::pos2(left, y),
            egui::pos2(left + inner, y + galley.size().y.max(ROW_BOX_POINTS)),
        );
        if matches!(row.mark, RowMark::Box { .. }) {
            shapes.push(Shape::rect_stroke(
                mark,
                CORNER_RADIUS_POINTS,
                outline_stroke(CONTROL_OUTLINE),
                StrokeKind::Inside,
            ));
        }
        shapes.push(Shape::galley(
            egui::pos2(text_left, y),
            galley,
            Color32::PLACEHOLDER,
        ));
        row_rects.push((row_rect, mark));
        y = row_rect.bottom();
    }
    y += ITEM_SPACING_POINTS + ITEM_SPACING_POINTS / 2.0;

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
    // A checklist's row is known to a screen reader as a check box with its
    // state, the range key's as a label; neither is a stop, since nothing is
    // done on it.
    for (at, (row, (row_rect, _))) in rows.iter().zip(&row_rects).enumerate() {
        let response = ui.interact(*row_rect, id.with(("row", at)), Sense::hover());
        response.widget_info(|| match row.mark {
            RowMark::Box { ticked } => {
                WidgetInfo::selected(Role::CheckBox, true, ticked, &row.words)
            }
            RowMark::Range | RowMark::MinRange => {
                WidgetInfo::labeled(Role::Label, true, &row.words)
            }
        });
    }

    let first = if next { &COACH_NEXT } else { &COACH_SKIP };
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
        // "Next" is the panel's primary button.
        let primary = next && press == Press::Skip;
        let (fill, ink) = if primary {
            (COLOURS.accent, COLOURS.text_on_accent)
        } else {
            (COLOURS.raised, COLOURS.text)
        };
        let outline = if hovered || focused {
            outline_stroke(COLOURS.text)
        } else {
            outline_stroke(CONTROL_OUTLINE)
        };
        shapes.push(Shape::rect_filled(
            button,
            CORNER_RADIUS_POINTS,
            colour(fill),
        ));
        shapes.push(Shape::rect_stroke(
            button,
            CORNER_RADIUS_POINTS,
            outline,
            StrokeKind::Inside,
        ));
        let at_text = button.center() - galley.size() / 2.0;
        shapes.push(Shape::galley(at_text, galley, colour(ink)));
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
    // The ticks and the range key's marks are painted over the panel: the
    // layer's later
    // shapes are still under the info box, which is drawn after them.
    for (row, (_, mark)) in rows.iter().zip(&row_rects) {
        match row.mark {
            RowMark::Box { ticked: false } => {}
            RowMark::Box { ticked: true } => paint_tick(&painter, *mark, colour(COLOURS.text)),
            RowMark::Range => {
                let ink = colour(world_colours().light).gamma_multiply(RANGE_OPACITY);
                let stroke = Stroke::new(RANGE_MARK_POINTS, ink);
                let radius = (mark.width() - RANGE_MARK_POINTS) / 2.0;
                dashed_circle(&painter, mark.center(), radius, stroke);
            }
            RowMark::MinRange => {
                let ink = colour(world_colours().min_range);
                let stroke = Stroke::new(RANGE_MARK_POINTS, ink);
                let radius = (mark.width() - RANGE_MARK_POINTS) / 2.0;
                let fill = ink.gamma_multiply(MIN_RANGE_FILL);
                painter.circle(mark.center(), radius, fill, stroke);
            }
        }
    }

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

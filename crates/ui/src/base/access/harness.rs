//! The checks of a screen as it is drawn (SPECS.md R11.8 b and c, section
//! 10.13), on the interface library's test harness. Compiled for tests
//! only: `egui_kittest` is a development dependency.
//!
//! A screen's test calls [`check_screen`] with a value of the view, the
//! screen's `State::default` and its `show`. The pieces below are for tests
//! of a screen's own behaviour: [`driven_harness`] shows a screen and keeps
//! what its frames asked, and the small helpers after it read the result.

use camera::Camera;
use egui::accesskit::{Action as AccessAction, Role};
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{AccessKitNode, NodeT, Queryable};
use render::look::{Rgb, Triangle};
use render::team::{Pattern, TeamRow};
use session::view::{OnlineView, Place, View};
use session::{Command, PresentationEvent};
use settings::TeamPatterns;
use settings::{Action, KeyChord, Settings};
use sim::UnitKind;

use crate::base::context::{ScreenContext, ScreenRequest};
use crate::base::pieces::Looks;
use crate::base::{focus, scale, theme};
use crate::frame::{
    AppRequest, AppStatus, DebugTimings, FeedbackStatus, ReplaysStatus, UiInput, UiOutput,
};

use super::MIN_TARGET_POINTS;

/// What the frame's input holds besides the view: the default settings, a
/// camera, no actions, time 0, and `game`'s part with nothing asked.
#[derive(Clone, Debug)]
pub(crate) struct Fixture {
    /// The settings in effect; the harness sets the interface scale.
    pub settings: Settings,
    /// The camera.
    pub camera: Camera,
    /// What only `game` knows.
    pub app: AppStatus<'static>,
    /// The actions of every frame.
    pub actions: Vec<Action>,
    /// The time of every frame, in milliseconds.
    pub now_ms: u64,
    /// Where swatches and icons come from: [`test_looks`].
    pub looks: Looks,
}

impl Default for Fixture {
    fn default() -> Fixture {
        Fixture {
            settings: Settings::default(),
            camera: Camera::default(),
            app: app_status(),
            actions: Vec::new(),
            now_ms: 0,
            looks: test_looks(),
        }
    }
}

/// `game`'s part of the input with nothing asked and the debug tools off.
pub(crate) fn app_status() -> AppStatus<'static> {
    AppStatus {
        game_version: "0.2.0",
        debug_tools: false,
        clipboard: None,
        captured_key: None,
        monitors: &[],
        exclusive_available: true,
        display_confirmation_s: None,
        log_dir_custom: false,
        kept_match_file: None,
        match_file_unreadable: false,
        timings: DebugTimings::default(),
        crash_offer: false,
        tutorial: false,
        camera_input: camera::CameraInput::default(),
        ask_share_matches: false,
        feedback: FeedbackStatus::default(),
        replays: ReplaysStatus::default(),
    }
}

/// The rows of section 12.6, made by hand: the team table until `render`'s
/// is filled in, and in every test that must not depend on it.
static TEST_TEAMS: [TeamRow; 8] = [
    test_team(1, 0xE69F00, Pattern::Solid),
    test_team(2, 0x56B4E9, Pattern::Stripes),
    test_team(3, 0x009E73, Pattern::Dots),
    test_team(4, 0xF0E442, Pattern::OneBand),
    test_team(5, 0x3D7FE0, Pattern::CrossHatch),
    test_team(6, 0xD55E00, Pattern::Half),
    test_team(7, 0xCC79A7, Pattern::Quarters),
    test_team(8, 0xBBBBBB, Pattern::Rings),
];

const fn test_team(number: u8, colour: u32, pattern: Pattern) -> TeamRow {
    TeamRow {
        number,
        colour: Rgb::hex(colour),
        pattern,
    }
}

/// The row of entry `number` among [`TEST_TEAMS`].
fn test_team_row(number: u8) -> Option<&'static TeamRow> {
    TEST_TEAMS.get(usize::from(number).checked_sub(1)?)
}

/// A stand-in for a pattern's ink: none for solid, else one triangle in the
/// unit's left half, so a test can see where the ink goes.
fn test_pattern(pattern: Pattern, _weight: TeamPatterns, _radius_px: f32) -> Vec<Triangle> {
    match pattern {
        Pattern::Solid => Vec::new(),
        _ => vec![[[-1.0, -1.0], [1.0, -1.0], [0.0, 0.0]]],
    }
}

/// A stand-in for a kind's shape: a triangle pointing the way the unit
/// faces, +x, inside the unit circle.
fn test_kind(_kind: UnitKind) -> Vec<Triangle> {
    vec![[[1.0, 0.0], [-0.5, -0.8], [-0.5, 0.8]]]
}

/// Looks made by hand, for tests: the colours of section 12.6 and stand-in
/// shapes, so no test waits for `render`'s tables.
pub(crate) fn test_looks() -> Looks {
    Looks {
        team: test_team_row,
        pattern: test_pattern,
        kind: test_kind,
    }
}

/// A screen as the harness shows it: its state, and what its last frame
/// returned and asked.
#[derive(Debug)]
pub(crate) struct Shown<S> {
    /// The screen's state.
    pub state: S,
    /// What the last frame returned.
    pub out: UiOutput,
    /// What the screen asked of the router, over every frame so far.
    pub requests: Vec<ScreenRequest>,
    /// How many frames have run.
    pub frames: u64,
}

/// A harness that shows a screen each frame, as the router would: in a
/// window of `window` logical pixels at an interface scale, with the theme
/// on, focus put on the first control in the frame it opens, and the focus
/// ring painted after it.
pub(crate) fn screen_harness<'a, S: 'a>(
    view: &'a View<'a>,
    fixture: Fixture,
    scale_percent: u32,
    window: egui::Vec2,
    state: S,
    mut show: impl FnMut(&mut ScreenContext<'_, '_>, &mut S) + 'a,
) -> Harness<'a, Shown<S>> {
    let mut fixture = fixture;
    fixture.settings.display.interface_scale = scale_percent;
    let shown = Shown {
        state,
        out: UiOutput::default(),
        requests: Vec::new(),
        frames: 0,
    };
    Harness::builder()
        .with_size(scale::window_in_points(window, scale_percent))
        .with_pixels_per_point(scale::zoom(scale_percent))
        .with_accessibility_check(false)
        .with_context_setup(theme::apply)
        .build_ui_state(
            move |ui, shown: &mut Shown<S>| {
                let input = UiInput {
                    view,
                    settings: &fixture.settings,
                    camera: &fixture.camera,
                    actions: &fixture.actions,
                    events: &[],
                    now_ms: fixture.now_ms,
                    app: &fixture.app,
                };
                let ctx = ui.ctx().clone();
                let opened = shown.frames == 0;
                // As the router does (section 10.1, A155): Tab, and the
                // arrow keys and Enter on a focused control, put the
                // keyboard in use. The harness draws a screen alone, so it
                // counts the keys as on a menu screen.
                focus::note_keyboard_use(&ctx, false, input.settings.controls.arrows_move_packs);
                if opened {
                    focus::start_on_first_control(&ctx);
                }
                let mut out = UiOutput::default();
                let mut requests = Vec::new();
                let mut context = ScreenContext {
                    egui: &ctx,
                    input: &input,
                    out: &mut out,
                    ui,
                    opened,
                    screen_requests: &mut requests,
                    looks: fixture.looks,
                };
                show(&mut context, &mut shown.state);
                focus::end_frame(&ctx);
                shown.out = out;
                shown.requests.extend(requests);
                shown.frames += 1;
            },
            shown,
        )
}

/// A screen's state with what its frames gave: every command and request
/// over every frame, and the actions and events to hand the next frame.
#[derive(Debug, Default)]
pub(crate) struct Driven<S> {
    pub state: S,
    pub commands: Vec<Command>,
    pub requests: Vec<AppRequest>,
    pub screens: Vec<ScreenRequest>,
    /// Handed to the next frame only.
    pub actions: Vec<Action>,
    /// Handed to the next frame only.
    pub events: Vec<PresentationEvent>,
    /// The time of every frame from now on, when set.
    pub now_ms: Option<u64>,
    /// What the last frame returned as the arena view and `menu_open`.
    pub arena_view: camera::ViewRect,
    pub menu_open: bool,
    /// What the last frame returned as the board in view (section 16.8).
    pub board_in_view: Option<u8>,
}

/// Shows a screen through [`Driven`]: the frame's actions and events come
/// from it, and what the frame asked is kept in it.
pub(crate) fn drive<S>(
    show: fn(&mut ScreenContext<'_, '_>, &mut S),
) -> impl Fn(&mut ScreenContext<'_, '_>, &mut Driven<S>) + Clone {
    move |context, driven| {
        let actions = std::mem::take(&mut driven.actions);
        let events = std::mem::take(&mut driven.events);
        let input = UiInput {
            actions: &actions,
            events: &events,
            now_ms: driven.now_ms.unwrap_or(context.input.now_ms),
            ..*context.input
        };
        let mut requests = Vec::new();
        {
            let mut inner = ScreenContext {
                egui: context.egui,
                input: &input,
                out: &mut *context.out,
                ui: &mut *context.ui,
                opened: context.opened,
                screen_requests: &mut requests,
                looks: context.looks,
            };
            show(&mut inner, &mut driven.state);
        }
        driven.commands.extend(context.out.commands.iter().cloned());
        driven.requests.extend(context.out.requests.iter().cloned());
        driven.arena_view = context.out.arena_view;
        driven.menu_open = context.out.menu_open;
        driven.board_in_view = context.out.board_in_view;
        driven.screens.extend(requests.iter().copied());
        context.screen_requests.extend(requests);
    }
}

/// A harness at 100% in the smallest window that shows a screen through
/// [`Driven`], from the screen's default state.
pub(crate) fn driven_harness<'a, S: Default + 'a>(
    view: &'a View<'a>,
    fixture: Fixture,
    show: fn(&mut ScreenContext<'_, '_>, &mut S),
) -> Harness<'a, Shown<Driven<S>>> {
    driven_harness_from(view, fixture, S::default(), show)
}

/// [`driven_harness`] from a state of the test's own.
pub(crate) fn driven_harness_from<'a, S: 'a>(
    view: &'a View<'a>,
    fixture: Fixture,
    state: S,
    show: fn(&mut ScreenContext<'_, '_>, &mut S),
) -> Harness<'a, Shown<Driven<S>>> {
    let driven = Driven {
        state,
        commands: Vec::new(),
        requests: Vec::new(),
        screens: Vec::new(),
        actions: Vec::new(),
        events: Vec::new(),
        now_ms: None,
        arena_view: camera::ViewRect::default(),
        menu_open: false,
        board_in_view: None,
    };
    let mut harness = screen_harness(
        view,
        fixture,
        100,
        scale::SMALLEST_WINDOW,
        driven,
        drive(show),
    );
    harness.run_ok();
    harness
}

/// Every command the screen's frames gave so far.
pub(crate) fn commands<S>(harness: &Harness<'_, Shown<Driven<S>>>) -> Vec<Command> {
    harness.state().state.commands.clone()
}

/// Everything the screen's frames asked of `game` so far.
pub(crate) fn requests<S>(harness: &Harness<'_, Shown<Driven<S>>>) -> Vec<AppRequest> {
    harness.state().state.requests.clone()
}

/// The view outside a match and outside the lobby: the menus.
pub(crate) fn menu_view() -> View<'static> {
    View {
        place: Place::Menu,
        online: OnlineView::default(),
    }
}

/// A binding from its text, such as "Ctrl+Z".
pub(crate) fn chord(text: &str) -> KeyChord {
    KeyChord::parse(text).expect("a binding")
}

/// The frame's input with the debug tools on (section 13.7).
pub(crate) fn with_debug_tools(fixture: Fixture) -> Fixture {
    let mut fixture = fixture;
    fixture.app.debug_tools = true;
    fixture
}

/// The name of the stop that has focus.
pub(crate) fn focused_label<S>(harness: &Harness<'_, S>) -> Option<String> {
    focused_stop(harness).map(|stop| stop.label)
}

/// The names of the stops in the order Tab visits them.
pub(crate) fn stops<S>(harness: &mut Harness<'_, S>) -> Vec<String> {
    tab_cycle(harness)
        .expect("a sound Tab cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect()
}

/// Whether some node of the accessibility tree has exactly this label.
pub(crate) fn shows<S>(harness: &Harness<'_, S>, label: &str) -> bool {
    harness.query_all_by_label(label).next().is_some()
}

/// Whether some node's label contains this text.
pub(crate) fn shows_part<S>(harness: &Harness<'_, S>, part: &str) -> bool {
    harness.query_all_by_label_contains(part).next().is_some()
}

/// [`shows`] for a text that stands once: panics where two nodes have it.
pub(crate) fn has_text<S>(harness: &Harness<'_, S>, words: &str) -> bool {
    harness.query_by_label(words).is_some()
}

/// A text as the last frame painted it, whether a label or painted
/// straight onto a painter (as the shop's stat block is).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct PaintedText {
    /// Its words.
    pub words: String,
    /// The colour of its glyphs.
    pub colour: egui::Color32,
    /// Where it is, in points.
    pub rect: egui::Rect,
    /// Whether it was cut short to fit its room: `words` is the whole text
    /// also then.
    pub elided: bool,
    /// The opacity it was painted at, to one decimal: 1 as written, 0.5 on
    /// a control drawn as one that cannot be used (section 10.1, "Disabled
    /// controls"). Every text colour of the theme is opaque, so it is the
    /// alpha of the glyphs as painted.
    pub opacity: f32,
}

/// Every shape the last frame painted, nested ones included.
pub(crate) fn painted_shapes<S>(harness: &Harness<'_, S>) -> Vec<egui::Shape> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            other => out.push(other.clone()),
        }
    }
    let mut shapes = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut shapes);
    }
    shapes
}

/// Every text the last frame painted.
pub(crate) fn painted_texts<S>(harness: &Harness<'_, S>) -> Vec<PaintedText> {
    painted_shapes(harness)
        .into_iter()
        .filter_map(|shape| {
            let egui::Shape::Text(text) = &shape else {
                return None;
            };
            let section = text
                .galley
                .job
                .sections
                .first()
                .map(|section| section.format.color);
            let colour = text.override_text_color.unwrap_or(match section {
                Some(colour) if colour != egui::Color32::PLACEHOLDER => colour,
                _ => text.fallback_color,
            });
            // A faded painter has multiplied the alpha of every colour of
            // the shape: the glyphs' own, or the colour they take.
            let glyphs = text
                .galley
                .rows
                .iter()
                .flat_map(|row| row.visuals.mesh.vertices.iter())
                .map(|vertex| vertex.color)
                .find(|&glyph| glyph != egui::Color32::PLACEHOLDER);
            let alpha = glyphs.unwrap_or(colour).a();
            let opacity = (f32::from(alpha) / 255.0 * 10.0).round() / 10.0;
            Some(PaintedText {
                words: text.galley.text().to_string(),
                colour,
                rect: shape.visual_bounding_rect(),
                elided: text.galley.elided,
                opacity,
            })
        })
        .collect()
}

/// Where the last frame painted the warning sign of R11.4
/// (`pieces::warning_sign`): a triangle outlined in the warning colour.
pub(crate) fn warning_signs<S>(harness: &Harness<'_, S>) -> Vec<egui::Rect> {
    let warning = theme::colour(theme::COLOURS.warning);
    painted_shapes(harness)
        .into_iter()
        .filter_map(|shape| match &shape {
            egui::Shape::Path(path)
                if path.closed
                    && path.points.len() == 3
                    && path.stroke.color == egui::epaint::ColorMode::Solid(warning) =>
            {
                Some(shape.visual_bounding_rect())
            }
            _ => None,
        })
        .collect()
}

/// Every filled circle the last frame painted, with its fill colour, as
/// the dot of a Build screen tile with a level bought this build phase is
/// (section 10.5; A195).
pub(crate) fn painted_dots<S>(harness: &Harness<'_, S>) -> Vec<(egui::Rect, egui::Color32)> {
    painted_shapes(harness)
        .into_iter()
        .filter_map(|shape| match &shape {
            egui::Shape::Circle(circle) if circle.fill != egui::Color32::TRANSPARENT => {
                Some((shape.visual_bounding_rect(), circle.fill))
            }
            _ => None,
        })
        .collect()
}

/// Whether the last frame painted `words` as a warning (section 10.1,
/// "Times"; R11.4): in the warning colour, with the warning sign just left
/// of it on the same line.
pub(crate) fn shows_warning<S>(harness: &Harness<'_, S>, words: &str) -> bool {
    let warning = theme::colour(theme::COLOURS.warning);
    let signs = warning_signs(harness);
    painted_texts(harness)
        .iter()
        .filter(|text| text.words == words && text.colour == warning)
        .any(|text| {
            signs.iter().any(|sign| {
                let gap = text.rect.left() - sign.right();
                (-1.0..=2.0 * theme::BODY_POINTS).contains(&gap)
                    && sign.center().y > text.rect.top()
                    && sign.center().y < text.rect.bottom()
            })
        })
}

/// Section 10.1 (Q194): on a screen without a top bar, the banner line sits
/// at the top centre of the screen: the harness draws a region 1,264 points
/// wide from x = 8, so its centre is at 640. An alert's warning sign (16
/// points and a gap of 8) stands left of its words and is centred with
/// them, which moves the words 12 points right.
pub(crate) fn at_top_centre<S>(harness: &Harness<'_, S>, label: &str) {
    let rect = harness.get_by_label(label).rect();
    assert!(
        (rect.center().x - 640.0).abs() <= 12.5,
        "`{label}` is not centred: {rect:?}"
    );
    assert!(rect.top() < 48.0, "`{label}` is not at the top: {rect:?}");
}

/// A stop as Tab finds it: its name and where it is, in points.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Stop {
    /// The control's name: its label, else its value, else its role.
    pub label: String,
    /// Its rectangle, in points.
    pub rect: egui::Rect,
}

/// Every node of the accessibility tree.
fn nodes<'t, S>(harness: &'t Harness<'_, S>) -> Vec<AccessKitNode<'t>> {
    harness
        .root()
        .children_recursive()
        .map(|node| node.accesskit_node())
        .collect()
}

/// Whether a node is a stop: a control that takes keyboard focus and is
/// enabled and shown.
fn is_stop(node: &AccessKitNode<'_>) -> bool {
    node.data().supports_action(AccessAction::Focus) && !node.is_disabled() && !node.is_hidden()
}

/// A node's name, for messages.
fn name_of(node: &AccessKitNode<'_>) -> String {
    node.label()
        .filter(|label| !label.trim().is_empty())
        .or_else(|| node.value())
        .unwrap_or_else(|| format!("{:?}", node.role()))
}

/// A node's rectangle in points.
fn rect_of(node: &AccessKitNode<'_>, pixels_per_point: f32) -> egui::Rect {
    node.bounding_box().map_or(egui::Rect::NOTHING, |rect| {
        egui::Rect::from_min_max(
            egui::pos2(rect.x0 as f32, rect.y0 as f32) / pixels_per_point,
            egui::pos2(rect.x1 as f32, rect.y1 as f32) / pixels_per_point,
        )
    })
}

/// The dialog a node is inside, if any: a modal dialog or a panel opened
/// over the screen, inside which Tab stays (section 10.1).
fn dialog_of<'t>(node: &AccessKitNode<'t>) -> Option<AccessKitNode<'t>> {
    std::iter::successors(node.parent(), AccessKitNode::parent)
        .find(|ancestor| ancestor.role() == Role::Dialog)
}

/// The stop that has focus now, if one has.
pub(crate) fn focused_stop<S>(harness: &Harness<'_, S>) -> Option<Stop> {
    let ppp = harness.ctx.pixels_per_point();
    nodes(harness)
        .into_iter()
        .find(AccessKitNode::is_focused)
        .map(|node| Stop {
            label: name_of(&node),
            rect: rect_of(&node, ppp),
        })
}

/// Clicks the one control named `label` and lets the interface settle.
pub(crate) fn click<S>(harness: &mut Harness<'_, S>, label: &str) {
    harness.get_by_label(label).click();
    harness.run_ok();
}

/// Clicks the one button named `label`, where a label or another control
/// shares the name, and lets the interface settle.
pub(crate) fn click_button<S>(harness: &mut Harness<'_, S>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run_ok();
}

/// Presses a key with these modifiers and lets the interface settle. A
/// press that leaves nothing focused gets one more frame, in which the
/// interface library hands focus on after the last stop.
pub(crate) fn press<S>(harness: &mut Harness<'_, S>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run_ok();
    if focused_stop(harness).is_none() {
        harness.step();
        harness.run_ok();
    }
}

/// R11.8 (c): every control that has no name: by the library's own check
/// (a control of a kind a user acts on, such as a button or a field), and
/// every other stop with no label. A control needs a visible text label, or
/// a tooltip, which also names it.
pub(crate) fn unnamed_controls<S>(harness: &Harness<'_, S>) -> Vec<String> {
    let ppp = harness.ctx.pixels_per_point();
    let mut unnamed = harness.unnamed_widgets();
    for node in nodes(harness).iter().filter(|node| is_stop(node)) {
        let named = node.label().is_some_and(|label| !label.trim().is_empty());
        if !named {
            unnamed.push(format!(
                "a stop with no name, {:?} at {:?}",
                node.role(),
                rect_of(node, ppp)
            ));
        }
    }
    unnamed
}

/// Every stop smaller than [`MIN_TARGET_POINTS`] in either direction.
pub(crate) fn small_targets<S>(harness: &Harness<'_, S>) -> Vec<String> {
    let ppp = harness.ctx.pixels_per_point();
    nodes(harness)
        .iter()
        .filter(|node| is_stop(node))
        .filter_map(|node| {
            let rect = rect_of(node, ppp);
            let small = rect.width() < MIN_TARGET_POINTS - 0.01
                || rect.height() < MIN_TARGET_POINTS - 0.01;
            small.then(|| {
                format!(
                    "`{}` is {:.1} x {:.1} points, less than {MIN_TARGET_POINTS} x {MIN_TARGET_POINTS}",
                    name_of(node),
                    rect.width(),
                    rect.height()
                )
            })
        })
        .collect()
}

/// R11.8 (b) with section 10.13: from where focus is, pressing Tab visits
/// every enabled stop exactly once and comes back to the first, without
/// leaving an open dialog; and each stop is inside the window while it has
/// focus, so every control can be reached and seen at this scale. Returns
/// the stops in the order Tab visits them, or what went wrong. A screen
/// with no stop passes with none.
pub(crate) fn tab_cycle<S>(harness: &mut Harness<'_, S>) -> Result<Vec<Stop>, String> {
    let window = harness.ctx.content_rect();
    let ppp = harness.ctx.pixels_per_point();
    let any_stop = nodes(harness).iter().any(is_stop);
    if !any_stop {
        return Ok(Vec::new());
    }
    // From a stop, or from nothing focused: the first Tab lands on a stop.
    if focused_stop(harness).is_none() {
        press(harness, Modifiers::NONE, Key::Tab);
    }
    let (first_id, scope) = {
        let all = nodes(harness);
        let Some(first) = all.iter().find(|node| node.is_focused()) else {
            return Err("Tab focuses no control".to_string());
        };
        let scope = dialog_of(first).map(|dialog| dialog.id());
        (first.id(), scope)
    };
    let expected: Vec<(String, _)> = nodes(harness)
        .iter()
        .filter(|node| is_stop(node))
        .filter(|node| dialog_of(node).map(|dialog| dialog.id()) == scope)
        .map(|node| (name_of(node), node.id()))
        .collect();

    // Tab may also stop on a control that names itself disabled and still
    // takes focus: a shop item that cannot be bought, or a control that
    // edits once the plan is locked in (section 10.5, "Locked in"). Those
    // are visited and returned with the others, so the walk is as long as
    // the controls that take focus are many.
    let focusable = nodes(harness)
        .iter()
        .filter(|node| node.data().supports_action(AccessAction::Focus) && !node.is_hidden())
        .count();
    let mut visited = Vec::new();
    let mut visited_ids = Vec::new();
    let mut problems = Vec::new();
    for _ in 0..focusable.max(expected.len()) + 2 {
        let current = nodes(harness)
            .into_iter()
            .find(|node| node.is_focused())
            .map(|node| {
                (
                    node.id(),
                    name_of(&node),
                    rect_of(&node, ppp),
                    dialog_of(&node),
                )
            });
        let Some((id, label, rect, dialog)) = current else {
            problems.push(format!("after `{:?}` Tab focused nothing", visited.last()));
            break;
        };
        if !visited_ids.is_empty() && id == first_id {
            break;
        }
        if visited_ids.contains(&id) {
            problems.push(format!("Tab visited `{label}` twice before coming back"));
            break;
        }
        if dialog.map(|dialog| dialog.id()) != scope {
            problems.push(format!("Tab left the open dialog for `{label}`"));
            break;
        }
        if !window.expand(0.5).contains_rect(rect) {
            problems.push(format!(
                "`{label}` is out of view when it has focus: {rect:?} in {window:?}"
            ));
        }
        visited_ids.push(id);
        visited.push(Stop { label, rect });
        press(harness, Modifiers::NONE, Key::Tab);
    }
    for (label, id) in &expected {
        if !visited_ids.contains(id) {
            problems.push(format!("Tab never reached `{label}`"));
        }
    }
    if problems.is_empty() {
        Ok(visited)
    } else {
        Err(problems.join("\n"))
    }
}

/// Where the arrow keys have put the group that has focus: the focused
/// control's identity and name. A group whose items are separate controls
/// moves focus from one to the next; one that changes a value keeps focus
/// and changes its name.
fn arrow_position<S>(harness: &Harness<'_, S>) -> Option<String> {
    nodes(harness)
        .into_iter()
        .find(AccessKitNode::is_focused)
        .map(|node| format!("{:?}\u{0}{}", node.id(), name_of(&node)))
}

/// The name in a position of [`arrow_position`].
fn position_name(position: &str) -> &str {
    position.split('\u{0}').next_back().unwrap_or(position)
}

/// The most items [`arrow_walk`] goes through before it calls a group
/// endless (one that wraps round, for one).
const ARROW_WALK_LIMIT: usize = 64;

/// R11.8 (b): "inside every group the arrow keys reach every item", with
/// section 10.1: they stop "at its first and last items rather than
/// wrapping round". From the group that has focus, presses `back` until it
/// stops moving, then `forward` item by item to the last, once more to see
/// it stay there, and `back` again all the way to the first, to see the
/// same items in the reverse order and that it stays there too. Returns the
/// names of the items in the order `forward` visits them, or what went
/// wrong: nothing focused, an item reached twice (a wrap), a different
/// order back, or a group that never stops.
pub(crate) fn arrow_walk<S>(
    harness: &mut Harness<'_, S>,
    back: Key,
    forward: Key,
) -> Result<Vec<String>, String> {
    let items = walk(harness, back, forward, &arrow_position)?;
    Ok(items
        .iter()
        .map(|item| position_name(item).to_string())
        .collect())
}

/// [`arrow_walk`] for a group that keeps focus and names its current item
/// in a text of its own, such as a chart whose focused round "shows its
/// values as text" (UI10, UI11): the position is the first text for which
/// `is_caption` holds. Returns those texts.
pub(crate) fn arrow_walk_showing<S>(
    harness: &mut Harness<'_, S>,
    back: Key,
    forward: Key,
    is_caption: impl Fn(&str) -> bool,
) -> Result<Vec<String>, String> {
    // A text (`Role::Label`) keeps its words in its value.
    let shown = |harness: &Harness<'_, S>| {
        nodes(harness)
            .iter()
            .filter_map(|node| node.label().or_else(|| node.value()))
            .find(|label| is_caption(label))
    };
    walk(harness, back, forward, &shown)
}

/// The walk of [`arrow_walk`], with what tells one item from the next.
fn walk<S>(
    harness: &mut Harness<'_, S>,
    back: Key,
    forward: Key,
    position: &dyn Fn(&Harness<'_, S>) -> Option<String>,
) -> Result<Vec<String>, String> {
    let step = |harness: &mut Harness<'_, S>, key| {
        press(harness, Modifiers::NONE, key);
        harness.run_ok();
        position(harness)
    };
    let Some(mut at) = position(harness) else {
        return Err("no group has focus".to_string());
    };
    // To the first item.
    let mut steps = 0;
    loop {
        let Some(next) = step(harness, back) else {
            return Err(format!("{back:?} left no item current"));
        };
        if next == at {
            break;
        }
        at = next;
        steps += 1;
        if steps > ARROW_WALK_LIMIT {
            return Err(format!(
                "{back:?} never stops: it wraps round or never ends"
            ));
        }
    }
    // Forward to the last.
    let mut items = vec![at.clone()];
    loop {
        let Some(next) = step(harness, forward) else {
            return Err(format!(
                "{forward:?} left no item current after `{}`",
                position_name(&at)
            ));
        };
        if next == at {
            break;
        }
        if items.contains(&next) {
            return Err(format!(
                "{forward:?} came back to `{}` after `{}`: it wraps round",
                position_name(&next),
                position_name(&at)
            ));
        }
        items.push(next.clone());
        at = next;
        if items.len() > ARROW_WALK_LIMIT {
            return Err(format!("{forward:?} never stops"));
        }
    }
    // Back to the first, item by item, and no further.
    for expected in items.iter().rev().skip(1) {
        let next = step(harness, back);
        if next.as_ref() != Some(expected) {
            return Err(format!(
                "{back:?} reached {:?} where `{}` was expected",
                next.as_deref().map(position_name),
                position_name(expected)
            ));
        }
    }
    if step(harness, back).as_ref() != items.first() {
        return Err(format!("{back:?} does not stop at the first item"));
    }
    Ok(items)
}

/// [`arrow_walk`] with Left and Right.
pub(crate) fn arrow_walk_across<S>(harness: &mut Harness<'_, S>) -> Result<Vec<String>, String> {
    arrow_walk(harness, Key::ArrowLeft, Key::ArrowRight)
}

/// [`arrow_walk`] with Up and Down.
pub(crate) fn arrow_walk_down<S>(harness: &mut Harness<'_, S>) -> Result<Vec<String>, String> {
    arrow_walk(harness, Key::ArrowUp, Key::ArrowDown)
}

/// The scales, in per cent, at which [`check_screen`] walks the whole Tab
/// cycle: every fifth, 75% and 150% among them. Walking it at every whole
/// per cent made the interface's tests take about eleven minutes in a debug
/// build; the layout checks still run at every whole per cent.
pub(crate) const TAB_CYCLE_EVERY_PERCENT: u32 = 5;

/// Where the checks of [`check_screen_with`] run. Every screen walks the Tab
/// cycle at every fifth scale (Q292) with [`Checks::STANDARD`], or at fewer
/// with the Feedback screen's [`Checks::SETTLED_AT_EVERY_QUARTER`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Checks {
    /// The screen is laid out and its targets measured at every scale that
    /// is a multiple of this many per cent.
    pub layout_every_percent: u32,
    /// Of those scales, the Tab cycle is walked at every multiple of this
    /// many per cent.
    pub tab_every_percent: u32,
    /// Whether a second frame is run before anything is measured.
    pub settle: bool,
}

impl Checks {
    /// What [`check_screen`] does: every whole per cent, with the Tab cycle
    /// at every fifth.
    pub(crate) const STANDARD: Checks = Checks {
        layout_every_percent: scale::SCALE_STEP_PERCENT,
        tab_every_percent: TAB_CYCLE_EVERY_PERCENT,
        settle: false,
    };

    /// Every 25 per cent (75% to 150%, four scales), each after a second
    /// frame and with the Tab cycle.
    pub(crate) const SETTLED_AT_EVERY_QUARTER: Checks = Checks {
        layout_every_percent: 25,
        tab_every_percent: 25,
        settle: true,
    };

    /// The scales the layout checks run at.
    pub(crate) fn layout_scales(self) -> impl Iterator<Item = u32> {
        scale::every_scale()
            .filter(move |percent| percent.is_multiple_of(self.layout_every_percent))
    }

    /// Whether the Tab cycle is walked at this scale, one of
    /// [`Checks::layout_scales`].
    pub(crate) fn walks_tab_at(self, scale_percent: u32) -> bool {
        scale_percent.is_multiple_of(self.tab_every_percent)
    }
}

/// Runs every check on a screen in its state from `make_state`, and panics
/// with all that failed:
///
/// - at 100% in the smallest window: every control is named (R11.8 c);
/// - at every scale from 75% to 150% in the smallest window (section 10.13),
///   every whole per cent: the screen lays out, and no stop is smaller than
///   [`MIN_TARGET_POINTS`];
/// - at every fifth per cent of those: Tab visits every stop once and
///   returns (R11.8 b), and each stop is in view while it has focus.
pub(crate) fn check_screen<'a, S: 'a>(
    view: &'a View<'a>,
    make_state: impl Fn() -> S,
    show: impl Fn(&mut ScreenContext<'_, '_>, &mut S) + Clone + 'a,
) {
    check_screen_with(
        view,
        &Fixture::default(),
        Checks::STANDARD,
        make_state,
        show,
    );
}

/// The checks of [`check_screen`] with a fixture of the test's own (other
/// settings, or something `game` reports), at the scales `checks` names.
pub(crate) fn check_screen_with<'a, S: 'a>(
    view: &'a View<'a>,
    fixture: &Fixture,
    checks: Checks,
    make_state: impl Fn() -> S,
    show: impl Fn(&mut ScreenContext<'_, '_>, &mut S) + Clone + 'a,
) {
    let mut problems = Vec::new();
    for scale_percent in checks.layout_scales() {
        let mut harness = screen_harness(
            view,
            fixture.clone(),
            scale_percent,
            scale::SMALLEST_WINDOW,
            make_state(),
            show.clone(),
        );
        if checks.settle {
            harness.run_ok();
        }
        if scale_percent == 100 {
            problems.extend(
                unnamed_controls(&harness)
                    .into_iter()
                    .map(|problem| format!("100%: unnamed: {problem}")),
            );
        }
        problems.extend(
            small_targets(&harness)
                .into_iter()
                .map(|problem| format!("{scale_percent}%: {problem}")),
        );
        if checks.walks_tab_at(scale_percent)
            && let Err(problem) = tab_cycle(&mut harness)
        {
            problems.push(format!("{scale_percent}%: {problem}"));
        }
    }
    assert!(
        problems.is_empty(),
        "{}",
        problems.join(
            "
"
        )
    );
}

/// The checks of [`check_screen`] with the debug tools on, which show the
/// verification texts (section 10.1, Q203).
pub(crate) fn check_screen_with_debug_tools<S: 'static>(
    view: &View<'_>,
    make_state: impl Fn() -> S,
    show: fn(&mut ScreenContext<'_, '_>, &mut S),
) {
    let fixture = with_debug_tools(Fixture::default());
    check_screen_with(view, &fixture, Checks::STANDARD, make_state, show);
}

/// The match the mockups show (`context/design/mockups/README.md`): Kestrel
/// (slot 0, entry 1, the local player) against Halcyon (slot 1, entry 2),
/// round 3, with 2,602 and 2,868 life points. A test builds a view of it
/// with [`SampleMatch::view`] in any phase.
#[derive(Clone, Debug)]
pub(crate) struct SampleMatch {
    /// The match state.
    pub state: sim::MatchState,
}

impl SampleMatch {
    /// The match at round 3.
    pub(crate) fn new() -> SampleMatch {
        let player = |slot: u8, lp| sim::PlayerState {
            slot: sim::Slot(slot),
            team: sim::TeamId(slot),
            lp,
            gold: 400,
            out: false,
            packs: Vec::new(),
            techs: Vec::new(),
            next_unit_counter: 1,
            cards: Vec::new(),
            bulk_count: 0,
            beacon: None,
            spent: sim::GoldSpent::default(),
            gold_from_cards: 0,
        };
        SampleMatch {
            state: sim::MatchState {
                layout: sim::LayoutId::Duel,
                wall_layout: sim::WallLayoutId::NONE,
                banned: Vec::new(),
                round: 3,
                players: vec![player(0, 2602), player(1, 2868)],
                pack_totals: Vec::new(),
                rules: sim::MatchRules::standard(),
                offer: None,
            },
        }
    }

    /// The view of the match in `phase`, online, with `online` as what the
    /// online session adds (the banner, chat).
    pub(crate) fn view<'a>(
        &'a self,
        phase: session::view::PhaseView<'a>,
        online: session::view::OnlineView<'a>,
    ) -> View<'a> {
        use protocol::message::{BattleSpeed, SeatKind};
        use session::view::{EscapeOptions, MatchView, Place, PlayMode, PlayerView};
        let player = |slot: u8, name, colour| PlayerView {
            slot: sim::Slot(slot),
            team: sim::TeamId(slot),
            kind: SeatKind::Person,
            name,
            colour,
            speed: BattleSpeed::X1,
            wants_rematch: false,
            gone: false,
            points: 0,
            went_out: None,
            shares: false,
        };
        View {
            place: Place::Match(MatchView {
                mode: PlayMode::Online,
                match_id: protocol::MatchId([7; 16]),
                local_slot: sim::Slot(0),
                players: vec![player(0, "Kestrel", 1), player(1, "Halcyon", 2)],
                state: &self.state,
                phase,
                escape: EscapeOptions {
                    surrender: Ok(()),
                    leaving_forfeits: true,
                },
                paused: false,
                last_digest: None,
                last_round: None,
                match_check: None,
                round_robin: None,
            }),
            online,
        }
    }
}

/// The Ban phase with nothing picked: the simplest phase of a match view.
pub(crate) fn ban_phase() -> session::view::PhaseView<'static> {
    session::view::PhaseView::Ban(session::view::BanView {
        timer_left_ms: Some(30_000),
        picks: &[],
        stage: session::view::BanStage::Choosing,
    })
}

/// A match of more than two players, as the mockups of section 16.8 show
/// them (`context/design/mockups/16-*`): a free-for-all of Kestrel, Halcyon,
/// Marlin and Anvil in round 5, or a round robin of eight in round 5 with
/// Juniper out and Anvil fighting a copy of Osprey. Kestrel (slot 0) is the
/// local player. A test builds a view of it with [`LargerMatch::view`] in
/// any phase.
#[derive(Clone, Debug)]
pub(crate) struct LargerMatch {
    /// The match state.
    pub state: sim::MatchState,
    /// Each player's name, in slot order.
    pub names: Vec<&'static str>,
    /// Each player's points (a free-for-all), in slot order.
    pub points: Vec<u32>,
    /// How each player went out, in slot order.
    pub went_out: Vec<Option<session::view::WentOut>>,
    /// A round robin's pairs this round; empty in a free-for-all.
    pub pairs: Vec<protocol::event::PairingBoard>,
    /// A round robin's boards, in board order, each with its battle, its
    /// result and its damage rows once over.
    pub boards: Vec<SampleBoard>,
    /// A round robin's rounds so far, for Game over.
    pub rounds: Vec<session::view::RoundBoards>,
    /// The board the session has in view (section 16.8).
    pub board_in_view: Option<u8>,
}

/// One board of [`LargerMatch`].
#[derive(Clone, Debug)]
pub(crate) struct SampleBoard {
    pub pair: protocol::event::PairingBoard,
    pub battle: sim::BattleState,
    pub result: Option<sim::RoundResult>,
    pub damage: Option<Vec<session::view::DamageRow>>,
}

impl LargerMatch {
    fn player(slot: u8, lp: i32, out: bool) -> sim::PlayerState {
        sim::PlayerState {
            slot: sim::Slot(slot),
            team: sim::TeamId(slot),
            lp,
            gold: 300,
            out,
            packs: Vec::new(),
            techs: Vec::new(),
            next_unit_counter: 1,
            cards: Vec::new(),
            bulk_count: 0,
            beacon: None,
            spent: sim::GoldSpent::default(),
            gold_from_cards: 0,
        }
    }

    fn pack(slot: u8, kind: UnitKind, x: i32, y: i32, round: u32) -> sim::PlacedPack {
        sim::PlacedPack {
            kind,
            centre: sim::Vec2 {
                x: sim::Fx::from_int(x),
                y: sim::Fx::from_int(y),
            },
            rotated: false,
            first_unit_id: sim::UnitId((u32::from(slot) << sim::UnitId::COUNTER_BITS) | round),
            round,
            level: 1,
            xp: 0,
            paid: sim::data::pack(kind).cost,
        }
    }

    /// The free-for-all of the mockups: round 5, every player in.
    pub fn free_for_all() -> LargerMatch {
        let mut players: Vec<_> = (0..4).map(|slot| Self::player(slot, 3000, false)).collect();
        players[0].packs = vec![Self::pack(0, UnitKind::Striker, 960, 1700, 1)];
        players[1].packs = vec![Self::pack(1, UnitKind::Chaff, 200, 960, 1)];
        players[2].packs = vec![Self::pack(2, UnitKind::Sentinel, 960, 200, 1)];
        players[3].packs = vec![Self::pack(3, UnitKind::Artillery, 1700, 960, 1)];
        LargerMatch {
            state: sim::MatchState {
                layout: sim::LayoutId::Ffa4,
                wall_layout: sim::WallLayoutId(8),
                banned: Vec::new(),
                round: 5,
                players,
                pack_totals: Vec::new(),
                rules: sim::MatchRules::standard(),
                offer: None,
            },
            names: vec!["Kestrel", "Halcyon", "Marlin", "Anvil"],
            points: vec![1240, 1580, 980, 1460],
            went_out: vec![None; 4],
            pairs: Vec::new(),
            boards: Vec::new(),
            rounds: Vec::new(),
            board_in_view: None,
        }
    }

    /// The round robin of the mockups: round 5, Juniper (slot 3) out in
    /// round 4; board 1 Osprey v Bastion, board 2 Kestrel v Halcyon, board
    /// 3 Marlin v Talon, board 4 Anvil v a copy of Osprey.
    pub fn round_robin() -> LargerMatch {
        use protocol::event::PairingBoard;
        let lps = [2602, 2868, 1940, 0, 3410, 2210, 1325, 2775];
        let mut players: Vec<_> = lps
            .iter()
            .enumerate()
            .map(|(slot, &lp)| Self::player(slot as u8, lp, slot == 3))
            .collect();
        for (slot, player) in players.iter_mut().enumerate() {
            let slot = slot as u8;
            player.packs = vec![Self::pack(slot, UnitKind::Striker, 240, 600, 1)];
        }
        let pair = |board, seat0, seat1, copy| PairingBoard {
            board,
            seat0: sim::Slot(seat0),
            seat1: sim::Slot(seat1),
            copy,
        };
        let pairs = vec![
            pair(1, 4, 7, false),
            pair(2, 0, 1, false),
            pair(3, 2, 5, false),
            pair(4, 6, 4, true),
        ];
        let mut state = sim::MatchState {
            layout: sim::LayoutId::Rr8,
            wall_layout: sim::WallLayoutId(2),
            banned: Vec::new(),
            round: 5,
            players,
            pack_totals: Vec::new(),
            rules: sim::MatchRules::standard(),
            offer: None,
        };
        let boards = pairs
            .iter()
            .map(|pair| {
                let mut board = state.clone();
                board
                    .players
                    .retain(|player| player.slot == pair.seat0 || player.slot == pair.seat1);
                SampleBoard {
                    pair: *pair,
                    battle: sim::state::create_battle(&board, u64::from(pair.board)),
                    result: None,
                    damage: None,
                }
            })
            .collect();
        state.players[0].gold = 300;
        let went_out = (0..8)
            .map(|slot| {
                (slot == 3).then_some(session::view::WentOut {
                    round: 4,
                    how: session::view::OutHow::LifePoints,
                })
            })
            .collect();
        LargerMatch {
            state,
            names: vec![
                "Kestrel", "Halcyon", "Marlin", "Juniper", "Osprey", "Talon", "Anvil", "Bastion",
            ],
            points: vec![0; 8],
            went_out,
            pairs,
            boards,
            rounds: Vec::new(),
            board_in_view: Some(2),
        }
    }

    /// The view of the match in `phase`, online, with `online` as what the
    /// online session adds.
    pub fn view<'a>(
        &'a self,
        phase: session::view::PhaseView<'a>,
        online: session::view::OnlineView<'a>,
    ) -> View<'a> {
        use protocol::message::{BattleSpeed, SeatKind};
        use session::view::{
            BoardView, EscapeOptions, MatchView, Place, PlayMode, PlayerView, RoundRobinView,
        };
        let players = self
            .state
            .players
            .iter()
            .enumerate()
            .map(|(index, player)| PlayerView {
                slot: player.slot,
                team: player.team,
                kind: if self.names[index] == "Anvil" || self.names[index] == "Bastion" {
                    SeatKind::Ai
                } else {
                    SeatKind::Person
                },
                name: self.names[index],
                colour: player.slot.0 + 1,
                speed: BattleSpeed::X1,
                wants_rematch: false,
                gone: false,
                points: self.points[index],
                went_out: self.went_out[index],
                shares: false,
            })
            .collect();
        let round_robin = (self.state.layout == sim::LayoutId::Rr8).then(|| {
            Box::new(RoundRobinView {
                pairs: &self.pairs,
                board_in_view: self.board_in_view,
                boards: self
                    .boards
                    .iter()
                    .map(|board| BoardView {
                        pair: board.pair,
                        seed: u64::from(board.pair.board),
                        battle: &board.battle,
                        previous_positions: &[],
                        result: board.result.as_ref(),
                        damage: board.damage.as_deref(),
                    })
                    .collect(),
                rounds: &self.rounds,
            })
        });
        View {
            place: Place::Match(MatchView {
                mode: PlayMode::Online,
                match_id: protocol::MatchId([9; 16]),
                local_slot: sim::Slot(0),
                players,
                state: &self.state,
                phase,
                escape: EscapeOptions {
                    surrender: Ok(()),
                    leaving_forfeits: true,
                },
                paused: false,
                last_digest: None,
                last_round: None,
                match_check: None,
                round_robin,
            }),
            online,
        }
    }
}

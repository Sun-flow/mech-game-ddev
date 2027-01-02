//! Tests of the Build screen against SPECS.md sections 8.9, 10.5, 12.2 and
//! 12.3. The screen runs the draft plan's edits (section 15.6, "Tests
//! first"): the driver below applies every edit the screen sends to a real
//! `session::DraftPlan`, so the next frame's view shows its result, as the
//! session does (section 5.4, "Commands").

use camera::{Camera, Scene, ViewRect, WorldPoint, WorldRect};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::message::{BattleSpeed, SeatKind};
use session::view::{
    BuildStage, BuildView, EscapeOptions, MatchView, OnlineView, PhaseView, Place, PlayMode,
    PlayerView, View,
};
use session::{Command, DraftEdit, DraftPlan};
use settings::{Action, Bindings};
use sim::data::{LayoutId, layout, rule_constants, techs_for};
use sim::{
    Direction, Fx, MatchState, OwnedTech, PackId, PackTotals, PlacedPack, PlayerState, Slot,
    StatTotals, TeamId, Tech, UnitId, UnitKind, Vec2, WallLayoutId,
};

use super::*;
use crate::Screen;
use crate::base::access::harness::{
    Fixture, arrow_walk_down, check_screen, chord, focused_label, painted_texts, press, shows,
    shows_warning, tab_cycle, warning_signs,
};
use crate::base::access::text_table_problems;
use crate::base::pieces::{kind_name, number};
use crate::base::text::{TextOwner, parts};
use crate::base::{focus, scale};
use crate::frame::{DragPreview, UiInput, UiOutput};

// Package 61's tests, of the tutorial's coach on this screen (section
// 10.17), are in a file of their own beside this one, a child of this
// module as package 54's are.
#[path = "tests_coach.rs"]
mod coach;

mod beacon;
mod held;
/// Package 57's tests: the pack's label (section 10.5; A196).
mod label;
mod refund_and_sell;
mod sell_tests;
// Package 54's tests, of the screen after Lock in and of the timer alert,
// are in a file of their own beside this one (section 18.13). The module is
// a child of this one, so it uses the driver and the helpers below as they
// are.
#[path = "tests_locked.rs"]
mod locked;
// Package 71's tests of the offer of reinforcement cards (section 20.10).
#[path = "tests_offer.rs"]
mod offer;
// The tests of the right click and the middle click on the field (section
// 10.5, "Controls" and "Grabbing"), in a file of their own beside this
// one, a child of this module.
#[path = "tests_buttons.rs"]
mod buttons;

// ---------------------------------------------------------------------------
// The match the tests play: the mockups' match at round 3 (section 15.4,
// "Mockups"), with packs from earlier rounds on both sides.
// ---------------------------------------------------------------------------

fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

fn id(slot: u8, counter: u32) -> PackId {
    PackId(UnitId::from_parts(Slot(slot), counter).0)
}

fn placed(kind: UnitKind, slot: u8, counter: u32, centre: Vec2, round: u32) -> PlacedPack {
    PlacedPack {
        kind,
        centre,
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
        round,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    }
}

/// Kestrel's Strikers, bought in round 1.
const STRIKERS: PackId = PackId(1);
/// Kestrel's Rangers, bought in round 2.
const RANGERS: PackId = PackId(4);

/// Round 3 of a duel without walls. Kestrel (slot 0, the local player) has
/// 600 gold, Strikers from round 1 at (300, 600) and Rangers from round 2
/// at (300, 1,000), and owns Range for the Striker. Halcyon (slot 1) has
/// Artillery from round 2 at (700, 500) and Scouts from round 1 at
/// (700, 900), and owns Armour for the Artillery.
fn match_state() -> MatchState {
    let kestrel = PlayerState {
        slot: Slot(0),
        team: TeamId(0),
        lp: 2602,
        gold: 600,
        out: false,
        packs: vec![
            placed(UnitKind::Striker, 0, 1, point(300, 600), 1),
            placed(UnitKind::Ranger, 0, 4, point(300, 1000), 2),
        ],
        techs: vec![OwnedTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        }],
        next_unit_counter: 7,
        cards: Vec::new(),
        bulk_count: 0,
        beacon: None,
        spent: sim::GoldSpent::default(),
        gold_from_cards: 0,
    };
    let halcyon = PlayerState {
        slot: Slot(1),
        team: TeamId(1),
        lp: 2868,
        gold: 600,
        out: false,
        packs: vec![
            placed(UnitKind::Artillery, 1, 1, point(700, 500), 2),
            placed(UnitKind::Scout, 1, 3, point(700, 900), 1),
        ],
        techs: vec![OwnedTech {
            kind: UnitKind::Artillery,
            tech: Tech::ArmourBoost,
        }],
        next_unit_counter: 9,
        cards: Vec::new(),
        bulk_count: 0,
        beacon: None,
        spent: sim::GoldSpent::default(),
        gold_from_cards: 0,
    };
    MatchState {
        layout: LayoutId::Duel,
        wall_layout: WallLayoutId::NONE,
        banned: Vec::new(),
        round: 3,
        players: vec![kestrel, halcyon],
        pack_totals: vec![PackTotals {
            pack: STRIKERS,
            // Damage is a raw `Fx` sum (R6.16): 1,980 points and a half.
            last_round: StatTotals {
                damage_dealt: (1980 << Fx::FRACTION_BITS) + (1 << (Fx::FRACTION_BITS - 1)),
                damage_soaked: 1210 << Fx::FRACTION_BITS,
                kills: 7,
            },
            whole_match: StatTotals {
                damage_dealt: 3740 << Fx::FRACTION_BITS,
                damage_soaked: 1800 << Fx::FRACTION_BITS,
                kills: 12,
            },
        }],
        rules: sim::MatchRules::standard(),
        offer: None,
    }
}

/// The view of the match in the build phase, with `plan` as the draft.
fn match_view<'a>(
    state: &'a MatchState,
    plan: &'a sim::RoundPlan,
    stage: BuildStage,
    can_undo: bool,
) -> View<'a> {
    let player = |slot: u8, name, colour| PlayerView {
        slot: Slot(slot),
        team: TeamId(slot),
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
            local_slot: Slot(0),
            players: vec![player(0, "Kestrel", 1), player(1, "Halcyon", 2)],
            state,
            phase: PhaseView::Build(BuildView {
                round: 3,
                timer_left_ms: Some(41_000),
                stage,
                plan,
                skip_clicked: false,
                own_sold: 0,
                can_undo,
                sells_left: 1,
                moves_left: 0,
                planning: None,
            }),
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
        online: OnlineView::default(),
    }
}

/// Sets the build timer of a view of the build phase: its time left, or
/// none for a phase with no time limit.
fn set_timer(view: &mut View<'_>, timer_left_ms: Option<u32>) {
    if let Place::Match(in_match) = &mut view.place
        && let PhaseView::Build(phase) = &mut in_match.phase
    {
        phase.timer_left_ms = timer_left_ms;
    }
}

/// The camera's scene for Kestrel's seat of `duel` (section 12.5).
fn scene() -> Scene {
    let world = |value: Fx| (f64::from(value.raw()) / 65_536.0) as f32;
    let row = layout(LayoutId::Duel);
    let seat = row.seats[0];
    let rect = |r: sim::Rect| WorldRect {
        min: WorldPoint {
            x: world(r.min.x),
            y: world(r.min.y),
        },
        max: WorldPoint {
            x: world(r.max.x),
            y: world(r.max.y),
        },
    };
    Scene {
        arena: WorldRect {
            min: WorldPoint { x: 0.0, y: 0.0 },
            max: WorldPoint {
                x: world(row.arena_width),
                y: world(row.arena_height),
            },
        },
        zone: rect(seat.deploy_zone),
        up: WorldPoint {
            x: f32::from(seat.camera_up.x),
            y: f32::from(seat.camera_up.y),
        },
    }
}

// ---------------------------------------------------------------------------
// The driver: the screen with a live draft plan.
// ---------------------------------------------------------------------------

/// The window the driver shows the screen in: 1,920 x 1,080 at 100%.
const WINDOW: egui::Vec2 = egui::vec2(1920.0, 1080.0);

struct Driver {
    match_state: MatchState,
    draft: DraftPlan,
    stage: BuildStage,
    /// The build timer's time left; none for a phase with no time limit,
    /// as against the AI (section 4.3).
    timer_left_ms: Option<u32>,
    fixture: Fixture,
    camera: Camera,
    /// The actions of the next frame only.
    actions: Vec<Action>,
    screen: State,
    /// What the last frame returned.
    out: UiOutput,
    /// Every command so far.
    commands: Vec<Command>,
    /// Whether the last frame left a press of Escape for the escape menu.
    escape_left: bool,
    /// The region the screen was given: the window, inside the test
    /// harness's margin.
    full: egui::Rect,
    frames: u64,
    /// The match the view is of.
    match_id: protocol::MatchId,
}

impl Driver {
    fn new() -> Driver {
        Driver {
            match_state: match_state(),
            draft: DraftPlan::new(Slot(0)),
            stage: BuildStage::Planning,
            timer_left_ms: Some(41_000),
            fixture: Fixture::default(),
            camera: Camera::default(),
            actions: Vec::new(),
            screen: State::default(),
            out: UiOutput::default(),
            commands: Vec::new(),
            escape_left: false,
            full: egui::Rect::NOTHING,
            frames: 0,
            match_id: protocol::MatchId([7; 16]),
        }
    }

    /// Applies an edit to the draft, as a test's setup.
    fn edit(&mut self, edit: DraftEdit) {
        self.draft
            .apply(&self.match_state, &edit)
            .expect("the setup's edit is valid");
    }

    /// Sets a test up: buys a pack of `kind` and brings it to (x, y),
    /// turned as `rotated` says, by the edits a player makes: the pack
    /// drops near the centre of the deploy zone, rotated for this seat
    /// (R8.25), and is moved from there, and turned where it must be. That
    /// is two or three steps of the undo history.
    fn place(&mut self, kind: UnitKind, x: i32, y: i32, rotated: bool) {
        self.edit(buy(kind));
        let dropped = *self.draft.plan().packs.last().expect("the pack bought");
        let id = PackId(dropped.first_unit_id.0);
        let to = point(x, y);
        // It turns where it dropped and then moves, or moves and then
        // turns, whichever the rules allow from here.
        let orders: &[&[bool]] = if dropped.rotated == rotated {
            &[&[false]]
        } else {
            &[&[true, false], &[false, true, false]]
        };
        let arrived = orders.iter().find_map(|order| {
            let mut trial = self.draft.clone();
            for &turn in *order {
                let now = trial
                    .plan()
                    .packs
                    .iter()
                    .find(|pack| pack.first_unit_id == dropped.first_unit_id)?
                    .centre;
                let edit = if turn {
                    DraftEdit::Rotate { packs: vec![id] }
                } else if now == to {
                    continue;
                } else {
                    DraftEdit::Move {
                        packs: vec![id],
                        delta: to - now,
                    }
                };
                trial.apply(&self.match_state, &edit).ok()?;
            }
            Some(trial)
        });
        self.draft = arrived.expect("the setup's pack can be brought to its place");
        let placed = *self.draft.plan().packs.last().expect("the pack bought");
        assert_eq!((placed.centre, placed.rotated), (to, rotated));
    }

    fn frame(&mut self, ui: &mut egui::Ui) {
        let plan = self.draft.plan().clone();
        let mut view = match_view(&self.match_state, &plan, self.stage, self.draft.can_undo());
        set_timer(&mut view, self.timer_left_ms);
        if let Place::Match(in_match) = &mut view.place {
            in_match.match_id = self.match_id;
        }
        if let Place::Match(in_match) = &mut view.place
            && let PhaseView::Build(phase) = &mut in_match.phase
        {
            phase.skip_clicked = self.draft.shown().skip_clicked;
            phase.own_sold = self.draft.shown().own_sold;
            phase.sells_left = self.draft.sells_left(&self.match_state);
            phase.moves_left = self.draft.moves_left(&self.match_state);
        }
        let actions = std::mem::take(&mut self.actions);
        let input = UiInput {
            view: &view,
            settings: &self.fixture.settings,
            camera: &self.camera,
            actions: &actions,
            events: &[],
            now_ms: self.fixture.now_ms,
            app: &self.fixture.app,
        };
        let ctx = ui.ctx().clone();
        self.full = ui.max_rect();
        let opened = self.frames == 0;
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
            looks: self.fixture.looks,
        };
        show(&mut context, &mut self.screen);
        self.escape_left = focus::escape_pressed(&ctx);
        focus::end_frame(&ctx);
        drop(view);
        for command in &out.commands {
            match command {
                // A refused edit changes nothing, as in the session.
                Command::Draft(edit) => {
                    self.draft.apply(&self.match_state, edit).ok();
                }
                Command::LockIn => self.stage = BuildStage::LockedIn,
                _ => {}
            }
        }
        if self.camera.view_height.current <= 0.0 && out.arena_view.width > 0.0 {
            // The whole field in view (`camera.recentre`), so every pack
            // can be clicked.
            let mut camera = Camera::start(&scene(), out.arena_view);
            camera.recentre(&scene(), out.arena_view);
            camera.focus.current = camera.focus.target;
            camera.view_height.current = camera.view_height.target;
            self.camera = camera;
        }
        self.commands.extend(out.commands.iter().cloned());
        self.out = out;
        self.frames += 1;
    }
}

fn harness(driver: Driver) -> Harness<'static, Driver> {
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .with_context_setup(crate::base::theme::apply)
        .build_ui_state(|ui, driver: &mut Driver| driver.frame(ui), driver);
    harness.run_ok();
    harness
}

/// A harness on a fresh driver, after `setup`.
fn started(setup: impl FnOnce(&mut Driver)) -> Harness<'static, Driver> {
    let mut driver = Driver::new();
    setup(&mut driver);
    harness(driver)
}

/// Runs one frame with these actions, then lets the screen settle.
fn act(harness: &mut Harness<'_, Driver>, actions: &[Action]) {
    harness.state_mut().actions = actions.to_vec();
    harness.step();
    harness.run_ok();
}

fn key(harness: &mut Harness<'_, Driver>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run_ok();
}

/// Moves focus from the field, where the screen opens (Q216), back to the
/// shop, the stop before it.
fn to_the_shop(harness: &mut Harness<'_, Driver>) {
    assert_eq!(focused_label(harness).as_deref(), Some("Field"));
    key(harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(harness).as_deref(), Some("Chaff"));
}

/// The draft edits sent so far.
fn edits(harness: &Harness<'_, Driver>) -> Vec<DraftEdit> {
    harness
        .state()
        .commands
        .iter()
        .filter_map(|command| match command {
            Command::Draft(edit) => Some(edit.clone()),
            _ => None,
        })
        .collect()
}

fn selection(harness: &Harness<'_, Driver>) -> Vec<PackId> {
    harness.state().out.world.selection.clone()
}

/// What covers the arena view but the Sell button in its lower left corner,
/// which always shows (section 20.10).
fn box_covers(harness: &Harness<'_, Driver>) -> Vec<ViewRect> {
    let mut covers = harness.state().out.arena_covers.clone();
    let sell = covers.pop().expect("the Sell button's");
    let view = harness.state().out.arena_view;
    assert_eq!(sell.x, view.x + 10.0);
    assert_eq!(sell.y + sell.height, view.y + view.height - 10.0);
    covers
}

/// Where a ground point is on the screen, in points (100%: one point is
/// one logical pixel).
fn on_screen(harness: &Harness<'_, Driver>, x: f32, y: f32) -> Pos2 {
    let driver = harness.state();
    let at = camera::world_to_screen(&driver.camera, driver.out.arena_view, WorldPoint { x, y });
    egui::pos2(at.x, at.y)
}

fn click_at(harness: &mut Harness<'_, Driver>, at: Pos2, button: PointerButton, shift: bool) {
    let modifiers = if shift {
        Modifiers::SHIFT
    } else {
        Modifiers::NONE
    };
    harness.event(Event::PointerMoved(at));
    if shift {
        harness.event(Event::ModifiersChanged(modifiers));
    }
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers,
        });
    }
    if shift {
        harness.event(Event::ModifiersChanged(Modifiers::NONE));
    }
    harness.run_ok();
}

fn drag(harness: &mut Harness<'_, Driver>, from: Pos2, to: Pos2, modifiers: Modifiers) {
    harness.event(Event::PointerMoved(from));
    harness.event(Event::ModifiersChanged(modifiers));
    harness.event(Event::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers,
    });
    for step in 1..=4 {
        let t = step as f32 / 4.0;
        harness.event(Event::PointerMoved(from + (to - from) * t));
    }
}

fn drop_at(harness: &mut Harness<'_, Driver>, at: Pos2, modifiers: Modifiers) {
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers,
    });
    harness.event(Event::ModifiersChanged(Modifiers::NONE));
    harness.run_ok();
}

/// Chooses the shop item of `kind` with the keyboard, from a shop item
/// with focus and no kind banned: up to the first item with the arrow keys,
/// down to the kind's, then Enter.
fn choose(harness: &mut Harness<'_, Driver>, kind: UnitKind) {
    let names: Vec<&str> = shop::SHOP_ORDER
        .iter()
        .map(|&kind| pack_name(kind))
        .collect();
    let focused = focused_label(harness).unwrap_or_default();
    assert!(
        names.contains(&focused.as_str()),
        "a shop item has focus, not {focused}"
    );
    for _ in 0..names.len() {
        press(harness, Modifiers::NONE, Key::ArrowUp);
    }
    let index = shop::SHOP_ORDER
        .iter()
        .position(|&offered| offered == kind)
        .expect("offered");
    for _ in 0..index {
        press(harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(focused_label(harness).as_deref(), Some(pack_name(kind)));
    key(harness, Modifiers::NONE, Key::Enter);
}

fn buy(kind: UnitKind) -> DraftEdit {
    DraftEdit::Buy { kind }
}

/// The ID the draft gives the next pack bought: Kestrel's next counter is 7.
const FIRST_NEW: PackId = PackId(7);

// ---------------------------------------------------------------------------
// The interface's functions.
// ---------------------------------------------------------------------------

/// Section 10.5, the toolbar: with the default keys the hint line reads as
/// the spec quotes it.
#[test]
fn section_10_5_the_hint_line_with_the_default_keys() {
    assert_eq!(
        hint_line(&Bindings::defaults()),
        "Click twice or drag: move · R: rotate · Z: refund · X: sell · G: grid · Ctrl+Z: undo · Right drag: pan · Wheel: zoom"
    );
}

/// Section 10.5 (Q125): the hint line names "the keys bound at that
/// moment": a rebound key, the second slot when the first is empty; an
/// action with no key at all keeps its place, with "unbound" where the key
/// would be.
#[test]
fn section_10_5_the_hint_line_follows_the_bindings() {
    let mut bindings = Bindings::defaults();
    bindings.slots[Action::BuildRotate as usize] = [Some(chord("KeyT")), None];
    bindings.slots[Action::BuildRefund as usize] = [None, Some(chord("Backspace"))];
    bindings.slots[Action::BuildToggleGrid as usize] = [None, None];
    assert_eq!(
        hint_line(&bindings),
        "Click twice or drag: move · T: rotate · Backspace: refund · X: sell · unbound: grid · Ctrl+Z: undo · Right drag: pan · Wheel: zoom"
    );
    bindings.slots[Action::BuildRotate as usize] = [None, None];
    assert!(
        hint_line(&bindings).contains("· unbound: rotate ·"),
        "section 10.5 quotes \"unbound: rotate\""
    );
}

/// Section 10: every word the screen shows is in its part of the text
/// table, which is sound; the sentences of section 10.5 are there word for
/// word, with every pack of 12.2 and every tech of 12.3.
#[test]
fn section_10_5_the_screens_texts() {
    let part: Vec<_> = parts()
        .into_iter()
        .filter(|part| part.owner == TextOwner::Screen(Screen::Build))
        .collect();
    assert_eq!(text_table_problems(&part), Vec::<String>::new());
    let english: Vec<&str> = TEXT.iter().map(|entry| entry.english).collect();
    for sentence in [
        "Not enough gold",
        "Not enough XP",
        "Owned",
        "Techs",
        "Last round",
        "Match",
        "Damage",
        "Kills",
        "Undo",
        "Grid",
        "Rotate",
        "Refund",
        "Sell",
        "Lock in",
        "unbound",
    ] {
        assert!(english.contains(&sentence), "{sentence}");
    }
    // Section 10.5, "Cannot buy": the three reasons, word for word.
    assert_eq!(
        refusal_words(EditRefusal::NotEnoughGold, 3).as_deref(),
        Some("Not enough gold")
    );
    assert_eq!(
        refusal_words(EditRefusal::PackLimit, 3).as_deref(),
        Some("3 packs already bought this round")
    );
    assert_eq!(
        refusal_words(EditRefusal::NoRoom, 3).as_deref(),
        Some("No room in the deploy zone")
    );
    assert_eq!(
        refusal_words(EditRefusal::Level(sim::LevelFault::NotEnoughXp), 3).as_deref(),
        Some("Not enough XP")
    );
    // The selected-pack panel's words that the info box does not show
    // (section 10.5; UI16).
    for gone in ["Buy", "Statistics", "Damage soaked", "base N"] {
        assert!(!english.contains(&gone), "{gone}");
    }
    // Q152: the tier headings carry no price.
    assert!(!english.contains(&"N gold each"));
    assert!(!TEXT.iter().any(|entry| entry.key == "build.tier_cost"));
    // Section 12.2's pack names and 12.3's tech names.
    let packs = [
        "Chaff",
        "Skirmishers",
        "Scouts",
        "Sniper",
        "Strikers",
        "Bruisers",
        "Sentinels",
        "Rangers",
        "Dragoons",
        "Berserkers",
        "Interceptors",
        "Echo",
        "Seeders",
        "Artillery",
        "Shields",
        "Summoner",
    ];
    assert_eq!(packs.len(), shop::SHOP_ORDER.len());
    for (kind, name) in shop::SHOP_ORDER.into_iter().zip(packs) {
        assert_eq!(pack_name(kind), name);
    }
    assert_eq!(texts::tech_name(Tech::RangeBoost), "Range");
    assert_eq!(texts::tech_name(Tech::HighCaliber), "High-Caliber");
    assert_eq!(texts::tech_name(Tech::FlakBurst), "Flak Burst");
    assert_eq!(texts::tech_name(Tech::Aftershock), "Aftershock");
    assert_eq!(
        texts::tech_effect(Tech::Aftershock, UnitKind::Echo),
        "One second after its shot bursts, a second blast in the same area deals half the shot's damage."
    );
    assert_eq!(
        texts::tech_effect(Tech::HighCaliber, UnitKind::Ranger),
        "Damage x 23/20."
    );
    assert_eq!(texts::tech_name(Tech::Toxin), "Toxin");
    assert_eq!(
        texts::tech_effect(Tech::Toxin, UnitKind::Ranger),
        "Each unit its shot hits has a 50% chance to gain a stack of poison: 2% of its maximum HP a second for 4 s, up to 5 stacks."
    );
    assert_eq!(
        texts::tech_name(Tech::IncendiaryRounds),
        "Incendiary Rounds"
    );
    assert_eq!(
        texts::tech_effect(Tech::IncendiaryRounds, UnitKind::Skirmisher),
        "Each hit has a 30% chance to set the unit burning: 30 damage a second for 3 s."
    );
    // Section 12.3, techs 35 to 39: the Seeder's five (A159).
    for (tech, name, effect) in [
        (
            Tech::IncendiaryCanisters,
            "Incendiary Canisters",
            "Its ground burns: a unit standing on it loses 40 HP a second, ignoring armour.",
        ),
        (
            Tech::CryoCanisters,
            "Cryo Canisters",
            "Its ground freezes: a unit that has stood on it for 1.5 seconds is frozen for 0.75 seconds.",
        ),
        (
            Tech::TwinLaunch,
            "Twin Launch",
            "Each launch fires a second canister at a second enemy in range.",
        ),
        (
            Tech::WideCanisters,
            "Wide Canisters",
            "Splash radius +10, so its ground is wider.",
        ),
        (
            Tech::LingeringGround,
            "Lingering Ground",
            "Its ground lasts 2 seconds longer.",
        ),
    ] {
        assert_eq!(texts::tech_name(tech), name);
        assert_eq!(texts::tech_effect(tech, UnitKind::Seeder), effect);
    }
    // R8.1: each further level of Wide Canisters adds 5 and of Lingering
    // Ground 30 ticks, a second.
    assert_eq!(
        texts::tech_level_effect(Tech::WideCanisters, UnitKind::Seeder, 2),
        "Splash radius +5."
    );
    assert_eq!(
        texts::tech_level_effect(Tech::LingeringGround, UnitKind::Seeder, 3),
        "Its ground lasts 1 second longer."
    );
    // Section 10.5, "Icons": Wide Canisters changes the splash radius, and
    // Lingering Ground, a behaviour tech with levels, shows two letters.
    assert_eq!(
        icons::tech_stat(Tech::WideCanisters),
        Some(icons::Stat::Splash)
    );
    assert_eq!(texts::tech_letters(Tech::LingeringGround), Some("LG"));
    // Q126, Q151: the two sentences no edit can lead to any more are gone.
    for gone in [
        "You need a pack of this kind",
        "A tech bought this round needs this pack",
    ] {
        assert!(!english.contains(&gone), "{gone}");
    }
    // The names of packs and kinds are the base's part of the table, which
    // every screen shares; the screen's own part holds the rest.
    // 93 texts that stand alone, what each of the twelve stats means and
    // "Attacks per second" (R18.9), the level of a pack from level 6 whose
    // name does not show new and the label with its round gone (A196), the
    // two lines that offer a sale (A195), the two reasons for no sell and
    // no move left (R20.23, R20.24), eleven of the beacon (20.10),
    // what a Summoner summons (R21.12) and the shop's heading of its
    // Thralls (A233), three numerals, a name and an
    // effect per tech (53, the Summoner's six of its own among them), 14
    // effects of a later level, the four effects that differ by kind (A234)
    // and 37 pairs of letters.
    assert_eq!(TEXT.len(), 105 + 20 + 4 + 2 * 53 + 14 + 4 + 37);
    for name in crate::base::pieces::PACK_NAMES
        .iter()
        .chain(&crate::base::pieces::KIND_NAMES)
    {
        assert!(crate::base::pieces::TEXT.contains(name), "{}", name.key);
    }
}

/// A99, A196: the label above a pack's box, "Strikers", with no round; the
/// words of numbers in the panel.
#[test]
fn a99_the_label_of_a_pack_and_the_words_of_numbers() {
    assert_eq!(field_label(UnitKind::Striker, 2, true), "Strikers");
    assert_eq!(
        field_label(UnitKind::Artillery, 12, true),
        "Artillery · Lv 12"
    );
    assert_eq!(put("NAME · RN", &[("N", "NN"), ("NAME", "N")]), "N · RNN");
    assert_eq!(unit_count(UnitKind::Sniper), "1 unit");
    assert_eq!(unit_count(UnitKind::Chaff), "18 units");
    assert_eq!(number(Fx::from_int(1500)), "1,500");
    assert_eq!(number(Fx::from_decimal(3, 2)), "1.5");
    assert_eq!(number(Fx::from_decimal(2, 5)), "0.4");
    assert_eq!(number(Fx::from_decimal(11, 20)), "0.55");
    assert_eq!(number(Fx::ZERO), "0");
}

/// Section 10.5: the arrow keys follow the screen. Without a camera they
/// go by the seat's starting direction (section 12.5): for seat 0 of
/// `duel` up the screen is +x and its right is +y.
#[test]
fn section_10_5_arrows_without_a_camera_follow_the_seat() {
    let up = Direction { x: 1, y: 0 };
    let axis = |dx, dy| field::seat_axis(up, egui::vec2(dx, dy));
    assert_eq!(axis(0.0, -1.0), Direction { x: 1, y: 0 });
    assert_eq!(axis(0.0, 1.0), Direction { x: -1, y: 0 });
    assert_eq!(axis(1.0, 0.0), Direction { x: 0, y: 1 });
    assert_eq!(axis(-1.0, 0.0), Direction { x: 0, y: -1 });
    let down = Direction { x: -1, y: 0 };
    assert_eq!(
        field::seat_axis(down, egui::vec2(1.0, 0.0)),
        Direction { x: 0, y: -1 }
    );
}

// ---------------------------------------------------------------------------
// The screen's contents.
// ---------------------------------------------------------------------------

/// Section 10.5, "Contents": the shop holds the packs that are not banned,
/// grouped by tier with the tier named by the group's heading, which
/// carries no price, since each item shows its own (Q152).
#[test]
fn section_10_5_the_shop_offers_the_packs_not_banned_by_tier() {
    let harness = started(|driver| driver.match_state.banned = vec![UnitKind::Dragoon]);
    for name in [
        "Chaff",
        "Skirmishers",
        "Scouts",
        "Sniper",
        "Strikers",
        "Bruisers",
        "Sentinels",
        "Rangers",
        "Berserkers",
        "Interceptors",
        "Artillery",
        "Shields",
    ] {
        assert!(harness.query_by_label(name).is_some(), "{name}");
    }
    assert!(harness.query_by_label("Dragoons").is_none());
    for heading in ["Shop", "Tier 1", "Tier 2", "Tier 3"] {
        assert!(harness.query_by_label(heading).is_some(), "{heading}");
    }
    assert!(harness.query_by_label_contains("gold each").is_none());
    let tiers: Vec<u32> = shop::SHOP_ORDER
        .iter()
        .map(|&kind| sim::data::pack(kind).tier)
        .collect();
    assert!(tiers.is_sorted(), "{tiers:?}");
}

/// Section 10.5, "Contents", and R8.22, R8.26: the top bar shows the
/// round, the timer, the gold after the plan, "Packs k / 3" and the army
/// value, which counts this round's packs.
#[test]
fn section_10_5_the_top_bar() {
    let harness = started(|_| {});
    for words in [
        "Round 3",
        "Build time",
        "0:41",
        "Gold",
        "600",
        "Packs",
        "0 / 3",
    ] {
        assert!(harness.query_by_label(words).is_some(), "{words}");
    }
    assert!(harness.query_by_label("Army value").is_some());
    assert!(harness.query_by_label("400").is_some(), "200 + 200");
    let harness = started(|driver| driver.place(UnitKind::Artillery, 100, 300, false));
    assert!(harness.query_by_label("300").is_some(), "gold 600 - 300");
    assert!(harness.query_by_label("1 / 3").is_some());
    assert!(harness.query_by_label("700").is_some(), "army 400 + 300");
}

/// Section 10.1, "Bars", 10.5 and 10.12, "The view" (Q145, Q146): the
/// arena view is everything between the top bar and the toolbar, each 40
/// points high, that the shop does not take, with a pack selected or not.
/// The toolbar runs the window's full width. The info box (UI16) floats in
/// the arena view's lower right corner while a pack is selected, 10 points
/// from its right edge and from the toolbar, 300 points wide, and never
/// changes the arena view; a click on it is the box's, not the field's.
#[test]
fn section_10_5_the_info_box_floats_in_the_lower_right_corner() {
    let mut harness = started(|_| {});
    let view = harness.state().out.arena_view;
    let full = harness.state().full;
    assert_eq!(view.y, full.top() + 40.0);
    assert_eq!(view.height, full.height() - 80.0);
    assert_eq!(view.x + view.width, full.right());
    let undo = harness.get_by_label("Undo").rect();
    assert!(undo.left() < full.left() + SHOP_POINTS, "{undo:?}");
    assert!(harness.query_by_label("Last round").is_none());
    assert!(box_covers(&harness).is_empty());
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert_eq!(harness.state().out.arena_view, view);
    let covers = box_covers(&harness);
    assert_eq!(covers.len(), 1);
    let placed = covers[0];
    assert_eq!(placed.width, 300.0);
    assert_eq!(placed.x + placed.width, view.x + view.width - 10.0);
    assert_eq!(placed.y + placed.height, view.y + view.height - 10.0);
    // As high as its contents: far less than the arena view.
    assert!(placed.height < 320.0, "{placed:?}");
    let heading = harness.get_by_label("Last round").rect();
    assert!(heading.left() > placed.x && heading.right() < placed.x + placed.width);
    assert!(heading.top() > placed.y && heading.bottom() < placed.y + placed.height);
    // A click on the box's own ground is the box's: the selection stays.
    let on_box = egui::pos2(placed.x + 150.0, placed.y + placed.height - 110.0);
    click_at(&mut harness, on_box, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert_eq!(harness.state().out.arena_view, view);
    key(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(selection(&harness).is_empty());
    assert_eq!(harness.state().out.arena_view, view);
    assert!(box_covers(&harness).is_empty());
    // With the box gone the same click is the field's: it takes focus.
    assert_ne!(focused_label(&harness).as_deref(), Some("Field"));
    click_at(&mut harness, on_box, PointerButton::Primary, false);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
}

/// Section 10.5, "Place and size": the box is as high as its contents, so
/// a kind with more stats and a second row of tiles has a higher box, and
/// each stands on the same line 10 points above the toolbar.
#[test]
fn section_10_5_the_info_box_is_as_high_as_its_contents() {
    let state = match_state();
    let plan = sim::RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        ..sim::RoundPlan::default()
    };
    let view = match_view(&state, &plan, BuildStage::Planning, false);
    let Place::Match(in_match) = &view.place else {
        panic!("a match");
    };
    let PhaseView::Build(phase) = &in_match.phase else {
        panic!("the build phase");
    };
    let build = Build::new(in_match, phase);
    let field = egui::Rect::from_min_max(egui::pos2(280.0, 40.0), egui::pos2(1900.0, 1000.0));
    let placed = |selection: Vec<PackId>| {
        let state = State {
            selection,
            ..State::default()
        };
        info_box::place(&state, &build, field)
    };
    assert_eq!(placed(Vec::new()), None);
    let strikers = placed(vec![STRIKERS]).expect("a box");
    assert_eq!(strikers.right(), 1890.0);
    assert_eq!(strikers.bottom(), 990.0);
    assert_eq!(strikers.width(), 300.0);
    // The opponent's Artillery: two more stats (minimum range, splash), so
    // one more row of them, and one tile where the Strikers have six; no
    // Sell, which only an own pack has.
    let artillery = placed(vec![id(1, 1)]).expect("a box");
    assert_eq!(artillery.height(), strikers.height() + 20.0 - 28.0);
    assert_eq!(artillery.bottom(), 990.0);
    // The opponent's Scouts own no tech: no "Techs", no tiles.
    let scouts = placed(vec![id(1, 3)]).expect("a box");
    assert!(scouts.height() < strikers.height() - 34.0 - 28.0);
}

/// R11.1 and section 10.5, "Focus and the field": the field is one stop
/// between the shop and the toolbar; disabled buttons are no stops. "The
/// screen opens with focus on the field (Q216)", so Tab goes on from
/// there, round to the Units icon of the top bar, the first stop (section
/// 10.15), and the shop, and Shift+Tab from the field reaches the shop.
#[test]
fn section_10_5_the_tab_order_is_shop_field_toolbar() {
    let mut harness = started(|_| {});
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    let stops = tab_cycle(&mut harness).expect("a full cycle");
    let labels: Vec<_> = stops.iter().map(|stop| stop.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Field", "Sell 1 / 1", "Grid", "Lock in", "Units", "Chaff"]
    );
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    key(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Chaff"));
}

/// Section 10.5, "Focus and the field" (UI16): while a pack is selected the
/// info box is one stop after the field and before the toolbar. Tab enters
/// it at Level up, Right and Left move between Level up and the tiles in
/// table order, stopping at the last (Q110), and Enter buys.
#[test]
fn section_10_5_the_info_box_is_one_stop_after_the_field() {
    let mut harness = started(|driver| driver.screen.selection = vec![STRIKERS]);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    let stops = tab_cycle(&mut harness).expect("a full cycle");
    let labels: Vec<_> = stops.iter().map(|stop| stop.label.as_str()).collect();
    // Level up is faded here (no experience) and names itself disabled;
    // Tab still lands on it.
    assert_eq!(labels[0], "Field");
    assert_eq!(
        &labels[labels.len() - 4..],
        ["Grid", "Lock in", "Units", "Chaff"]
    );
    key(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Sell 1 / 1"));
    key(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Level up · 200"));
    let mut walked = Vec::new();
    for _ in 0..8 {
        key(&mut harness, Modifiers::NONE, Key::ArrowRight);
        walked.push(focused_label(&harness).expect("a tile"));
    }
    assert_eq!(
        walked,
        [
            "Sell · 200",
            "Range II",
            "Armour I",
            "Hardened Frame I",
            "High-Caliber I",
            "Rapid Fire I",
            "Armour Pierce",
            "Armour Pierce",
        ]
    );
    key(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(focused_label(&harness).as_deref(), Some("Rapid Fire I"));
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::BuyTech {
            kind: UnitKind::Striker,
            tech: Tech::RapidFire,
        }]
    );
    // Tab leaves the box for the toolbar.
    key(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Undo"));
}

/// Section 10.1 (W2) and section 10.5 (Q216): "The screen opens with focus
/// on the field".
#[test]
fn q216_the_screen_opens_with_focus_on_the_field() {
    let harness = started(|_| {});
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
}

// ---------------------------------------------------------------------------
// Buying.
// ---------------------------------------------------------------------------

/// Section 10.5, "Buying": Enter on a shop item buys the pack at once. It
/// drops at the centre of the deploy zone, (500, 1,750), rotated for seat 0
/// of `duel` (A90), and becomes the selection, alone; focus stays on the
/// shop item. There is no placement ghost (Q136).
#[test]
fn section_10_5_enter_on_a_shop_item_buys_the_pack_at_once() {
    let mut harness = started(|_| {});
    to_the_shop(&mut harness);
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(edits(&harness), vec![buy(UnitKind::Chaff)]);
    let plan = harness.state().draft.plan().clone();
    assert_eq!(plan.packs.len(), 1);
    assert_eq!(
        (plan.packs[0].centre, plan.packs[0].rotated),
        (point(500, 1_750), true)
    );
    assert_eq!(PackId(plan.packs[0].first_unit_id.0), FIRST_NEW);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert_eq!(focused_label(&harness).as_deref(), Some("Chaff"));
}

/// Section 10.5, "Controls": a click on a shop item buys the pack too, and
/// the new pack is the selection.
#[test]
fn section_10_5_a_click_on_a_shop_item_buys_the_pack() {
    let mut harness = started(|_| {});
    let item = harness.get_by_label("Bruisers").rect().center();
    click_at(&mut harness, item, PointerButton::Primary, false);
    harness.run_ok();
    assert_eq!(edits(&harness), vec![buy(UnitKind::Bruiser)]);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    // Rotated Bruisers are 30 x 67.5 and the centre of the zone is free.
    let bought = harness.state().draft.plan().packs[0];
    assert_eq!((bought.centre, bought.rotated), (point(500, 1_750), true));
}

/// R11.8 (b) with sections 10.1 and 10.5: inside the shop Up and Down
/// reach every item in the shop's order, a faded one included, and stop at
/// the first and the last.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_shop_item() {
    let mut harness = started(|_| {});
    to_the_shop(&mut harness);
    let expected: Vec<&str> = shop::SHOP_ORDER
        .iter()
        .map(|&kind| pack_name(kind))
        .collect();
    assert_eq!(
        arrow_walk_down(&mut harness).expect("a sound group"),
        expected
    );
}

/// Section 10.5, "Buying": focus stays on the shop item, so several packs
/// are bought in a row; each drops at the free spot nearest the centre of
/// the zone and is the selection in turn. After 3 the item cannot be
/// bought (R8.25).
#[test]
fn section_10_5_packs_are_bought_in_a_row_from_the_shop() {
    let mut harness = started(|_| {});
    to_the_shop(&mut harness);
    for _ in 0..3 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Sniper"));
    let mut selected = Vec::new();
    for _ in 0..4 {
        key(&mut harness, Modifiers::NONE, Key::Enter);
        selected.push(selection(&harness));
    }
    assert_eq!(edits(&harness), vec![buy(UnitKind::Sniper); 3]);
    // Snipers are 20 x 20 and keep the margin of 20 (Q322): the centre,
    // then 40 from it with the smaller y, then 40 from it with the smaller x.
    let centres: Vec<Vec2> = harness
        .state()
        .draft
        .plan()
        .packs
        .iter()
        .map(|pack| pack.centre)
        .collect();
    assert_eq!(
        centres,
        vec![point(500, 1_750), point(500, 1_710), point(460, 1_750)]
    );
    let third = PackId(FIRST_NEW.0 + 2);
    assert_eq!(
        selected,
        vec![
            vec![FIRST_NEW],
            vec![PackId(FIRST_NEW.0 + 1)],
            vec![third],
            vec![third]
        ]
    );
    assert_eq!(focused_label(&harness).as_deref(), Some("Sniper"));
    // "Sniper" is also the panel's heading now; every item is disabled.
    assert!(harness.get_by_label("Chaff").accesskit_node().is_disabled());
}

/// Section 10.5, the toolbar: Undo, Grid, Rotate and Sell each carry their
/// key in the tooltip, as bound at that moment; an action with no key shows
/// "unbound" there (Q125).
#[test]
fn section_10_5_the_toolbar_tooltips_name_the_keys() {
    let defaults = Bindings::defaults();
    let tip = |name, action| toolbar::tooltip_text(name, &defaults, action);
    assert_eq!(tip(&texts::UNDO, Action::BuildUndo), "Undo (Ctrl+Z)");
    assert_eq!(tip(&texts::GRID, Action::BuildToggleGrid), "Grid (G)");
    assert_eq!(tip(&texts::ROTATE, Action::BuildRotate), "Rotate (R)");
    assert_eq!(tip(&texts::REFUND, Action::BuildRefund), "Refund (Z)");
    assert_eq!(
        tip(&texts::LOCK_IN, Action::BuildLockIn),
        "Lock in (Ctrl+Enter)"
    );
    let mut unbound = Bindings::defaults();
    unbound.slots[Action::BuildRotate as usize] = [None, None];
    assert_eq!(
        toolbar::tooltip_text(&texts::ROTATE, &unbound, Action::BuildRotate),
        "Rotate (unbound)"
    );
}

/// Section 10.5, "Controls": Escape clears the selection, or else is left
/// for the escape menu. A pack just bought is the selection, so Escape
/// clears that and takes nothing back.
#[test]
fn section_10_5_escape_clears_the_selection_then_opens_the_menu() {
    let mut harness = started(|_| {});
    to_the_shop(&mut harness);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    escape(&mut harness);
    assert!(!harness.state().escape_left);
    assert!(selection(&harness).is_empty());
    assert_eq!(harness.state().draft.plan().packs.len(), 1);
    assert_eq!(edits(&harness), vec![buy(UnitKind::Chaff)]);
    escape(&mut harness);
    assert!(harness.state().escape_left);
}

/// One press of Escape in a frame of its own, the key's release in the
/// next.
fn escape(harness: &mut Harness<'_, Driver>) {
    harness.key_down(Key::Escape);
    harness.step();
    let left = harness.state().escape_left;
    harness.key_up(Key::Escape);
    harness.run_ok();
    harness.state_mut().escape_left = left;
}

/// Section 10.5, "Buying": the pack bought is the selection, so
/// `build.rotate` turns it "as usual" and `build.undo` takes the rotation
/// and then the buy back.
#[test]
fn section_10_5_a_bought_pack_is_rotated_and_undone_from_where_it_dropped() {
    let mut harness = started(|_| {});
    to_the_shop(&mut harness);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    act(&mut harness, &[Action::BuildRotate]);
    assert_eq!(
        edits(&harness),
        vec![
            buy(UnitKind::Chaff),
            DraftEdit::Rotate {
                packs: vec![FIRST_NEW]
            }
        ]
    );
    let turned = harness.state().draft.plan().packs[0];
    assert_eq!((turned.centre, turned.rotated), (point(500, 1_750), false));
    act(&mut harness, &[Action::BuildUndo]);
    assert!(harness.state().draft.plan().packs[0].rotated);
    act(&mut harness, &[Action::BuildUndo]);
    assert!(harness.state().draft.plan().packs.is_empty());
    assert!(selection(&harness).is_empty());
    assert!(harness.get_by_label("Undo").accesskit_node().is_disabled());
}

/// Section 10.5, "Buying" and A93: the pack bought is "ready to be dragged
/// from there". Over another pack the drag is invalid and releasing it
/// moves nothing; on a free spot it moves the pack, by whole units.
#[test]
fn a93_a_bought_pack_is_dragged_from_where_it_dropped() {
    let mut harness = started(|_| {});
    to_the_shop(&mut harness);
    choose(&mut harness, UnitKind::Striker);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    let dropped = on_screen(&harness, 500.0, 1750.0);
    let over_strikers = on_screen(&harness, 300.0, 600.0);
    drag(&mut harness, dropped, over_strikers, Modifiers::NONE);
    harness.run_ok();
    let preview = harness.state().out.world.drag.clone().expect("a preview");
    assert_eq!(preview.packs, vec![FIRST_NEW]);
    assert!(!preview.valid);
    drop_at(&mut harness, over_strikers, Modifiers::NONE);
    assert_eq!(edits(&harness), vec![buy(UnitKind::Striker)]);

    let dropped = on_screen(&harness, 500.0, 1750.0);
    let free = on_screen(&harness, 120.4, 1720.3);
    drag(&mut harness, dropped, free, Modifiers::NONE);
    harness.run_ok();
    drop_at(&mut harness, free, Modifiers::NONE);
    assert_eq!(
        edits(&harness),
        vec![
            buy(UnitKind::Striker),
            DraftEdit::Move {
                packs: vec![FIRST_NEW],
                delta: point(-380, -30),
            }
        ]
    );
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(120, 1_720)
    );
}

/// Section 10.5, "Grid": the toggle lasts across frames and shows on the
/// button. That a drag snaps to multiples of 10 while the grid is shown is
/// tested with the drag, below.
#[test]
fn section_10_5_the_grid_toggle_lasts_and_shows_on_the_button() {
    let mut harness = started(|_| {});
    act(&mut harness, &[Action::BuildToggleGrid]);
    assert!(harness.state().out.world.grid);
    harness.run_ok();
    assert!(harness.state().out.world.grid);
    let grid = harness.get_by_label("Grid");
    assert_eq!(
        grid.accesskit_node().data().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    act(&mut harness, &[Action::BuildToggleGrid]);
    assert!(!harness.state().out.world.grid);
    assert_eq!(
        harness
            .get_by_label("Grid")
            .accesskit_node()
            .data()
            .toggled(),
        Some(egui::accesskit::Toggled::False)
    );
}

/// Section 10.5, "Cannot buy" (Q129): with too little gold a shop item is
/// only faded (disabled for assistive technology), with no reason on it.
/// The arrow keys still reach it; trying to buy it, with Enter or a click,
/// buys nothing, keeps focus on it and shows the reason in place of the
/// hint line for 5 seconds. After 3 packs every item is faded, and the
/// reason names the limit; the next edit ends the notice.
#[test]
fn section_10_5_a_shop_item_that_cannot_be_bought() {
    let mut harness = started(|driver| driver.match_state.players[0].gold = 150);
    to_the_shop(&mut harness);
    let strikers = harness.get_by_label("Strikers");
    assert!(strikers.accesskit_node().is_disabled());
    assert!(!harness.get_by_label("Chaff").accesskit_node().is_disabled());
    assert!(harness.query_by_label_contains("Not enough gold").is_none());
    for _ in 0..4 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Strikers"));
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(edits(&harness).is_empty());
    assert!(harness.state().draft.plan().packs.is_empty());
    assert_eq!(focused_label(&harness).as_deref(), Some("Strikers"));
    assert!(harness.query_by_label_contains("Not enough gold").is_some());
    assert!(harness.query_by_label_contains("Wheel: zoom").is_none());
    // The notice is timed; then the hint line is back.
    harness.state_mut().fixture.now_ms += NOTICE_MS;
    harness.run_ok();
    assert!(harness.query_by_label_contains("Not enough gold").is_none());
    assert!(harness.query_by_label_contains("Wheel: zoom").is_some());

    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 1000;
        driver.place(UnitKind::Chaff, 100, 200, false);
        driver.place(UnitKind::Chaff, 100, 400, false);
        driver.place(UnitKind::Chaff, 100, 1400, false);
    });
    assert!(harness.get_by_label("Chaff").accesskit_node().is_disabled());
    let item = harness.get_by_label("Chaff").rect().center();
    click_at(&mut harness, item, PointerButton::Primary, false);
    assert!(edits(&harness).is_empty());
    assert!(
        harness
            .query_by_label_contains("3 packs already bought this round")
            .is_some()
    );
    // "or until the next edit".
    act(&mut harness, &[Action::BuildUndo]);
    assert_eq!(edits(&harness), vec![DraftEdit::Undo]);
    assert!(harness.query_by_label_contains("already bought").is_none());
}

/// Section 10.5, "Cannot buy", and R8.25 (Q147): an item whose pack has no
/// room in the deploy zone is faded too, and says "No room in the deploy
/// zone" when the player tries to buy it. Kestrel's zone, 1,000 x 3,500, is
/// tiled by hand with Strikers (70 x 20), 13 across and 175 down, then
/// Snipers (20 x 20), 3 across and 175 down: the strip left, x 970 to
/// 1,000, is 30 wide. Rotated Chaff are 35 wide and have no
/// room; a Sniper, 20 wide, has, and is bought.
#[test]
fn r8_25_a_pack_with_no_room_is_faded_and_says_so() {
    let mut harness = started(|driver| {
        let kestrel = &mut driver.match_state.players[0];
        kestrel.packs.clear();
        for row in 0..175 {
            for column in 0..13 {
                let counter = 1 + 3 * (13 * row + column);
                kestrel.packs.push(placed(
                    UnitKind::Striker,
                    0,
                    u32::try_from(counter).expect("a counter"),
                    point(35 + 70 * column, 10 + 20 * row),
                    1,
                ));
            }
        }
        for row in 0..175 {
            for column in 0..3 {
                let counter = 6_826 + 3 * row + column;
                kestrel.packs.push(placed(
                    UnitKind::Sniper,
                    0,
                    u32::try_from(counter).expect("a counter"),
                    point(920 + 20 * column, 10 + 20 * row),
                    1,
                ));
            }
        }
        kestrel.next_unit_counter = 7_351;
        driver.match_state.pack_totals.clear();
    });
    assert!(harness.get_by_label("Chaff").accesskit_node().is_disabled());
    assert!(
        !harness
            .get_by_label("Sniper")
            .accesskit_node()
            .is_disabled()
    );
    assert!(harness.query_by_label_contains("No room").is_none());
    let item = harness.get_by_label("Chaff").rect().center();
    click_at(&mut harness, item, PointerButton::Primary, false);
    assert!(edits(&harness).is_empty());
    assert!(
        harness
            .query_by_label_contains("No room in the deploy zone")
            .is_some()
    );
    let item = harness.get_by_label("Sniper").rect().center();
    click_at(&mut harness, item, PointerButton::Primary, false);
    assert_eq!(edits(&harness), vec![buy(UnitKind::Sniper)]);
    assert!(harness.query_by_label_contains("No room").is_none());
    assert_eq!(selection(&harness), vec![PackId(7_351)]);
}

/// Section 10.1, "Disabled controls", and section 10.5 (Q129): a shop item
/// or tech card that cannot be bought is drawn at the theme's disabled
/// opacity, 50%, exactly once. egui's own disabled state cannot be used for
/// it, because a disabled widget senses no click and it must still take one
/// to say why; so it fades itself, and inside a Ui that egui has already
/// disabled (and faded) it does not fade again.
#[test]
fn section_10_1_a_faded_item_is_faded_once() {
    let mut harness = Harness::builder()
        .with_context_setup(crate::base::theme::apply)
        .build_ui(|ui| {
            let rect = ui.max_rect();
            assert_eq!(ui.visuals().disabled_alpha(), 0.5);
            assert_eq!(
                crate::base::pieces::faded_painter(ui, rect, false).opacity(),
                1.0
            );
            assert_eq!(
                crate::base::pieces::faded_painter(ui, rect, true).opacity(),
                0.5
            );
            ui.add_enabled_ui(false, |ui| {
                assert_eq!(
                    crate::base::pieces::faded_painter(ui, rect, true).opacity(),
                    0.5
                );
                assert_eq!(
                    crate::base::pieces::faded_painter(ui, rect, false).opacity(),
                    0.5
                );
            });
        });
    harness.run();
}

// ---------------------------------------------------------------------------
// Selecting, moving, rotating, selling, undoing, locking in.
// ---------------------------------------------------------------------------

/// Section 10.5, "Select one pack": `build.next_pack` and
/// `build.previous_pack` step through the local player's packs in purchase
/// order, then the other players' by slot and purchase order; with Shift
/// they extend the selection (UN16).
#[test]
fn section_10_5_next_and_previous_pack() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 200, false));
    let halcyon_artillery = id(1, 1);
    let halcyon_scouts = id(1, 3);
    let mut seen = Vec::new();
    for _ in 0..6 {
        act(&mut harness, &[Action::BuildNextPack]);
        seen.extend(selection(&harness));
    }
    assert_eq!(
        seen,
        [
            STRIKERS,
            RANGERS,
            FIRST_NEW,
            halcyon_artillery,
            halcyon_scouts,
            STRIKERS
        ]
    );
    act(&mut harness, &[Action::BuildPreviousPack]);
    assert_eq!(selection(&harness), vec![halcyon_scouts]);
    harness.event(Event::ModifiersChanged(Modifiers::SHIFT));
    act(&mut harness, &[Action::BuildNextPack]);
    harness.event(Event::ModifiersChanged(Modifiers::NONE));
    harness.run_ok();
    assert_eq!(selection(&harness), vec![halcyon_scouts, STRIKERS]);
}

/// Section 10.5, "Move" and "Focus and the field", and section 12.10
/// (Q148, Q132): with the setting "Arrow keys move packs" on and the field
/// focused, the arrow keys move the selection by 10, and by 1 with Shift,
/// along the world axis nearest the screen direction pressed (for seat 0 of
/// `duel` up the screen is +x and its right is +y); only the local
/// player's own packs of this round move, and another selected pack is
/// left alone. The camera does not pan meanwhile.
#[test]
fn section_10_5_with_the_setting_the_arrow_keys_move_the_selected_packs() {
    let mut harness = started(|driver| {
        driver.fixture.settings.controls.arrows_move_packs = true;
        driver.place(UnitKind::Chaff, 100, 200, false);
    });
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    act(
        &mut harness,
        &[Action::BuildNextPack, Action::BuildNextPack],
    );
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    harness.event(Event::ModifiersChanged(Modifiers::SHIFT));
    act(&mut harness, &[Action::BuildNextPack]);
    harness.event(Event::ModifiersChanged(Modifiers::NONE));
    harness.run_ok();
    assert_eq!(selection(&harness), vec![FIRST_NEW, id(1, 1)]);
    key(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::Move {
            packs: vec![FIRST_NEW],
            delta: point(10, 0),
        })
    );
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(110, 200)
    );
    key(&mut harness, Modifiers::SHIFT, Key::ArrowRight);
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::Move {
            packs: vec![FIRST_NEW],
            delta: point(0, 1),
        })
    );
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(110, 201)
    );
    harness.key_down(Key::ArrowDown);
    harness.step();
    assert!(!harness.state().out.camera.pan_down);
    // Section 12.10 (Q153): the field holds the arrow keys while they move
    // packs, so the base tells `game` not to pan by them.
    let taken = crate::base::focus::keys_taken(&harness.ctx, None);
    assert!(
        taken.iter().any(|chord| chord.key == "ArrowDown"),
        "{taken:?}"
    );
    harness.key_up(Key::ArrowDown);
    harness.run_ok();
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(100, 201)
    );
    assert_eq!(selection(&harness), vec![FIRST_NEW, id(1, 1)]);
}

/// Whether the field asks for a pan of its own or holds an arrow key this
/// frame: it does neither while the arrow keys act through their bindings.
fn field_uses_the_arrows(harness: &Harness<'_, Driver>) -> bool {
    let camera = harness.state().out.camera;
    let pans = camera.pan_up || camera.pan_down || camera.pan_left || camera.pan_right;
    pans || !crate::base::focus::keys_taken(&harness.ctx, None).is_empty()
}

/// Section 10.5, "Focus and the field" (Q222): "The field does not use the
/// arrow keys itself: while it has focus the camera pans only through the
/// bindings of the pan actions". With the setting off, as by default, the
/// field asks for no pan of its own and holds no arrow key, pressed or
/// held, so `game` does with them what they are bound to; also while a
/// pack of this round is selected, and they never move a pack, with or
/// without Shift (Q148).
#[test]
fn q222_the_arrow_keys_pan_only_through_their_bindings_also_with_packs_selected() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 200, false));
    assert!(!harness.state().fixture.settings.controls.arrows_move_packs);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    for _ in 0..3 {
        act(&mut harness, &[Action::BuildNextPack]);
    }
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    harness.key_down(Key::ArrowRight);
    harness.step();
    assert!(!field_uses_the_arrows(&harness), "the press");
    harness.step();
    assert!(!field_uses_the_arrows(&harness), "held");
    harness.key_up(Key::ArrowRight);
    harness.step();
    harness.step();
    key(&mut harness, Modifiers::NONE, Key::ArrowUp);
    key(&mut harness, Modifiers::SHIFT, Key::ArrowLeft);
    assert!(edits(&harness).is_empty());
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(100, 200)
    );
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
}

/// Section 10.5, "Focus and the field" (Q131, Q222): with the setting on,
/// "while no selected pack can be moved they act through their bindings":
/// a pack from an earlier round is selected (R8.27), and the field neither
/// pans nor holds the keys.
#[test]
fn q131_with_nothing_movable_selected_the_arrow_keys_pan_through_their_bindings() {
    let mut harness = started(|driver| driver.fixture.settings.controls.arrows_move_packs = true);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    harness.key_down(Key::ArrowUp);
    harness.step();
    assert!(!field_uses_the_arrows(&harness), "the press");
    harness.step();
    assert!(!field_uses_the_arrows(&harness), "held");
    harness.key_up(Key::ArrowUp);
    harness.run_ok();
    assert!(edits(&harness).is_empty());
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
}

/// Section 12.10 (Q148, Q222): with the setting on, "the arrow keys in the
/// field of the Build screen move the selected packs by 10 instead,
/// whatever they are bound to": with the pan actions' second slots emptied
/// they still move the pack, and the field holds them.
#[test]
fn q222_with_the_setting_the_arrow_keys_move_packs_whatever_they_are_bound_to() {
    let mut harness = started(|driver| {
        driver.fixture.settings.controls.arrows_move_packs = true;
        for action in [
            Action::CameraPanUp,
            Action::CameraPanDown,
            Action::CameraPanLeft,
            Action::CameraPanRight,
        ] {
            driver
                .fixture
                .settings
                .controls
                .bindings
                .set(action, 1, None, false)
                .expect("a slot can be emptied");
        }
        driver.place(UnitKind::Chaff, 100, 200, false);
    });
    for _ in 0..3 {
        act(&mut harness, &[Action::BuildNextPack]);
    }
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    harness.key_down(Key::ArrowUp);
    harness.step();
    assert!(
        crate::base::focus::keys_taken(&harness.ctx, None)
            .iter()
            .any(|chord| chord.key == "ArrowUp")
    );
    harness.key_up(Key::ArrowUp);
    harness.run_ok();
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(110, 200)
    );
}

/// R8.25 and section 10.5: a move that would make the plan invalid is not
/// applied. With the setting "Arrow keys move packs" on, the Chaff at the
/// zone's edge cannot move further out.
#[test]
fn r8_25_a_move_out_of_the_zone_is_not_sent() {
    let mut harness = started(|driver| {
        driver.fixture.settings.controls.arrows_move_packs = true;
        driver.place(UnitKind::Chaff, 963, 200, false);
    });
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    act(&mut harness, &[Action::BuildPreviousPack]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    let before = edits(&harness).len();
    key(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(edits(&harness).len(), before);
}

/// Section 10.5, "Controls": every edit asked for in one frame is carried
/// out, in the order asked (Q133).
#[test]
fn q133_every_edit_asked_in_one_frame_is_sent_in_order() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    for _ in 0..3 {
        act(&mut harness, &[Action::BuildPreviousPack]);
    }
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    act(
        &mut harness,
        &[
            Action::BuildRotate,
            Action::BuildRotate,
            Action::BuildRotate,
            Action::BuildRefund,
        ],
    );
    let rotate = DraftEdit::Rotate {
        packs: vec![FIRST_NEW],
    };
    assert_eq!(
        edits(&harness),
        vec![
            rotate.clone(),
            rotate.clone(),
            rotate,
            DraftEdit::Refund {
                packs: vec![FIRST_NEW]
            }
        ]
    );
    assert!(harness.state().draft.plan().packs.is_empty());
}

/// Section 10.5: `build.rotate` and `build.refund` act on each selected own
/// pack of this round, and `build.undo` reverts the last step.
#[test]
fn section_10_5_rotate_sell_and_undo_by_key() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    act(&mut harness, &[Action::BuildPreviousPack]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    act(&mut harness, &[Action::BuildRotate]);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Rotate {
            packs: vec![FIRST_NEW]
        }]
    );
    act(&mut harness, &[Action::BuildUndo]);
    assert_eq!(edits(&harness).last(), Some(&DraftEdit::Undo));
    assert!(!harness.state().draft.plan().packs[0].rotated);
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(
        edits(&harness).last(),
        Some(&DraftEdit::Refund {
            packs: vec![FIRST_NEW]
        })
    );
    assert!(harness.state().draft.plan().packs.is_empty());
    assert!(selection(&harness).is_empty());
}

/// R8.27 and section 10.5, "Selection" (Q130, Q150): a pack from an
/// earlier round can be selected and inspected, but not moved, rotated or
/// sold: rotate, sell and a drag send nothing for it, and Rotate and Sell
/// are disabled. Buying a tech from its info box is checked with the box
/// below.
#[test]
fn r8_27_earlier_packs_are_locked() {
    let mut harness = started(|_| {});
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert!(harness.query_by_label("Last round").is_some());
    for name in ["Rotate", "Refund"] {
        assert!(
            harness.get_by_label(name).accesskit_node().is_disabled(),
            "{name}"
        );
    }
    act(&mut harness, &[Action::BuildRotate]);
    act(&mut harness, &[Action::BuildRefund]);
    act(&mut harness, &[Action::BuildUndo]);
    assert!(edits(&harness).is_empty());
    let from = on_screen(&harness, 300.0, 600.0);
    let to = on_screen(&harness, 300.0, 700.0);
    drag(&mut harness, from, to, Modifiers::NONE);
    harness.run_ok();
    assert!(harness.state().out.world.drag.is_none());
    drop_at(&mut harness, to, Modifiers::NONE);
    assert!(edits(&harness).is_empty());
}

/// Section 10.5 and R8.25 (Q151): "Selling the last pack of a kind keeps
/// the kind's techs, those bought this round included": the sale is sent,
/// nothing is said, and Undo brings the pack back (Q143).
#[test]
fn q151_selling_the_last_pack_of_a_kind_keeps_its_tech() {
    let mut harness = started(|driver| {
        driver.place(UnitKind::Bruiser, 100, 300, false);
        driver.edit(DraftEdit::BuyTech {
            kind: UnitKind::Bruiser,
            tech: Tech::Cleave,
        });
    });
    act(&mut harness, &[Action::BuildPreviousPack]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(!harness.get_by_label("Sell").accesskit_node().is_disabled());
    let before = harness.state().draft.plan().clone();
    act(&mut harness, &[Action::BuildRefund]);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Refund {
            packs: vec![FIRST_NEW]
        }]
    );
    let plan = harness.state().draft.plan().clone();
    assert!(plan.packs.is_empty());
    assert_eq!(plan.techs, before.techs);
    assert_eq!(plan.techs.len(), 1);
    assert!(harness.query_by_label_contains("needs this pack").is_none());
    act(&mut harness, &[Action::BuildUndo]);
    assert_eq!(harness.state().draft.plan(), &before);
}

/// R8.28 and section 10.5, "Locked in" (Q130, A192): `build.lock_in` locks
/// in; then no control edits the plan: the toolbar's Undo, Rotate and
/// Sell, the shop's items and the info box's tiles and Level up name
/// themselves as controls that cannot be used, Lock in reads "Locked in"
/// and is disabled, and no edit is sent. Selecting packs, by click and by
/// `build.next_pack`, reading the info box and the grid still work, and
/// the keys of the actions that edit do nothing and show nothing. What a
/// try at one of the controls shows is in `tests_locked.rs`.
#[test]
fn section_10_5_locked_in_no_control_edits() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    act(&mut harness, &[Action::BuildLockIn]);
    assert_eq!(harness.state().commands, vec![Command::LockIn]);
    harness.run_ok();
    assert!(harness.query_by_label("Lock in").is_none());
    for name in [
        "Undo",
        "Rotate",
        "Refund",
        "Sell 1 / 1",
        "Locked in",
        "Chaff",
    ] {
        assert!(
            harness.get_by_label(name).accesskit_node().is_disabled(),
            "{name}"
        );
    }
    assert!(!harness.get_by_label("Grid").accesskit_node().is_disabled());
    let item = harness.get_by_label("Strikers").rect().center();
    click_at(&mut harness, item, PointerButton::Primary, false);
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert!(harness.query_by_label("Techs").is_some());
    // Range, owned once, still has a level to buy (R8.1), and its tile
    // cannot be used, as every tile that could buy a level.
    for tile in [
        "Range II",
        "Armour I",
        "Armour Pierce",
        "Level up · 200",
        "Sell · 200",
    ] {
        assert!(
            harness.get_by_label(tile).accesskit_node().is_disabled(),
            "{tile}"
        );
    }
    let artillery = on_screen(&harness, 700.0, 500.0);
    click_at(&mut harness, artillery, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![id(1, 1)]);
    act(&mut harness, &[Action::BuildPreviousPack]);
    // The click on the shop's item said "Locked in"; the keys say nothing.
    harness.state_mut().fixture.now_ms += NOTICE_MS;
    harness.run_ok();
    act(
        &mut harness,
        &[
            Action::BuildRotate,
            Action::BuildRefund,
            Action::BuildSellPack,
            Action::BuildUndo,
            Action::BuildLockIn,
        ],
    );
    assert_eq!(harness.state().commands, vec![Command::LockIn]);
    assert_eq!(harness.state().screen.notice, None);
    // Section 12.10 (A192): `build.toggle_grid` stays active.
    assert!(!harness.state().out.world.grid);
    act(&mut harness, &[Action::BuildToggleGrid]);
    assert!(harness.state().out.world.grid);
}

/// Section 10.5, "Waiting for plans (the Reveal state)": as "Locked in".
#[test]
fn section_10_5_waiting_for_plans_is_as_locked_in() {
    let mut harness = started(|driver| driver.stage = BuildStage::WaitingForPlans);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    let item = harness.get_by_label("Chaff").rect().center();
    click_at(&mut harness, item, PointerButton::Primary, false);
    assert!(edits(&harness).is_empty());
    assert!(shows_warning(&harness, "Locked in"));
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    act(
        &mut harness,
        &[Action::BuildLockIn, Action::BuildToggleGrid],
    );
    assert!(harness.state().commands.is_empty());
    assert!(harness.state().out.world.grid);
    assert!(harness.query_by_label("Lock in").is_none());
    assert!(
        harness
            .get_by_role_and_label(egui::accesskit::Role::Button, "Locked in")
            .accesskit_node()
            .is_disabled()
    );
}

/// Section 10.5, the toolbar: each button does what its key does; Lock in
/// is a button.
#[test]
fn section_10_5_the_toolbar_buttons() {
    let mut harness = started(|driver| driver.edit(buy(UnitKind::Chaff)));
    harness.get_by_label("Undo").click();
    harness.run_ok();
    assert_eq!(edits(&harness), vec![DraftEdit::Undo]);
    assert!(harness.state().draft.plan().packs.is_empty());
    harness.get_by_label("Grid").click();
    harness.run_ok();
    assert!(harness.state().out.world.grid);
    harness.get_by_label("Lock in").click();
    harness.run_ok();
    assert_eq!(harness.state().commands.last(), Some(&Command::LockIn));
}

// ---------------------------------------------------------------------------
// The mouse.
// ---------------------------------------------------------------------------

/// Section 10.5, "Selection": a click selects any pack on the field,
/// another player's included; Shift adds; a click on empty ground clears.
#[test]
fn section_10_5_clicks_select_and_clear() {
    let mut harness = started(|_| {});
    let strikers = on_screen(&harness, 300.0, 600.0);
    click_at(&mut harness, strikers, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    // The panel floats, so the ground did not move under it (Q146).
    let artillery = on_screen(&harness, 700.0, 500.0);
    click_at(&mut harness, artillery, PointerButton::Primary, true);
    assert_eq!(selection(&harness), vec![STRIKERS, id(1, 1)]);
    // Empty ground clear of the panel, which floats over the arena's right
    // edge while packs are selected.
    let empty = on_screen(&harness, 200.0, 1200.0);
    click_at(&mut harness, empty, PointerButton::Primary, false);
    assert!(selection(&harness).is_empty());
}

/// UN16, section 10.5 "Select several": a box dragged over the field
/// selects every own pack of this round whose centre is inside it, and
/// Shift adds to the selection.
#[test]
fn un16_a_drag_box_selects_own_packs_of_this_round() {
    let mut harness = started(|driver| {
        driver.place(UnitKind::Chaff, 100, 300, false);
        driver.place(UnitKind::Chaff, 100, 700, false);
        driver.place(UnitKind::Chaff, 100, 1200, false);
    });
    act(&mut harness, &[Action::BuildNextPack]);
    // A box around the first two new packs and Kestrel's Strikers, from
    // empty ground.
    let from = on_screen(&harness, 30.0, 250.0);
    let to = on_screen(&harness, 400.0, 800.0);
    drag(&mut harness, from, to, Modifiers::NONE);
    harness.run_ok();
    drop_at(&mut harness, to, Modifiers::NONE);
    assert_eq!(
        selection(&harness),
        vec![FIRST_NEW, PackId(FIRST_NEW.0 + 18)]
    );
    // The box grabbed them (A123); Escape puts them back and keeps the
    // selection, so the next box starts a selection box, not a placing.
    assert!(harness.state().out.world.drag.is_some());
    escape(&mut harness);
    assert!(harness.state().out.world.drag.is_none());
    // Clear of the panel, which floats over the arena's right edge while
    // packs are selected (Q146).
    let from = on_screen(&harness, 30.0, 1150.0);
    let to = on_screen(&harness, 200.0, 1250.0);
    drag(&mut harness, from, to, Modifiers::SHIFT);
    drop_at(&mut harness, to, Modifiers::SHIFT);
    assert_eq!(
        selection(&harness),
        vec![
            FIRST_NEW,
            PackId(FIRST_NEW.0 + 18),
            PackId(FIRST_NEW.0 + 36)
        ]
    );
}

/// Section 10.5, "Move": dragging a pack of this round selects it and moves
/// it; the drag is shown as a preview and sent as one move when the button
/// is released. With the grid shown the offset is a multiple of 10.
#[test]
fn section_10_5_dragging_a_pack_moves_it_in_one_step() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    act(&mut harness, &[Action::BuildToggleGrid]);
    let from = on_screen(&harness, 100.0, 300.0);
    let to = on_screen(&harness, 133.0, 318.0);
    drag(&mut harness, from, to, Modifiers::NONE);
    harness.run_ok();
    let preview = harness.state().out.world.drag.clone().expect("a preview");
    assert_eq!(preview.packs, vec![FIRST_NEW]);
    assert_eq!(preview.delta, point(30, 20));
    assert!(preview.valid);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(edits(&harness).is_empty());
    drop_at(&mut harness, to, Modifiers::NONE);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Move {
            packs: vec![FIRST_NEW],
            delta: point(30, 20),
        }]
    );
    assert!(harness.state().out.world.drag.is_none());
}

/// Section 10.5: while a drag is over a spot where the move would be
/// refused, the preview says so, and releasing there sends nothing.
#[test]
fn section_10_5_a_drag_onto_another_pack_is_not_applied() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let from = on_screen(&harness, 100.0, 300.0);
    let to = on_screen(&harness, 300.0, 600.0);
    drag(&mut harness, from, to, Modifiers::NONE);
    harness.run_ok();
    let preview = harness.state().out.world.drag.clone().expect("a preview");
    assert!(!preview.valid);
    drop_at(&mut harness, to, Modifiers::NONE);
    assert!(edits(&harness).is_empty());
}

/// Section 10.5, "Focus and the field" (Q222): with nothing placed or
/// selected, too, the field asks for no pan of its own and holds no arrow
/// key: the camera pans through the bindings of the pan actions.
#[test]
fn q222_with_nothing_to_move_the_arrow_keys_pan_through_their_bindings() {
    let mut harness = started(|_| {});
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
    harness.key_down(Key::ArrowUp);
    harness.step();
    assert!(!field_uses_the_arrows(&harness), "the press");
    harness.step();
    assert!(!field_uses_the_arrows(&harness), "held");
    harness.key_up(Key::ArrowUp);
    harness.step();
    harness.step();
    assert_eq!(focused_label(&harness).as_deref(), Some("Field"));
}

// ---------------------------------------------------------------------------
// The info box (section 10.5; UI16).
// ---------------------------------------------------------------------------

/// Whether the tile's card is showing.
fn card_shown(harness: &Harness<'_, Driver>) -> bool {
    let card = egui::Id::unique("build_info_box_tech_card");
    harness.ctx.memory(|memory| {
        memory
            .areas()
            .visible_last_frame(&egui::LayerId::new(egui::Order::Tooltip, card))
    })
}

/// A tile of the box, or Level up, by its name: the control, not the
/// heading of the card a tile opens, which reads the same.
fn tile<'h>(harness: &'h Harness<'_, Driver>, name: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(egui::accesskit::Role::Button, name)
}

/// The texts painted wholly inside `rect`.
fn painted_in(harness: &Harness<'_, Driver>, rect: egui::Rect) -> Vec<String> {
    painted_texts(harness)
        .into_iter()
        .filter(|text| rect.expand(1.0).contains_rect(text.rect))
        .map(|text| text.words)
        .collect()
}

/// Section 10.5, "Contents, top to bottom", and UN15: an own pack's box
/// shows the kind's name, the unit count as "x3", the round as "· R1" and
/// "Lv 1"; "XP a / b" against the threshold (a tier 2 pack at level 1:
/// 1,440) with Level up at the pack's cost; its stats, each under an icon
/// that carries the stat's name, with a changed stat's base value beside it
/// (range 200, base 160, from Range); Damage and Kills last round and whole
/// match, without damage soaked; and a tile per tech of the kind (section
/// 12.3). The Strikers are from round 1, so locked, and techs for their
/// kind are still bought from their box (R8.27; Q130).
#[test]
fn un15_the_info_box_of_an_own_pack() {
    let mut harness = started(|_| {});
    act(&mut harness, &[Action::BuildNextPack]);
    harness.run_ok();
    for words in [
        "Striker",
        "x3",
        "Lv 1",
        "XP 0 / 1,440",
        "Level up · 200",
        "200",
        "160",
        "600",
        "210",
        "0.625",
        "70",
        "0",
        "Last round",
        "Match",
        "Damage",
        "Kills",
        "1,980",
        "3,740",
        "7",
        "12",
        "Techs",
    ] {
        assert!(shows(&harness, words), "{words}");
    }
    // Each stat's icon has the stat's name as its label (R11.8).
    for name in [
        "HP",
        "Range",
        "Attacks/s",
        "Move speed",
        "Armour",
        "Damage per second",
        "Projectile speed",
    ] {
        assert!(shows(&harness, name), "{name}");
    }
    // DPS, 210 x 0.625 = 131.25, and the Striker's projectile speed, which
    // reads as its range with the tech does (A171, A172).
    assert!(shows(&harness, "131.25"));
    assert_eq!(harness.query_all_by_label("200").count(), 2);
    // The stat "Damage" and the row "Damage".
    assert_eq!(harness.query_all_by_label("Damage").count(), 2);
    for absent in ["Minimum range", "Splash radius", "Barrier HP"] {
        assert!(!shows(&harness, absent), "{absent}");
    }
    // Damage soaked is not in the box.
    assert!(!shows(&harness, "1,210"));
    assert!(!shows(&harness, "1,800"));
    assert!(harness.query_by_label_contains("soaked").is_none());
    // Damage shows in whole points, rounded down, as on the Result and
    // Game over screens: never the raw sum.
    assert!(harness.query_by_label_contains("129,761").is_none());
    // Striker's six techs, in table order; Range is owned once and has two
    // levels left (R8.1), so its tile names the second.
    for tile in [
        "Range II",
        "Armour I",
        "Hardened Frame I",
        "High-Caliber I",
        "Rapid Fire I",
        "Armour Pierce",
    ] {
        let node = self::tile(&harness, tile);
        assert_eq!(node.rect().size(), egui::vec2(34.0, 34.0), "{tile}");
        assert!(!node.accesskit_node().is_disabled(), "{tile}");
    }
    assert!(!shows(&harness, "Owned"));
    // A tile shows the cost of the next level in its corner, 200 + 200 x 1
    // owned for each of them, and Range the level reached beside it.
    let range = tile(&harness, "Range II").rect();
    assert_eq!(painted_in(&harness, range), ["400", "I"]);
    let armour = tile(&harness, "Armour I").rect();
    assert_eq!(painted_in(&harness, armour), ["400"]);
    // A behaviour tech's tile shows two letters from the text table.
    let pierce = tile(&harness, "Armour Pierce").rect();
    assert_eq!(painted_in(&harness, pierce), ["AP", "400"]);
    tile(&harness, "Range II").click();
    harness.run_ok();
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::BuyTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        }]
    );
    // The box counts this round's purchase (Q139): Range at its second
    // level, 220, and every next level at 600.
    assert!(shows(&harness, "Range III"));
    assert!(shows(&harness, "220"));
    let range = tile(&harness, "Range III").rect();
    assert_eq!(painted_in(&harness, range), ["600", "II"]);
}

/// Section 10.5, "Contents" 5: seven tiles fill a row of the box, and the
/// row wraps after seven, as it does for the kinds with nine techs. The
/// geometry is checked on the numbers.
#[test]
fn section_10_5_seven_tiles_fill_a_row() {
    assert_eq!(info_box::TILES_PER_ROW, 7);
    assert_eq!(info_box::TILE_POINTS, 34.0);
    let mut harness = started(|_| {});
    act(&mut harness, &[Action::BuildNextPack]);
    let first = tile(&harness, "Range II").rect();
    let second = tile(&harness, "Armour I").rect();
    let step = second.left() - first.left();
    let box_rect = harness.state().out.arena_covers[0];
    // The seventh tile would end at the box's inner right edge.
    let seventh_right = first.left() + 6.0 * step + 34.0;
    assert_eq!(first.left(), box_rect.x + 10.0);
    assert_eq!(step, 41.0);
    assert_eq!(seventh_right, box_rect.x + box_rect.width - 10.0);
    assert_eq!(first.top(), second.top());
}

/// The player's Strikers with Range owned `levels` times.
fn range_levels(driver: &mut Driver, levels: usize) {
    driver.match_state.players[0].techs = vec![
        OwnedTech {
            kind: UnitKind::Striker,
            tech: Tech::RangeBoost,
        };
        levels
    ];
}

/// R8.1 and R8.22 step 4 in the box: a tech with levels shows the cost of
/// its next level until all three are owned, and then the level it is
/// owned at, "III"; the stats count every level (160 + 40 + 20 + 20). A
/// click on a tile with nothing left to buy buys nothing.
#[test]
fn r8_1_a_tile_shows_its_level_once_every_level_is_owned() {
    let mut harness = started(|driver| range_levels(driver, 2));
    act(&mut harness, &[Action::BuildNextPack]);
    harness.run_ok();
    let range = tile(&harness, "Range III").rect();
    assert_eq!(painted_in(&harness, range), ["600", "II"]);
    assert!(shows(&harness, "220"));

    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 800;
        range_levels(driver, 3);
    });
    act(&mut harness, &[Action::BuildNextPack]);
    harness.run_ok();
    let range = tile(&harness, "Range III").rect();
    assert_eq!(painted_in(&harness, range), ["III"]);
    let armour = tile(&harness, "Armour I").rect();
    assert_eq!(painted_in(&harness, armour), ["800"]);
    assert!(shows(&harness, "240"));
    assert!(shows(&harness, "160"));
    tile(&harness, "Range III").click();
    harness.run_ok();
    assert!(edits(&harness).is_empty());
    assert!(harness.query_by_label_contains("Not enough").is_none());
    tile(&harness, "Armour I").click();
    harness.run_ok();
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::BuyTech {
            kind: UnitKind::Striker,
            tech: Tech::ArmourBoost,
        }]
    );
}

/// Section 10.5, "Contents" 5: hovering or focusing a tile opens a card to
/// the left of the box with the tech's name and next level, that level's
/// effect text and its cost; once no further level can be bought, the
/// level reached and "Owned". A tech with one level shows its name alone.
#[test]
fn section_10_5_a_tile_opens_its_card_to_the_left_of_the_box() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].techs.extend(
            [OwnedTech {
                kind: UnitKind::Striker,
                tech: Tech::HighCaliber,
            }; 3],
        );
    });
    act(&mut harness, &[Action::BuildNextPack]);
    assert!(!card_shown(&harness));
    tile(&harness, "Range II").hover();
    harness.run_ok();
    assert!(card_shown(&harness));
    // The tile and the card's heading.
    assert_eq!(harness.query_all_by_label("Range II").count(), 2);
    let effect = harness.get_by_label("Attack range +20.").rect();
    let box_rect = harness.state().out.arena_covers[0];
    assert!(effect.right() < box_rect.x, "{effect:?}");
    assert!(effect.bottom() <= box_rect.y + box_rect.height);
    // Four techs and levels owned for the kind: 200 + 200 x 4.
    assert!(shows(&harness, "1,000 gold"));
    assert!(!shows(&harness, "Owned"));

    tile(&harness, "Armour I").hover();
    harness.run_ok();
    assert!(shows(&harness, "Armour +30."));
    assert!(!shows(&harness, "Attack range +20."));

    tile(&harness, "High-Caliber III").hover();
    harness.run_ok();
    assert!(shows(&harness, "Damage x 43/40."));
    assert!(shows(&harness, "Owned"));
    assert!(!shows(&harness, "1,000 gold"));

    tile(&harness, "Armour Pierce").hover();
    harness.run_ok();
    assert!(shows(&harness, "Its shots ignore armour."));
    assert!(shows(&harness, "1,000 gold"));

    // Off the tiles the card goes; a tile with keyboard focus shows it.
    let away = egui::pos2(box_rect.x - 400.0, box_rect.y - 200.0);
    harness.input_mut().events.push(Event::PointerMoved(away));
    harness.run_ok();
    harness.step();
    assert!(!card_shown(&harness));
    for next in [Key::Tab, Key::Tab, Key::ArrowRight, Key::ArrowRight] {
        key(&mut harness, Modifiers::NONE, next);
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Range II"));
    harness.run_ok();
    assert!(card_shown(&harness));
    assert!(shows(&harness, "Attack range +20."));
}

/// Section 10.5, "Contents" and "Cannot buy" (Q129): a tile the gold does
/// not reach is faded (disabled for assistive technology) and shows no
/// reason; a click on it buys nothing and says "Not enough gold" in place
/// of the hint line. A tile with every level owned is not faded.
#[test]
fn section_10_5_a_tile_that_cannot_be_bought() {
    let mut harness = started(|driver| {
        driver.match_state.players[0].gold = 300;
        range_levels(driver, 3);
    });
    act(&mut harness, &[Action::BuildNextPack]);
    harness.run_ok();
    assert!(harness.query_by_label_contains("Not enough gold").is_none());
    for tile in ["Armour I", "High-Caliber I", "Armour Pierce"] {
        assert!(self::tile(&harness, tile).accesskit_node().is_disabled());
    }
    tile(&harness, "Armour I").click();
    harness.run_ok();
    assert!(edits(&harness).is_empty());
    assert!(harness.query_by_label_contains("Not enough gold").is_some());
}

/// Kestrel's Strikers, a tier 2 pack at level 1, with `xp`.
fn strikers_xp(driver: &mut Driver, xp: u32) {
    driver.match_state.players[0].packs[0].xp = xp;
}

/// Section 10.5, "Contents" 2, and R17.10: with its `xp` at the threshold
/// the bar is full and Level up buys the level for the pack's cost. The
/// box then counts the level bought this round (Q139): "Lv 2", the
/// experience left against the next threshold (1,440 x 2 x 2), and the
/// stats of level 2 beside the kind's own (R17.7: HP and damage twice the
/// base).
#[test]
fn r17_10_level_up_buys_a_level_from_the_info_box() {
    let mut harness = started(|driver| strikers_xp(driver, 1_560));
    act(&mut harness, &[Action::BuildNextPack]);
    assert!(shows(&harness, "XP 1,560 / 1,440"));
    let button = tile(&harness, "Level up · 200");
    assert!(!button.accesskit_node().is_disabled());
    assert!(button.rect().height() >= 24.0);
    button.click();
    harness.run_ok();
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::BuyLevel { pack: STRIKERS }]
    );
    for words in ["Lv 2", "XP 120 / 5,760", "1,200", "600", "420", "210"] {
        assert!(shows(&harness, words), "{words}");
    }
    // The gold is taken: 600 - 200.
    assert!(shows(&harness, "400"));
    // It cannot level again, and a try says so.
    let button = tile(&harness, "Level up · 200");
    assert!(button.accesskit_node().is_disabled());
    button.click();
    harness.run_ok();
    assert_eq!(edits(&harness).len(), 1);
    assert!(harness.query_by_label_contains("Not enough XP").is_some());
}

/// Section 10.5, "Cannot buy": Level up is faded while the pack cannot
/// level or the player lacks the gold, and a try shows the reason in place
/// of the hint line: "Not enough XP", whatever the gold, or "Not enough
/// gold". A pack of this round cannot level.
#[test]
fn section_10_5_level_up_says_why_it_cannot_be_bought() {
    let try_it = |setup: &dyn Fn(&mut Driver)| {
        let mut harness = started(|driver| setup(driver));
        if selection(&harness).is_empty() {
            act(&mut harness, &[Action::BuildNextPack]);
        }
        let button = harness.get_by_label_contains("Level up");
        assert!(button.accesskit_node().is_disabled());
        button.click();
        harness.run_ok();
        assert!(edits(&harness).is_empty());
        harness
    };
    let harness = try_it(&|driver| strikers_xp(driver, 1_439));
    assert!(harness.query_by_label_contains("Not enough XP").is_some());
    let harness = try_it(&|driver| {
        strikers_xp(driver, 1_439);
        driver.match_state.players[0].gold = 0;
    });
    assert!(harness.query_by_label_contains("Not enough XP").is_some());
    let harness = try_it(&|driver| {
        strikers_xp(driver, 1_440);
        driver.match_state.players[0].gold = 199;
    });
    assert!(harness.query_by_label_contains("Not enough gold").is_some());
    // A pack bought this round: level 1, no experience, a Chaff pack's
    // threshold and cost.
    let harness = try_it(&|driver| {
        driver.edit(buy(UnitKind::Chaff));
        driver.screen.selection = vec![FIRST_NEW];
    });
    assert!(shows(&harness, "XP 0 / 720"));
    assert!(shows(&harness, "Level up · 100"));
    // The round a pack was bought is not written (A196).
    assert!(!shows(&harness, "· R3"));
    assert!(harness.query_by_label_contains("Not enough XP").is_some());
}

/// Section 10.5, "The info box for other selections": another player's
/// pack shows the same box with that player's level and experience, its
/// stats with that player's techs and level (Armour 30 beside 0; at level
/// 2, HP 1,700 beside 850), its statistics, no Level up, and tiles only for
/// the techs they own, with their levels; nothing can be bought, and a
/// tile's card reads "Owned".
#[test]
fn section_10_5_the_info_box_of_another_players_pack() {
    let mut harness = started(|driver| {
        let artillery = &mut driver.match_state.players[1].packs[0];
        artillery.level = 2;
        artillery.xp = 300;
        driver.match_state.players[1].techs.push(OwnedTech {
            kind: UnitKind::Artillery,
            tech: Tech::ArmourBoost,
        });
    });
    for _ in 0..3 {
        act(&mut harness, &[Action::BuildNextPack]);
    }
    assert_eq!(selection(&harness), vec![id(1, 1)]);
    harness.run_ok();
    for words in [
        "x2",
        "Lv 2",
        // Tier 3 at level 2: 2,160 x 2 x 2.
        "XP 300 / 8,640",
        "45",
        "0",
        "1,700",
        "850",
        "150",
        "Minimum range",
        "Splash radius",
        "Last round",
        "Techs",
    ] {
        assert!(shows(&harness, words), "{words}");
    }
    // The shop's item and the box's heading.
    assert_eq!(harness.query_all_by_label("Artillery").count(), 2);
    assert!(harness.query_by_label_contains("Level up").is_none());
    // Only the tech they own, at its level; the kind's other techs have no
    // tile.
    let owned = tile(&harness, "Armour II");
    assert!(owned.accesskit_node().is_disabled());
    let at = owned.rect();
    assert_eq!(painted_in(&harness, at), ["II"]);
    assert!(harness.query_by_label_contains("Blast Radius").is_none());
    for other in ["Range I", "Range", "Slow Shells"] {
        assert!(
            harness
                .query_all_by_role_and_label(egui::accesskit::Role::Button, other)
                .next()
                .is_none(),
            "{other}"
        );
    }
    tile(&harness, "Armour II").hover();
    harness.run_ok();
    assert!(shows(&harness, "Armour +15."));
    assert!(shows(&harness, "Owned"));
    tile(&harness, "Armour II").click();
    harness.run_ok();
    assert!(edits(&harness).is_empty());
    assert!(harness.query_by_label_contains("Not enough").is_none());

    // The opponent's Scouts own no tech: no heading and no tile.
    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![id(1, 3)]);
    assert!(shows(&harness, "Lv 1"));
    assert!(!shows(&harness, "Techs"));
}

/// Section 10.5, "The info box for other selections": several packs show
/// their number, their summed cost and one line per pack, in the same
/// corner, with no tiles.
#[test]
fn section_10_5_the_info_box_of_several_packs() {
    let mut harness = started(|_| {});
    act(&mut harness, &[Action::BuildNextPack]);
    harness.event(Event::ModifiersChanged(Modifiers::SHIFT));
    act(&mut harness, &[Action::BuildNextPack]);
    act(&mut harness, &[Action::BuildNextPack]);
    harness.event(Event::ModifiersChanged(Modifiers::NONE));
    harness.run_ok();
    assert_eq!(selection(&harness), vec![STRIKERS, RANGERS, id(1, 1)]);
    for words in [
        "3 packs selected",
        "Total cost 700 gold",
        "200 gold",
        "300 gold",
    ] {
        assert!(shows(&harness, words), "{words}");
    }
    // One line per pack with its name and cost, and no round (A196): each
    // name stands in the shop and in the box.
    for name in ["Strikers", "Rangers", "Artillery"] {
        assert_eq!(harness.query_all_by_label(name).count(), 2, "{name}");
    }
    assert!(harness.query_by_label_contains("· R1").is_none());
    assert!(harness.query_by_label_contains("· R2").is_none());
    assert!(!shows(&harness, "Techs"));
    assert!(harness.query_by_label_contains("Level up").is_none());
    let view = harness.state().out.arena_view;
    let placed = harness.state().out.arena_covers[0];
    assert_eq!(placed.x + placed.width, view.x + view.width - 10.0);
    assert_eq!(placed.y + placed.height, view.y + view.height - 10.0);
    let line = harness
        .query_all_by_label("Artillery")
        .map(|node| node.rect())
        .max_by(|a, b| a.bottom().total_cmp(&b.bottom()))
        .expect("the box's last line");
    assert!(line.bottom() <= placed.y + placed.height);
}

/// Section 10.5, "Locked in" (A192): the box can still be read, and nothing
/// in it buys: Level up and the tiles that could buy a level name
/// themselves as controls that cannot be used, a try at one sends no edit
/// and says "Locked in", and a tile still opens its card.
#[test]
fn section_10_5_locked_in_the_info_box_buys_nothing() {
    let mut harness = started(|driver| {
        strikers_xp(driver, 1_560);
        driver.stage = BuildStage::LockedIn;
        driver.screen.selection = vec![STRIKERS];
    });
    assert!(shows(&harness, "XP 1,560 / 1,440"));
    assert!(
        tile(&harness, "Level up · 200")
            .accesskit_node()
            .is_disabled()
    );
    assert!(tile(&harness, "Range II").accesskit_node().is_disabled());
    tile(&harness, "Level up · 200").click();
    tile(&harness, "Range II").click();
    harness.run_ok();
    assert!(edits(&harness).is_empty());
    assert!(shows_warning(&harness, "Locked in"));
    tile(&harness, "Range II").hover();
    harness.run_ok();
    assert!(card_shown(&harness));
}

/// Section 12.3 (A234): a tech's text is its effect for the kind the player
/// reads, and names no other kind. Chaff are named where a tech makes them.
#[test]
fn section_12_3_a_techs_text_speaks_of_its_own_kind_only() {
    for kind in UnitKind::ALL {
        for &tech in techs_for(kind) {
            for level in 1..=tech.levels() {
                let effect = texts::tech_level_effect(tech, kind, level);
                for other in UnitKind::ALL {
                    let own = other == kind || (tech, other) == (Tech::ChaffBay, UnitKind::Chaff);
                    assert!(
                        own || !effect.contains(kind_name(other)),
                        "{tech:?} for {kind:?}: {effect}"
                    );
                }
            }
        }
    }
    // The techs whose numbers differ by kind, as their cells give them.
    for (kind, first, later) in [
        (
            UnitKind::Sentinel,
            "Splash radius +10.",
            "Splash radius +5.",
        ),
        (UnitKind::Bruiser, "Splash radius +10.", "Splash radius +5."),
        (
            UnitKind::Artillery,
            "Splash radius +15.",
            "Splash radius +7.5.",
        ),
        (
            UnitKind::Berserker,
            "Splash radius becomes 12.",
            "Splash radius +5.",
        ),
    ] {
        let of_level = |level| texts::tech_level_effect(Tech::SplashBoost, kind, level);
        assert_eq!([of_level(1), of_level(2)], [first, later], "{kind:?}");
    }
    for (kind, percent) in [
        (UnitKind::Sentinel, "2%"),
        (UnitKind::Bruiser, "4%"),
        (UnitKind::Dragoon, "4%"),
        (UnitKind::Seeder, "4%"),
    ] {
        assert_eq!(
            texts::tech_effect(Tech::Regeneration, kind),
            format!("It heals {percent} of its maximum HP a second.")
        );
        // Two healings a second, as the rule's table has them (R21.11).
        let healed = rule_constants().regeneration.of(kind);
        assert_eq!(format!("{}%", 200 * healed.n / healed.d), percent);
    }
}

/// Section 10.5, "Icons": every tech's tile has an icon or two letters,
/// never both and never neither; a tech with levels has an effect text for
/// its later levels that differs from its first, and a tech with one level
/// has only that one.
#[test]
fn section_10_5_every_tech_has_a_tile_and_every_level_an_effect() {
    let mut with_levels = 0;
    let mut with_letters = 0;
    for number in 1..=u8::try_from(Tech::COUNT).expect("few techs") {
        let tech = Tech::from_number(number).expect("a tech");
        let letters = texts::tech_letters(tech);
        assert_ne!(
            icons::tech_stat(tech).is_some(),
            letters.is_some(),
            "{tech:?}"
        );
        if let Some(letters) = letters {
            with_letters += 1;
            assert_eq!(letters.chars().count(), 2, "{tech:?}");
        }
        with_levels += usize::from(tech.levels() > 1);
        for kind in UnitKind::ALL {
            if !techs_for(kind).contains(&tech) {
                continue;
            }
            let [first, second, third] =
                [1, 2, 3].map(|level| texts::tech_level_effect(tech, kind, level));
            assert_eq!(first, texts::tech_effect(tech, kind));
            assert_eq!(second, third);
            assert_eq!(second != first, tech.levels() > 1, "{tech:?} {kind:?}");
        }
    }
    assert_eq!(with_levels, texts::LATER_LEVEL_EFFECTS.len());
    assert_eq!(with_letters, texts::TECH_LETTERS.len());
    assert_eq!(texts::tech_letters(Tech::Pierce), Some("Pi"));
    assert_eq!(icons::tech_stat(Tech::Fortify), Some(icons::Stat::Hp));
    assert_eq!(
        icons::tech_stat(Tech::Barrier),
        Some(icons::Stat::BarrierRadius)
    );
    assert_eq!(
        icons::tech_stat(Tech::FortressMode),
        Some(icons::Stat::BarrierHp)
    );
    assert_eq!(
        texts::tech_level_effect(Tech::HighCaliber, UnitKind::Ranger, 2),
        "Damage x 43/40."
    );
    assert_eq!(
        texts::tech_level_effect(Tech::Fortify, UnitKind::Dragoon, 3),
        "Maximum HP +125 and armour +7.5."
    );
    assert_eq!(texts::numeral(1), "I");
    assert_eq!(texts::numeral(3), "III");
}

/// Section 10.5, "Contents" 3: the box's stats in its order: damage,
/// attacks per second and DPS, the first row of three (A171); HP, armour,
/// move speed and range; then projectile speed for a kind that is not
/// melee (A172), and minimum range, splash radius, barrier radius and
/// barrier HP each only when not 0. A stat changed by a tech or a level has
/// its base value, the kind's own at level 1, beside it.
#[test]
fn section_10_5_the_stats_of_the_info_box_in_order() {
    let names = |kind, techs: &[Tech], level| -> Vec<&'static str> {
        info_box::box_stats(kind, techs, level)
            .into_iter()
            .map(|line| line.name)
            .collect()
    };
    let seven = [
        "Damage",
        "Attacks/s",
        "DPS",
        "HP",
        "Armour",
        "Move speed",
        "Range",
    ];
    let mut striker = seven.to_vec();
    striker.push("Projectile speed");
    assert_eq!(names(UnitKind::Striker, &[], 1), striker);
    let mut artillery = striker.clone();
    artillery.extend(["Minimum range", "Splash radius"]);
    assert_eq!(names(UnitKind::Artillery, &[], 1), artillery);
    // A melee kind has no projectile speed (A172).
    let mut shield = seven.to_vec();
    shield.extend(["Barrier radius", "Barrier HP"]);
    assert_eq!(names(UnitKind::Shield, &[], 1), shield);
    let mut bruiser = seven.to_vec();
    bruiser.push("Splash radius");
    assert_eq!(names(UnitKind::Bruiser, &[], 1), bruiser);
    // A level 3 Sentinel: 6,600 HP, 255 damage and armour 180 (R17.7).
    let sentinel = info_box::box_stats(UnitKind::Sentinel, &[], 3);
    let line = |stat| {
        sentinel
            .iter()
            .find(|line| line.stat == stat)
            .map(|line| (line.value.as_str(), line.base.as_deref()))
    };
    assert_eq!(line(icons::Stat::Hp), Some(("6,600", Some("2,200"))));
    assert_eq!(line(icons::Stat::Damage), Some(("255", Some("85"))));
    assert_eq!(line(icons::Stat::Armour), Some(("180", Some("60"))));
    assert_eq!(line(icons::Stat::Range).and_then(|(_, base)| base), None);
}

/// The line of `stat` among `lines`: its value, base value and gain.
fn stat_of(
    lines: &[info_box::StatLine],
    stat: icons::Stat,
) -> Option<(&str, Option<&str>, Option<&str>)> {
    lines.iter().find(|line| line.stat == stat).map(|line| {
        (
            line.value.as_str(),
            line.base.as_deref(),
            line.gain.as_deref(),
        )
    })
}

/// Section 10.5, "DPS" (A171, A258): damage x attacks per second of the
/// stats shown, with one decimal at least and three at most, by the same
/// formula for every kind; its base value is the kind's own at level 1.
#[test]
fn a171_dps_is_damage_times_attacks_per_second() {
    let dps = |kind, techs: &[Tech], level| {
        let lines = info_box::box_stats(kind, techs, level);
        stat_of(&lines, icons::Stat::Dps)
            .map(|(value, base, _)| (value.to_string(), base.map(str::to_string)))
    };
    let plain = |words: &str| Some((words.to_string(), None));
    // 210 x 0.625; 800 x 0.15 and 85 x 0.4, whose rates are stored a little
    // under what they are written as and count as written; 185 x 0.375.
    assert_eq!(dps(UnitKind::Striker, &[], 1), plain("131.25"));
    assert_eq!(dps(UnitKind::Ranger, &[], 1), plain("69.375"));
    assert_eq!(dps(UnitKind::Sniper, &[], 1), plain("120.0"));
    assert_eq!(dps(UnitKind::Sentinel, &[], 1), plain("34.0"));
    // The Echo's pulse by the same formula: no splash, no second blast.
    let echo = sim::data::unit_stats(UnitKind::Echo);
    let expected = f64::from(echo.damage.raw()) * f64::from(echo.attacks_per_second.raw())
        / (65_536.0 * 65_536.0);
    assert_eq!(
        dps(UnitKind::Echo, &[Tech::Aftershock], 1),
        plain(&format!("{expected:.1}"))
    );
    // Rapid Fire: 210 x 0.825 beside 131.25. The 0.2 it adds is raw 13,107,
    // a little under 0.2, and the rate still counts as the 0.825 it is
    // written as; its third level, 1.025, is stored 1 raw unit over.
    // Level 2: 420 x 0.625.
    assert_eq!(
        dps(UnitKind::Striker, &[Tech::RapidFire], 1),
        Some(("173.25".to_string(), Some("131.25".to_string())))
    );
    assert_eq!(
        dps(UnitKind::Striker, &[Tech::RapidFire; 3], 1).map(|(value, _)| value),
        Some("215.25".to_string())
    );
    assert_eq!(
        dps(UnitKind::Striker, &[], 2),
        Some(("262.5".to_string(), Some("131.25".to_string())))
    );
    // Thousands are grouped as everywhere: 800 x 10 x 0.15.
    assert_eq!(
        dps(UnitKind::Sniper, &[], 10).map(|(value, _)| value),
        Some("1,200.0".to_string())
    );
}

/// Sections 10.5 and 10.15 (A172): every kind that is not melee has a
/// projectile speed, the number of section 12.1; the Sniper's reads
/// "instant"; a melee kind and the Summoner have none.
#[test]
fn a172_projectile_speed_in_every_stat_list() {
    for kind in UnitKind::ALL {
        let stats = sim::data::unit_stats(kind);
        for lines in [
            info_box::box_stats(kind, &[], 1),
            info_box::stat_lines(kind, &[], 1),
        ] {
            let line = stat_of(&lines, icons::Stat::ProjectileSpeed);
            match stats.projectile {
                // The Summoner shoots nothing (R21.12).
                None | Some(sim::ProjectileKind::Summon) => {
                    assert_eq!(line, None, "{kind:?}");
                }
                Some(sim::ProjectileKind::InstantShot) => {
                    assert_eq!(line, Some(("instant", None, None)), "{kind:?}");
                }
                Some(_) => {
                    let speed = crate::base::pieces::number(stats.projectile_speed);
                    assert_eq!(line, Some((speed.as_str(), None, None)), "{kind:?}");
                }
            }
        }
    }
    let striker = info_box::box_stats(UnitKind::Striker, &[], 1);
    assert_eq!(
        stat_of(&striker, icons::Stat::ProjectileSpeed),
        Some(("200", None, None))
    );
    let sniper = info_box::box_stats(UnitKind::Sniper, &[], 1);
    assert_eq!(
        sniper
            .iter()
            .find(|line| line.stat == icons::Stat::ProjectileSpeed)
            .map(|line| line.name),
        Some("Projectile speed")
    );
}

/// Section 10.5, "The gains of a level" (A171, R17.7): the next level adds
/// the kind's own HP, damage and armour once more, and with the damage
/// DPS; no other stat has a gain.
#[test]
fn a171_what_a_level_adds_to_each_stat() {
    let sentinel = info_box::box_stats(UnitKind::Sentinel, &[], 1);
    let gain = |lines: &[info_box::StatLine], stat| {
        stat_of(lines, stat).and_then(|(_, _, gain)| gain.map(str::to_string))
    };
    let some = |words: &str| Some(words.to_string());
    assert_eq!(gain(&sentinel, icons::Stat::Hp), some("+2,200"));
    assert_eq!(gain(&sentinel, icons::Stat::Damage), some("+85"));
    assert_eq!(gain(&sentinel, icons::Stat::Armour), some("+60"));
    assert_eq!(gain(&sentinel, icons::Stat::Dps), some("+34.0"));
    for stat in [
        icons::Stat::Attacks,
        icons::Stat::Range,
        icons::Stat::MoveSpeed,
        icons::Stat::Splash,
    ] {
        assert_eq!(gain(&sentinel, stat), None, "{stat:?}");
    }
    // The same from level 2 to 3; with High-Caliber the damage a level
    // adds is the tech's too: 210 x 23/20 = 241.5. DPS goes from 301.875
    // to 452.8125, written 452.813: the gain is the true one, 150.9375,
    // rounded half up at its third decimal (A258).
    let striker = info_box::box_stats(UnitKind::Striker, &[Tech::HighCaliber], 2);
    assert_eq!(gain(&striker, icons::Stat::Hp), some("+600"));
    assert_eq!(gain(&striker, icons::Stat::Damage), some("+241.5"));
    assert_eq!(gain(&striker, icons::Stat::Dps), some("+150.938"));
    // A Striker has no armour, and a level adds none.
    assert_eq!(gain(&striker, icons::Stat::Armour), None);
}

/// Section 10.5, "Contents" 1 (A171): one diamond per level beside "Lv N",
/// up to level 5; from level 6 the number stands alone.
#[test]
fn a171_one_diamond_per_level_up_to_five() {
    assert_eq!(info_box::level_diamonds(1), 1);
    assert_eq!(info_box::level_diamonds(3), 3);
    assert_eq!(info_box::level_diamonds(5), 5);
    assert_eq!(info_box::MOST_DIAMONDS, 5);
    assert_eq!(info_box::level_diamonds(6), 0);
    assert_eq!(info_box::level_diamonds(40), 0);
    assert_eq!(info_box::level_diamonds(0), 0);
}

/// Section 10.5, "The gains of a level" (A171): while the pointer is on
/// Level up, each stat a level would raise shows "+N" beside its value,
/// where its base value stands, and the others show nothing new; off the
/// button the gains go. They show also while the level cannot be bought.
/// After a level is bought the box shows the new totals without gains
/// until the pointer has left Level up and come back.
#[test]
fn a171_level_up_shows_the_gains_while_hovered() {
    // The Strikers of round 1, with Range (200 beside its base 160).
    // The DPS gain is the DPS at level 2 less the DPS now, before either is
    // rounded (A258): 262.5 less 131.25 (210 x 0.625).
    let mut harness = started(|driver| strikers_xp(driver, 1_560));
    act(&mut harness, &[Action::BuildNextPack]);
    harness.run_ok();
    for gain in ["+600", "+210", "+131.25"] {
        assert!(!shows(&harness, gain), "{gain}");
    }
    assert!(shows(&harness, "160"));
    let button = tile(&harness, "Level up · 200").rect();
    hover(&mut harness, button.center());
    for gain in ["+600", "+210", "+131.25"] {
        assert!(shows(&harness, gain), "{gain}");
    }
    // No other stat gains; a base value is not shown meanwhile.
    let painted = painted_texts(&harness);
    assert_eq!(
        painted
            .iter()
            .filter(|text| text.words.starts_with('+'))
            .count(),
        3,
        "{painted:?}"
    );
    assert!(!shows(&harness, "160"));
    // The gain is in the success colour and starts with a plus sign.
    let gain = painted
        .iter()
        .find(|text| text.words == "+600")
        .expect("the gain is painted");
    assert_eq!(
        gain.colour,
        crate::base::theme::colour(crate::base::theme::COLOURS.success)
    );

    // Bought: the new totals, and no gains while the pointer stays.
    tile(&harness, "Level up · 200").click();
    harness.run_ok();
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::BuyLevel { pack: STRIKERS }]
    );
    harness.run_ok();
    for words in ["Lv 2", "1,200", "420", "262.5"] {
        assert!(shows(&harness, words), "{words}");
    }
    // Level 3 would add 393.75 (630 x 0.625) less 262.5, the same again.
    for gain in ["+600", "+210", "+131.25"] {
        assert!(!shows(&harness, gain), "{gain}");
    }
    // Off the button and back on: what the next level would add, though
    // the pack cannot level now.
    let field = harness.get_by_label("Field").rect();
    hover(&mut harness, field.left_top() + egui::vec2(20.0, 20.0));
    hover(&mut harness, button.center());
    assert!(
        tile(&harness, "Level up · 200")
            .accesskit_node()
            .is_disabled()
    );
    for gain in ["+600", "+210", "+131.25"] {
        assert!(shows(&harness, gain), "{gain}");
    }
    hover(&mut harness, field.left_top() + egui::vec2(20.0, 20.0));
    assert!(!shows(&harness, "+600"));
}

/// Section 10.5, "The gains of a level" (A171): the keyboard focus on
/// Level up shows the gains as the pointer does, and Tab onwards hides
/// them; another player's pack has no Level up and never shows them.
#[test]
fn a171_level_up_shows_the_gains_while_focused() {
    let mut harness = started(|_| {});
    act(&mut harness, &[Action::BuildNextPack]);
    harness.run_ok();
    assert!(!shows(&harness, "+600"));
    for _ in 0..12 {
        if focused_label(&harness).as_deref() == Some("Level up · 200") {
            break;
        }
        press(&mut harness, Modifiers::NONE, Key::Tab);
    }
    assert_eq!(focused_label(&harness).as_deref(), Some("Level up · 200"));
    // The router notes that the keyboard is in use (A155); a screen on its
    // own is told.
    focus::set_keyboard_in_use(&harness.ctx, true);
    harness.run_ok();
    for gain in ["+600", "+210", "+131.25"] {
        assert!(shows(&harness, gain), "{gain}");
    }
    press(&mut harness, Modifiers::NONE, Key::Tab);
    harness.run_ok();
    assert!(!shows(&harness, "+600"));
}

// ---------------------------------------------------------------------------
// R11.8: the accessibility checks.
// ---------------------------------------------------------------------------

/// R11.8 (b, c) and section 10.13: the screen in its default state, with a
/// pack selected and its info box open, and locked in passes the checks
/// at every scale in the smallest window.
#[test]
fn r11_8_the_screen_passes_the_checks() {
    let state = match_state();
    let mut draft = DraftPlan::new(Slot(0));
    draft.apply(&state, &buy(UnitKind::Chaff)).expect("valid");
    let plan = draft.plan().clone();
    let planning = match_view(&state, &plan, BuildStage::Planning, true);
    check_screen(&planning, State::default, show);
    check_screen(
        &planning,
        || State {
            selection: vec![STRIKERS],
            ..State::default()
        },
        show,
    );
    check_screen(
        &planning,
        || State {
            selection: vec![FIRST_NEW, id(1, 1)],
            ..State::default()
        },
        show,
    );
    // Another player's pack, with its tile; and an own pack that can
    // level, so that Level up is a stop.
    check_screen(
        &planning,
        || State {
            selection: vec![id(1, 1)],
            ..State::default()
        },
        show,
    );
    let mut levelling = match_state();
    levelling.players[0].packs[0].xp = 2_000;
    let levelling_view = match_view(&levelling, &plan, BuildStage::Planning, true);
    check_screen(
        &levelling_view,
        || State {
            selection: vec![STRIKERS],
            ..State::default()
        },
        show,
    );
    let locked = match_view(&state, &plan, BuildStage::LockedIn, false);
    check_screen(&locked, State::default, show);
    // The build timer's warning (section 10.1, "Times"; Q300), with the
    // timer alert in the middle and in the corner.
    for left in [14_000, 5_000] {
        let mut warning = match_view(&state, &plan, BuildStage::Planning, true);
        set_timer(&mut warning, Some(left));
        check_screen(&warning, State::default, show);
    }
}

/// The screen draws nothing outside the build phase, where the router may
/// still call it in a test.
#[test]
fn outside_the_build_phase_the_screen_draws_nothing() {
    let sample = crate::base::access::harness::SampleMatch::new();
    let view = sample.view(
        crate::base::access::harness::ban_phase(),
        OnlineView::default(),
    );
    let mut harness = crate::base::access::harness::screen_harness(
        &view,
        Fixture::default(),
        100,
        scale::SMALLEST_WINDOW,
        State::default(),
        show,
    );
    harness.run_ok();
    assert_eq!(harness.state().out, UiOutput::default());
}

/// Section 10.5 (A128): the selected packs and the pack under the pointer
/// show range circles, each with its units' attack range counting the
/// techs the info box counts: Kestrel's Strikers 160 + 40 for
/// the Range she owns; her Rangers 300 + 40 once she buys Range for them
/// this round; Halcyon's Artillery 400 with its minimum range 150, under
/// the pointer, whose Armour leaves both alone.
#[test]
fn a128_selected_and_hovered_packs_show_their_range_with_techs() {
    let ranges = |harness: &Harness<'_, Driver>| harness.state().out.world.ranges.clone();
    let mut harness = started(|_| {});
    assert!(ranges(&harness).is_empty());

    act(&mut harness, &[Action::BuildNextPack]);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert_eq!(
        ranges(&harness),
        vec![(STRIKERS, Fx::from_int(200), Fx::ZERO)]
    );

    let mut harness = started(|driver| {
        driver.edit(DraftEdit::BuyTech {
            kind: UnitKind::Ranger,
            tech: Tech::RangeBoost,
        });
    });
    act(
        &mut harness,
        &[Action::BuildNextPack, Action::BuildNextPack],
    );
    assert_eq!(selection(&harness), vec![RANGERS]);
    assert_eq!(
        ranges(&harness),
        vec![(RANGERS, Fx::from_int(340), Fx::ZERO)]
    );

    let artillery = on_screen(&harness, 700.0, 500.0);
    harness.event(Event::PointerMoved(artillery));
    harness.run_ok();
    assert_eq!(
        ranges(&harness),
        vec![
            (RANGERS, Fx::from_int(340), Fx::ZERO),
            (id(1, 1), Fx::from_int(400), Fx::from_int(150)),
        ]
    );
    // The world's drawing gets no card in the Build screen.
    assert!(harness.state().out.world.carded_units.is_empty());
}

// ---------------------------------------------------------------------------
// Grabbing (section 10.5, "Grabbing"; A123).
// ---------------------------------------------------------------------------

/// The pointer moves to `at` with no button held.
fn hover(harness: &mut Harness<'_, Driver>, at: Pos2) {
    harness.event(Event::PointerMoved(at));
    harness.run_ok();
}

fn grabbed(harness: &Harness<'_, Driver>) -> Option<DragPreview> {
    harness.state().out.world.drag.clone()
}

/// A123: a click on a pack that is already selected grabs it; it jumps to
/// be centred on the cursor (A124, Q237), follows the cursor with no
/// button held, and the next click places it as one move.
#[test]
fn a123_a_click_on_a_selected_pack_grabs_it_and_the_next_click_places_it() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let on_pack = on_screen(&harness, 110.0, 300.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(grabbed(&harness).is_none());
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    // Grabbed 10 to the right of its centre: it jumps by 10.
    let preview = grabbed(&harness).expect("grabbed");
    assert_eq!(
        (preview.packs, preview.delta),
        (vec![FIRST_NEW], point(10, 0))
    );
    // Followed with no button held, its centre under the cursor.
    let free = on_screen(&harness, 130.0, 1300.0);
    hover(&mut harness, free);
    let preview = grabbed(&harness).expect("still grabbed");
    assert_eq!(preview.delta, point(30, 1000));
    assert!(preview.valid);
    assert!(edits(&harness).is_empty());
    click_at(&mut harness, free, PointerButton::Primary, false);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Move {
            packs: vec![FIRST_NEW],
            delta: point(30, 1000),
        }]
    );
    assert!(grabbed(&harness).is_none());
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
}

/// A123: a double click on a pack that is not selected selects it with the
/// first click and grabs it with the second.
#[test]
fn a123_a_double_click_selects_then_grabs() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let on_pack = on_screen(&harness, 100.0, 300.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert_eq!(grabbed(&harness).expect("grabbed").packs, vec![FIRST_NEW]);
}

/// A123 and R8.27: a pack that cannot be moved is never grabbed; a second
/// click on it only selects it again.
#[test]
fn a123_a_locked_pack_is_not_grabbed() {
    let mut harness = started(|_| {});
    let strikers = on_screen(&harness, 300.0, 600.0);
    click_at(&mut harness, strikers, PointerButton::Primary, false);
    click_at(&mut harness, strikers, PointerButton::Primary, false);
    assert_eq!(selection(&harness), vec![STRIKERS]);
    assert!(grabbed(&harness).is_none());
}

/// A123: a click where the move would be refused sends nothing and puts
/// the packs back where they were (treemom, 2026-12-12); Escape puts them
/// back too and keeps the selection.
#[test]
fn a123_a_refused_spot_or_escape_puts_grabbed_packs_back() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let on_pack = on_screen(&harness, 100.0, 300.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    let over_strikers = on_screen(&harness, 300.0, 600.0);
    hover(&mut harness, over_strikers);
    assert!(!grabbed(&harness).expect("grabbed").valid);
    click_at(&mut harness, over_strikers, PointerButton::Primary, false);
    assert!(edits(&harness).is_empty());
    assert!(grabbed(&harness).is_none());
    assert_eq!(
        harness.state().draft.plan().packs[0].centre,
        point(100, 300)
    );
    assert_eq!(selection(&harness), vec![FIRST_NEW]);

    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    assert!(grabbed(&harness).is_some());
    escape(&mut harness);
    assert!(grabbed(&harness).is_none());
    assert!(!harness.state().escape_left);
    assert_eq!(selection(&harness), vec![FIRST_NEW]);
    assert!(edits(&harness).is_empty());
}

/// A123: the drag box grabs the movable packs it selects; the group keeps
/// its shape, centred on the cursor (A124), and the next click places it.
#[test]
fn a123_the_drag_box_grabs_what_it_selects() {
    let mut harness = started(|driver| {
        driver.place(UnitKind::Chaff, 100, 300, false);
        driver.place(UnitKind::Chaff, 100, 700, false);
    });
    let from = on_screen(&harness, 30.0, 250.0);
    let to = on_screen(&harness, 400.0, 800.0);
    drag(&mut harness, from, to, Modifiers::NONE);
    harness.run_ok();
    drop_at(&mut harness, to, Modifiers::NONE);
    let both = vec![FIRST_NEW, PackId(FIRST_NEW.0 + 18)];
    // The box also covers the locked Strikers, which are not selected.
    assert_eq!(selection(&harness), both);
    // The box around both packs is centred at (100, 500); the cursor is at
    // (400, 800), so both move by the same (300, 300).
    let preview = grabbed(&harness).expect("grabbed");
    assert_eq!(
        (preview.packs, preview.delta),
        (both.clone(), point(300, 300))
    );
    let lower = on_screen(&harness, 100.0, 1000.0);
    hover(&mut harness, lower);
    click_at(&mut harness, lower, PointerButton::Primary, false);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Move {
            packs: both,
            delta: point(0, 500),
        }]
    );
    assert!(grabbed(&harness).is_none());
}

/// A123: grabbed packs can be rotated from the toolbar's key while they
/// follow the cursor; selling them ends the grab; buying puts them back.
#[test]
fn a123_edits_while_grabbed() {
    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let on_pack = on_screen(&harness, 100.0, 300.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    act(&mut harness, &[Action::BuildRotate]);
    assert_eq!(
        edits(&harness),
        vec![DraftEdit::Rotate {
            packs: vec![FIRST_NEW]
        }]
    );
    assert!(grabbed(&harness).is_some());
    act(&mut harness, &[Action::BuildRefund]);
    harness.run_ok();
    assert!(grabbed(&harness).is_none());

    let mut harness = started(|driver| driver.place(UnitKind::Chaff, 100, 300, false));
    let on_pack = on_screen(&harness, 100.0, 300.0);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    click_at(&mut harness, on_pack, PointerButton::Primary, false);
    to_the_shop(&mut harness);
    key(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(grabbed(&harness).is_none());
}

/// Section 10.12, "Whose the mouse is" (A123): while the info box shows it
/// is reported as covering the arena view, so the camera neither zooms nor
/// drags there; with no selection nothing covers the arena.
#[test]
fn a123_the_info_box_covers_the_arena_for_the_wheel() {
    let mut harness = started(|_| {});
    assert!(box_covers(&harness).is_empty());
    act(&mut harness, &[Action::BuildNextPack]);
    let covers = box_covers(&harness);
    let view = harness.state().out.arena_view;
    assert_eq!(covers.len(), 1);
    let placed = covers[0];
    assert_eq!(placed.x + placed.width, view.x + view.width - 10.0);
    assert_eq!(placed.y + placed.height, view.y + view.height - 10.0);
    assert_eq!(placed.width, 300.0);
    assert!(placed.y > view.y);
}

/// Section 10.5, "The shop's stat block" (Q232): resting the pointer on a
/// shop item shows the block beside the pointer, with the kind's summary
/// and the stats counting the local player's techs: Kestrel owns Range for
/// the Striker, so range reads 200 beside its base 160. Off the item it
/// goes. After Lock in it shows as well (`tests_locked.rs`).
#[test]
fn section_10_5_the_shop_stat_block() {
    let lines = info_box::box_stats(UnitKind::Striker, &[Tech::RangeBoost], 1);
    let shown: Vec<_> = lines
        .iter()
        .map(|line| (line.name, line.value.as_str(), line.base.as_deref()))
        .collect();
    assert!(shown.contains(&("Range", "200", Some("160"))));
    assert!(shown.contains(&("HP", "600", None)));
    assert!(shown.iter().all(|(name, _, _)| *name != "Minimum range"));

    let block = egui::Id::unique("build_shop_stat_block");
    let shown = |harness: &Harness<'_, Driver>| {
        harness.ctx.memory(|memory| {
            memory
                .areas()
                .visible_last_frame(&egui::LayerId::new(egui::Order::Tooltip, block))
        })
    };
    let mut harness = started(|_| {});
    assert!(!shown(&harness));
    harness.get_by_label("Strikers").hover();
    harness.run_ok();
    assert!(shown(&harness));
    // The stats are painted with the info box's icons, in its grid of
    // three columns and in its order (UI16; A171, A172): values without
    // their names; damage, attacks per second and DPS in the first row,
    // DPS under its letters; HP, armour and move speed under them; then
    // range and the projectile speed.
    let painted = painted_texts(&harness);
    let at = |words: &str| {
        // The block is painted last, over everything.
        painted
            .iter()
            .rfind(|text| text.words == words)
            .unwrap_or_else(|| panic!("{words} in {painted:?}"))
            .rect
    };
    assert!(painted.iter().all(|text| text.words != "Range"));
    let (damage, rate, dps, letters) = (at("210"), at("0.625"), at("131.25"), at("DPS"));
    assert_eq!(damage.top(), rate.top());
    assert_eq!(damage.top(), dps.top());
    assert!(damage.left() < rate.left() && rate.left() < letters.left());
    assert!(letters.right() < dps.left() && letters.top() < dps.bottom());
    let (hp, speed) = (at("600"), at("70"));
    assert!(hp.top() > damage.bottom() - 1.0);
    assert_eq!(hp.left(), damage.left());
    assert!(speed.left() > rate.left());
    // The range with the tech and the projectile speed both read 200: they
    // are the last two painted, the range first.
    let mut both = painted
        .iter()
        .filter(|text| text.words == "200")
        .map(|text| text.rect);
    let projectile = both.next_back().expect("the projectile speed");
    let range = both.next_back().expect("the range");
    let base = at("160");
    assert!(range.top() > hp.bottom() - 1.0);
    assert_eq!(range.left(), damage.left());
    assert!(base.left() > range.right() && base.top() < range.bottom());
    assert_eq!(projectile.top(), range.top());
    // Both follow an icon in the second column; a glyph's own edge may
    // differ by a point.
    assert!((projectile.left() - rate.left()).abs() <= 1.0);
    // The block never shows a level's gains.
    assert!(painted.iter().all(|text| !text.words.starts_with('+')));
    let item = harness.get_by_label("Strikers").rect();
    let below = egui::pos2(item.right() + 600.0, item.center().y);
    harness.input_mut().events.push(Event::PointerMoved(below));
    harness.run_ok();
    harness.step();
    assert!(!shown(&harness));
}

// ---------------------------------------------------------------------------
// Larger battles (section 16.8).
// ---------------------------------------------------------------------------

/// No plan this round.
fn empty_plan() -> &'static sim::RoundPlan {
    Box::leak(Box::new(sim::RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        ..sim::RoundPlan::default()
    }))
}

fn larger_build(plan: &sim::RoundPlan) -> PhaseView<'_> {
    PhaseView::Build(BuildView {
        round: 5,
        timer_left_ms: Some(41_000),
        stage: BuildStage::Planning,
        plan,
        skip_clicked: false,
        own_sold: 0,
        can_undo: false,
        sells_left: 1,
        moves_left: 0,
        planning: None,
    })
}

/// Section 16.8, Build, round robin: "The top bar adds 'Board b against
/// NAME' with the opponent's swatch", and the standings float over the
/// field.
#[test]
fn section_16_8_a_round_robins_top_bar_names_the_board_and_opponent() {
    let sample = crate::base::access::harness::LargerMatch::round_robin();
    let view = sample.view(larger_build(empty_plan()), OnlineView::default());
    let harness = crate::base::access::harness::driven_harness(&view, Fixture::default(), show);
    let words = harness.get_by_label("Board 2 against").rect();
    let halcyon = harness
        .query_all_by_label("Halcyon")
        .map(|node| node.rect())
        .find(|rect| rect.top() < scale::MATCH_BAR_HEIGHT_POINTS)
        .expect("Halcyon in the top bar");
    assert!(words.right() < halcyon.left());
    assert!(harness.query_by_label("Standings").is_some());
}

/// "Board b against a copy of NAME" for an unpaired player (R16.5).
#[test]
fn section_16_8_an_unpaired_player_is_against_a_copy() {
    let mut sample = crate::base::access::harness::LargerMatch::round_robin();
    sample.pairs[1].seat1 = Slot(4);
    sample.pairs[1].copy = true;
    let view = sample.view(larger_build(empty_plan()), OnlineView::default());
    let harness = crate::base::access::harness::driven_harness(&view, Fixture::default(), show);
    assert!(
        harness
            .query_by_label("Board 2 against a copy of Osprey")
            .is_some()
    );
}

/// The match state the field of `in_match`'s build phase shows when it is
/// not the match's own: the board of the planning picture.
fn planning_state(in_match: &MatchView<'_>) -> Option<MatchState> {
    let PhaseView::Build(build) = &in_match.phase else {
        panic!("a build phase");
    };
    in_match.planning(build).board.clone()
}

/// Section 16.8 with R16.6: a round robin's field is the player's own
/// board in their planning frame: their own packs as they are, the
/// opponent's turned a half turn about the centre, and nobody else's.
#[test]
fn section_16_8_a_round_robins_field_is_the_players_own_board() {
    let sample = crate::base::access::harness::LargerMatch::round_robin();
    let view = sample.view(larger_build(empty_plan()), OnlineView::default());
    let Place::Match(in_match) = &view.place else {
        panic!("a match");
    };
    let state = planning_state(in_match).expect("a round robin");
    let slots: Vec<Slot> = state.players.iter().map(|player| player.slot).collect();
    assert_eq!(slots, [Slot(0), Slot(1)]);
    assert_eq!(state.players[0].packs[0].centre, point(240, 600));
    assert_eq!(state.players[1].packs[0].centre, point(1_760, 2_900));
    // The real state is unchanged.
    assert_eq!(in_match.state.players.len(), 8);

    // A copy: the copied player's packs, turned, even when that player is
    // out; a real opponent who is out has none on the board.
    let mut copy = crate::base::access::harness::LargerMatch::round_robin();
    copy.pairs[1].seat1 = Slot(3);
    copy.pairs[1].copy = true;
    let view = copy.view(larger_build(empty_plan()), OnlineView::default());
    let Place::Match(in_match) = &view.place else {
        panic!("a match");
    };
    let state = planning_state(in_match).expect("a round robin");
    assert_eq!(state.players[1].slot, Slot(3));
    assert_eq!(state.players[1].packs[0].centre, point(1_760, 2_900));
    copy.pairs[1].copy = false;
    let view = copy.view(larger_build(empty_plan()), OnlineView::default());
    let Place::Match(in_match) = &view.place else {
        panic!("a match");
    };
    let state = planning_state(in_match).expect("a round robin");
    assert!(state.players[1].packs.is_empty());

    // A free-for-all's field is the whole arena with every player's packs.
    let free = crate::base::access::harness::LargerMatch::free_for_all();
    let view = free.view(larger_build(empty_plan()), OnlineView::default());
    let Place::Match(in_match) = &view.place else {
        panic!("a match");
    };
    assert!(planning_state(in_match).is_none());
}

/// R11.8: the Build screen of both larger modes passes the checks.
#[test]
fn r11_8_the_larger_build_screens_pass_the_checks() {
    for sample in [
        crate::base::access::harness::LargerMatch::round_robin(),
        crate::base::access::harness::LargerMatch::free_for_all(),
    ] {
        let view = sample.view(larger_build(empty_plan()), OnlineView::default());
        check_screen(&view, State::default, show);
    }
}

/// Section 10.1, "Numbers", with 10.5 (Q294): attacks per second has at
/// least one decimal in the info box and the shop's stat block,
/// its base value beside a changed one included; other numbers keep their
/// form.
#[test]
fn q294_attacks_per_second_reads_1_0_in_the_panel_and_the_stat_block() {
    let attacks = |lines: &[info_box::StatLine]| {
        lines
            .iter()
            .find(|line| line.name == "Attacks/s")
            .map(|line| (line.value.clone(), line.base.clone()))
    };
    let bruiser = info_box::stat_lines(UnitKind::Bruiser, &[], 1);
    assert_eq!(attacks(&bruiser), Some(("0.5".to_string(), None)));
    assert!(
        bruiser
            .iter()
            .any(|line| line.name == "HP" && line.value == "1,500" && line.base.is_none())
    );
    let skirmisher = info_box::stat_lines(UnitKind::Skirmisher, &[], 1);
    assert_eq!(attacks(&skirmisher), Some(("1.0".to_string(), None)));
    let striker = info_box::stat_lines(UnitKind::Striker, &[Tech::RapidFire], 1);
    assert_eq!(
        attacks(&striker),
        Some(("0.825".to_string(), Some("0.625".to_string())))
    );

    // On screen: the info box of a pack of Skirmishers bought this round.
    let harness = started(|driver| {
        driver.edit(buy(UnitKind::Skirmisher));
        driver.screen.selection = vec![FIRST_NEW];
    });
    assert!(harness.query_by_label("Attacks/s").is_some());
    assert!(harness.query_by_label("1.0").is_some());

    // The shop's stat block, which is painted, not built of labels.
    let mut harness = started(|_| {});
    harness.get_by_label("Skirmishers").hover();
    harness.run_ok();
    let painted = painted_texts(&harness);
    assert!(
        painted.iter().any(|text| text.words == "1.0"),
        "{painted:?}"
    );
    assert!(!painted.iter().any(|text| text.words == "1"));
}

/// Section 10.5 (A159): a kind whose damage is 0, the Seeder and the
/// Summoner, shows a dash, "-", where its damage would stand and where its
/// DPS would, here and in the shop's stat block; every other kind's damage
/// is its number.
#[test]
fn a159_a_damage_of_0_is_a_dash_in_the_info_box_and_the_stat_block() {
    let damage = |lines: &[info_box::StatLine]| {
        lines
            .iter()
            .find(|line| line.name == "Damage")
            .map(|line| (line.value.clone(), line.base.clone()))
    };
    for level in [1, 2, 3] {
        let seeder = info_box::box_stats(UnitKind::Seeder, &[Tech::WideCanisters], level);
        assert_eq!(damage(&seeder), Some(("-".to_string(), None)), "{level}");
    }
    // Its DPS is a dash too, with no gain of a level; its other stats are
    // numbers, the splash radius its ground's.
    let seeder = info_box::box_stats(UnitKind::Seeder, &[], 1);
    for line in seeder.iter().filter(|line| line.value == "-") {
        assert_eq!((line.base.as_ref(), line.gain.as_ref()), (None, None));
    }
    for (name, value) in [
        ("DPS", "-"),
        ("HP", "900"),
        ("Range", "220"),
        ("Splash radius", "40"),
        ("Projectile speed", "125"),
    ] {
        assert!(
            seeder
                .iter()
                .any(|line| line.name == name && line.value == value),
            "{name} {value}"
        );
    }
    for kind in UnitKind::ALL {
        let lines = info_box::stat_lines(kind, &[], 1);
        let dash = damage(&lines).is_some_and(|(value, _)| value == "-");
        let none = matches!(kind, UnitKind::Seeder | UnitKind::Summoner);
        assert_eq!(dash, none, "{kind:?}");
    }
    assert!(TEXT.contains(&texts::NO_DAMAGE));

    // On screen: the info box of a pack of Seeders bought this round.
    let harness = started(|driver| {
        driver.edit(buy(UnitKind::Seeder));
        driver.screen.selection = vec![FIRST_NEW];
    });
    assert!(harness.query_all_by_label("Damage").count() >= 1);
    // Its damage and its DPS.
    assert_eq!(harness.query_all_by_label("-").count(), 2);

    // The shop's stat block, which is painted, not built of labels.
    let mut harness = started(|_| {});
    harness.get_by_label("Seeders").hover();
    harness.run_ok();
    let painted = painted_texts(&harness);
    assert!(painted.iter().any(|text| text.words == "-"), "{painted:?}");
}

/// Section 10.5 (R21.12): the Summoner's box and stat block have a dash for
/// its damage, its DPS and its attacks per second, and no projectile speed.
#[test]
fn r21_12_the_summoners_stats() {
    let lines = info_box::box_stats(UnitKind::Summoner, &[], 1);
    let shown: Vec<(&str, &str)> = lines
        .iter()
        .map(|line| (line.name, line.value.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("Damage", "-"),
            ("Attacks/s", "-"),
            ("DPS", "-"),
            ("HP", "1,200"),
            ("Armour", "0"),
            ("Move speed", "30"),
            ("Range", "200"),
        ]
    );
    // Another kind's attacks per second is never a dash.
    for kind in UnitKind::ALL {
        let lines = info_box::stat_lines(kind, &[], 1);
        let dash = lines
            .iter()
            .any(|line| line.name == "Attacks/s" && line.value == "-");
        assert_eq!(dash, kind == UnitKind::Summoner, "{kind:?}");
    }
}

/// Section 10.5, "Summoning" (R21.13, P78.1): the box of a Summoner says what
/// it summons, and while the pointer is on that line a card shows the stats
/// of its Thralls, at the pack's level and with its owner's techs; no other
/// kind's box has the line.
#[test]
fn r21_13_the_summoners_box_shows_its_thralls() {
    let words = "Summons 4 Thralls every 10 s";
    let state = |techs: &[Tech]| {
        let mut player = Driver::new().match_state.players[0].clone();
        player.techs = techs
            .iter()
            .map(|tech| sim::OwnedTech {
                kind: UnitKind::Summoner,
                tech: *tech,
            })
            .collect();
        player
    };
    let value = |lines: &[info_box::StatLine], name: &str| {
        let line = lines.iter().find(|line| line.name == name);
        line.map(|line| line.value.clone()).expect("the stat")
    };
    let plain = info_box::thrall_box_stats(&state(&[]), UnitKind::Summoner, 1).expect("a card");
    assert_eq!(value(&plain, "HP"), "400");
    assert_eq!(value(&plain, "Damage"), "120");
    let grown = info_box::thrall_box_stats(
        &state(&[Tech::HardenedFrame, Tech::RangedSpawns]),
        UnitKind::Summoner,
        2,
    )
    .expect("a card");
    // 400 x 2 x 6/5, and the range of Ranged Spawns.
    assert_eq!(value(&grown, "HP"), "960");
    assert_eq!(value(&grown, "Range"), "140");
    assert!(info_box::thrall_box_stats(&state(&[]), UnitKind::Seeder, 1).is_none());

    let mut harness = started(|driver| {
        driver.edit(buy(UnitKind::Summoner));
        driver.screen.selection = vec![FIRST_NEW];
    });
    assert!(harness.query_by_label("Thrall").is_none());
    let line = harness.get_by_label(words).rect();
    hover(&mut harness, line.center());
    let card = harness.get_by_label("Thrall").rect();
    assert!(card.right() < line.left(), "beside the box: {card:?}");
    for value in ["120", "0.5", "60.0", "400", "65", "30"] {
        assert!(harness.query_all_by_label(value).count() >= 1, "{value}");
    }

    let harness = started(|driver| {
        driver.edit(buy(UnitKind::Seeder));
        driver.screen.selection = vec![FIRST_NEW];
    });
    assert!(harness.query_by_label(words).is_none());

    // A281: the time is the pack owner's, a second less for each level of
    // Swift Summoning they have for the Summoner.
    assert_eq!(info_box::summons_words(0), words);
    assert_eq!(info_box::summons_words(1), "Summons 4 Thralls every 9 s");
    assert_eq!(info_box::summons_words(2), "Summons 4 Thralls every 8 s");
    assert_eq!(info_box::summons_words(3), "Summons 4 Thralls every 7 s");
    let harness = started(|driver| {
        let swift = sim::OwnedTech {
            kind: UnitKind::Summoner,
            tech: Tech::SwiftSummoning,
        };
        driver.match_state.players[0].techs.extend([swift; 2]);
        driver.edit(buy(UnitKind::Summoner));
        driver.screen.selection = vec![FIRST_NEW];
    });
    assert!(harness.query_by_label(words).is_none());
    assert!(
        harness
            .query_by_label("Summons 4 Thralls every 8 s")
            .is_some()
    );
}

/// Section 10.5, the shop (R21.13; AC145): the Summoner is the last item,
/// and its stat block holds, under its own stats and the heading "Each
/// Thrall", a Thrall's stats. The time between two Thralls is in the summary
/// and is not said again (A233).
#[test]
fn r21_13_the_shops_stat_block_of_the_summoner() {
    let mut harness = started(|_| {});
    harness.get_by_label("Summoner").scroll_to_me();
    harness.run_ok();
    harness.get_by_label("Summoner").hover();
    harness.run_ok();
    let painted = painted_texts(&harness);
    let last = |words: &str| {
        painted
            .iter()
            .rfind(|text| text.words == words)
            .unwrap_or_else(|| panic!("{words} in {painted:?}"))
            .rect
    };
    let line = last("Each Thrall");
    let summons = painted.iter().filter(|text| text.words.contains("ummons"));
    assert_eq!(summons.count(), 1, "{painted:?}");
    assert!(last("1,200").bottom() <= line.top());
    for value in ["120", "0.5", "60.0", "400", "65", "30"] {
        assert!(last(value).top() >= line.bottom() - 1.0, "{value}");
    }
    let dashes = painted.iter().filter(|text| text.words == "-").count();
    assert_eq!(dashes, 3, "damage, attacks per second and DPS");
    let window = harness.ctx.content_rect();
    assert!(last("30").bottom() <= window.bottom());
}

/// Section 10.5 with 10.1, "Times" (Q300, A198): the build timer in the
/// top bar warns for its last 15 seconds, from the moment it shows 0:15
/// until it shows 0:00: the time in the warning colour with the warning
/// sign beside it. At 0:16 it is drawn as before, and a build phase with no
/// time limit (against the AI, section 4.3) shows no timer and no warning.
/// The setting "Timer alert" is off here, so the top bar's sign is the only
/// one; the alert's own tests are in `tests_locked.rs`.
#[test]
fn q300_the_build_timer_warns_in_its_last_15_seconds() {
    let text_colour = crate::base::theme::colour(crate::base::theme::COLOURS.text);
    let started = |timer_left_ms: Option<u32>| {
        started(|driver| {
            driver.timer_left_ms = timer_left_ms;
            driver.fixture.settings.interface.timer_alert = false;
        })
    };
    for (ms, time) in [(16_000, "0:16"), (15_001, "0:16")] {
        let harness = started(Some(ms));
        assert!(harness.query_by_label(time).is_some(), "{ms} ms");
        assert!(!shows_warning(&harness, time), "{ms} ms");
        assert!(warning_signs(&harness).is_empty(), "{ms} ms");
        let painted = painted_texts(&harness);
        let timer = painted.iter().find(|text| text.words == time);
        assert_eq!(timer.map(|text| text.colour), Some(text_colour), "{ms} ms");
    }
    for (ms, time) in [(15_000, "0:15"), (9_001, "0:10"), (0, "0:00")] {
        let harness = started(Some(ms));
        assert!(harness.query_by_label("Build time").is_some(), "{ms} ms");
        assert!(harness.query_by_label(time).is_some(), "{ms} ms");
        assert!(shows_warning(&harness, time), "{ms} ms");
        assert_eq!(warning_signs(&harness).len(), 1, "{ms} ms");
    }
    let harness = started(None);
    assert!(harness.query_by_label("Build time").is_none());
    assert!(warning_signs(&harness).is_empty());
}

/// The level mark of the pack of `kind` on the field of `state`, with the
/// plan buying `levels`, in `stage`.
fn level_mark_of(
    state: &MatchState,
    levels: Vec<sim::UnitId>,
    stage: BuildStage,
    kind: UnitKind,
) -> LevelMark {
    let plan = sim::RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels,
        ..sim::RoundPlan::default()
    };
    let view = match_view(state, &plan, stage, false);
    let Place::Match(in_match) = &view.place else {
        panic!("a match");
    };
    let PhaseView::Build(phase) = &in_match.phase else {
        panic!("the build phase");
    };
    let build = Build::new(in_match, phase);
    let pack = build
        .planning
        .packs
        .iter()
        .find(|pack| pack.kind == kind)
        .expect("a pack of the kind");
    build.level_mark(pack)
}

/// Section 10.5, "The level line" (A188): a pack's label carries one diamond
/// for each level from level 2 to 5, any player's pack; from level 6 it
/// says "Lv N" instead, and at level 1 it carries nothing.
#[test]
fn a188_a_packs_label_carries_its_level() {
    let mut state = match_state();
    let mark =
        |state: &MatchState, kind| level_mark_of(state, Vec::new(), BuildStage::Planning, kind);
    assert_eq!(mark(&state, UnitKind::Striker).diamonds(), 0);
    state.players[0].packs[0].level = 2;
    state.players[1].packs[0].level = 5;
    assert_eq!(mark(&state, UnitKind::Striker).diamonds(), 2);
    assert_eq!(mark(&state, UnitKind::Artillery).diamonds(), 5);
    state.players[1].packs[0].level = 6;
    assert_eq!(mark(&state, UnitKind::Artillery).diamonds(), 0);
    assert_eq!(field_label(UnitKind::Striker, 1, true), "Strikers");
    assert_eq!(field_label(UnitKind::Striker, 5, true), "Strikers");
    assert_eq!(field_label(UnitKind::Striker, 6, true), "Strikers · Lv 6");
    assert_eq!(
        field_label(UnitKind::Artillery, 14, true),
        "Artillery · Lv 14"
    );
}

/// Section 10.5, "The level line" (A188): the label of an own pack that can
/// level (R17.10: 1,440 for Strikers at level 1) ends in the level-up
/// arrow while the player plans and after Lock in alike (A192), whatever
/// their gold, and never on another player's pack.
#[test]
fn a188_the_label_of_an_own_pack_that_can_level_carries_the_arrow() {
    let mut state = match_state();
    let mark = |state: &MatchState, stage, kind| level_mark_of(state, Vec::new(), stage, kind);
    state.players[0].packs[0].xp = 1_439;
    assert!(!mark(&state, BuildStage::Planning, UnitKind::Striker).can_level);
    state.players[0].packs[0].xp = 1_440;
    state.players[0].gold = 0;
    assert!(mark(&state, BuildStage::Planning, UnitKind::Striker).can_level);
    assert!(mark(&state, BuildStage::LockedIn, UnitKind::Striker).can_level);
    assert!(mark(&state, BuildStage::WaitingForPlans, UnitKind::Striker).can_level);
    // The Rangers have no experience; the opponent's Artillery has plenty.
    assert!(!mark(&state, BuildStage::Planning, UnitKind::Ranger).can_level);
    state.players[1].packs[0].xp = u32::MAX;
    assert!(!mark(&state, BuildStage::Planning, UnitKind::Artillery).can_level);
}

/// Section 10.5, "The level line" (A188; Q139): an own pack's label counts
/// the levels bought this round: with the experience of one level, buying
/// it leaves level 2 and no arrow; with that of two (1,440 and 5,760), the
/// arrow stays after the first.
#[test]
fn a188_a_label_counts_the_levels_bought_this_round() {
    let mut state = match_state();
    let bought = vec![sim::UnitId(STRIKERS.0)];
    state.players[0].packs[0].xp = 1_440;
    let one = level_mark_of(
        &state,
        bought.clone(),
        BuildStage::Planning,
        UnitKind::Striker,
    );
    assert_eq!((one.level, one.can_level), (2, false));
    state.players[0].packs[0].xp = 1_440 + 5_760;
    let two = level_mark_of(&state, bought, BuildStage::Planning, UnitKind::Striker);
    assert_eq!((two.level, two.can_level), (2, true));
    // Another player's plan is not known: their pack shows the level it had.
    let other = level_mark_of(
        &state,
        vec![sim::UnitId(STRIKERS.0)],
        BuildStage::Planning,
        UnitKind::Artillery,
    );
    assert_eq!(other.level, 1);
}

/// Section 10.5, "The shop": a new match shows the list from its top,
/// wherever the last match left it; within a match it stays where the
/// player scrolled it.
#[test]
fn section_10_5_the_shop_starts_at_its_top_in_a_new_match() {
    let chaff_top = |harness: &Harness<'_, Driver>| harness.get_by_label("Chaff").rect().top();
    let mut harness = started(|_| {});
    let at_top = chaff_top(&harness);
    harness.get_by_label("Summoner").scroll_to_me();
    harness.run_ok();
    let scrolled = chaff_top(&harness);
    assert!(
        scrolled < at_top,
        "the list scrolled: {scrolled} < {at_top}"
    );
    // The same match: where the player left it.
    harness.run_ok();
    assert_eq!(chaff_top(&harness), scrolled);
    // Another match.
    harness.state_mut().match_id = protocol::MatchId([8; 16]);
    harness.run_ok();
    assert_eq!(chaff_top(&harness), at_top);
}

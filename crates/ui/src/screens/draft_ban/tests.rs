//! Tests of the Draft/ban screen against SPECS.md section 10.4 (with 10.1,
//! 11 and R8.29), and the helpers the other screens of package 27 share in
//! their tests.

use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use session::Command;
use session::view::{BanStage, BanView, Banner, OnlineView, PhaseView, RevealedBan};
use settings::Action;
use sim::Slot;
use sim::data::{UnitKind, packs, rule_constants};

use super::*;
use crate::base::access::harness::{
    Fixture, SampleMatch, arrow_walk_across, check_screen, focused_stop, press, screen_harness,
    small_targets, tab_cycle, unnamed_controls,
};
use crate::base::context::{ScreenContext, ScreenRequest};
use crate::base::scale::SMALLEST_WINDOW;
use crate::frame::{AppRequest, UiInput};
use session::PresentationEvent;

// ---------------------------------------------------------------------------
// Helpers shared by the tests of package 27's screens.
// ---------------------------------------------------------------------------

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
        driven.screens.extend(requests.iter().copied());
        context.screen_requests.extend(requests);
    }
}

/// A harness at 100% in the smallest window that shows a screen through
/// [`Driven`].
pub(crate) fn driven_harness<'a, S: Default + 'a>(
    view: &'a session::view::View<'a>,
    fixture: Fixture,
    show: fn(&mut ScreenContext<'_, '_>, &mut S),
) -> Harness<'a, crate::base::access::harness::Shown<Driven<S>>> {
    let mut harness = screen_harness(
        view,
        fixture,
        100,
        SMALLEST_WINDOW,
        Driven::default(),
        drive(show),
    );
    harness.run_ok();
    harness
}

/// The name of the stop that has focus.
pub(crate) fn focused<S>(harness: &Harness<'_, S>) -> Option<String> {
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

/// The frame's input with the debug tools on (section 13.7).
pub(crate) fn with_debug_tools(fixture: Fixture) -> Fixture {
    let mut fixture = fixture;
    fixture.app.debug_tools = true;
    fixture
}

/// The checks of `check_screen` (R11.8 b and c, section 10.13) with the
/// debug tools on, which show the verification texts (section 10.1, Q203).
pub(crate) fn check_screen_with_debug_tools<S: 'static>(
    view: &session::view::View<'_>,
    make_state: impl Fn() -> S,
    show: fn(&mut ScreenContext<'_, '_>, &mut S),
) {
    let mut problems = Vec::new();
    for scale_percent in crate::base::scale::every_scale() {
        let mut harness = screen_harness(
            view,
            with_debug_tools(Fixture::default()),
            scale_percent,
            SMALLEST_WINDOW,
            make_state(),
            show,
        );
        if scale_percent == 100 {
            problems.extend(unnamed_controls(&harness));
        }
        problems.extend(small_targets(&harness));
        if let Err(problem) = tab_cycle(&mut harness) {
            problems.push(format!("{scale_percent}%: {problem}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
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

// ---------------------------------------------------------------------------
// The screen's views.
// ---------------------------------------------------------------------------

fn ban<'a>(picks: &'a [UnitKind], stage: BanStage<'a>) -> PhaseView<'a> {
    PhaseView::Ban(BanView {
        timer_left_ms: 18_000,
        picks,
        stage,
    })
}

const BERSERKER_PICKED: [UnitKind; 1] = [UnitKind::Berserker];
const TWO_PICKED: [UnitKind; 2] = [UnitKind::Berserker, UnitKind::Sniper];

// ---------------------------------------------------------------------------
// Texts and data.
// ---------------------------------------------------------------------------

/// The texts quote "2", the number of bans of R8.29: they hold while the
/// data does.
#[test]
fn r8_29_the_texts_name_the_number_of_bans_in_the_data() {
    assert_eq!(rule_constants().bans_per_player, 2);
    assert!(text(&HEADING).contains(" 2 "));
    assert!(text(&BAN_LIMIT).ends_with(" 2"));
    assert!(text(&YOUR_BANS).ends_with("/ 2"));
}

/// Section 10.4: the role is put together from data: category, melee or
/// projectile, splash, barrier, and "shoots down rockets" for the
/// Interceptor. Expected values from the table of section 12.1 and R8.33.
#[test]
fn section_10_4_the_role_is_put_together_from_data() {
    assert_eq!(role(UnitKind::Berserker), "Swarm, melee, splash");
    assert_eq!(role(UnitKind::Striker), "Ranged, bullet");
    assert_eq!(role(UnitKind::Ranger), "Ranged, laser");
    assert_eq!(role(UnitKind::Artillery), "Ranged, rocket, splash");
    assert_eq!(role(UnitKind::Sentinel), "Frontline, melee, splash");
    assert_eq!(role(UnitKind::Dragoon), "Frontline, bullet");
    assert_eq!(role(UnitKind::Shield), "Support, melee, barrier");
    assert_eq!(
        role(UnitKind::Interceptor),
        "Support, bullet, shoots down rockets"
    );
    assert_eq!(role(UnitKind::Chaff), "Swarm, melee");
}

/// Section 10.4: the detail line holds the role, HP, damage, range, attacks
/// per second, pack size and cost (sections 12.1 and 12.2).
#[test]
fn section_10_4_the_detail_line() {
    assert_eq!(
        detail(UnitKind::Berserker),
        "Swarm, melee, splash   ·   HP 1,000   ·   Damage 200   ·   Range 60   ·   \
         1.0 attacks per second   ·   Pack of 3   ·   200 gold"
    );
    assert!(detail(UnitKind::Ranger).contains("0.75 attacks per second"));
    assert!(detail(UnitKind::Sentinel).contains("HP 2,200"));
    assert!(detail(UnitKind::Sentinel).contains("0.8 attacks per second"));
    assert!(detail(UnitKind::Chaff).contains("Pack of 18   ·   100 gold"));
}

/// Every kind has a name of its own.
#[test]
fn every_kind_is_named() {
    let names: Vec<&str> = UnitKind::ALL.iter().map(|kind| kind_name(*kind)).collect();
    assert_eq!(names[UnitKind::Striker as usize], "Striker");
    assert_eq!(names[UnitKind::Interceptor as usize], "Interceptor");
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), UnitKind::COUNT);
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// R11.8: the screen passes the checks in each of its stages.
#[test]
fn r11_8_the_screen_passes_the_checks() {
    let sample = SampleMatch::new();
    let revealed = [
        RevealedBan {
            slot: Slot(0),
            kind: UnitKind::Berserker,
        },
        RevealedBan {
            slot: Slot(1),
            kind: UnitKind::Artillery,
        },
    ];
    for phase in [
        ban(&[], BanStage::Choosing),
        ban(&BERSERKER_PICKED, BanStage::Choosing),
        ban(&TWO_PICKED, BanStage::Confirmed),
        ban(&BERSERKER_PICKED, BanStage::Revealed(&revealed)),
    ] {
        let view = sample.view(phase, OnlineView::default());
        check_screen(&view, State::default, show);
    }
}

/// Section 10.4: 13 cards in the order of section 12.2; the cards are one
/// stop, then Confirm bans; focus starts on the first card (section 10.1).
#[test]
fn section_10_4_thirteen_cards_in_order_as_one_stop() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&[], BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(focused(&harness).as_deref(), Some("Chaff, Tier 1"));
    for row in packs() {
        let label = format!("{}, Tier {}", kind_name(row.kind), row.tier);
        assert!(shows(&harness, &label), "no card `{label}`");
    }
    assert_eq!(stops(&mut harness), ["Chaff, Tier 1", "Confirm bans"]);
    assert!(shows(&harness, "Choose up to 2 kinds to ban"));
    assert!(shows(&harness, "0:18"), "the timer");
    assert!(shows(&harness, "Your bans: 0 / 2"));
}

/// Section 10.4, Controls: the arrow keys move between cards, in the order
/// of section 12.2 with Left and Right, by rows with Up and Down; the detail
/// line follows the focused card.
#[test]
fn section_10_4_the_arrow_keys_move_between_cards() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&[], BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows_part(&harness, "Pack of 18"), "Chaff's detail line");
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused(&harness).as_deref(), Some("Skirmisher, Tier 1"));
    assert!(
        shows_part(&harness, "Pack of 12"),
        "Skirmisher's detail line"
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(focused(&harness).as_deref(), Some("Chaff, Tier 1"));
    // Down: from the row of tier 1 to the row of tier 2, and back up.
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    let below = focused(&harness).expect("a card has focus");
    assert!(below.ends_with("Tier 2"), "{below}");
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(focused(&harness).as_deref(), Some("Chaff, Tier 1"));
    // Right from the last card of the order stays on it.
    for _ in 0..20 {
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    }
    assert_eq!(focused(&harness).as_deref(), Some("Shield, Tier 3"));
}

/// R11.8 (b) with section 10.1: Left and Right reach all 13 cards, in the
/// order of section 12.2, and stop at the first and the last; a banned card
/// is reached like any other.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_card() {
    let sample = SampleMatch::new();
    let view = sample.view(
        ban(&BERSERKER_PICKED, BanStage::Choosing),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let cards = arrow_walk_across(&mut harness).expect("a sound group");
    let expected: Vec<String> = packs()
        .iter()
        .map(|row| format!("{}, ", kind_name(row.kind)))
        .collect();
    assert_eq!(cards.len(), expected.len(), "{cards:?}");
    for (card, name) in cards.iter().zip(&expected) {
        assert!(card.starts_with(name.as_str()), "{card} for {name}");
    }
}

/// The fills of every card drawn in the last frame: rectangles of a card's
/// size, as painted.
fn card_fills<S>(harness: &Harness<'_, S>) -> Vec<egui::Color32> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Color32>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            egui::Shape::Rect(rect)
                if (rect.rect.size() - CARD_SIZE).length() < 0.01
                    && rect.fill != egui::Color32::TRANSPARENT =>
            {
                out.push(rect.fill);
            }
            _ => {}
        }
    }
    let mut fills = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut fills);
    }
    fills
}

/// Section 10.1, "Disabled controls": once the bans are confirmed the cards
/// lock, so they are drawn whole at 50% opacity, as a disabled control is;
/// while choosing they are drawn at full opacity (R32-b).
#[test]
fn section_10_1_locked_cards_are_drawn_at_half_opacity() {
    let sample = SampleMatch::new();
    for (stage, alpha) in [(BanStage::Choosing, 255), (BanStage::Confirmed, 128)] {
        let view = sample.view(ban(&TWO_PICKED, stage), OnlineView::default());
        let harness = driven_harness(&view, Fixture::default(), show);
        let fills = card_fills(&harness);
        assert_eq!(fills.len(), 13, "{stage:?}: {fills:?}");
        for fill in fills {
            assert!(
                fill.a().abs_diff(alpha) <= 1,
                "{stage:?}: a card filled {fill:?}"
            );
        }
    }
}

/// Section 10.4, Controls: Space or Enter toggles a ban.
#[test]
fn section_10_4_space_or_enter_toggles_a_ban() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&[], BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Space);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        harness.state().state.commands,
        [
            Command::ToggleBan(UnitKind::Chaff),
            Command::ToggleBan(UnitKind::Skirmisher)
        ]
    );
}

/// Section 10.4, Choosing: a banned card carries a cross and the word
/// BANNED; a third pick is refused with "You can ban 2", and nothing is
/// sent; taking back a pick is always possible.
#[test]
fn section_10_4_a_third_pick_is_refused() {
    let sample = SampleMatch::new();
    let view = sample.view(ban(&TWO_PICKED, BanStage::Choosing), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Berserker, BANNED"));
    assert!(shows(&harness, "Sniper, BANNED"));
    assert!(shows(&harness, "Your bans: 2 / 2"));
    harness.get_by_label("Striker, Tier 2").click();
    harness.run_ok();
    assert!(harness.state().state.commands.is_empty());
    assert!(shows(&harness, "You can ban 2"));
    harness.get_by_label("Sniper, BANNED").click();
    harness.run_ok();
    assert_eq!(
        harness.state().state.commands,
        [Command::ToggleBan(UnitKind::Sniper)]
    );
    assert!(
        !shows(&harness, "You can ban 2"),
        "an accepted toggle clears it"
    );
}

/// Section 10.4, Controls: Enter on Confirm bans confirms.
#[test]
fn section_10_4_confirm_bans() {
    let sample = SampleMatch::new();
    let view = sample.view(
        ban(&BERSERKER_PICKED, BanStage::Choosing),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("Confirm bans"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().state.commands, [Command::ConfirmBans]);
}

/// Section 10.4, Confirmed: the cards lock and Confirm bans with them; the
/// banner reads "Waiting for the other player" (section 10.1).
#[test]
fn section_10_4_confirmed_locks_the_cards() {
    let sample = SampleMatch::new();
    let online = OnlineView {
        banner: Some(Banner::WaitingForOthers),
        ..OnlineView::default()
    };
    let view = sample.view(ban(&BERSERKER_PICKED, BanStage::Confirmed), online);
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(stops(&mut harness).is_empty(), "nothing can be changed");
    assert!(shows(&harness, "Waiting for the other player"));
    assert!(shows(&harness, "Berserker, BANNED"));
    harness.get_by_label("Chaff, Tier 1").click();
    harness.run_ok();
    assert!(harness.state().state.commands.is_empty());
}

/// Section 10.4 and 10.1 (Q194): Draft/ban has no match top bar, so no LP
/// strip; the banner keeps its place at the top centre of the screen.
#[test]
fn q194_no_top_bar_and_the_banner_at_the_top_centre() {
    let sample = SampleMatch::new();
    let online = OnlineView {
        banner: Some(Banner::Disconnected { slot: Slot(1) }),
        ..OnlineView::default()
    };
    let view = sample.view(ban(&BERSERKER_PICKED, BanStage::Choosing), online);
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "2,602 LP"), "no LP strip");
    assert!(!shows(&harness, "2,868 LP"), "no LP strip");
    at_top_centre(&harness, "Halcyon disconnected");
    let heading = harness.get_by_label("Choose up to 2 kinds to ban").rect();
    let banner = harness.get_by_label("Halcyon disconnected").rect();
    assert!(banner.bottom() <= heading.top(), "above the heading");
}

/// Section 10.4, Revealed: every player's bans on the cards, each with the
/// banning player's swatch and name (section 10.1: a team is a swatch and a
/// name).
#[test]
fn section_10_4_revealed_shows_who_banned_what() {
    let sample = SampleMatch::new();
    let revealed = [
        RevealedBan {
            slot: Slot(0),
            kind: UnitKind::Berserker,
        },
        RevealedBan {
            slot: Slot(1),
            kind: UnitKind::Artillery,
        },
        RevealedBan {
            slot: Slot(1),
            kind: UnitKind::Berserker,
        },
    ];
    let view = sample.view(
        ban(&BERSERKER_PICKED, BanStage::Revealed(&revealed)),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Berserker, BANNED"));
    assert!(shows(&harness, "Artillery, BANNED"));
    assert!(shows(&harness, "Striker, Tier 2"));
    // The names under the cards: Kestrel once, Halcyon twice; there is no
    // LP strip (Q194).
    assert_eq!(harness.query_all_by_label("Kestrel").count(), 1);
    assert_eq!(harness.query_all_by_label("Halcyon").count(), 2);
}

/// The screen draws nothing when the view is not in the Ban phase.
#[test]
fn nothing_outside_the_ban_phase() {
    let view = session::view::View {
        place: session::view::Place::Menu,
        online: OnlineView::default(),
    };
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "Confirm bans"));
}

//! Tests of the Battle screen against SPECS.md sections 10.6, 7.5 and 7.7
//! (with 10.1, 10.11, 11 and 12.10).

use camera::{Camera, Eased, ViewRect, WorldPoint, world_to_screen};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::message::{BattleSpeed, SeatKind};
use session::view::{
    BattleView, ChatLine, ChatView, OnlineView, PhaseView, Place, PlayMode, SyncLine, TickFraction,
    View,
};
use session::{Command, PresentationEvent};
use settings::{Action, Bindings};
use sim::data::UnitKind;
use sim::{BattleEvent, BattleState, Fx, PlacedPack, Slot, UnitId, Vec2};

use super::*;
use crate::base::access::harness::{
    Driven, Fixture, LargerMatch, SampleMatch, arrow_walk_across, check_screen,
    check_screen_with_debug_tools, chord, click, commands, drive, driven_harness, focused_label,
    press, shows, shows_part, stops, with_debug_tools,
};
use crate::base::context::ScreenContext;
use crate::base::pieces::{ChatState, show_chat};

// Package 61's tests, of the tutorial's coach on this screen (section
// 10.17), are in a file of their own beside this one, a child of this
// module as the Build screen's are.
#[path = "tests_coach.rs"]
mod coach;

// ---------------------------------------------------------------------------
// A battle to show.
// ---------------------------------------------------------------------------

fn at(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

fn placed(kind: UnitKind, centre: Vec2, slot: u8, counter: u32) -> PlacedPack {
    PlacedPack {
        kind,
        centre,
        rotated: false,
        first_unit_id: UnitId((u32::from(slot) << UnitId::COUNTER_BITS) | counter),
        round: 1,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    }
}

/// Kestrel (slot 0): Strikers (units 1 to 3) and Shields (units 4 and 5);
/// Halcyon (slot 1): Sentinels (units 1 and 2 of slot 1).
pub(crate) fn sample_battle(sample: &SampleMatch) -> BattleState {
    let mut state = sample.state.clone();
    state.players[0].packs = vec![
        placed(UnitKind::Striker, at(300, 800), 0, 1),
        placed(UnitKind::Shield, at(300, 900), 0, 4),
    ];
    state.players[1].packs = vec![placed(UnitKind::Sentinel, at(660, 840), 1, 1)];
    sim::state::create_battle(&state, 7)
}

fn battle_phase(battle: &BattleState, speed_in_use: BattleSpeed) -> PhaseView<'_> {
    PhaseView::Battle(BattleView {
        round: 3,
        attempt: 0,
        battle,
        previous_positions: &[],
        tick_fraction: TickFraction {
            numerator: 0,
            denominator: 1,
        },
        speed_in_use,
    })
}

fn online(sync: Option<SyncLine>) -> OnlineView<'static> {
    OnlineView {
        sync,
        ..OnlineView::default()
    }
}

fn set_mode(view: &mut View<'_>, mode: PlayMode) {
    if let Place::Match(in_match) = &mut view.place {
        in_match.mode = mode;
    }
}

fn set_speeds(view: &mut View<'_>, local: BattleSpeed, other: BattleSpeed) {
    if let Place::Match(in_match) = &mut view.place {
        in_match.players[0].speed = local;
        in_match.players[1].speed = other;
    }
}

/// A camera over the middle of the duel arena (960 by 1,680), 1,000 world
/// units high, not turned.
fn camera() -> Camera {
    fn still<T: Copy>(value: T) -> Eased<T> {
        Eased {
            current: value,
            target: value,
        }
    }
    Camera {
        focus: still(WorldPoint { x: 480.0, y: 840.0 }),
        view_height: still(1000.0),
        rotation: still(0.0),
        ..Camera::default()
    }
}

pub(crate) fn fixture() -> Fixture {
    Fixture {
        camera: camera(),
        ..Fixture::default()
    }
}

/// Where a unit's centre is on the screen, in points at 100%.
fn on_screen(view: ViewRect, pos: Vec2) -> egui::Pos2 {
    let point = WorldPoint {
        x: pos.x.raw() as f32 / 65536.0,
        y: pos.y.raw() as f32 / 65536.0,
    };
    let screen = world_to_screen(&camera(), view, point);
    egui::pos2(screen.x, screen.y)
}

fn unit_pos(battle: &BattleState, id: u32) -> Vec2 {
    battle.unit(UnitId(id)).expect("the unit").pos
}

const HALCYON_FIRST: u32 = (1 << UnitId::COUNTER_BITS) | 1;

// ---------------------------------------------------------------------------
// Numbers and words.
// ---------------------------------------------------------------------------

/// Section 10.6: the battle clock counts down from 3:00 in battle time (the
/// longest battle, 5,400 ticks at 30 a second, R8.15 and R6.4).
#[test]
fn section_10_6_the_battle_clock_counts_down_from_3_00() {
    assert_eq!(clock(battle_clock_ms(0, 5_400)), "3:00");
    assert_eq!(clock(battle_clock_ms(1, 5_400)), "3:00");
    assert_eq!(clock(battle_clock_ms(30, 5_400)), "2:59");
    // Tick 690: 4,710 ticks left, 157 s.
    assert_eq!(clock(battle_clock_ms(690, 5_400)), "2:37");
    assert_eq!(clock(battle_clock_ms(5400, 5_400)), "0:00");
    assert_eq!(clock(battle_clock_ms(10_000, 5_400)), "0:00");
}

/// R7.18: the speeds step 1, 2, 4 and stop at the ends.
#[test]
fn r7_18_speed_steps() {
    assert_eq!(step_speed(BattleSpeed::X1, true), Some(BattleSpeed::X2));
    assert_eq!(step_speed(BattleSpeed::X2, true), Some(BattleSpeed::X4));
    assert_eq!(step_speed(BattleSpeed::X4, true), None);
    assert_eq!(step_speed(BattleSpeed::X4, false), Some(BattleSpeed::X2));
    assert_eq!(step_speed(BattleSpeed::X1, false), None);
    assert_eq!(speed_words(BattleSpeed::X4), "4x");
}

/// Section 7.5: the words of the sync line.
#[test]
fn section_7_5_the_sync_line() {
    assert_eq!(
        sync_words(SyncLine::InSync { tick: 1560 }),
        ("In sync (tick 1,560)".to_string(), false)
    );
    assert_eq!(
        sync_words(SyncLine::WaitingForCheck),
        ("Waiting for the other player's check".to_string(), false)
    );
    assert_eq!(
        sync_words(SyncLine::ResultsDiffer),
        ("Results differ".to_string(), true),
        "an alert, drawn with a warning sign (R11.4)"
    );
}

/// The card's numbers: HP rounded up, so a living unit never shows 0;
/// summed statistics cut down.
#[test]
fn section_10_6_numbers_on_the_card() {
    assert_eq!(hp(Fx::from_int(870)), "870");
    assert_eq!(hp(Fx::from_raw(1)), "1");
    assert_eq!(hp(Fx::from_decimal(13005, 10)), "1,301");
    assert_eq!(raw_sum(i64::from(Fx::from_int(2930).raw()) + 5), "2,930");
    assert_eq!(units_words(8), "8 units");
    assert_eq!(units_words(1), "1 unit");
    assert_eq!(units_words(0), "0 units");
}

/// R7.18: the sentence names the player's own choice, the speed in use, and,
/// when the two differ, who chose the slower speed; the AI is not a player
/// who chooses.
#[test]
fn r7_18_the_speed_sentence() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    set_speeds(&mut view, BattleSpeed::X2, BattleSpeed::X1);
    let Place::Match(in_match) = &view.place else {
        unreachable!()
    };
    assert_eq!(
        speed_sentence(in_match, BattleSpeed::X1),
        "Your choice: 2x.  In use: 1x.  Halcyon chose 1x."
    );
    assert_eq!(
        speed_sentence(in_match, BattleSpeed::X2),
        "Your choice: 2x.  In use: 2x."
    );
    let mut against_ai = view.clone();
    if let Place::Match(in_match) = &mut against_ai.place {
        in_match.players[1].kind = SeatKind::Ai;
        assert_eq!(
            speed_sentence(in_match, BattleSpeed::X1),
            "Your choice: 2x.  In use: 1x."
        );
    }
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// R11.8: the screen passes the checks online, against the AI, in a replay
/// and in the sandbox.
#[test]
fn r11_8_the_screen_passes_the_checks() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    for (mode, sync) in [
        (PlayMode::Online, Some(SyncLine::InSync { tick: 690 })),
        (PlayMode::Online, Some(SyncLine::ResultsDiffer)),
        (PlayMode::AgainstAi, None),
        (PlayMode::Replay, None),
        (PlayMode::Sandbox, None),
    ] {
        let mut view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(sync));
        set_mode(&mut view, mode);
        check_screen(&view, State::default, show);
        check_screen_with_debug_tools(&view, State::default, show);
    }
}

/// Section 10.6 and 10.1: the top bar holds "Round n", the battle clock and
/// every player's LP; the status row is the only place with controls, the
/// speed buttons as one stop; the screen opens with no control focused
/// (section 12.10). The arena view is everything between the bars.
#[test]
fn section_10_6_the_bars_and_the_arena_view() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(
        battle_phase(&battle, BattleSpeed::X1),
        online(Some(SyncLine::InSync { tick: 690 })),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    assert_eq!(focused_label(&harness), None, "no control focused at first");
    for label in [
        "Round 3",
        "Battle clock",
        "3:00",
        "2,602 LP",
        "2,868 LP",
        "Speed",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert!(shows_part(&harness, "Your choice: 1x."));
    // The test harness draws inside a margin of 8 points: the region is
    // 1,264 x 704 from (8, 8). The bars take 40 each.
    assert_eq!(
        harness.state().state.arena_view,
        ViewRect {
            x: 8.0,
            y: 48.0,
            width: 1264.0,
            height: 624.0
        }
    );
    assert_eq!(stops(&mut harness), ["1x"]);
}

/// Sections 7.5, 10.1 and 10.6 (Q203): the sync line shows only while the
/// debug tools are on; without them a player sees none of its three states.
#[test]
fn q203_the_sync_line_only_with_the_debug_tools() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    for (line, words) in [
        (SyncLine::InSync { tick: 690 }, "In sync (tick 690)"),
        (
            SyncLine::WaitingForCheck,
            "Waiting for the other player's check",
        ),
        (SyncLine::ResultsDiffer, "Results differ"),
    ] {
        let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(Some(line)));
        let harness = driven_harness(&view, fixture(), show);
        assert!(!shows(&harness, words), "`{words}` without the debug tools");
        assert!(shows(&harness, "Speed"), "the status row is still there");
        let harness = driven_harness(&view, with_debug_tools(fixture()), show);
        assert!(shows(&harness, words), "`{words}` with the debug tools");
    }
}

/// Section 7.5: the sync line is not shown against the AI or in a replay,
/// even with the debug tools on.
#[test]
fn section_7_5_no_sync_line_against_the_ai_or_in_a_replay() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    for mode in [PlayMode::AgainstAi, PlayMode::Replay] {
        let mut view = sample.view(
            battle_phase(&battle, BattleSpeed::X1),
            online(Some(SyncLine::InSync { tick: 690 })),
        );
        set_mode(&mut view, mode);
        let harness = driven_harness(&view, with_debug_tools(fixture()), show);
        assert!(!shows(&harness, "In sync (tick 690)"), "{mode:?}");
        assert!(shows(&harness, "Speed"), "{mode:?}");
    }
}

/// Section 10.6: at the lower left of the arena view, each player's swatch,
/// name and count of living units.
#[test]
fn section_10_6_each_players_living_units() {
    let sample = SampleMatch::new();
    let mut battle = sample_battle(&sample);
    let striker = battle.unit_mut(UnitId(1)).expect("a Striker");
    striker.alive = false;
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let harness = driven_harness(&view, fixture(), show);
    // Kestrel: 2 Strikers and 2 Shields alive; Halcyon: 2 Sentinels.
    assert_eq!(harness.query_all_by_label("4 units").count(), 1);
    assert_eq!(harness.query_all_by_label("2 units").count(), 1);
    let four = harness.get_by_label("4 units").rect();
    let two = harness.get_by_label("2 units").rect();
    assert!(four.left() < two.left(), "the local player first");
    assert!(four.bottom() <= 680.0 && four.top() > 600.0, "{four:?}");
}

/// What a frame of the screen and the closed chat over it keep.
#[derive(Debug, Default)]
struct WithChat {
    battle: State,
    chat: ChatState,
}

fn battle_with_chat(context: &mut ScreenContext<'_, '_>, state: &mut WithChat) {
    show(context, &mut state.battle);
    show_chat(context, &mut state.chat);
}

/// Section 10.6: the counts stand above the chat lines (section 10.11),
/// which the router draws at the lower left.
#[test]
fn section_10_6_the_counts_stand_above_the_chat_lines() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let lines = [ChatLine {
        from: Slot(1),
        text: "nice wall of Sentinels".to_string(),
        at_ms: 0,
    }];
    let online = OnlineView {
        chat: Some(ChatView {
            lines: &lines,
            muted: [false; Slot::COUNT],
        }),
        ..OnlineView::default()
    };
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online);
    let mut harness = driven_harness(&view, fixture(), battle_with_chat);
    harness.run_ok();
    let counts = harness.get_by_label("5 units").rect();
    let chat = harness.get_by_label("nice wall of Sentinels").rect();
    assert!(counts.bottom() <= chat.top(), "{counts:?} over {chat:?}");
}

/// R7.18: the speed buttons send the chosen speed; the player's own choice
/// sends nothing; `battle.speed_up` and `battle.speed_down` step from the
/// player's choice.
#[test]
fn r7_18_the_speed_control() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    set_speeds(&mut view, BattleSpeed::X2, BattleSpeed::X1);
    let mut harness = driven_harness(&view, fixture(), show);
    assert!(shows_part(&harness, "Halcyon chose 1x."));
    click(&mut harness, "4x");
    click(&mut harness, "2x");
    harness.state_mut().state.actions = vec![Action::BattleSpeedUp];
    harness.run_ok();
    harness.state_mut().state.actions = vec![Action::BattleSpeedDown];
    harness.run_ok();
    assert_eq!(
        commands(&harness),
        [
            Command::SetSpeed(BattleSpeed::X4),
            Command::SetSpeed(BattleSpeed::X4),
            Command::SetSpeed(BattleSpeed::X1),
        ]
    );
}

/// Section 10.1: the speed buttons are one stop that starts on the
/// player's choice; Left and Right move inside it, Enter chooses.
#[test]
fn section_10_1_the_speed_buttons_by_keyboard() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut view = sample.view(battle_phase(&battle, BattleSpeed::X2), online(None));
    set_speeds(&mut view, BattleSpeed::X2, BattleSpeed::X2);
    let mut harness = driven_harness(&view, fixture(), show);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("2x"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("4x"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(commands(&harness), [Command::SetSpeed(BattleSpeed::X4)]);
}

/// Section 10.6 (Q301): each speed button's tooltip names the keys of
/// `battle.speed_up` and `battle.speed_down` as bound at that moment, in
/// the form of the Build toolbar's tooltips; the keys step the speed, so
/// all three buttons carry the same tooltip. A key that is not bound shows
/// "unbound".
#[test]
fn q301_the_speed_tooltip_names_the_bound_keys() {
    let defaults = Bindings::defaults();
    assert_eq!(speed_tooltip(&defaults), "Faster: ] · Slower: [");
    let mut rebound = Bindings::defaults();
    rebound.slots[Action::BattleSpeedUp as usize] = [None, Some(chord("Ctrl+KeyF"))];
    rebound.slots[Action::BattleSpeedDown as usize] = [None, None];
    assert_eq!(speed_tooltip(&rebound), "Faster: Ctrl+F · Slower: unbound");
}

/// Section 10.6 (Q301): hovering a speed button, or giving it focus, shows
/// that tooltip on the screen, and it follows a rebinding; a replay's speed
/// buttons, the same control, show it too.
#[test]
fn q301_hovering_a_speed_button_shows_its_keys() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut rebound = fixture();
    rebound.settings.controls.bindings.slots[Action::BattleSpeedUp as usize] =
        [Some(chord("KeyF")), None];
    for (fixture, tip) in [
        (fixture(), "Faster: ] · Slower: ["),
        (rebound, "Faster: F · Slower: ["),
    ] {
        for mode in [PlayMode::Online, PlayMode::Replay] {
            set_mode(&mut view, mode);
            for button in ["1x", "2x", "4x"] {
                let mut harness = driven_harness(&view, fixture.clone(), show);
                harness
                    .ctx
                    .all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
                assert!(!shows(&harness, tip), "{mode:?} {button}");
                harness.get_by_label(button).hover();
                harness.run_ok();
                harness.run_ok();
                assert!(shows(&harness, tip), "{mode:?} {button}: {tip}");
            }
        }
    }
    // By keyboard: the focused button shows it too (section 10.1, W7).
    set_mode(&mut view, PlayMode::Online);
    let mut harness = driven_harness(&view, fixture(), show);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("1x"));
    harness.run_ok();
    assert!(shows(&harness, "Faster: ] · Slower: ["));
}

/// R11.8 (b) with section 10.1: inside the speed buttons Left and Right
/// reach 1x, 2x and 4x and stop at both ends.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_speed_button() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        arrow_walk_across(&mut harness).expect("a sound group"),
        ["1x", "2x", "4x"]
    );
}

/// Section 13.7: in the sandbox the speed is its own, and there is no speed
/// control.
#[test]
fn section_10_6_no_speed_control_in_the_sandbox() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    set_mode(&mut view, PlayMode::Sandbox);
    let mut harness = driven_harness(&view, fixture(), show);
    assert!(!shows(&harness, "Speed"));
    assert!(stops(&mut harness).is_empty());
    harness.state_mut().state.actions = vec![Action::BattleSpeedUp];
    harness.run_ok();
    assert!(commands(&harness).is_empty());
}

/// Section 10.6: a hovered unit shows a card with its kind, HP of maximum,
/// barrier HP if any, the owner's swatch and name, and its damage dealt,
/// soaked and kills this round.
#[test]
fn section_10_6_a_hovered_unit_shows_its_card() {
    let sample = SampleMatch::new();
    let mut battle = sample_battle(&sample);
    let shield_id = UnitId(4);
    let shield = battle.unit_mut(shield_id).expect("a Shield");
    shield.hp = Fx::from_int(870);
    shield.barrier_hp = Fx::from_int(1640);
    shield.damage_dealt = i64::from(Fx::from_int(120).raw());
    shield.damage_soaked = i64::from(Fx::from_int(2930).raw());
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let arena = harness.state().state.arena_view;
    harness.hover_at(on_screen(arena, unit_pos(&battle, 4)));
    harness.run_ok();
    for label in [
        "Shield",
        "HP 870 of 1,300",
        "Barrier 1,640 of 3,500",
        "This round",
        "dealt 120 · soaked 2,930 · kills 0",
        // UI16: the pack's level, and the pack's line: no earlier round
        // in this match state, so the match is this round.
        "Lv 1",
        "Pack · round: dealt 120, kills 0 · match: dealt 120, kills 0",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    // A128: the unit whose card shows gets its range circle.
    let carded = |harness: &egui_kittest::Harness<'_, _>| {
        let shown: &crate::base::access::harness::Shown<Driven<State>> = harness.state();
        shown.out.world.carded_units.first().copied()
    };
    assert_eq!(carded(&harness), Some(shield_id));
    assert_eq!(
        harness.query_all_by_label("Kestrel").count(),
        3,
        "card, LP strip, counts"
    );
    // A Sentinel has no barrier.
    harness.hover_at(on_screen(arena, unit_pos(&battle, HALCYON_FIRST)));
    harness.run_ok();
    assert!(shows(&harness, "Sentinel"));
    assert!(shows(&harness, "HP 2,200 of 2,200"));
    assert!(!shows_part(&harness, "Barrier"));
    // Away from every unit: no card.
    harness.hover_at(egui::pos2(20.0, 300.0));
    harness.run_ok();
    assert!(!shows(&harness, "This round"));
    assert_eq!(carded(&harness), None);
}

/// Section 10.6 (A152, A159): the card has "a line naming its statuses when
/// it has any, in this order and separated by " · ": "Poison xN" with N its
/// `poison_stacks` when that is above 0, "Burning" when its `burn_ticks` is
/// above 0, "Frozen" when its `frozen_ticks` is above 0".
#[test]
fn section_10_6_the_card_names_the_units_statuses() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut unit = battle.unit(UnitId(HALCYON_FIRST)).expect("a unit").clone();
    assert_eq!(statuses(&unit, false), None, "no status, no line");
    // What builds up to a status is not one: frost before it freezes, the
    // fire of a burning ground, a slow.
    unit.frost_ticks = 44;
    unit.fire_ticks = 14;
    unit.slow_ticks = 2;
    assert_eq!(statuses(&unit, false), None);
    unit.frozen_ticks = 22;
    assert_eq!(statuses(&unit, false).as_deref(), Some("Frozen"));
    unit.poison_stacks = 3;
    assert_eq!(
        statuses(&unit, false).as_deref(),
        Some("Poison x3 · Frozen")
    );
    unit.burn_ticks = 1;
    assert_eq!(
        statuses(&unit, false).as_deref(),
        Some("Poison x3 · Burning · Frozen")
    );
    unit.poison_stacks = 0;
    unit.frozen_ticks = 0;
    assert_eq!(statuses(&unit, false).as_deref(), Some("Burning"));
    unit.frozen_ticks = 3;
    unit.acid_ticks = 1;
    assert_eq!(
        statuses(&unit, false).as_deref(),
        Some("Burning · Frozen · On acid")
    );
    for entry in [&CARD_POISON, &CARD_BURNING, &CARD_FROZEN, &CARD_ON_ACID] {
        assert!(TEXT.contains(entry), "{}", entry.key);
    }

    // On screen: the hovered unit's card shows the line, and a unit with no
    // status shows none.
    let mut battle = sample_battle(&sample);
    let hurt = battle.unit_mut(UnitId(HALCYON_FIRST)).expect("a Sentinel");
    hurt.poison_stacks = 2;
    hurt.frozen_ticks = 5;
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let arena = harness.state().state.arena_view;
    harness.hover_at(on_screen(arena, unit_pos(&battle, HALCYON_FIRST)));
    harness.run_ok();
    assert!(shows(&harness, "Sentinel"));
    assert!(shows(&harness, "Poison x2 · Frozen"));
    harness.hover_at(on_screen(arena, unit_pos(&battle, 4)));
    harness.run_ok();
    assert!(shows(&harness, "Shield"));
    assert!(!shows_part(&harness, "Poison"));
    assert!(!shows_part(&harness, "Frozen"));
}

/// Section 10.6 (R21.16): the card of a Summoner whose owner has Necromancy
/// has the line "Soul essence N / 15", also at 0; without the tech, and for
/// any other kind, there is none.
#[test]
fn section_10_6_the_card_shows_a_summoners_soul_essence() {
    let sample = SampleMatch::new();
    let battle_with = |techs: Vec<sim::OwnedTech>| {
        let mut state = sample.state.clone();
        state.players[0].packs = vec![
            placed(UnitKind::Summoner, at(300, 800), 0, 1),
            placed(UnitKind::Shield, at(300, 900), 0, 2),
        ];
        state.players[0].techs = techs;
        state.players[1].packs = vec![placed(UnitKind::Summoner, at(660, 200), 1, 1)];
        state.players[1].techs = Vec::new();
        sim::state::create_battle(&state, 7)
    };
    let necromancy = sim::OwnedTech {
        kind: UnitKind::Summoner,
        tech: sim::Tech::Necromancy,
    };
    let mut battle = battle_with(vec![necromancy]);
    let line = |battle: &BattleState, id: u32| {
        soul_essence(battle, battle.unit(UnitId(id)).expect("a unit"))
    };
    assert_eq!(line(&battle, 1).as_deref(), Some("Soul essence 0 / 15"));
    assert_eq!(line(&battle, 2), None, "a Shield");
    assert_eq!(line(&battle, HALCYON_FIRST), None, "without the tech");
    battle.unit_mut(UnitId(1)).expect("a Summoner").essence = 9;
    assert!(TEXT.contains(&CARD_ESSENCE));

    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let arena = harness.state().state.arena_view;
    harness.hover_at(on_screen(arena, unit_pos(&battle, 1)));
    harness.run_ok();
    assert!(shows(&harness, "Soul essence 9 / 15"));
}

/// Section 10.6 (R21.19): the card of a spawn whose owner has Soul Link says
/// what the link adds, 5% for each other living spawn of the owner, after
/// its statuses; with no other spawn, without the tech and for a unit that
/// is no spawn the words are left out.
#[test]
fn section_10_6_the_card_shows_what_soul_link_adds() {
    let sample = SampleMatch::new();
    let fought = |tech: bool, summoners: i32| {
        let mut state = sample.state.clone();
        state.players[0].packs = (0..summoners)
            .map(|index| {
                let id = index.unsigned_abs() + 1;
                placed(UnitKind::Summoner, at(300 + 100 * index, 1000), 0, id)
            })
            .collect();
        state.players[1].packs = vec![placed(UnitKind::Shield, at(660, 200), 1, 1)];
        state.players[0].techs = Vec::new();
        if tech {
            state.players[0].techs.push(sim::OwnedTech {
                kind: UnitKind::Summoner,
                tech: sim::Tech::SoulLink,
            });
        }
        let mut battle = sim::state::create_battle(&state, 7);
        // Until each Summoner has its first group of Thralls (R21.14).
        let mut frame = sim::state::TickFrame::default();
        while !battle.units.iter().any(Unit::is_spawn) {
            sim::state::step(&mut battle, &mut frame);
        }
        battle
    };
    let of_first_thrall = |battle: &BattleState| {
        let thrall = battle.units.iter().find(|unit| unit.is_spawn());
        soul_link(battle, thrall.expect("a Thrall"))
    };
    // A Summoner's first group is 4 Thralls (R21.14): three others.
    let mut battle = fought(true, 1);
    assert_eq!(
        of_first_thrall(&battle).as_deref(),
        Some("Soul Link +15%"),
        "three others"
    );
    // As when the three others of its group have died.
    battle.spawns[0] = 1;
    assert_eq!(of_first_thrall(&battle), None, "it is alone");
    assert_eq!(of_first_thrall(&fought(false, 3)), None, "no tech");
    let battle = fought(true, 3);
    assert_eq!(
        of_first_thrall(&battle).as_deref(),
        Some("Soul Link +55%"),
        "eleven others"
    );
    assert_eq!(soul_link(&battle, &battle.units[0]), None, "a Summoner");
    assert!(TEXT.contains(&CARD_SOUL_LINK));

    // On screen, after the statuses.
    let mut battle = battle;
    let thrall = battle.units.iter().find(|unit| unit.is_spawn());
    let (id, pos) = thrall.map(|unit| (unit.id, unit.pos)).expect("a Thrall");
    battle.unit_mut(id).expect("the Thrall").poison_stacks = 2;
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let arena = harness.state().state.arena_view;
    harness.hover_at(on_screen(arena, pos));
    harness.run_ok();
    assert!(shows(&harness, "Thrall"));
    assert!(shows(&harness, "Poison x2 · Soul Link +55%"));
}

/// Section 10.6 (UI29, AC138): after "Frozen" the card names the states of
/// the new techs, in this order: "Intangible" when the unit is intangible
/// "and it is not reviving", "Reviving", "Elusive xN", "Shrouded", "Bulked
/// up", "Haste", and "Regenerating" for a unit whose owner has the tech.
#[test]
fn section_10_6_the_card_names_the_states_of_the_new_techs() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let plain = battle.unit(UnitId(HALCYON_FIRST)).expect("a unit").clone();
    let line = |change: fn(&mut Unit)| {
        let mut unit = plain.clone();
        change(&mut unit);
        statuses(&unit, false).unwrap_or_default()
    };
    assert_eq!(line(|unit| unit.intangible_ticks = 1), "Intangible");
    assert_eq!(line(|unit| unit.revive_ticks = 1), "Reviving");
    assert_eq!(
        line(|unit| (unit.frozen_ticks, unit.revive_ticks) = (4, 60)),
        "Frozen · Reviving"
    );
    assert_eq!(line(|unit| unit.elusive = 3), "Elusive x3");
    assert_eq!(line(|unit| unit.shrouded = true), "Shrouded");
    assert_eq!(line(|unit| unit.bulk_ticks = 300), "Bulked up");
    assert_eq!(line(|unit| unit.haste_ticks = 180), "Haste");
    assert_eq!(statuses(&plain, true).as_deref(), Some("Regenerating"));
    // What is used up is no state.
    let used = |unit: &mut Unit| {
        unit.final_stand_used = true;
        unit.undying_used = true;
        unit.bulk_used = true;
    };
    assert_eq!(line(used), "");
    // Together, in the order of section 10.6.
    let mut unit = plain.clone();
    unit.poison_stacks = 2;
    unit.burn_ticks = 9;
    unit.acid_ticks = 9;
    unit.intangible_ticks = 9;
    unit.elusive = 6;
    unit.shrouded = true;
    unit.bulk_ticks = 9;
    unit.haste_ticks = 9;
    assert_eq!(
        statuses(&unit, true).as_deref(),
        Some(
            "Poison x2 · Burning · On acid · Intangible · Elusive x6 · Shrouded · Bulked up · Haste · Regenerating"
        )
    );
    for entry in [
        &CARD_INTANGIBLE,
        &CARD_REVIVING,
        &CARD_ELUSIVE,
        &CARD_SHROUDED,
        &CARD_BULKED_UP,
        &CARD_HASTE,
        &CARD_REGENERATING,
    ] {
        assert!(TEXT.contains(entry), "{}", entry.key);
    }

    // On screen: the hovered Sentinel of a player who owns Regeneration for
    // the Sentinel, and the same battle without the tech.
    for owned in [true, false] {
        let mut battle = sample_battle(&sample);
        let sentinel = battle.unit(UnitId(HALCYON_FIRST)).expect("a Sentinel");
        let (owner, kind) = (sentinel.owner, sentinel.kind);
        if owned {
            let player = battle.players.iter_mut().find(|p| p.slot == owner);
            let player = player.expect("its owner");
            player.techs[kind as usize] = sim::state::tech_levels(&[Tech::Regeneration]);
        }
        let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
        let mut harness = driven_harness(&view, fixture(), show);
        let arena = harness.state().state.arena_view;
        harness.hover_at(on_screen(arena, unit_pos(&battle, HALCYON_FIRST)));
        harness.run_ok();
        assert!(shows(&harness, "Sentinel"));
        assert_eq!(shows(&harness, "Regenerating"), owned);
    }
}

/// Section 10.6 (R8.7, A186): "for an Interceptor the line "Interception
/// N%" with N its chance to shoot down the next rocket it shoots at ... so
/// "Interception 100%" at the start of a battle and "Interception 60%"
/// after two rockets"; no other kind has the line.
#[test]
fn section_10_6_the_card_shows_an_interceptors_chance() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let mut unit = battle.unit(UnitId(HALCYON_FIRST)).expect("a unit").clone();
    unit.intercepts = 2;
    assert_eq!(interception(&unit), None, "a Sentinel has no such line");
    unit.kind = UnitKind::Interceptor;
    let line = |count: u16| {
        let mut unit = unit.clone();
        unit.intercepts = count;
        interception(&unit).expect("an Interceptor's line")
    };
    assert_eq!(line(0), "Interception 100%");
    assert_eq!(line(1), "Interception 80%");
    assert_eq!(line(2), "Interception 60%");
    assert_eq!(line(3), "Interception 40%");
    assert_eq!(line(4), "Interception 20%");
    assert_eq!(line(5), "Interception 20%");
    assert!(
        TEXT.contains(&CARD_INTERCEPTION),
        "{}",
        CARD_INTERCEPTION.key
    );

    // On screen: the hovered Interceptor's card shows the line, and another
    // kind's card does not.
    let mut battle = sample_battle(&sample);
    let guard = battle.unit_mut(UnitId(HALCYON_FIRST)).expect("a unit");
    guard.kind = UnitKind::Interceptor;
    guard.intercepts = 2;
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let arena = harness.state().state.arena_view;
    harness.hover_at(on_screen(arena, unit_pos(&battle, HALCYON_FIRST)));
    harness.run_ok();
    assert!(shows(&harness, "Interceptor"));
    assert!(shows(&harness, "Interception 60%"));
    harness.hover_at(on_screen(arena, unit_pos(&battle, 4)));
    harness.run_ok();
    assert!(shows(&harness, "Shield"));
    assert!(!shows_part(&harness, "Interception"));
}

/// Section 10.6 (UI16): the card adds the pack's level and a line with the
/// pack's damage dealt and kills for this round, summed over its units,
/// dead or alive, and for the match, this round included; for any player's
/// unit, so an opponent's packs can be compared.
#[test]
fn ui16_the_card_shows_the_packs_level_and_its_damage_and_kills() {
    let mut sample = SampleMatch::new();
    let sentinels = sim::PackId(UnitId::from_parts(sim::Slot(1), 1).0);
    sample.state.pack_totals = vec![sim::PackTotals {
        pack: sentinels,
        last_round: sim::StatTotals::default(),
        whole_match: sim::StatTotals {
            damage_dealt: i64::from(Fx::from_int(1_000).raw()),
            damage_soaked: 0,
            kills: 4,
        },
    }];
    let mut battle = sample_battle(&sample);
    let of_pack: Vec<UnitId> = battle
        .units
        .iter()
        .filter(|unit| unit.pack_id == sentinels)
        .map(|unit| unit.id)
        .collect();
    assert_eq!(of_pack.len(), 2, "a pack of two Sentinels");
    assert_eq!(of_pack[0], UnitId(HALCYON_FIRST));
    for (id, dealt, kills) in [(of_pack[0], 300, 1), (of_pack[1], 45, 2)] {
        let unit = battle.unit_mut(id).expect("a Sentinel");
        unit.level = 2;
        // And a half, which the sum cuts off.
        unit.damage_dealt = i64::from(Fx::from_int(dealt).raw()) + 0x4000;
        unit.kills = kills;
    }
    // A dead unit's numbers still count for its pack.
    let second = battle.unit_mut(of_pack[1]).expect("a Sentinel");
    second.alive = false;
    second.hp = Fx::ZERO;
    assert_eq!(
        pack_damage(&battle, sentinels).map(|pack| (pack.damage_dealt, pack.kills)),
        Some((i64::from(Fx::from_int(345).raw()) + 0x8000, 3))
    );
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let arena = harness.state().state.arena_view;
    harness.hover_at(on_screen(arena, unit_pos(&battle, HALCYON_FIRST)));
    harness.run_ok();
    for label in [
        "Sentinel",
        "Lv 2",
        "dealt 300 · soaked 0 · kills 1",
        "Pack · round: dealt 345, kills 3 · match: dealt 1,345, kills 7",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
}

/// Section 10.6: `battle.inspect_next` first shows the living unit nearest
/// the centre of the view, then steps through the living units inside the
/// view in ID order, going round; `inspect_previous` steps back; Escape
/// closes the card.
#[test]
fn section_10_6_inspecting_by_key() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let inspected = |harness: &egui_kittest::Harness<'_, _>| {
        let shown: &crate::base::access::harness::Shown<Driven<State>> = harness.state();
        shown.state.state.inspected.map(|inspected| inspected.unit)
    };
    // The centre is (480, 840). Nearest: the Sentinels at x 660 are 180
    // away (the one at y 840 or the nearest of the two), the Strikers and
    // Shields at x 300 are 180 away at best too; the lower ID wins a tie.
    let centre = WorldPoint { x: 480.0, y: 840.0 };
    let nearest = battle
        .units
        .iter()
        .map(|unit| {
            let x = unit.pos.x.raw() as f32 / 65536.0 - centre.x;
            let y = unit.pos.y.raw() as f32 / 65536.0 - centre.y;
            (x.hypot(y), unit.id)
        })
        .min_by(|a, b| a.partial_cmp(b).expect("numbers"))
        .map(|(_, id)| id);
    harness.state_mut().state.actions = vec![Action::BattleInspectNext];
    harness.run_ok();
    assert_eq!(inspected(&harness), nearest);
    assert!(shows(&harness, "This round"), "its card is shown");
    // A128: a card asked for by key gets the range circle too.
    let shown: &crate::base::access::harness::Shown<Driven<State>> = harness.state();
    assert_eq!(shown.out.world.carded_units.first().copied(), nearest);
    let ids: Vec<UnitId> = battle.units.iter().map(|unit| unit.id).collect();
    let start = ids
        .iter()
        .position(|id| Some(*id) == nearest)
        .expect("listed");
    harness.state_mut().state.actions = vec![Action::BattleInspectNext];
    harness.run_ok();
    assert_eq!(inspected(&harness), Some(ids[(start + 1) % ids.len()]));
    harness.state_mut().state.actions = vec![Action::BattleInspectPrevious];
    harness.run_ok();
    harness.state_mut().state.actions = vec![Action::BattleInspectPrevious];
    harness.run_ok();
    assert_eq!(
        inspected(&harness),
        Some(ids[(start + ids.len() - 1) % ids.len()])
    );
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(inspected(&harness), None);
    assert!(!shows(&harness, "This round"));
}

/// Section 10.6: any camera movement closes a card asked for by key.
#[test]
fn section_10_6_camera_movement_closes_the_card() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    harness.state_mut().state.actions = vec![Action::BattleInspectNext];
    harness.run_ok();
    assert!(harness.state().state.state.inspected.is_some());
    // The same frames with the camera's target moved: a pan.
    let mut moved = camera();
    moved.focus.target.x += 10.0;
    let state = std::mem::take(&mut harness.state_mut().state.state);
    let mut harness = crate::base::access::harness::screen_harness(
        &view,
        Fixture {
            camera: moved,
            ..Fixture::default()
        },
        100,
        crate::base::scale::SMALLEST_WINDOW,
        Driven {
            state,
            ..Driven::default()
        },
        drive(show),
    );
    harness.run_ok();
    assert!(harness.state().state.state.inspected.is_none());
}

/// Escape with no card open is left for the router, which opens the escape
/// menu (section 10.6, Controls).
#[test]
fn section_10_6_escape_without_a_card_is_the_routers() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = crate::base::access::harness::screen_harness(
        &view,
        fixture(),
        100,
        crate::base::scale::SMALLEST_WINDOW,
        (State::default(), false),
        |context: &mut ScreenContext<'_, '_>, (state, escape): &mut (State, bool)| {
            show(context, state);
            *escape |= crate::base::focus::escape_pressed(context.egui);
        },
    );
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(harness.state().state.1, "the press was not taken");
}

fn hit(victim: u32, removed: Fx, pos: Vec2) -> PresentationEvent {
    PresentationEvent::Battle(BattleEvent::Hit {
        victim: UnitId(victim),
        attacker: UnitId(HALCYON_FIRST),
        removed,
        pos,
    })
}

/// Section 10.6: with the Damage numbers setting on, each hit's HP removed
/// shows for 0.6 s; a hit that removed nothing shows nothing; with the
/// setting off there are none.
#[test]
fn section_10_6_damage_numbers_last_0_6_s() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut on = fixture();
    on.settings.interface.damage_numbers = true;
    let mut harness = driven_harness(&view, on, show);
    harness.state_mut().state.now_ms = Some(1_000);
    harness.state_mut().state.events = vec![
        hit(1, Fx::from_decimal(1205, 10), unit_pos(&battle, 1)),
        hit(2, Fx::ZERO, unit_pos(&battle, 2)),
    ];
    harness.step();
    let words: Vec<String> = harness
        .state()
        .state
        .state
        .numbers
        .iter()
        .map(|number| number.words.clone())
        .collect();
    assert_eq!(words, ["121"], "rounded up; nothing for a hit of 0");
    harness.state_mut().state.now_ms = Some(1_599);
    harness.step();
    assert_eq!(harness.state().state.state.numbers.len(), 1);
    harness.state_mut().state.now_ms = Some(1_600);
    harness.step();
    assert!(harness.state().state.state.numbers.is_empty());

    let mut off = fixture();
    off.settings.interface.damage_numbers = false;
    let mut harness = driven_harness(&view, off, show);
    harness.state_mut().state.events = vec![hit(1, Fx::from_int(50), unit_pos(&battle, 1))];
    harness.step();
    assert!(harness.state().state.state.numbers.is_empty());
}

/// Section 10.6 and R11.5: a damage number rises and fades over its 0.6 s;
/// with reduced motion it appears and disappears without moving or fading.
#[test]
fn r11_5_damage_numbers_with_reduced_motion_stay_still() {
    assert_eq!(number_motion(0, false), (0.0, 1.0));
    let (rise, alpha) = number_motion(300, false);
    assert!(rise > 0.0 && (alpha - 0.5).abs() < 1e-6, "{rise} {alpha}");
    for age in [0, 300, 599] {
        assert_eq!(number_motion(age, true), (0.0, 1.0));
    }
}

/// A new battle (the next round, or a replayed attempt) starts with no
/// numbers and no card.
#[test]
fn section_10_6_a_new_battle_starts_clean() {
    let mut state = State {
        numbers: vec![DamageNumber {
            at: WorldPoint { x: 0.0, y: 0.0 },
            radius: 1.0,
            words: "5".to_string(),
            since_ms: 0,
        }],
        battle: Some((2, 0)),
        ..State::default()
    };
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = crate::base::access::harness::screen_harness(
        &view,
        fixture(),
        100,
        crate::base::scale::SMALLEST_WINDOW,
        std::mem::take(&mut state),
        show,
    );
    harness.run_ok();
    assert!(harness.state().state.numbers.is_empty());
    assert_eq!(harness.state().state.battle, Some((3, 0)));
}

/// The screen draws nothing outside the Battle phase.
#[test]
fn nothing_outside_the_battle_phase() {
    let sample = SampleMatch::new();
    let view = sample.view(
        crate::base::access::harness::ban_phase(),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert!(!shows(&harness, "Speed"));
    assert_eq!(harness.state().state.arena_view, ViewRect::default());
}

/// Section 10.6 (A124): a click on a unit selects it, and its card stays
/// while the pointer moves away; hovering another unit shows that card
/// too; a click away from every unit clears the selection, and so does
/// Escape.
#[test]
fn a124_a_clicked_unit_keeps_its_card() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    let arena = harness.state().state.arena_view;
    let selected = |harness: &egui_kittest::Harness<'_, _>| {
        let shown: &crate::base::access::harness::Shown<Driven<State>> = harness.state();
        shown.state.state.selected
    };
    let click = |harness: &mut egui_kittest::Harness<'_, _>, at: egui::Pos2| {
        harness.hover_at(at);
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        harness.run_ok();
    };
    click(&mut harness, on_screen(arena, unit_pos(&battle, 4)));
    assert_eq!(selected(&harness), Some(UnitId(4)));
    harness.hover_at(egui::pos2(20.0, 300.0));
    harness.run_ok();
    assert!(shows(&harness, "Shield"), "the card stays");
    // Hovering a Sentinel shows its card as well as the Shield's.
    harness.hover_at(on_screen(arena, unit_pos(&battle, HALCYON_FIRST)));
    harness.run_ok();
    assert!(shows(&harness, "Shield") && shows(&harness, "Sentinel"));
    // A128: both show their range circles, the selected one first.
    let shown: &crate::base::access::harness::Shown<Driven<State>> = harness.state();
    assert_eq!(
        shown.out.world.carded_units,
        vec![UnitId(4), UnitId(HALCYON_FIRST)]
    );
    // Another unit clicked takes the selection.
    click(
        &mut harness,
        on_screen(arena, unit_pos(&battle, HALCYON_FIRST)),
    );
    assert_eq!(selected(&harness), Some(UnitId(HALCYON_FIRST)));
    // A click away from every unit clears it.
    click(&mut harness, egui::pos2(20.0, 300.0));
    assert_eq!(selected(&harness), None);
    assert!(!shows(&harness, "This round"));
    // Escape clears it too, and is not left for the escape menu.
    click(&mut harness, on_screen(arena, unit_pos(&battle, 4)));
    assert_eq!(selected(&harness), Some(UnitId(4)));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(selected(&harness), None);
}

// ---------------------------------------------------------------------------
// Section 16.8: the larger battles.
// ---------------------------------------------------------------------------

/// The mockups' round robin in battle: the session shows Kestrel's own
/// board, board 2.
fn round_robin_phase(sample: &LargerMatch) -> PhaseView<'_> {
    PhaseView::Battle(BattleView {
        round: 5,
        attempt: 0,
        battle: &sample.boards[1].battle,
        previous_positions: &[],
        tick_fraction: TickFraction {
            numerator: 0,
            denominator: 1,
        },
        speed_in_use: BattleSpeed::X1,
    })
}

/// The labels of the board tabs, left to right.
fn tab_labels<S>(harness: &egui_kittest::Harness<'_, S>) -> Vec<String> {
    let mut tabs: Vec<(f32, String)> = harness
        .query_all_by_role(egui::accesskit::Role::Tab)
        .map(|node| {
            (
                node.rect().left(),
                node.accesskit_node()
                    .label()
                    .unwrap_or_default()
                    .to_string(),
            )
        })
        .collect();
    tabs.sort_by(|a, b| a.0.total_cmp(&b.0));
    tabs.into_iter().map(|(_, label)| label).collect()
}

/// The board tab that is drawn pressed.
fn pressed_tab<S>(harness: &egui_kittest::Harness<'_, S>) -> Option<String> {
    harness
        .query_all_by_role(egui::accesskit::Role::Tab)
        .find(|node| node.accesskit_node().data().toggled() == Some(egui::accesskit::Toggled::True))
        .map(|node| {
            node.accesskit_node()
                .label()
                .unwrap_or_default()
                .to_string()
        })
}

/// Section 16.8 (Q277): a round robin's battle has a row of board tabs in
/// the top bar, one per board, each with both names, "4 Anvil v copy of
/// Osprey"; the local player's own board first and drawn pressed, as the
/// board in view; the board is reported to `game`.
#[test]
fn section_16_8_the_board_tabs() {
    let sample = LargerMatch::round_robin();
    let view = sample.view(round_robin_phase(&sample), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    assert_eq!(
        tab_labels(&harness),
        [
            "2 Kestrel v Halcyon",
            "1 Osprey v Bastion",
            "3 Marlin v Talon",
            "4 Anvil v copy of Osprey",
        ]
    );
    assert_eq!(
        pressed_tab(&harness).as_deref(),
        Some("2 Kestrel v Halcyon")
    );
    assert_eq!(harness.state().state.board_in_view, Some(2));
    let bar_bottom = harness.get_by_label("Round 5").rect().bottom();
    for label in tab_labels(&harness) {
        let tab = harness.get_by_label(&label).rect();
        assert!(tab.bottom() < bar_bottom + 12.0, "`{label}` in the top bar");
    }
    // The tabs are one stop, on the board in view.
    let stops = stops(&mut harness);
    assert_eq!(
        stops.iter().filter(|stop| stop.contains(" v ")).count(),
        1,
        "{stops:?}"
    );
    assert!(
        stops.contains(&"2 Kestrel v Halcyon".to_string()),
        "{stops:?}"
    );
}

/// Section 16.8: a tab shows its board; `battle.next_board` and
/// `battle.previous_board` step through the tabs, going round at the ends;
/// the units-alive list shows the players of the board in view.
#[test]
fn section_16_8_a_tab_or_page_down_shows_another_board() {
    let sample = LargerMatch::round_robin();
    let view = sample.view(round_robin_phase(&sample), online(None));
    let mut harness = driven_harness(&view, fixture(), show);
    // Bastion is named once, in the standings, while board 2 is shown.
    assert_eq!(harness.query_all_by_label("Bastion").count(), 1);
    click(&mut harness, "1 Osprey v Bastion");
    assert_eq!(harness.state().state.board_in_view, Some(1));
    assert_eq!(pressed_tab(&harness).as_deref(), Some("1 Osprey v Bastion"));
    assert_eq!(
        harness.query_all_by_label("Bastion").count(),
        2,
        "the units-alive list names the board's players"
    );
    let step = |harness: &mut Driven_<'_>, action: Action| {
        harness.state_mut().state.actions = vec![action];
        harness.run_ok();
        harness.state().state.board_in_view
    };
    assert_eq!(step(&mut harness, Action::BattleNextBoard), Some(3));
    assert_eq!(step(&mut harness, Action::BattleNextBoard), Some(4));
    // A copy is named as one in the units-alive list.
    assert_eq!(harness.query_all_by_label("copy of Osprey").count(), 2);
    assert_eq!(step(&mut harness, Action::BattleNextBoard), Some(2));
    assert_eq!(step(&mut harness, Action::BattlePreviousBoard), Some(4));
    assert_eq!(step(&mut harness, Action::BattlePreviousBoard), Some(3));
}

type Driven_<'a> = egui_kittest::Harness<
    'a,
    crate::base::access::harness::Shown<crate::base::access::harness::Driven<State>>,
>;

/// Section 16.8: "A player who is out starts on board 1", and with no board
/// of their own the tabs are in board order.
#[test]
fn section_16_8_a_player_who_is_out_starts_on_board_1() {
    let mut sample = LargerMatch::round_robin();
    sample.state.players[0].out = true;
    sample.board_in_view = Some(1);
    let view = sample.view(round_robin_phase(&sample), online(None));
    let harness = driven_harness(&view, fixture(), show);
    assert_eq!(
        tab_labels(&harness).first().map(String::as_str),
        Some("1 Osprey v Bastion")
    );
    assert_eq!(harness.state().state.board_in_view, Some(1));
    assert_eq!(pressed_tab(&harness).as_deref(), Some("1 Osprey v Bastion"));
}

/// The presentation events are those of the player's own board: another
/// board shows no damage numbers, and changing board starts with none.
#[test]
fn section_16_8_no_damage_numbers_on_another_board() {
    let sample = LargerMatch::round_robin();
    let view = sample.view(round_robin_phase(&sample), online(None));
    let mut on = fixture();
    on.settings.interface.damage_numbers = true;
    let mut harness = driven_harness(&view, on, show);
    let kestrel = sample.boards[1].battle.units[0].clone();
    let event = || {
        PresentationEvent::Battle(BattleEvent::Hit {
            victim: kestrel.id,
            attacker: kestrel.id,
            removed: Fx::from_int(40),
            pos: kestrel.pos,
        })
    };
    harness.state_mut().state.events = vec![event()];
    harness.run_ok();
    assert_eq!(harness.state().state.state.numbers.len(), 1);
    harness.state_mut().state.actions = vec![Action::BattleNextBoard];
    harness.run_ok();
    assert!(harness.state().state.state.numbers.is_empty());
    harness.state_mut().state.events = vec![event()];
    harness.run_ok();
    assert!(harness.state().state.state.numbers.is_empty());
}

/// Section 16.8: no tabs and no board outside a round robin; a
/// free-for-all's units-alive list has every player.
#[test]
fn section_16_8_a_free_for_all_has_no_tabs() {
    let sample = LargerMatch::free_for_all();
    let battle = sim::state::create_battle(&sample.state, 1);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    let harness = driven_harness(&view, fixture(), show);
    assert!(tab_labels(&harness).is_empty());
    assert_eq!(harness.state().state.board_in_view, None);
    assert!(shows(&harness, "Standings"));
    for name in ["Kestrel", "Halcyon", "Marlin", "Anvil"] {
        // The top bar, the standings and the units-alive list.
        assert_eq!(harness.query_all_by_label(name).count(), 3, "{name}");
    }
}

/// R11.8: a round robin's and a free-for-all's battles pass the checks.
#[test]
fn r11_8_the_larger_battles_pass_the_checks() {
    let sample = LargerMatch::round_robin();
    let view = sample.view(round_robin_phase(&sample), online(None));
    check_screen(&view, State::default, show);
    let sample = LargerMatch::free_for_all();
    let battle = sim::state::create_battle(&sample.state, 1);
    let view = sample.view(battle_phase(&battle, BattleSpeed::X1), online(None));
    check_screen(&view, State::default, show);
}

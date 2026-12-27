//! Tests of the shared pieces against SPECS.md sections 10.1, 10.10, 10.11,
//! 12.6 and 12.10: the texts, the key labels, the swatch and icon shapes,
//! the top bar, the confirmation dialog, the Mute button and chat.

use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use session::Command;
use session::view::{Banner, ChatLine, ChatView, OnlineView, Place, View};
use settings::{Action, Bindings};
use sim::Slot;

use super::chat::{CLOSED_FADE_MS, CLOSED_SHOW_MS, COUNT_FROM, MESSAGE_LIMIT, closed_opacity};
use super::*;
use crate::base::access::harness::{
    Fixture, LargerMatch, SampleMatch, ban_phase, check_screen, chord, click, focused_label,
    menu_view, press, screen_harness, tab_cycle, test_looks,
};
use crate::base::access::text_table_problems;
use crate::base::context::ScreenContext;
use crate::base::scale::SMALLEST_WINDOW;
use crate::base::text::{TextOwner, parts};

mod held;

// ---------------------------------------------------------------------------
// Texts.
// ---------------------------------------------------------------------------

/// The base's part of the text table is sound by the table's own checks.
#[test]
fn the_base_texts_are_sound() {
    let base = parts()
        .into_iter()
        .filter(|part| part.owner == TextOwner::Base)
        .collect::<Vec<_>>();
    assert!(!base.is_empty());
    assert_eq!(text_table_problems(&base), Vec::<String>::new());
    // A name for every kind, the Thrall among them, and one for every pack
    // (R21.13: the Thrall has none).
    assert_eq!(
        TEXT.len(),
        101 + sim::UnitKind::TOTAL + sim::UnitKind::COUNT
    );
}

/// A placeholder is filled only where it is a word of its own, and a value
/// is never searched for placeholders.
#[test]
fn fill_replaces_whole_words_only() {
    assert_eq!(fill(&LIFE_POINTS, &[(NUMBER, "2,602")]), "2,602 LP");
    assert_eq!(fill(&KEY_NUMPAD, &[(NUMBER, "5")]), "Numpad 5");
    assert_eq!(
        fill(&BANNER_WAITING_FOR, &[(NAME, "N"), (TIME, "0:43")]),
        "Waiting for N (0:43)"
    );
    assert_eq!(
        fill(&BANNER_DISCONNECTED, &[(NAME, "Halcyon")]),
        "Halcyon disconnected"
    );
    // With nothing to fill, the text is as it is.
    assert_eq!(fill(&BANNER_DISCONNECTED, &[]), "NAME disconnected");
}

/// Numbers as the mockups write them.
#[test]
fn thousands_groups_by_three() {
    assert_eq!(thousands(0), "0");
    assert_eq!(thousands(999), "999");
    assert_eq!(thousands(2602), "2,602");
    assert_eq!(thousands(1_000_000), "1,000,000");
    assert_eq!(thousands(-1250), "-1,250");
    assert_eq!(thousands(i64::MIN), "-9,223,372,036,854,775,808");
}

/// Section 10.1, "Numbers" (Q294): attacks per second has at least one
/// decimal and at most three, on every screen (A253).
#[test]
fn q294_attacks_per_second_has_one_decimal_at_least() {
    assert_eq!(attack_rate(Fx::ONE), "1.0");
    assert_eq!(attack_rate(Fx::from_int(2)), "2.0");
    assert_eq!(attack_rate(Fx::from_decimal(3, 10)), "0.3");
    assert_eq!(attack_rate(Fx::from_decimal(125, 100)), "1.25");
    assert_eq!(attack_rate(Fx::from_decimal(3, 2)), "1.5");
    assert_eq!(attack_rate(Fx::from_decimal(11, 20)), "0.55");
    // The Striker of section 12.1, and with Rapid Fire (section 12.3):
    // 0.625 + 0.2.
    assert_eq!(attack_rate(Fx::from_decimal(625, 1000)), "0.625");
    assert_eq!(
        attack_rate(Fx::from_decimal(625, 1000) + Fx::from_decimal(2, 10)),
        "0.825"
    );
    // The Sniper's 0.15 and the Echo's 0.3 are not whole in sixteen bits
    // after the point (raw 9,830 and 19,661), and read as written.
    assert_eq!(attack_rate(Fx::from_decimal(15, 100)), "0.15");
    assert_eq!(attack_rate(Fx::from_decimal(3, 10)), "0.3");
    // Frenzy's later levels add 0.125: the Chaff's 0.75 + 0.25 + 0.125.
    assert_eq!(
        attack_rate(Fx::from_decimal(3, 4) + Fx::from_decimal(1, 4) + Fx::from_decimal(125, 1000)),
        "1.125"
    );
    // A fourth decimal is rounded to the nearest thousandth, and zeros at
    // the end are not written: 0.4375 reads 0.438, 0.9996 reads 1.0.
    assert_eq!(attack_rate(Fx::from_decimal(4375, 10_000)), "0.438");
    assert_eq!(attack_rate(Fx::from_decimal(9996, 10_000)), "1.0");
    assert_eq!(attack_rate(Fx::ZERO), "0.0");
}

/// Section 10.1: times are M:SS, and a part second counts as a whole one.
#[test]
fn clock_rounds_up_to_the_second() {
    assert_eq!(clock(0), "0:00");
    assert_eq!(clock(1), "0:01");
    assert_eq!(clock(43_000), "0:43");
    assert_eq!(clock(42_001), "0:43");
    assert_eq!(clock(60_000), "1:00");
    assert_eq!(clock(125_500), "2:06");
}

/// Section 10.1, "Times" (Q300, A198): a phase timer warns from the moment
/// it shows 0:15 until it shows 0:00, by the seconds it shows.
#[test]
fn q300_a_timer_warns_from_0_15() {
    assert!(!timer_warns(16_000));
    assert!(!timer_warns(15_001), "shows 0:16");
    assert!(timer_warns(15_000), "shows 0:15");
    assert!(timer_warns(10_000));
    assert!(timer_warns(1));
    assert!(timer_warns(0));
    assert_eq!(TIMER_WARNING_SECONDS, 15);
}

/// Section 10.1, "Names": control characters removed, at most 24
/// characters, an empty name "Player n".
#[test]
fn section_10_1_names_as_shown() {
    assert_eq!(display_name("Kestrel", Slot(0)), "Kestrel");
    assert_eq!(display_name("Kes\u{7}trel\n", Slot(0)), "Kestrel");
    assert_eq!(display_name("", Slot(0)), "Player 1");
    assert_eq!(display_name("  ", Slot(1)), "Player 2");
    assert_eq!(display_name("\u{1b}", Slot(7)), "Player 8");
    let long = "ä".repeat(30);
    assert_eq!(display_name(&long, Slot(0)).chars().count(), 24);
}

// ---------------------------------------------------------------------------
// Key labels.
// ---------------------------------------------------------------------------

/// Section 12.10's default keys as the hint line and the Controls page name
/// them.
#[test]
fn section_12_10_the_default_keys_by_name() {
    let cases = [
        ("KeyR", "R"),
        ("Ctrl+KeyZ", "Ctrl+Z"),
        ("Delete", "Delete"),
        ("KeyG", "G"),
        ("Equal", "="),
        ("Minus", "-"),
        ("Home", "Home"),
        ("End", "End"),
        ("Period", "."),
        ("Comma", ","),
        ("BracketRight", "]"),
        ("BracketLeft", "["),
        ("Ctrl+Enter", "Ctrl+Enter"),
        ("F11", "F11"),
        ("KeyT", "T"),
        ("Digit7", "7"),
        ("Alt+KeyQ", "Alt+Q"),
        ("Ctrl+Alt+KeyQ", "Ctrl+Alt+Q"),
        ("ArrowUp", "Up"),
        ("PageDown", "Page Down"),
        ("Numpad5", "Numpad 5"),
        ("NumpadAdd", "Numpad +"),
        ("NumpadEnter", "Numpad Enter"),
        ("Backslash", "\\"),
    ];
    for (binding, label) in cases {
        assert_eq!(key_label(&chord(binding)), label, "{binding}");
    }
}

/// A key the table does not know is shown by its physical name, never as
/// nothing.
#[test]
fn an_unknown_key_keeps_its_name() {
    assert_eq!(key_label(&chord("Lang1")), "Lang1");
}

/// Every default key has a label with no physical-name prefix left in it.
#[test]
fn every_default_key_has_a_readable_label() {
    let bindings = Bindings::defaults();
    for action in Action::ALL {
        for slot in bindings.of(action).iter().flatten() {
            let label = key_label(slot);
            assert!(!label.is_empty(), "{action:?}");
            assert!(
                !label.contains("Key") && !label.contains("Digit") && !label.contains("Bracket"),
                "{action:?}: {label}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Swatches and icons.
// ---------------------------------------------------------------------------

/// Section 12.6: in a swatch a pattern is drawn as on a unit facing up: the
/// unit's front (+x) is up the screen and its left (-y) is the screen's left.
#[test]
fn section_12_6_shapes_face_up() {
    let centre = egui::pos2(10.0, 10.0);
    assert_eq!(facing_up([1.0, 0.0], centre, 5.0), egui::pos2(10.0, 5.0));
    assert_eq!(facing_up([0.0, -1.0], centre, 5.0), egui::pos2(5.0, 10.0));
    assert_eq!(facing_up([0.0, 1.0], centre, 5.0), egui::pos2(15.0, 10.0));
}

/// The stand-in kind shape, a triangle pointing +x, becomes an icon that
/// points up and stays inside its square; the stand-in ink, in the unit's
/// left-front... here its -y half, lands in the swatch's left half.
#[test]
fn section_12_9_an_icon_fits_its_square_and_points_up() {
    let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(16.0, 16.0));
    let looks = test_looks();
    let icon = mesh_in(&(looks.kind)(sim::UnitKind::Striker), rect, Color32::WHITE);
    assert_eq!(icon.indices.len(), 3);
    let tip = icon.vertices[0].pos;
    assert_eq!(tip, egui::pos2(8.0, 0.0));
    for vertex in &icon.vertices {
        assert!(rect.expand(0.01).contains(vertex.pos), "{:?}", vertex.pos);
    }
    let pattern = (looks.pattern)(Pattern::Stripes, TeamPatterns::Normal, 8.0);
    let ink = mesh_in(&pattern, rect, colour(PATTERN_INK));
    let xs: Vec<f32> = ink.vertices.iter().map(|vertex| vertex.pos.x).collect();
    assert!(xs.iter().all(|x| *x <= 8.0 + 0.01), "{xs:?}");
    assert!(
        ink.vertices
            .iter()
            .all(|vertex| vertex.color == colour(PATTERN_INK))
    );
}

/// UI8: an empty seat's swatch, and a team's, take one body line and no
/// input; the ink is the colour section 12.6 names.
#[test]
fn section_12_6_the_swatch_is_a_line_high_and_takes_no_input() {
    assert_eq!(PATTERN_INK, Rgb::hex(0x14171C));
    let view = menu_view();
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Vec::new(),
        |context: &mut ScreenContext<'_, '_>, rects: &mut Vec<Rect>| {
            let looks = context.looks;
            egui::CentralPanel::default().show(context.ui, |ui| {
                rects.clear();
                for entry in [0, 1, 8, 9] {
                    let swatch = team_swatch(ui, &looks, entry, TeamPatterns::Normal);
                    assert!(!swatch.sense.is_focusable());
                    rects.push(swatch.rect);
                }
                let icon = kind_icon(ui, &looks, sim::UnitKind::Striker, Color32::WHITE);
                rects.push(icon.rect);
            });
        },
    );
    for rect in &harness.state().state {
        assert_eq!(rect.size(), egui::Vec2::splat(BODY_POINTS));
    }
}

// ---------------------------------------------------------------------------
// The banner line and the LP strip.
// ---------------------------------------------------------------------------

/// Section 10.1, "Banner": the words of each banner, and which are alerts.
#[test]
fn section_10_1_banner_words() {
    let name = |slot: Slot| ["Kestrel", "Halcyon"][usize::from(slot.0)].to_string();
    let cases = [
        (
            Banner::WaitingForOthers,
            "Waiting for the other player",
            false,
        ),
        (
            Banner::WaitingFor {
                slot: Slot(1),
                allowance_left_ms: 42_200,
            },
            "Waiting for Halcyon (0:43)",
            false,
        ),
        (
            Banner::Disconnected { slot: Slot(1) },
            "Halcyon disconnected",
            true,
        ),
        (Banner::ConnectionLost, "Connection lost", true),
    ];
    for (banner, words, alert) in cases {
        assert_eq!(banner_text(&banner, &[false; Slot::COUNT], 2, name), words);
        assert_eq!(banner_is_alert(&banner), alert, "{banner:?}");
    }
}

/// Section 10.1, "Banner" (Q321): with three or more players the waiting
/// line names the people it waits for, in slot order; with three or more
/// of them it counts them. A duel keeps "the other player", and so does a
/// larger match while nobody in particular is waited for.
#[test]
fn section_10_1_the_waiting_line_of_a_larger_match_names_who_is_left() {
    let names = ["Kestrel", "Halcyon", "Anvil", "Marlin"];
    let name = |slot: Slot| names[usize::from(slot.0)].to_string();
    let waiting = |slots: &[usize]| {
        let mut set = [false; Slot::COUNT];
        for &slot in slots {
            set[slot] = true;
        }
        set
    };
    let words = |slots: &[usize], players: usize| {
        banner_text(&Banner::WaitingForOthers, &waiting(slots), players, name)
    };
    assert_eq!(words(&[3], 4), "Waiting for Marlin");
    assert_eq!(words(&[3, 1], 4), "Waiting for Halcyon and Marlin");
    assert_eq!(words(&[1, 2, 3], 4), "Waiting for 3 players");
    assert_eq!(words(&[], 4), "Waiting for the other player");
    assert_eq!(words(&[1], 2), "Waiting for the other player");
}

/// Section 5.4: the local player comes first, then the others by slot.
#[test]
fn section_5_4_the_local_player_first() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let Place::Match(mut in_match) = view.place else {
        unreachable!()
    };
    let order = |in_match: &MatchView<'_>| -> Vec<u8> {
        hud_order(in_match)
            .iter()
            .map(|player| player.slot.0)
            .collect()
    };
    assert_eq!(order(&in_match), [0, 1]);
    in_match.local_slot = Slot(1);
    assert_eq!(order(&in_match), [1, 0]);
    assert_eq!(match_name(&in_match, Slot(1)), "Halcyon");
    assert_eq!(match_name(&in_match, Slot(5)), "Player 6");
}

/// A screen's top bar: its own items at the left, the banner, the LP
/// strip with the local player first and life points as "2,602 LP".
#[test]
fn section_10_1_the_top_bar() {
    let sample = SampleMatch::new();
    let online = OnlineView {
        banner: Some(Banner::Disconnected { slot: Slot(1) }),
        ..OnlineView::default()
    };
    let view = sample.view(ban_phase(), online);
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
            match_top_bar(context, |ui| {
                ui.label("Round 3");
            });
        },
    );
    let at = |label: &str| harness.get_by_label(label).rect();
    let round = at("Round 3");
    let banner = at("Halcyon disconnected");
    let kestrel = at("Kestrel");
    let kestrel_lp = at("2,602 LP");
    let halcyon = at("Halcyon");
    let halcyon_lp = at("2,868 LP");
    // One line, at the top of the window.
    for rect in [round, banner, kestrel, kestrel_lp, halcyon, halcyon_lp] {
        assert!(rect.bottom() <= MATCH_BAR_HEIGHT_POINTS + 0.5, "{rect:?}");
    }
    // Left to right: the round, the banner, then Kestrel (local) and Halcyon.
    assert!(round.right() < banner.left());
    assert!(banner.right() < kestrel.left());
    assert!(kestrel.right() < kestrel_lp.left());
    assert!(kestrel_lp.right() < halcyon.left());
    assert!(halcyon.right() < halcyon_lp.left());
    // The strip ends at the right margin.
    let window = harness.ctx.content_rect();
    assert!(halcyon_lp.right() <= window.right() - 8.0);
}

/// Where the bar is narrow, the banner moves left of the strip, and the
/// screen's own items are cut off rather than drawn under either.
#[test]
fn section_10_1_a_narrow_bar_does_not_overlap() {
    let sample = SampleMatch::new();
    let online = OnlineView {
        banner: Some(Banner::WaitingFor {
            slot: Slot(1),
            allowance_left_ms: 43_000,
        }),
        ..OnlineView::default()
    };
    let view = sample.view(ban_phase(), online);
    let harness = screen_harness(
        &view,
        Fixture::default(),
        150,
        SMALLEST_WINDOW,
        (),
        |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
            match_top_bar(context, |ui| {
                ui.label("A long line of the screen's own items that cannot fit");
            });
        },
    );
    let banner = harness.get_by_label("Waiting for Halcyon (0:43)").rect();
    let strip_left = harness.get_by_label("Kestrel").rect().left();
    assert!(banner.right() <= strip_left, "{banner:?} and {strip_left}");
    let window = harness.ctx.content_rect();
    assert!(banner.left() >= window.left());
}

// ---------------------------------------------------------------------------
// Larger battles: the top bar's strip and the standings (section 16.8).
// ---------------------------------------------------------------------------

/// The top bar and the standings over an arena below it, as the Build,
/// Battle and Result screens draw them.
fn bar_and_standings(context: &mut ScreenContext<'_, '_>, _: &mut ()) {
    let bar = match_top_bar(context, |ui| {
        ui.label("Round 5");
    });
    let arena = egui::Rect::from_min_max(
        egui::pos2(0.0, bar.rect.bottom()),
        context.ui.max_rect().max,
    );
    let _ = standings(context, arena, false, None);
}

/// The same with the standings as the Build screen draws them (Q323).
fn bar_and_build_standings(context: &mut ScreenContext<'_, '_>, _: &mut ()) {
    let bar = match_top_bar(context, |ui| {
        ui.label("Round 5");
    });
    let arena = egui::Rect::from_min_max(
        egui::pos2(0.0, bar.rect.bottom()),
        context.ui.max_rect().max,
    );
    let _ = standings(context, arena, true, None);
}

fn larger_harness<'a>(
    view: &'a View<'a>,
) -> egui_kittest::Harness<'a, crate::base::access::harness::Shown<()>> {
    let mut harness = screen_harness(
        view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        bar_and_standings,
    );
    harness.run_ok();
    harness
}

/// The labels of the nodes inside the standings list, top to bottom.
fn labels_below(
    harness: &egui_kittest::Harness<'_, crate::base::access::harness::Shown<()>>,
    top: f32,
) -> Vec<String> {
    let mut found: Vec<(f32, f32, String)> = harness
        .query_all_by_role(egui::accesskit::Role::Label)
        .filter_map(|node| {
            let rect = node.rect();
            let words = node.accesskit_node().value()?;
            (rect.top() > top).then_some((rect.center().y, rect.left(), words))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    // One line is the texts whose centres are within a few points of each
    // other (body and small text are centred on the line), read left to
    // right.
    let mut lines: Vec<Vec<(f32, f32, String)>> = Vec::new();
    for item in found {
        match lines.last_mut() {
            Some(line) if (item.0 - line[0].0).abs() < 6.0 => line.push(item),
            _ => lines.push(vec![item]),
        }
    }
    lines
        .into_iter()
        .flat_map(|mut line| {
            line.sort_by(|a, b| a.1.total_cmp(&b.1));
            line.into_iter().map(|(_, _, words)| words)
        })
        .collect()
}

/// Section 16.8 (Q276): a free-for-all's top bar shows every player's
/// swatch, name and points, the local player first and the others in slot
/// order, then "of 3,000".
#[test]
fn section_16_8_the_free_for_alls_top_bar_shows_every_players_points() {
    let sample = LargerMatch::free_for_all();
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = larger_harness(&view);
    let bar_items: Vec<String> = labels_below(&harness, -1.0).into_iter().take(10).collect();
    assert_eq!(
        bar_items,
        [
            "Round 5", "Kestrel", "1,240", "Halcyon", "1,580", "Marlin", "980", "Anvil", "1,460",
            "of 3,000"
        ]
    );
    assert!(harness.query_by_label("1,240 LP").is_none());
}

/// Section 16.8: a round robin's top bar shows the local player's LP only.
#[test]
fn section_16_8_the_round_robins_top_bar_shows_the_local_lp_only() {
    let sample = LargerMatch::round_robin();
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = larger_harness(&view);
    let bar = harness.get_by_label("2,602 LP").rect();
    assert!(bar.bottom() <= MATCH_BAR_HEIGHT_POINTS + 0.5);
    assert!(harness.query_by_label("2,868 LP").is_none());
}

/// Section 16.8: the standings float at the upper left of the arena view,
/// one row per player ordered by LP, highest first; each row names the
/// player's board this round or "copy of NAME"; a player who is out reads
/// "out". The local player is marked "you".
#[test]
fn section_16_8_the_round_robins_standings() {
    let sample = LargerMatch::round_robin();
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = larger_harness(&view);
    let heading = harness.get_by_label("Standings").rect();
    assert!(heading.top() >= MATCH_BAR_HEIGHT_POINTS);
    assert!(heading.left() < 40.0, "{heading:?}");
    let rows = labels_below(&harness, heading.bottom());
    assert_eq!(
        rows,
        [
            "Osprey",
            "Board 1",
            "3,410",
            "Halcyon",
            "Board 2",
            "2,868",
            "Bastion",
            "Board 1",
            "2,775",
            "Kestrel",
            "you",
            "Board 2",
            "2,602",
            "Talon",
            "Board 3",
            "2,210",
            "Marlin",
            "Board 3",
            "1,940",
            "Anvil",
            "copy of Osprey",
            "1,325",
            "Juniper",
            "out"
        ]
    );
}

/// The free-for-all's standings: by points, most first, with no board.
#[test]
fn section_16_8_the_free_for_alls_standings() {
    let sample = LargerMatch::free_for_all();
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = larger_harness(&view);
    let heading = harness.get_by_label("Standings").rect();
    let rows = labels_below(&harness, heading.bottom());
    assert_eq!(
        rows,
        [
            "Halcyon", "1,580", "Anvil", "1,460", "Kestrel", "you", "1,240", "Marlin", "980"
        ]
    );
}

/// Section 16.8: "The list folds to its heading and opens again with a
/// click or Enter; it starts open."
#[test]
fn section_16_8_the_standings_fold_and_open() {
    let sample = LargerMatch::free_for_all();
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = larger_harness(&view);
    let heading = harness.get_by_label("Standings").rect();
    assert_eq!(labels_below(&harness, heading.bottom()).len(), 9, "open");
    click(&mut harness, "Standings");
    let heading = harness.get_by_label("Standings").rect();
    assert!(
        labels_below(&harness, heading.bottom()).is_empty(),
        "folded"
    );
    harness.get_by_label("Standings").focus();
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let heading = harness.get_by_label("Standings").rect();
    assert_eq!(
        labels_below(&harness, heading.bottom()).len(),
        9,
        "open again"
    );
}

/// Section 16.8 (Q323): on the Build screen the list starts folded; opened
/// there, it shows "locked in" after each person whose `Commit` is held
/// (Q321).
#[test]
fn section_16_8_the_build_standings_start_folded_and_mark_who_locked_in() {
    let sample = LargerMatch::free_for_all();
    let mut locked_in = [false; Slot::COUNT];
    locked_in[1] = true;
    let online = OnlineView {
        locked_in,
        ..OnlineView::default()
    };
    let view = sample.view(ban_phase(), online);
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        bar_and_build_standings,
    );
    harness.run_ok();
    let heading = harness.get_by_label("Standings").rect();
    assert!(
        labels_below(&harness, heading.bottom()).is_empty(),
        "folded"
    );
    click(&mut harness, "Standings");
    let heading = harness.get_by_label("Standings").rect();
    assert_eq!(
        labels_below(&harness, heading.bottom()),
        [
            "Halcyon",
            "locked in",
            "1,580",
            "Anvil",
            "1,460",
            "Kestrel",
            "you",
            "1,240",
            "Marlin",
            "980"
        ]
    );
}

/// Section 10.1 (Q321): the banner takes only the space the left items
/// leave, so the left items are never cut by it.
#[test]
fn section_10_1_the_banner_never_covers_the_left_items() {
    let sample = LargerMatch::free_for_all();
    let mut waiting_for = [false; Slot::COUNT];
    waiting_for[1] = true;
    waiting_for[3] = true;
    let online = OnlineView {
        banner: Some(Banner::WaitingForOthers),
        waiting_for,
        ..OnlineView::default()
    };
    let view = sample.view(ban_phase(), online);
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
            match_top_bar(context, |ui| {
                ui.label("Round 1");
                ui.label("Army value 200");
            });
        },
    );
    let army = harness.get_by_label("Army value 200").rect();
    let banner = harness.get_by_label("Waiting for Halcyon and Anvil").rect();
    assert!(army.right() < banner.left(), "{army:?} and {banner:?}");
}

/// A duel has no standings list: section 10's screens are unchanged.
#[test]
fn section_16_8_a_duel_has_no_standings() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let harness = larger_harness(&view);
    assert!(harness.query_by_label("Standings").is_none());
}

/// R11.8: the top bar and the standings of both modes pass the checks.
#[test]
fn r11_8_the_larger_top_bars_and_standings_pass_the_checks() {
    for sample in [LargerMatch::free_for_all(), LargerMatch::round_robin()] {
        let view = sample.view(ban_phase(), OnlineView::default());
        check_screen(&view, || (), bar_and_standings);
    }
}

// ---------------------------------------------------------------------------
// The confirmation dialog.
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct Confirming {
    open: bool,
    answers: Vec<Answer>,
    menu_open: Vec<bool>,
}

fn confirming(context: &mut ScreenContext<'_, '_>, state: &mut Confirming) {
    egui::CentralPanel::default().show(context.ui, |ui| {
        if ui.button("Sell").clicked() {
            state.open = true;
        }
    });
    if state.open {
        let answer = confirmation_dialog(context, "sell", "Sell this pack?", "Sell pack");
        if answer != Answer::Waiting {
            state.open = false;
            state.answers.push(answer);
        }
    }
    state.menu_open.push(context.out.menu_open);
}

/// Section 10.10: the dialog opens with focus on Cancel, Escape cancels,
/// and focus goes back to what opened it.
#[test]
fn section_10_10_escape_cancels_with_focus_back_on_the_opener() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Confirming::default(),
        confirming,
    );
    assert_eq!(focused_label(&harness).as_deref(), Some("Sell"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(harness.state().state.open);
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    assert!(harness.state().out.menu_open);
    // Tab stays inside the dialog: its two buttons.
    let stops: Vec<String> = tab_cycle(&mut harness)
        .expect("a sound cycle")
        .into_iter()
        .map(|stop| stop.label)
        .collect();
    assert_eq!(stops, ["Cancel", "Sell pack"]);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(harness.state().state.answers, [Answer::Cancelled]);
    assert!(!harness.state().state.open);
    assert_eq!(focused_label(&harness).as_deref(), Some("Sell"));
    assert!(!harness.state().out.menu_open);
}

/// Section 10.10: a dialog opened by a mouse click also starts with focus
/// on Cancel, though the library drops focus on a click in the frame the
/// dialog opens; Tab then still stays inside the dialog.
#[test]
fn section_10_10_a_dialog_opened_by_the_mouse_starts_on_cancel() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Confirming::default(),
        confirming,
    );
    click(&mut harness, "Sell");
    assert!(harness.state().state.open);
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Sell pack"));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Cancel"));
}

/// What a test of the screens' dialog keeps: whether it is open, and what
/// it answered.
#[derive(Debug, Default)]
struct Asking {
    open: bool,
    answers: Vec<usize>,
}

fn asking(context: &mut ScreenContext<'_, '_>, state: &mut Asking) {
    egui::CentralPanel::default().show(context.ui, |ui| {
        if ui.button("Apply").clicked() {
            state.open = true;
        }
    });
    if state.open {
        let buttons = ["Keep", "Revert"];
        if let Some(answer) =
            crate::base::controls::dialog(context, "keep", "Keep these settings?", &buttons, 1)
        {
            state.open = false;
            state.answers.push(answer);
        }
    }
}

/// Clicks the control named `label` with the mouse itself: the pointer
/// moves there, the button goes down in one frame and up in the next, as a
/// player's click does.
fn mouse_click<S>(harness: &mut egui_kittest::Harness<'_, S>, label: &str) {
    let pos = harness
        .get_by_role_and_label(egui::accesskit::Role::Button, label)
        .rect()
        .center();
    harness.event(egui::Event::PointerMoved(pos));
    harness.step();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.step();
    }
    harness.run_ok();
}

/// Section 10.1, "Dialogs" (A179): a dialog that went away with no answer,
/// as "Keep these settings?" does when its time runs out, opens the next
/// time with focus on its safe button again, also when a mouse click opens
/// it; so does a confirmation. (The rule the screens' dialog had before
/// passes this too: its gap was read from the code and never shown.)
#[test]
fn section_10_1_a_dialog_reopened_after_no_answer_starts_on_its_safe_button() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Asking::default(),
        asking,
    );
    for round in 0..3 {
        mouse_click(&mut harness, "Apply");
        assert!(harness.state().state.open);
        assert_eq!(
            focused_label(&harness).as_deref(),
            Some("Revert"),
            "round {round}"
        );
        // No answer: the screen stops showing the dialog.
        harness.state_mut().state.open = false;
        harness.run_ok();
    }
    assert!(harness.state().state.answers.is_empty());

    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Confirming::default(),
        confirming,
    );
    for round in 0..3 {
        mouse_click(&mut harness, "Sell");
        assert_eq!(
            focused_label(&harness).as_deref(),
            Some("Cancel"),
            "round {round}"
        );
        harness.state_mut().state.open = false;
        harness.run_ok();
    }
}

/// Section 10.1, "Dialogs" (A179): the buttons of a dialog stand on one
/// line, and wrap onto the next where the dialog is too narrow for them,
/// in a confirmation as in the screens' dialog.
#[test]
fn section_10_1_a_dialogs_buttons_wrap() {
    fn long(context: &mut ScreenContext<'_, '_>, _: &mut ()) {
        let _ = confirmation_dialog(
            context,
            "long",
            "Sell?",
            "Sell this pack and give back all of the gold it cost you now",
        );
    }
    fn short(context: &mut ScreenContext<'_, '_>, _: &mut ()) {
        let _ = confirmation_dialog(context, "short", "Sell?", "Sell pack");
    }
    fn many(context: &mut ScreenContext<'_, '_>, _: &mut ()) {
        let buttons = [
            "Keep all of these settings",
            "Revert to the settings before",
            "Decide a little later",
        ];
        let _ = crate::base::controls::dialog(context, "many", "Keep?", &buttons, 1);
    }
    let view = menu_view();
    let top = |show: fn(&mut ScreenContext<'_, '_>, &mut ()), label: &str| {
        let harness = screen_harness(&view, Fixture::default(), 100, SMALLEST_WINDOW, (), show);
        harness
            .get_by_role_and_label(egui::accesskit::Role::Button, label)
            .rect()
    };
    let action = top(short, "Sell pack");
    let cancel = top(short, "Cancel");
    assert_eq!(action.top(), cancel.top());
    assert!(action.right() < cancel.left());

    let action = top(
        long,
        "Sell this pack and give back all of the gold it cost you now",
    );
    let cancel = top(long, "Cancel");
    assert!(action.width() <= 480.0);
    assert!(cancel.top() >= action.bottom(), "Cancel wraps under");

    let first = top(many, "Keep all of these settings");
    let last = top(many, "Decide a little later");
    assert!(last.top() >= first.bottom(), "the last button wraps under");
}

/// The action's button confirms; Cancel cancels.
#[test]
fn section_10_10_the_buttons_answer() {
    let view = menu_view();
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Confirming::default(),
        confirming,
    );
    click(&mut harness, "Sell");
    click(&mut harness, "Sell pack");
    click(&mut harness, "Sell");
    click(&mut harness, "Cancel");
    assert_eq!(
        harness.state().state.answers,
        [Answer::Confirmed, Answer::Cancelled]
    );
}

/// The dialog passes the accessibility checks at every scale.
#[test]
fn r11_8_the_dialog_passes_the_checks() {
    let view = menu_view();
    check_screen(
        &view,
        || Confirming {
            open: true,
            ..Confirming::default()
        },
        confirming,
    );
}

// ---------------------------------------------------------------------------
// The Mute button.
// ---------------------------------------------------------------------------

/// Section 10.11: the Mute button is named by its tooltip and says whether
/// it is pressed in; it is as large as a control.
#[test]
fn section_10_11_the_mute_button_names_its_state() {
    let view = menu_view();
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        (),
        |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
            egui::CentralPanel::default().show(context.ui, |ui| {
                let _ = mute_button(ui, Sense::click(), false, "Mute Halcyon");
                let _ = mute_button(ui, Sense::click(), true, "Unmute Kestrel");
            });
        },
    );
    let mute = harness.get_by_role_and_label(egui::accesskit::Role::Button, "Mute Halcyon");
    assert_eq!(mute.rect().size(), egui::Vec2::splat(ICON_BUTTON_POINTS));
    assert_ne!(
        mute.accesskit_node().data().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    let unmute = harness.get_by_role_and_label(egui::accesskit::Role::Button, "Unmute Kestrel");
    assert_eq!(
        unmute.accesskit_node().data().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
}

/// Section 10.1, "Icon buttons" (A181): pressed in, an icon button is the
/// background colour under an outline in the text colour, whichever
/// button it is; raised, it has the controls' outline.
#[test]
fn section_10_1_a_pressed_icon_button_is_outlined_in_the_text_colour() {
    assert_eq!(icon_button_box(true), (COLOURS.background, COLOURS.text));
    assert_eq!(
        icon_button_box(false),
        (COLOURS.raised, crate::base::theme::CONTROL_OUTLINE)
    );
}

// ---------------------------------------------------------------------------
// Chat.
// ---------------------------------------------------------------------------

fn line(from: u8, text: &str, at_ms: u64) -> ChatLine {
    ChatLine {
        from: Slot(from),
        text: text.to_string(),
        at_ms,
    }
}

/// What a chat test keeps: the chat, whether to open it in the first frame,
/// and every command it gave.
#[derive(Debug, Default)]
struct Chatting {
    chat: ChatState,
    open_at_start: bool,
    commands: Vec<Command>,
}

fn chatting(context: &mut ScreenContext<'_, '_>, state: &mut Chatting) {
    if std::mem::take(&mut state.open_at_start) {
        state.chat.open(context.egui);
    }
    show_chat(context, &mut state.chat);
    state.commands.extend(context.out.commands.iter().cloned());
}

fn open_chat() -> Chatting {
    Chatting {
        open_at_start: true,
        ..Chatting::default()
    }
}

/// Section 10.11: a closed chat shows a message for 8 s, then it fades; with
/// reduced motion it goes at 8 s without fading.
#[test]
fn section_10_11_closed_messages_fade() {
    let message = line(1, "gg", 1_000);
    assert_eq!(closed_opacity(&message, 1_000, false), 1.0);
    assert_eq!(closed_opacity(&message, 8_999, false), 1.0);
    let halfway = closed_opacity(&message, 9_000 + CLOSED_FADE_MS / 2, false);
    assert!((halfway - 0.5).abs() < 1e-6, "{halfway}");
    assert_eq!(
        closed_opacity(&message, 1_000 + CLOSED_SHOW_MS + CLOSED_FADE_MS, false),
        0.0
    );
    assert_eq!(closed_opacity(&message, 9_000, true), 0.0);
    assert_eq!(closed_opacity(&message, 8_999, true), 1.0);
    // A message from the future (a clock that stepped back) shows.
    assert_eq!(closed_opacity(&message, 0, false), 1.0);
}

/// R7.15: only people are in a chat; the local slot comes with them.
#[test]
fn r7_15_the_chat_players() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), OnlineView::default());
    let (players, local) = chat_players(&view);
    assert_eq!(local, Some(Slot(0)));
    assert_eq!(
        players
            .iter()
            .map(|player| (player.slot.0, player.name.as_str(), player.colour))
            .collect::<Vec<_>>(),
        [(0, "Kestrel", 1), (1, "Halcyon", 2)]
    );
    assert_eq!(chat_players(&menu_view()), (Vec::new(), None));
}

/// The closed state shows the newest five messages of the last 8 s, and a
/// click on them opens the panel.
#[test]
fn section_10_11_the_closed_state() {
    let sample = SampleMatch::new();
    let lines: Vec<ChatLine> = (0..8)
        .map(|index| line(index % 2, &format!("message {index}"), 0))
        .chain([line(1, "old", 0)])
        .collect();
    let mut lines = lines;
    lines.insert(0, line(1, "too old", 0));
    let chat = ChatView {
        lines: &lines,
        muted: [false; Slot::COUNT],
    };
    let online = OnlineView {
        chat: Some(chat),
        ..OnlineView::default()
    };
    let view = sample.view(ban_phase(), online);
    let fixture = Fixture {
        now_ms: 5_000,
        ..Fixture::default()
    };
    let mut harness = screen_harness(
        &view,
        fixture,
        100,
        SMALLEST_WINDOW,
        Chatting::default(),
        chatting,
    );
    assert!(harness.query_by_label("message 3").is_none());
    for shown in ["message 4", "message 7", "old"] {
        assert!(harness.query_by_label(shown).is_some(), "{shown}");
    }
    click(&mut harness, "old");
    assert!(harness.state().state.chat.is_open());
    // A click opens the panel with focus in the field too, though the
    // library drops focus on a click in the frame the panel opens.
    assert_eq!(focused_label(&harness).as_deref(), Some("Message"));
}

fn chat_view_online(lines: &[ChatLine], muted: [bool; Slot::COUNT]) -> OnlineView<'_> {
    OnlineView {
        chat: Some(ChatView { lines, muted }),
        ..OnlineView::default()
    }
}

/// Section 10.11: the panel opens with focus in the field; Enter sends the
/// text and closes it; with an empty field Enter only closes.
#[test]
fn section_10_11_enter_sends_and_closes() {
    let sample = SampleMatch::new();
    let lines = [line(1, "glhf", 0)];
    let view = sample.view(ban_phase(), chat_view_online(&lines, [false; Slot::COUNT]));
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        open_chat(),
        chatting,
    );
    harness.run_ok();
    assert!(harness.state().state.chat.is_open());
    assert!(harness.ctx.text_edit_focused());
    harness.event(Event::Text("gg wp".to_string()));
    harness.run_ok();
    assert_eq!(harness.state().state.chat.draft(), "gg wp");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(
        harness.state().state.commands,
        [Command::SendChat("gg wp".to_string())]
    );
    assert!(!harness.state().state.chat.is_open());
    assert_eq!(harness.state().state.chat.draft(), "");
    assert!(harness.state().out.menu_open || !harness.ctx.text_edit_focused());

    // Opened again, an empty field: Enter only closes.
    harness.state_mut().state.open_at_start = true;
    harness.run_ok();
    assert!(harness.state().state.chat.is_open());
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(!harness.state().state.chat.is_open());
    assert_eq!(harness.state().state.commands.len(), 1);
}

/// Section 10.11: Escape closes the panel and keeps the text typed.
#[test]
fn section_10_11_escape_closes_and_keeps_the_text() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), chat_view_online(&[], [false; Slot::COUNT]));
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        open_chat(),
        chatting,
    );
    harness.run_ok();
    harness.event(Event::Text("half a".to_string()));
    harness.run_ok();
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(!harness.state().state.chat.is_open());
    assert_eq!(harness.state().state.chat.draft(), "half a");
    assert!(harness.state().state.commands.is_empty());
}

/// R7.15: the field takes 200 characters and shows the count from 180.
#[test]
fn r7_15_the_field_counts_from_180() {
    let sample = SampleMatch::new();
    let view = sample.view(ban_phase(), chat_view_online(&[], [false; Slot::COUNT]));
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        open_chat(),
        chatting,
    );
    harness.run_ok();
    harness.event(Event::Text("a".repeat(COUNT_FROM - 1)));
    harness.run_ok();
    assert!(harness.query_by_label_contains("/ 200").is_none());
    harness.event(Event::Text("a".to_string()));
    harness.run_ok();
    assert!(harness.query_by_label("180 / 200").is_some());
    harness.event(Event::Text("a".repeat(100)));
    harness.run_ok();
    assert_eq!(harness.state().state.chat.draft().len(), MESSAGE_LIMIT);
    assert!(harness.query_by_label("200 / 200").is_some());
}

/// Section 10.11: the Mute button of each other player sends `SetMuted`; a
/// muted player is marked and their button unmutes. The local player has
/// none.
#[test]
fn section_10_11_mute_and_unmute() {
    let sample = SampleMatch::new();
    let mut muted = [false; Slot::COUNT];
    let view = sample.view(ban_phase(), chat_view_online(&[], muted));
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        open_chat(),
        chatting,
    );
    harness.run_ok();
    assert!(harness.query_by_label("Mute Kestrel").is_none());
    click(&mut harness, "Mute Halcyon");
    assert_eq!(
        harness.state().state.commands,
        [Command::SetMuted {
            slot: Slot(1),
            muted: true
        }]
    );
    drop(harness);

    muted[1] = true;
    let view = sample.view(ban_phase(), chat_view_online(&[], muted));
    let mut harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        open_chat(),
        chatting,
    );
    harness.run_ok();
    assert!(harness.query_by_label("muted").is_some());
    click(&mut harness, "Unmute Halcyon");
    assert_eq!(
        harness.state().state.commands,
        [Command::SetMuted {
            slot: Slot(1),
            muted: false
        }]
    );
}

/// Section 10.1: Tab stays inside the open panel: the Mute button, the
/// list of messages and the field; and the panel passes the checks at every
/// scale.
#[test]
fn r11_8_the_open_panel_passes_the_checks() {
    let sample = SampleMatch::new();
    let lines: Vec<ChatLine> = (0..30)
        .map(|index| line(index % 2, &format!("message {index}"), 0))
        .collect();
    let view = sample.view(ban_phase(), chat_view_online(&lines, [false; Slot::COUNT]));
    {
        let mut harness = screen_harness(
            &view,
            Fixture::default(),
            100,
            SMALLEST_WINDOW,
            open_chat(),
            chatting,
        );
        harness.run_ok();
        let stops: Vec<String> = tab_cycle(&mut harness)
            .expect("a sound cycle")
            .into_iter()
            .map(|stop| stop.label)
            .collect();
        assert_eq!(stops.len(), 3, "{stops:?}");
        assert!(stops.contains(&"Mute Halcyon".to_string()), "{stops:?}");
        assert!(stops.contains(&"Messages".to_string()), "{stops:?}");
    }
    check_screen(&view, open_chat, chatting);
}

/// With `render`'s real tables (package 11): every team entry in both
/// pattern weights and every kind's icon paint at one body line.
#[test]
fn section_12_6_swatches_and_icons_from_renders_tables() {
    let view = menu_view();
    let harness = screen_harness(
        &view,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Vec::new(),
        |context: &mut ScreenContext<'_, '_>, rects: &mut Vec<Rect>| {
            let looks = Looks::RENDER;
            egui::CentralPanel::default().show(context.ui, |ui| {
                rects.clear();
                for weight in [TeamPatterns::Normal, TeamPatterns::Bold] {
                    for entry in 1..=8 {
                        rects.push(team_swatch(ui, &looks, entry, weight).rect);
                    }
                }
                for kind in sim::UnitKind::ALL {
                    rects.push(kind_icon(ui, &looks, kind, Color32::WHITE).rect);
                }
            });
        },
    );
    let rects = &harness.state().state;
    assert_eq!(rects.len(), 16 + sim::UnitKind::COUNT);
    for rect in rects {
        assert_eq!(rect.size(), egui::Vec2::splat(BODY_POINTS));
    }
}

/// The radius the last swatch asked its pattern for, as `f32` bits.
static SWATCH_RADIUS_PX: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Section 12.6: a swatch asks for its pattern with its half side in
/// physical pixels, so the one-pixel minimum line holds on a swatch at any
/// display scale.
#[test]
fn section_12_6_a_swatch_gives_the_pattern_its_radius_in_pixels() {
    fn recording(pattern: Pattern, weight: TeamPatterns, radius_px: f32) -> Vec<Triangle> {
        SWATCH_RADIUS_PX.store(radius_px.to_bits(), std::sync::atomic::Ordering::SeqCst);
        render::team::pattern_mesh(pattern, weight, radius_px)
    }
    let looks = Looks {
        pattern: recording,
        ..test_looks()
    };
    for pixels_per_point in [1.0_f32, 1.5, 2.0] {
        let mut harness = egui_kittest::Harness::builder()
            .with_pixels_per_point(pixels_per_point)
            .build_ui(|ui| {
                team_swatch(ui, &looks, 1, TeamPatterns::Normal);
            });
        harness.run();
        let radius = f32::from_bits(SWATCH_RADIUS_PX.load(std::sync::atomic::Ordering::SeqCst));
        assert_eq!(radius, SWATCH_POINTS / 2.0 * pixels_per_point);
    }
}

// ---------------------------------------------------------------------------
// Names, the warning sign, the ink, the closed chat's place.
// ---------------------------------------------------------------------------

/// Sections 12.1 and 12.2: the kind and pack names, in the order of the
/// kinds, as the tables write them.
#[test]
fn section_12_1_and_12_2_kind_and_pack_names() {
    let kinds: Vec<&str> = sim::UnitKind::ALL.into_iter().map(kind_name).collect();
    assert_eq!(
        kinds,
        [
            "Striker",
            "Sentinel",
            "Ranger",
            "Scout",
            "Bruiser",
            "Artillery",
            "Chaff",
            "Sniper",
            "Skirmisher",
            "Dragoon",
            "Berserker",
            "Shield",
            "Interceptor",
            "Echo",
            "Seeder",
            "Summoner",
        ]
    );
    assert_eq!(kind_name(sim::UnitKind::Thrall), "Thrall");
    let packs: Vec<&str> = sim::UnitKind::ALL.into_iter().map(pack_name).collect();
    assert_eq!(
        packs,
        [
            "Strikers",
            "Sentinels",
            "Rangers",
            "Scouts",
            "Bruisers",
            "Artillery",
            "Chaff",
            "Sniper",
            "Skirmishers",
            "Dragoons",
            "Berserkers",
            "Shields",
            "Interceptors",
            "Echo",
            "Seeders",
            "Summoner",
        ]
    );
    // The Thrall has no pack (R21.13): its own name stands.
    assert_eq!(pack_name(sim::UnitKind::Thrall), "Thrall");
    for entry in KIND_NAMES.iter().chain(PACK_NAMES.iter()) {
        assert!(TEXT.contains(entry), "{} is in the base's part", entry.key);
    }
}

/// Section 13.1 (Q296): the message box when the game cannot start reads
/// "The game could not start: the window or the graphics could not be
/// opened. Updating the graphics driver may help. The log is in FOLDER.",
/// whose last sentence is left out when the log could not be started. Both
/// parts are in the base's part of the table, which `game` reads.
#[test]
fn section_13_1_the_texts_of_the_message_box_when_the_game_cannot_start() {
    assert_eq!(
        crate::base::CANNOT_START.english,
        "The game could not start: the window or the graphics could not be opened. \
         Updating the graphics driver may help."
    );
    assert_eq!(
        crate::base::CANNOT_START_LOG.english,
        "The log is in FOLDER."
    );
    for entry in [&CANNOT_START, &CANNOT_START_LOG] {
        assert!(TEXT.contains(entry), "{} is in the base's part", entry.key);
    }
}

/// Section 12.6: the pattern ink is render's, so a swatch and a unit agree.
#[test]
fn section_12_6_the_pattern_ink_is_renders() {
    assert_eq!(PATTERN_INK, render::look::world_colours().pattern_ink);
}

/// R11.4: the warning sign is one body line and takes no input.
#[test]
fn r11_4_the_warning_sign_is_a_line_high() {
    let mut harness = egui_kittest::Harness::builder().build_ui(|ui| {
        let sign = warning_sign(ui);
        assert_eq!(sign.rect.size(), egui::Vec2::splat(BODY_POINTS));
        assert!(!sign.sense.is_focusable());
    });
    harness.run();
}

/// Section 10.11: a screen can ask where the closed chat lines were drawn
/// (the Battle screen keeps its unit counts above them): nowhere while
/// there are none; their top, above the bottom row, while they show.
#[test]
fn section_10_11_the_closed_chat_top() {
    let sample = SampleMatch::new();
    let lines = [ChatLine {
        from: Slot(1),
        text: "gl hf".to_string(),
        at_ms: 4_000,
    }];
    let quiet = sample.view(ban_phase(), chat_view_online(&[], [false; Slot::COUNT]));
    let harness = screen_harness(
        &quiet,
        Fixture::default(),
        100,
        SMALLEST_WINDOW,
        Chatting::default(),
        chatting,
    );
    assert_eq!(closed_chat_top(&harness.ctx), None);
    let view = sample.view(ban_phase(), chat_view_online(&lines, [false; Slot::COUNT]));
    let fixture = Fixture {
        now_ms: 5_000,
        ..Fixture::default()
    };
    let mut harness = screen_harness(
        &view,
        fixture,
        100,
        SMALLEST_WINDOW,
        Chatting::default(),
        chatting,
    );
    harness.run_ok();
    let top = closed_chat_top(&harness.ctx).expect("the lines show");
    let window = harness.ctx.content_rect();
    assert!(
        top < window.bottom() - MATCH_BAR_HEIGHT_POINTS,
        "{top} in {window:?}"
    );
    assert!(top > window.center().y, "{top} in {window:?}");
}

//! Tests of the table checks against SPECS.md sections 11 and 12.12, and of
//! the text table as it stands.

use render::look::{Rgb, WorldColours};
use render::team::{Pattern, TeamRow};

use super::*;
use crate::base::text::{TextEntry, parts};
use crate::base::theme::COLOURS;

/// The WCAG formula at its ends: black on white is 21 : 1, a colour on
/// itself 1 : 1, and the order of the two does not matter.
#[test]
fn the_wcag_formula_at_its_ends() {
    let black = Rgb::hex(0x000000);
    let white = Rgb::hex(0xFFFFFF);
    assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-9);
    assert!((contrast_ratio(white, black) - 21.0).abs() < 1e-9);
    assert!((contrast_ratio(COLOURS.panel, COLOURS.panel) - 1.0).abs() < 1e-9);
    assert!((relative_luminance(white) - 1.0).abs() < 1e-9);
    assert_eq!(relative_luminance(black), 0.0);
}

/// Section 12.12's table gives each role's contrast on the three
/// backgrounds to one decimal; the formula gives the same, to within the
/// rounding.
#[test]
fn section_12_12_the_formula_gives_the_tables_ratios() {
    let table = [
        (COLOURS.text, [15.1, 13.3, 11.1]),
        (COLOURS.muted_text, [8.5, 7.5, 6.2]),
        (COLOURS.accent, [7.8, 6.8, 5.7]),
        (COLOURS.focus_ring, [12.4, 10.9, 9.1]),
        (COLOURS.warning, [7.9, 6.9, 5.7]),
        (COLOURS.success, [10.3, 9.1, 7.5]),
    ];
    let surfaces = [COLOURS.background, COLOURS.panel, COLOURS.raised];
    for (role, ratios) in table {
        for (surface, expected) in surfaces.into_iter().zip(ratios) {
            let ratio = contrast_ratio(role, surface);
            assert!(
                (ratio - expected).abs() <= 0.06,
                "{role:?} on {surface:?}: {ratio:.2}, the table says {expected}"
            );
        }
    }
    // "Text on the accent fill uses #14171C (7.8 : 1)."
    let on_accent = contrast_ratio(COLOURS.text_on_accent, COLOURS.accent);
    assert!((on_accent - 7.8).abs() <= 0.06, "{on_accent:.2}");
    // "#E8B84A for tier 3 (7.1 : 1 on a raised control)".
    let tier_3 = contrast_ratio(Rgb::hex(0xE8B84A), COLOURS.raised);
    assert!((tier_3 - 7.1).abs() <= 0.06, "{tier_3:.2}");
}

/// R11.8 (a): every pair of the theme meets its ratio. Six roles on three
/// backgrounds, the text on the accent, the ring on three backgrounds, three
/// tier stripes and the outline on two backgrounds: 29 pairs.
#[test]
fn r11_8_a_every_pair_of_the_theme_passes() {
    let pairs = theme_pairs(&COLOURS);
    assert_eq!(pairs.len(), 18 + 1 + 3 + 3 + 2);
    assert_eq!(failing_pairs(&pairs), Vec::<String>::new());
    let ring_pairs = pairs
        .iter()
        .filter(|pair| pair.what.starts_with("The focus ring"))
        .count();
    assert_eq!(ring_pairs, 3);
    assert!(
        pairs
            .iter()
            .filter(|pair| pair.what.starts_with("The focus ring"))
            .all(|pair| pair.minimum == 3.0)
    );
}

/// The mockups' control outline: "3.4 : 1 on a panel".
#[test]
fn the_mockups_control_outline_is_3_4_to_1_on_a_panel() {
    let ratio = contrast_ratio(crate::base::theme::CONTROL_OUTLINE, COLOURS.panel);
    assert!((ratio - 3.4).abs() <= 0.06, "{ratio:.2}");
}

/// A failing pair is reported with its ratio.
#[test]
fn a_failing_pair_is_reported() {
    let grey_on_grey = ContrastPair {
        what: "Grey on grey".to_string(),
        foreground: Rgb::hex(0x777777),
        background: Rgb::hex(0x666666),
        minimum: 4.5,
    };
    let failures = failing_pairs(&[grey_on_grey]);
    assert_eq!(failures.len(), 1);
    assert!(
        failures[0].starts_with("Grey on grey: 1."),
        "{}",
        failures[0]
    );
}

/// The rows of section 12.6, built by hand from the spec's table (the real
/// table is package 11's).
fn section_12_6_rows() -> [TeamRow; 8] {
    let row = |number, colour, pattern| TeamRow {
        number,
        colour: Rgb::hex(colour),
        pattern,
    };
    [
        row(1, 0xE69F00, Pattern::Solid),
        row(2, 0x56B4E9, Pattern::Stripes),
        row(3, 0x009E73, Pattern::Dots),
        row(4, 0xF0E442, Pattern::OneBand),
        row(5, 0x3D7FE0, Pattern::CrossHatch),
        row(6, 0xD55E00, Pattern::Half),
        row(7, 0xCC79A7, Pattern::Quarters),
        row(8, 0xBBBBBB, Pattern::Rings),
    ]
}

/// Section 12.12: each team colour on the arena ground and the three
/// backgrounds at 3 : 1; section 12.6 gives the ratio on the ground, which
/// the formula reproduces.
#[test]
fn section_12_12_the_team_pairs() {
    let ground = Rgb::hex(0x1B1E24);
    let rows = section_12_6_rows();
    let pairs = team_pairs(&rows, ground, &COLOURS);
    assert_eq!(pairs.len(), 8 * 4);
    assert_eq!(failing_pairs(&pairs), Vec::<String>::new());
    let on_ground = [7.4, 7.2, 4.9, 12.6, 4.2, 4.3, 5.5, 8.7];
    for (row, expected) in rows.iter().zip(on_ground) {
        let ratio = contrast_ratio(row.colour, ground);
        assert!(
            (ratio - expected).abs() <= 0.06,
            "entry {}: {ratio:.2}, the table says {expected}",
            row.number
        );
    }
}

/// Section 12.12: walls 3.6 : 1 and the deploy-zone line 6.4 : 1 on the
/// ground, each needing 3 : 1.
#[test]
fn section_12_12_the_world_pairs() {
    let world = WorldColours {
        ground: Rgb::hex(0x1B1E24),
        outside: Rgb::hex(0x14171C),
        arena_edge: Rgb::hex(0x3A424E),
        grid: Rgb::hex(0x262B33),
        light: Rgb::hex(0xE8ECF1),
        debug_reachable: Rgb::hex(0x5AB0FF),
        debug_unreached: Rgb::hex(0xFF5C8A),
        debug_uniform_grid: Rgb::hex(0xE8B84A),
        wall: Rgb::hex(0x6B7686),
        deploy_zone_line: Rgb::hex(0x8FA3B8),
        death_mark: Rgb::hex(0xA9B4C2),
        min_range: Rgb::hex(0xFF4D4D),
        pattern_ink: Rgb::hex(0x14171C),
    };
    let pairs = world_pairs(&world);
    assert_eq!(pairs.len(), 2);
    assert_eq!(failing_pairs(&pairs), Vec::<String>::new());
    assert!((pairs[0].ratio() - 3.6).abs() <= 0.06);
    assert!((pairs[1].ratio() - 6.4).abs() <= 0.06);
}

/// Section 10: the text table as it stands has unique, well-formed keys
/// under each owner's name and no empty text.
#[test]
fn section_10_the_text_table_is_sound() {
    assert_eq!(text_table_problems(&parts()), Vec::<String>::new());
}

/// The base's part of the table is under `base.`, and a screen's under its
/// module's name.
#[test]
fn every_owner_has_its_key_prefix() {
    assert_eq!(key_prefix(TextOwner::Base), "base");
    assert_eq!(key_prefix(TextOwner::Screen(Screen::DraftBan)), "draft_ban");
    assert_eq!(key_prefix(TextOwner::Screen(Screen::Lobby)), "lobby");
    let mut prefixes: Vec<&str> = Screen::ALL
        .iter()
        .map(|screen| key_prefix(TextOwner::Screen(*screen)))
        .collect();
    prefixes.push(key_prefix(TextOwner::Base));
    let count = prefixes.len();
    prefixes.sort_unstable();
    prefixes.dedup();
    assert_eq!(prefixes.len(), count, "two owners share a prefix");
}

/// Each kind of fault in the table is found.
#[test]
fn the_text_checks_find_each_fault() {
    const BAD: &[TextEntry] = &[
        TextEntry {
            key: "lobby.ready",
            english: "READY",
        },
        TextEntry {
            key: "lobby.ready",
            english: "Ready again",
        },
        TextEntry {
            key: "battle.speed",
            english: "Speed",
        },
        TextEntry {
            key: "lobby.Start",
            english: "Start",
        },
        TextEntry {
            key: "lobby.empty",
            english: " ",
        },
        TextEntry {
            key: "lobby.spaced",
            english: "Spaced ",
        },
        TextEntry {
            key: "lobby.control",
            english: "Bell\u{7}",
        },
    ];
    let problems = text_table_problems(&[TextPart {
        owner: TextOwner::Screen(Screen::Lobby),
        entries: BAD,
    }]);
    let expected = [
        "the key `lobby.ready` is used twice",
        "the key `battle.speed` does not begin with its owner's name `lobby.`",
        "the key `lobby.Start` is not `lobby.` and a name of a-z, 0-9, _ and .",
        "the text `lobby.empty` is empty",
        "the text `lobby.spaced` has a space at one end",
        "the text `lobby.control` holds a control character",
    ];
    assert_eq!(problems, expected);
}

// ---------------------------------------------------------------------------
// The harness finds what it is meant to find.
// ---------------------------------------------------------------------------

mod harness_checks {
    use egui::{Key, Modifiers, Sense};
    use session::view::{OnlineView, Place, View};

    use crate::base::access::harness::{
        Fixture, arrow_walk_across, check_screen, press, screen_harness, small_targets, tab_cycle,
        unnamed_controls,
    };
    use crate::base::context::ScreenContext;
    use crate::base::focus::{Group, GroupAxis};
    use crate::base::scale::SMALLEST_WINDOW;

    fn menu_view() -> View<'static> {
        View {
            place: Place::Menu,
            online: OnlineView::default(),
        }
    }

    /// R11.8 (c): a control with no label and no tooltip is found.
    #[test]
    fn r11_8_c_an_unnamed_control_is_found() {
        let view = menu_view();
        let harness = screen_harness(
            &view,
            Fixture::default(),
            100,
            SMALLEST_WINDOW,
            (),
            |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
                egui::CentralPanel::default().show(context.ui, |ui| {
                    let _ = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
                });
            },
        );
        assert_eq!(unnamed_controls(&harness).len(), 1);
    }

    /// Section 10.13: a control that is out of the window when it has focus
    /// is found, and one smaller than a target is found.
    #[test]
    fn section_10_13_a_control_out_of_view_or_too_small_is_found() {
        let view = menu_view();
        let mut harness = screen_harness(
            &view,
            Fixture::default(),
            200,
            SMALLEST_WINDOW,
            (),
            |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
                egui::CentralPanel::default().show(context.ui, |ui| {
                    let (_, tiny) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::click());
                    let _ = crate::base::focus::tooltip(tiny, "Tiny");
                    ui.add_space(1000.0);
                    let _ = ui.button("Far below");
                });
            },
        );
        assert_eq!(
            small_targets(&harness).len(),
            1,
            "{:?}",
            small_targets(&harness)
        );
        let error = tab_cycle(&mut harness).expect_err("the far button is out of view");
        assert!(error.contains("`Far below` is out of view"), "{error}");
    }

    /// R11.8 (b): with a dialog open, Tab stays inside it, and the stops
    /// behind it are not expected.
    #[test]
    fn r11_8_b_tab_stays_inside_an_open_dialog() {
        let view = menu_view();
        let mut harness = screen_harness(
            &view,
            Fixture::default(),
            100,
            SMALLEST_WINDOW,
            (),
            |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
                egui::CentralPanel::default().show(context.ui, |ui| {
                    let _ = ui.button("Behind");
                });
                egui::Modal::new(egui::Id::unique("dialog")).show(context.egui, |ui| {
                    let _ = ui.button("Yes");
                    let _ = ui.button("No");
                });
            },
        );
        // Focus starts behind the dialog in its first frame; Tab brings it
        // into the dialog, where it stays.
        press(&mut harness, Modifiers::NONE, Key::Tab);
        let stops: Vec<String> = tab_cycle(&mut harness)
            .expect("a sound cycle")
            .into_iter()
            .map(|stop| stop.label)
            .collect();
        assert_eq!(stops.len(), 2, "{stops:?}");
        assert!(stops.contains(&"Yes".to_string()) && stops.contains(&"No".to_string()));
    }

    /// R11.8 (b): the arrow keys reach every item of a group, which stops
    /// at its ends; the walk names them in order.
    #[test]
    fn r11_8_b_the_arrow_walk_reaches_every_item() {
        let view = menu_view();
        let mut harness = screen_harness(
            &view,
            Fixture::default(),
            100,
            SMALLEST_WINDOW,
            Group::default(),
            |context: &mut ScreenContext<'_, '_>, group: &mut Group| {
                egui::CentralPanel::default().show(context.ui, |ui| {
                    ui.horizontal(|ui| {
                        for (index, name) in ["One", "Two", "Three"].into_iter().enumerate() {
                            let _ = group.item(ui, index, 3, GroupAxis::Horizontal, |ui, sense| {
                                ui.add(egui::Button::new(name).sense(sense))
                            });
                        }
                    });
                });
            },
        );
        harness.run_ok();
        assert_eq!(
            arrow_walk_across(&mut harness).expect("a sound group"),
            ["One", "Two", "Three"]
        );
    }

    /// R11.8 (b) with section 10.1: a group that wraps round is found.
    #[test]
    fn r11_8_b_a_group_that_wraps_is_found() {
        let view = menu_view();
        let mut harness = screen_harness(
            &view,
            Fixture::default(),
            100,
            SMALLEST_WINDOW,
            0usize,
            |context: &mut ScreenContext<'_, '_>, at: &mut usize| {
                egui::CentralPanel::default().show(context.ui, |ui| {
                    let names = ["One", "Two", "Three"];
                    let button = ui.button(names[*at]);
                    if button.has_focus() {
                        let filter = egui::EventFilter {
                            horizontal_arrows: true,
                            ..egui::EventFilter::default()
                        };
                        ui.memory_mut(|memory| memory.set_focus_lock_filter(button.id, filter));
                        let take =
                            |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
                        if take(Key::ArrowRight) {
                            *at = (*at + 1) % names.len();
                        }
                        if take(Key::ArrowLeft) {
                            *at = (*at + names.len() - 1) % names.len();
                        }
                    }
                });
            },
        );
        harness.run_ok();
        let error = arrow_walk_across(&mut harness).expect_err("it wraps");
        assert!(
            error.contains("wraps") || error.contains("never stops"),
            "{error}"
        );
    }

    /// The whole check passes on a screen that follows the rules.
    #[test]
    fn the_whole_check_passes_on_a_sound_screen() {
        let view = menu_view();
        check_screen(
            &view,
            || (),
            |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
                egui::CentralPanel::default().show(context.ui, |ui| {
                    let _ = ui.button("Play");
                    let _ = ui.button("Quit");
                });
            },
        );
    }

    /// The whole check fails on a screen that does not.
    #[test]
    #[should_panic(expected = "unnamed")]
    fn the_whole_check_fails_on_an_unsound_screen() {
        let view = menu_view();
        check_screen(
            &view,
            || (),
            |context: &mut ScreenContext<'_, '_>, _: &mut ()| {
                egui::CentralPanel::default().show(context.ui, |ui| {
                    let _ = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
                });
            },
        );
    }
}

/// Sections 12.6 and 12.12 on `render`'s own tables (package 11): every
/// team colour and the world's walls and deploy-zone line pass on the
/// ground render draws.
#[test]
fn section_12_12_renders_tables_pass() {
    let world = render::look::world_colours();
    let teams = render::team::team_table();
    let mut pairs = team_pairs(teams, world.ground, &COLOURS);
    pairs.extend(world_pairs(world));
    assert_eq!(pairs.len(), 8 * 4 + 2);
    assert_eq!(failing_pairs(&pairs), Vec::<String>::new());
}

//! The rows of the look table and the team table against SPECS.md sections
//! 12.6, 12.9 and 12.12, and the contrast pairs of section 12.12 that hold a
//! world or team colour, computed here by the WCAG formula (R11.8 a). The
//! expected values are the spec's; no ratio is stored in the crate.

use render::look::{LookRow, Proportions, Rgb, Shape, WorldColours};
use render::team::{Pattern, PatternProportions, TEAM_ENTRY_COUNT, TeamRow};
use sim::{Fx, UnitKind};

// ---------------------------------------------------------------------------
// The WCAG formula.
// ---------------------------------------------------------------------------

/// One channel of an sRGB colour as linear light (WCAG 2 relative
/// luminance).
fn linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(colour: Rgb) -> f64 {
    0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b)
}

/// The contrast ratio of two colours: (lighter + 0.05) / (darker + 0.05).
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The ratio as the spec's tables write it, to one decimal.
fn one_decimal(ratio: f64) -> f64 {
    (ratio * 10.0).round() / 10.0
}

#[test]
fn the_contrast_formula_gives_the_known_extremes() {
    let black = Rgb::hex(0x000000);
    let white = Rgb::hex(0xFFFFFF);
    assert!((contrast(black, white) - 21.0).abs() < 1e-9);
    assert!((contrast(white, black) - 21.0).abs() < 1e-9);
    assert!((contrast(white, white) - 1.0).abs() < 1e-9);
}

// ---------------------------------------------------------------------------
// Section 12.9: the look table.
// ---------------------------------------------------------------------------

/// Section 12.9: Kind, Shape and Radius of each row. The section holds the
/// fifteen kinds before the Summoner; package 78 writes the Summoner's and
/// the Thrall's.
const LOOK: [(UnitKind, Shape, f32); 15] = [
    (UnitKind::Striker, Shape::Triangle, 10.0),
    (UnitKind::Sentinel, Shape::Square, 20.0),
    (UnitKind::Ranger, Shape::NarrowDiamond, 10.0),
    (UnitKind::Scout, Shape::Ring, 8.0),
    (UnitKind::Bruiser, Shape::Hexagon, 15.0),
    (UnitKind::Artillery, Shape::Pentagon, 15.0),
    (UnitKind::Chaff, Shape::Dot, 5.0),
    (UnitKind::Sniper, Shape::Plus, 10.0),
    (UnitKind::Skirmisher, Shape::Chevron, 5.0),
    (UnitKind::Dragoon, Shape::Octagon, 15.0),
    (UnitKind::Berserker, Shape::Star, 15.0),
    (UnitKind::Shield, Shape::Trapezoid, 15.0),
    (UnitKind::Interceptor, Shape::ThreeArms, 10.0),
    (UnitKind::Echo, Shape::RingedDot, 12.0),
    (UnitKind::Seeder, Shape::Semicircle, 12.0),
];

#[test]
fn section_12_9_every_row_of_the_look_table() {
    let table = render::look::look_table();
    for (index, (kind, shape, radius)) in LOOK.into_iter().enumerate() {
        let expected = LookRow {
            kind,
            shape,
            radius,
        };
        assert_eq!(table[index], expected, "row {index}");
        assert_eq!(*render::look::look(kind), expected, "look({kind:?})");
        assert_eq!(kind as usize, index, "the rows are in the kinds' order");
    }
}

/// Until package 78 writes their rows, the Summoner and the Thrall are drawn
/// with a stand-in shape at their own radius of section 12.1, so nothing
/// that draws a unit is without a row.
#[test]
fn the_summoner_and_the_thrall_have_a_stand_in_look_at_their_radius() {
    assert_eq!(render::look::look_table().len(), 15);
    for kind in [UnitKind::Summoner, UnitKind::Thrall] {
        let row = render::look::look(kind);
        assert_eq!(row.kind, kind);
        assert_eq!(
            sim::data::unit_stats(kind).radius,
            Fx::from_int(row.radius as i32),
            "{kind:?}"
        );
    }
    for kind in UnitKind::EVERY {
        assert_eq!(render::look::look(kind).kind, kind);
    }
}

#[test]
fn section_12_9_no_two_kinds_share_a_shape() {
    let table = render::look::look_table();
    for (i, a) in table.iter().enumerate() {
        for b in &table[i + 1..] {
            assert_ne!(a.shape, b.shape, "{:?} and {:?}", a.kind, b.kind);
        }
    }
}

/// Section 12.9: "Each shape is drawn inside the circle of the unit's radius,
/// so size shows the radius." The drawn radius is the unit's radius of
/// section 12.1, which the simulation holds.
#[test]
fn section_12_9_the_drawn_radius_is_the_units_radius() {
    for row in render::look::look_table() {
        let whole = row.radius as i32;
        assert_eq!(whole as f32, row.radius, "{:?}: a whole radius", row.kind);
        assert_eq!(
            sim::data::unit_stats(row.kind).radius,
            Fx::from_int(whole),
            "{:?}",
            row.kind
        );
    }
}

#[test]
fn section_12_9_the_proportions_and_times() {
    let expected = Proportions {
        narrow_diamond_length: 2.0,
        narrow_diamond_width: 11.0 / 10.0,
        ring_hole: 1.0 / 2.0,
        ringed_dot_centre: 1.0 / 2.0,
        ringed_dot_ring_width: 1.0 / 6.0,
        arm_width: 1.0 / 3.0,
        star_inner: 1.0 / 2.0,
        trapezoid_top: 1.0 / 2.0,
        health_bar_width: 2.0,
        health_bar_height: 1.0 / 4.0,
        health_bar_min_px: 3.0,
        health_bar_gap: 1.0 / 2.0,
        // "Each mark is twice as wide and twice as high as the bar is high".
        status_mark: 2.0,
        // "It reaches r / 8 beyond the shape in silver, 3 r / 16 in gold
        // and r / 4 in ruby ... and never less than 1 pixel".
        level_outline: [1.0 / 4.0, 5.0 / 16.0, 3.0 / 8.0],
        level_outline_min_px: 2.0,
        splash_ring_ms: 300,
        death_mark_ms: 600,
        // Section 10.6: "a unit's fill lightens for 100 ms when it is hit".
        hit_flash_ms: 100,
        damage_number_rise_points: 12.0,
        // "during its 0.6 s and fades over the last 0.2 s".
        damage_number_ms: 600,
        damage_number_fade_ms: 200,
        projectile_min_px: 2.0,
        bullet_radius: 2.0,
        laser_length: 12.0,
        laser_width: 1.5,
        rocket_length: 8.0,
        rocket_width: 4.0,
        pulse_radius: 4.0,
        pulse_min_px: 3.0,
        // "a square 4 across, never smaller than 3 pixels".
        canister_size: 4.0,
        canister_min_px: 3.0,
        // "a ring around it, at 5/4 of its radius".
        frozen_ring: 1.25,
        state_outline: 1.5,
        state_outline_min_px: 4.0,
        // R8.11: "a line 2 pixels wide ... drawn for 150 ms".
        shot_line_px: 2.0,
        shot_line_ms: 150,
    };
    assert_eq!(*render::look::proportions(), expected);
}

/// Section 12.12: every row of the table of world colours (Q207, Q212), and
/// the ink of the patterns of section 12.6.
#[test]
fn section_12_12_the_world_colours() {
    let expected = WorldColours {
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
        level_silver: Rgb::hex(0xB8C2CF),
        level_gold: Rgb::hex(0xFFE680),
        level_ruby: Rgb::hex(0xE8274B),
        pattern_ink: Rgb::hex(0x14171C),
    };
    assert_eq!(*render::look::world_colours(), expected);
}

// ---------------------------------------------------------------------------
// Section 12.6: the team table.
// ---------------------------------------------------------------------------

/// Section 12.6: Number, Colour, Pattern, and the contrast with the arena
/// ground as the table writes it.
const TEAMS: [(u8, u32, Pattern, f64); TEAM_ENTRY_COUNT] = [
    (1, 0xE69F00, Pattern::Solid, 7.4),
    (2, 0x56B4E9, Pattern::Stripes, 7.2),
    (3, 0x009E73, Pattern::Dots, 4.9),
    (4, 0xF0E442, Pattern::OneBand, 12.6),
    (5, 0x3D7FE0, Pattern::CrossHatch, 4.2),
    (6, 0xD55E00, Pattern::Half, 4.3),
    (7, 0xCC79A7, Pattern::Quarters, 5.5),
    (8, 0xBBBBBB, Pattern::Rings, 8.7),
];

#[test]
fn section_12_6_every_row_of_the_team_table() {
    let table = render::team::team_table();
    for (index, (number, colour, pattern, _)) in TEAMS.into_iter().enumerate() {
        let expected = TeamRow {
            number,
            colour: Rgb::hex(colour),
            pattern,
        };
        assert_eq!(table[index], expected, "row {index}");
        assert_eq!(
            render::team::team(number),
            Some(&expected),
            "team({number})"
        );
    }
}

/// W4: teams never differ by colour alone, so no two entries share a colour
/// or a pattern.
#[test]
fn section_12_6_no_two_entries_share_a_colour_or_a_pattern() {
    let table = render::team::team_table();
    for (i, a) in table.iter().enumerate() {
        for b in &table[i + 1..] {
            assert_ne!(a.colour, b.colour, "entries {} and {}", a.number, b.number);
            assert_ne!(
                a.pattern, b.pattern,
                "entries {} and {}",
                a.number, b.number
            );
        }
    }
}

/// R5.5: the number comes from a message, so any byte is looked up without
/// a panic; an empty seat has entry 0 and no row.
#[test]
fn section_12_6_a_number_outside_1_to_8_has_no_row() {
    for number in 0..=u8::MAX {
        let row = render::team::team(number);
        if (1..=8).contains(&number) {
            assert_eq!(row.map(|r| r.number), Some(number));
        } else {
            assert_eq!(row, None, "team({number})");
        }
    }
}

#[test]
fn section_12_6_the_measures_of_the_patterns_and_the_rim() {
    let expected = PatternProportions {
        line_width: 1.0 / 5.0,
        line_width_bold: 2.0 / 5.0,
        line_min_px: 1.0,
        stripe_spacing: 1.0 / 2.0,
        dot_radius: 4.0 / 25.0,
        dot_spacing: 1.0 / 2.0,
        band_width: 1.0 / 2.0,
        cross_hatch_spacing: 3.0 / 4.0,
        ring_radii: [7.0 / 20.0, 3.0 / 4.0],
        rim_width: 1.0 / 10.0,
        rim_min_px: 1.0,
    };
    assert_eq!(*render::team::pattern_proportions(), expected);
}

// ---------------------------------------------------------------------------
// Section 12.12: the contrast pairs, computed.
// ---------------------------------------------------------------------------

/// The three backgrounds of the interface (section 12.12): the background,
/// a panel, a raised control. They are the `ui` theme's; a team colour is
/// shown on them in a swatch.
const BACKGROUNDS: [(u32, &str); 3] = [
    (0x14171C, "the background"),
    (0x1E232B, "a panel"),
    (0x2A313B, "a raised control"),
];

/// Section 12.6's last column: each team colour on the arena ground, as the
/// table writes it to one decimal.
#[test]
fn section_12_6_the_contrast_column_is_what_the_formula_gives() {
    let ground = render::look::world_colours().ground;
    for (number, _, _, written) in TEAMS {
        let row = render::team::team(number).expect("entries 1 to 8 have rows");
        let ratio = contrast(row.colour, ground);
        assert_eq!(
            one_decimal(ratio),
            written,
            "entry {number}: {ratio:.3} : 1 on the ground"
        );
    }
}

/// Section 12.12: "each team colour of section 12.6 on the arena ground and
/// on each of the three backgrounds, at 3 : 1".
#[test]
fn section_12_12_each_team_colour_has_3_to_1_on_the_ground_and_every_background() {
    let ground = render::look::world_colours().ground;
    for row in render::team::team_table() {
        let ratio = contrast(row.colour, ground);
        assert!(
            ratio >= 3.0,
            "entry {}: {ratio:.2} : 1 on the ground",
            row.number
        );
        for (background, name) in BACKGROUNDS {
            let ratio = contrast(row.colour, Rgb::hex(background));
            assert!(
                ratio >= 3.0,
                "entry {}: {ratio:.2} : 1 on {name}",
                row.number
            );
        }
    }
}

/// Section 12.12: "walls and the deploy-zone line on the arena ground, at
/// 3 : 1", and the ratios the section writes beside them.
#[test]
fn section_12_12_walls_and_the_deploy_zone_line_have_3_to_1_on_the_ground() {
    let colours = render::look::world_colours();
    let wall = contrast(colours.wall, colours.ground);
    let line = contrast(colours.deploy_zone_line, colours.ground);
    assert!(wall >= 3.0, "walls: {wall:.2} : 1");
    assert!(line >= 3.0, "the deploy-zone line: {line:.2} : 1");
    assert_eq!(one_decimal(wall), 3.6, "walls: {wall:.3} : 1");
    assert_eq!(
        one_decimal(line),
        6.4,
        "the deploy-zone line: {line:.3} : 1"
    );
}

/// Section 12.6: the ink of the patterns is the interface's background
/// colour (`#14171C`), so a pattern stands out from every team colour as
/// that colour stands out from the background, which the pairs above check.
#[test]
fn section_12_6_the_pattern_ink_is_the_background_colour() {
    assert_eq!(
        render::look::world_colours().pattern_ink,
        Rgb::hex(BACKGROUNDS[0].0)
    );
}

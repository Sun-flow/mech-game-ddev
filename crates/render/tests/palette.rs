//! The palette file against `render`'s colour tables (SPECS.md section
//! 12.12, "The look files"; VZ5). `look/palette.toml` keeps the team colours
//! and the pattern ink of section 12.6 and the world colours of section
//! 12.12 under the names the spec's tables use; these tests read it and fail
//! when the team table or the world colours of the look table differ from
//! it, naming the entry. The game itself never reads the file in the first
//! milestone: only these tests do.

use std::collections::BTreeMap;
use std::path::PathBuf;

use render::look::{Rgb, WorldColours, world_colours};
use render::team::{TEAM_ENTRY_COUNT, team};

/// Where the palette file is: `look/palette.toml` at the repository's root.
fn palette_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../look/palette.toml")
}

/// The palette file, parsed.
fn palette() -> toml::Table {
    let path = palette_path();
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    text.parse::<toml::Table>()
        .unwrap_or_else(|error| panic!("{} is not valid TOML: {error}", path.display()))
}

/// `#RRGGBB` as a colour, or `None` for any other text.
fn parse_hex(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok().map(Rgb::hex)
}

/// How the spec's tables write a colour.
fn hex(colour: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", colour.r, colour.g, colour.b)
}

/// Compares the group `group` of the palette file with `table`, entry by
/// entry, both ways: every entry of the table is in the file with the same
/// colour, and the file has no entry the table lacks. Every difference is
/// listed, each naming its entry.
fn differences(palette: &toml::Table, group: &str, table: &[(&str, Rgb)]) -> Vec<String> {
    let Some(entries) = palette.get(group).and_then(toml::Value::as_table) else {
        return vec![format!("the palette file has no group [{group}]")];
    };
    let expected: BTreeMap<&str, Rgb> = table.iter().copied().collect();
    let mut found = Vec::new();
    for (name, colour) in &expected {
        match entries.get(*name) {
            None => found.push(format!(
                "[{group}] {name}: the crate's table has {}, the palette file has no such entry",
                hex(*colour)
            )),
            Some(value) => match value.as_str().and_then(parse_hex) {
                None => found.push(format!(
                    "[{group}] {name}: the palette file's value {value} is not a \"#RRGGBB\" string"
                )),
                Some(in_file) if in_file != *colour => found.push(format!(
                    "[{group}] {name}: the palette file has {}, the crate's table has {}",
                    hex(in_file),
                    hex(*colour)
                )),
                Some(_) => {}
            },
        }
    }
    for name in entries.keys() {
        if !expected.contains_key(name.as_str()) {
            found.push(format!(
                "[{group}] {name}: in the palette file but not in the crate's table"
            ));
        }
    }
    found
}

fn assert_agree(group: &str, found: &[String]) {
    assert!(
        found.is_empty(),
        "{} and the colour table of `render` disagree in [{group}]:\n{}",
        palette_path().display(),
        found.join("\n")
    );
}

/// The names of section 12.6's entries 1 to 8, as keys of the file.
const TEAM_NAMES: [&str; TEAM_ENTRY_COUNT] = [
    "orange",
    "sky_blue",
    "green",
    "yellow",
    "blue",
    "vermilion",
    "purple",
    "grey",
];

/// The team colours of section 12.6, entries 1 to 8, and the pattern ink,
/// as the crate holds them.
fn team_colours() -> Vec<(&'static str, Rgb)> {
    let mut table: Vec<(&str, Rgb)> = TEAM_NAMES
        .iter()
        .zip(1u8..)
        .map(|(name, number)| {
            let row = team(number).unwrap_or_else(|| panic!("no team entry {number}"));
            (*name, row.colour)
        })
        .collect();
    table.push(("pattern_ink", world_colours().pattern_ink));
    table
}

/// The world colours of section 12.12, by the names of the table's rows, as
/// the crate holds them. The pattern ink, held with them, is a team colour
/// of section 12.6 and is compared with the team colours.
fn world_colour_rows() -> Vec<(&'static str, Rgb)> {
    // Taken apart whole, so a colour added to the look table does not
    // compile here until it is given a name in the file.
    let WorldColours {
        ground,
        outside,
        arena_edge,
        grid,
        light,
        debug_reachable,
        debug_unreached,
        debug_uniform_grid,
        wall,
        deploy_zone_line,
        death_mark,
        min_range,
        level_silver,
        level_gold,
        level_ruby,
        pattern_ink: _,
    } = *world_colours();
    vec![
        ("arena_ground", ground),
        ("outside_the_arena", outside),
        ("arena_edge", arena_edge),
        ("walls", wall),
        ("deploy_zone_line", deploy_zone_line),
        ("grid", grid),
        ("light_marks", light),
        ("death_mark", death_mark),
        ("minimum_range", min_range),
        ("level_silver", level_silver),
        ("level_gold", level_gold),
        ("level_ruby", level_ruby),
        ("debug_reachable_cell", debug_reachable),
        ("debug_unreached_cell", debug_unreached),
        ("debug_uniform_grid", debug_uniform_grid),
    ]
}

/// Section 12.6 and 12.12: every team colour and the pattern ink in the
/// team table equal the palette file's, and the file has no other entry in
/// that group.
#[test]
fn the_team_colours_agree_with_the_palette_file() {
    let found = differences(&palette(), "team_colours", &team_colours());
    assert_agree("team_colours", &found);
}

/// Section 12.12: every world colour of the look table equals the palette
/// file's, and the file has no other entry in that group.
#[test]
fn the_world_colours_agree_with_the_palette_file() {
    let found = differences(&palette(), "world_colours", &world_colour_rows());
    assert_agree("world_colours", &found);
}

/// The comparison itself: a changed value on either side, a missing entry
/// and an extra one are each reported by the entry's name.
#[test]
fn a_difference_names_its_entry() {
    let file: toml::Table = r##"
        [world_colours]
        arena_ground = "#1B1E25"
        walls = "6B7686"
        extra = "#000000"
    "##
    .parse()
    .expect("the sample is valid TOML");
    let table = [
        ("arena_ground", Rgb::hex(0x1B1E24)),
        ("walls", Rgb::hex(0x6B7686)),
        ("grid", Rgb::hex(0x262B33)),
    ];
    let found = differences(&file, "world_colours", &table);
    assert_eq!(found.len(), 4, "{found:#?}");
    let names = |name: &str| found.iter().any(|line| line.contains(name));
    assert!(names(
        "[world_colours] arena_ground: the palette file has #1B1E25, the crate's table has #1B1E24"
    ));
    assert!(names("[world_colours] walls:"));
    assert!(names("[world_colours] grid:"));
    assert!(names("[world_colours] extra:"));
    assert_eq!(
        differences(&file, "team_colours", &table),
        ["the palette file has no group [team_colours]"]
    );
}

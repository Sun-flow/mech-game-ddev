//! The palette file against the theme of `ui` (SPECS.md section 12.12, "The
//! look files"; VZ5). `look/palette.toml` keeps the interface colours of
//! section 12.12 (every role of the table, the three backgrounds and the
//! text on the accent fill) and the tier stripe colours of the shop under
//! the names the spec uses; these tests read it and fail when the theme's
//! colours differ from it, naming the entry. The game itself never reads
//! the file in the first milestone: only these tests do.

use std::collections::BTreeMap;
use std::path::PathBuf;

use render::look::Rgb;
use ui::base::theme::{COLOURS, CONTROL_OUTLINE, Colours, DIVIDER};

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
                "[{group}] {name}: the theme has {}, the palette file has no such entry",
                hex(*colour)
            )),
            Some(value) => match value.as_str().and_then(parse_hex) {
                None => found.push(format!(
                    "[{group}] {name}: the palette file's value {value} is not a \"#RRGGBB\" string"
                )),
                Some(in_file) if in_file != *colour => found.push(format!(
                    "[{group}] {name}: the palette file has {}, the theme has {}",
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
                "[{group}] {name}: in the palette file but not in the theme"
            ));
        }
    }
    found
}

fn assert_agree(group: &str, found: &[String]) {
    assert!(
        found.is_empty(),
        "{} and the theme of `ui` disagree in [{group}]:\n{}",
        palette_path().display(),
        found.join("\n")
    );
}

/// The interface colours of section 12.12 by the names of the table's rows
/// and the backgrounds its columns name, as the theme holds them.
fn interface_colours() -> Vec<(&'static str, Rgb)> {
    // Taken apart whole, so a colour added to the theme does not compile
    // here until it is given a name in the file. The tier stripes are
    // compared in their own group.
    let Colours {
        background,
        panel,
        raised,
        text,
        muted_text,
        accent,
        focus_ring,
        warning,
        success,
        text_on_accent,
        tier_stripes: _,
    } = COLOURS;
    vec![
        ("background", background),
        ("panel", panel),
        ("raised_control", raised),
        ("text", text),
        ("muted_text", muted_text),
        ("accent", accent),
        ("focus_ring", focus_ring),
        ("warning_and_error", warning),
        ("success", success),
        ("control_outline", CONTROL_OUTLINE),
        ("divider", DIVIDER),
        ("text_on_accent", text_on_accent),
    ]
}

/// The tier stripes of the shop, tiers 1 to 3, as the theme holds them.
fn tier_stripes() -> Vec<(&'static str, Rgb)> {
    let [tier_1, tier_2, tier_3] = COLOURS.tier_stripes;
    vec![("tier_1", tier_1), ("tier_2", tier_2), ("tier_3", tier_3)]
}

/// Section 12.12: every role of the table, the three backgrounds and the
/// text on the accent fill equal the palette file's, and the file has no
/// other entry in that group.
#[test]
fn the_interface_colours_agree_with_the_palette_file() {
    let found = differences(&palette(), "interface_colours", &interface_colours());
    assert_agree("interface_colours", &found);
}

/// Section 12.12: the three tier stripe colours equal the palette file's,
/// and the file has no other entry in that group.
#[test]
fn the_tier_stripes_agree_with_the_palette_file() {
    let found = differences(&palette(), "tier_stripes", &tier_stripes());
    assert_agree("tier_stripes", &found);
}

/// The comparison itself: a changed value on either side, a missing entry
/// and an extra one are each reported by the entry's name.
#[test]
fn a_difference_names_its_entry() {
    let file: toml::Table = r##"
        [tier_stripes]
        tier_1 = "#A9B4C3"
        tier_2 = 5
        tier_4 = "#000000"
    "##
    .parse()
    .expect("the sample is valid TOML");
    let table = [
        ("tier_1", Rgb::hex(0xA9B4C2)),
        ("tier_2", Rgb::hex(0x5AB0FF)),
        ("tier_3", Rgb::hex(0xE8B84A)),
    ];
    let found = differences(&file, "tier_stripes", &table);
    assert_eq!(found.len(), 4, "{found:#?}");
    let names = |name: &str| found.iter().any(|line| line.contains(name));
    assert!(names(
        "[tier_stripes] tier_1: the palette file has #A9B4C3, the theme has #A9B4C2"
    ));
    assert!(names("[tier_stripes] tier_2:"));
    assert!(names("[tier_stripes] tier_3:"));
    assert!(names("[tier_stripes] tier_4:"));
    assert_eq!(
        differences(&file, "interface_colours", &table),
        ["the palette file has no group [interface_colours]"]
    );
}

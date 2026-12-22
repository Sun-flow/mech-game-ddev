//! Tests of the Units guide against SPECS.md section 10.15 (with 10.1 and
//! R11.8): its contents, its keys, its texts against the spec's table, and
//! the checks every screen passes.

use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::base::access::harness::{Fixture, check_screen, menu_view, press};
use crate::base::access::harness::{driven_harness, focused_label, shows, shows_part};

/// R11.8: the guide, open over the main menu, passes the checks of every
/// screen at every scale: named controls, large enough targets, and a Tab
/// cycle that stays inside it.
#[test]
fn r11_8_the_guide_passes_the_checks() {
    let view = menu_view();
    check_screen(&view, State::default, show);
}

/// Section 10.15, "States" and "Controls": the first time the guide opens
/// the chosen kind is Chaff and focus is on it in the list; Tab visits the
/// pressed icon, the list and the details, and the arrow keys choose the
/// next kind, whose details are shown.
#[test]
fn section_10_15_opens_on_chaff_and_the_arrows_choose() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(focused_label(&harness).as_deref(), Some("Chaff"));
    assert!(harness.state().state.menu_open, "W6: it is a menu");
    assert!(shows(&harness, "Units"));
    assert!(shows(&harness, "Every kind, before techs"));
    assert!(shows(&harness, "Chaff pack · 18 units · 100 gold · tier 1"));
    assert!(shows(&harness, text(&SUMMARIES[0])));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(focused_label(&harness).as_deref(), Some("Skirmisher"));
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Skirmisher);
    assert!(shows(
        &harness,
        "Skirmishers pack · 12 units · 100 gold · tier 1"
    ));
    assert!(shows(&harness, "About Skirmisher"));
}

/// Section 10.15: the details hold the kind's stats before techs, laid out
/// as the pack panel lays them out, and its techs with their effects.
#[test]
fn section_10_15_the_details_of_artillery() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    for _ in 0..13 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Artillery);
    assert!(shows(
        &harness,
        "Artillery pack · 2 units · 300 gold · tier 3"
    ));
    for (name, value) in [
        ("HP", "850"),
        ("Damage", "450"),
        ("Range", "450"),
        ("Minimum range", "150"),
        ("Attacks/s", "0.4"),
        ("Splash radius", "45"),
    ] {
        assert!(shows(&harness, name), "{name}");
        assert!(shows(&harness, value), "{name} {value}");
    }
    assert!(!shows(&harness, "Barrier HP"), "only where not 0");
    for tech in techs_for(UnitKind::Artillery) {
        assert!(shows(&harness, tech_name(*tech)), "{tech:?}");
    }
    assert!(shows_part(
        &harness,
        "the dashed part is too close to fire at"
    ));
}

/// Section 10.15 (A171, A172): the guide lists DPS, damage x attacks per
/// second, and a projectile speed for every kind that is not melee: the
/// Artillery's rockets 300, the Sniper's "instant"; Chaff, melee, has none.
#[test]
fn a172_the_guide_lists_dps_and_projectile_speed() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Chaff);
    assert!(shows(&harness, "DPS"));
    assert!(!shows(&harness, "Projectile speed"));
    for _ in 0..3 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Sniper);
    for words in ["DPS", "240.0", "Projectile speed", "instant"] {
        assert!(shows(&harness, words), "{words}");
    }
    for _ in 0..10 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Artillery);
    // 450 x 0.4.
    for words in ["DPS", "180.0", "Projectile speed", "300"] {
        assert!(shows(&harness, words), "{words}");
    }
    // The guide shows no level's gains.
    for gain in ["+850", "+450", "+180.0"] {
        assert!(!shows(&harness, gain), "{gain}");
    }
}

/// Section 10.15 with A148: the Echo is listed after the Interceptor, the
/// last kind of tier 2, with its summary, its playstyle, its stats and its
/// six techs.
#[test]
fn section_10_15_the_details_of_the_echo() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    for _ in 0..10 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Interceptor);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Echo);
    assert_eq!(focused_label(&harness).as_deref(), Some("Echo"));
    assert!(shows(&harness, "Echo pack · 1 unit · 200 gold · tier 2"));
    assert!(shows(&harness, "A slow shot that bursts over an area."));
    assert!(shows(
        &harness,
        "Clears swarms from behind a front line. Its shot is weak against anything sturdy, and it fires once a second, at one target's worth of ground, so fast units that reach it win."
    ));
    assert_eq!(
        summary(UnitKind::Echo),
        "A slow shot that bursts over an area."
    );
    for (name, value) in [
        ("HP", "1,600"),
        ("Damage", "240"),
        ("Range", "280"),
        ("Attacks/s", "1.0"),
        ("Move speed", "75"),
        ("Splash radius", "20"),
    ] {
        assert!(shows(&harness, name), "{name}");
        assert!(shows(&harness, value), "{name} {value}");
    }
    assert!(!shows(&harness, "Minimum range"), "only where not 0");
    assert!(!shows(&harness, "Barrier HP"), "only where not 0");
    let techs = techs_for(UnitKind::Echo);
    assert_eq!(techs.len(), 6);
    for tech in techs {
        assert!(shows(&harness, tech_name(*tech)), "{tech:?}");
    }
    assert!(shows(&harness, "Aftershock"));
    assert!(shows(
        &harness,
        "One second after its shot bursts, a second blast in the same area deals half the shot's damage."
    ));
}

/// Section 10.15 with A186: the Interceptor's playstyle says that its
/// interception fades: "Each rocket one shoots down makes its next shot at
/// a rocket less sure, by 20 points down to 20%, and a rocket it misses
/// flies on."
#[test]
fn section_10_15_the_interceptors_playstyle_tells_of_the_fading_interception() {
    assert_eq!(
        playstyle(UnitKind::Interceptor),
        "Interceptors are the answer to Artillery: they shoot its rockets out of the air. Against an army without rockets they are an ordinary ranged unit. Each rocket one shoots down makes its next shot at a rocket less sure, by 20 points down to 20%, and a rocket it misses flies on. Flak Burst turns a downed rocket against the units around where it fell."
    );
}

/// Section 10.15 with A159: the Seeder is listed after the Echo, the last
/// kind of tier 2, with its summary, its playstyle, its stats, a dash
/// where its damage would stand, and its eight techs.
#[test]
fn section_10_15_the_details_of_the_seeder() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    for _ in 0..11 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Echo);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Seeder);
    assert_eq!(focused_label(&harness).as_deref(), Some("Seeder"));
    assert!(shows(
        &harness,
        "Seeders pack · 2 units · 200 gold · tier 2"
    ));
    assert!(shows(
        &harness,
        "Lays ground that slows, burns or freezes; deals no damage itself."
    ));
    assert!(shows(
        &harness,
        "It fights from the middle of your army, ahead of your long-range units and behind your front line. Its ground acts on everyone standing in it, your own units too, so mind where your melee fights."
    ));
    assert_eq!(
        summary(UnitKind::Seeder),
        "Lays ground that slows, burns or freezes; deals no damage itself."
    );
    for (name, value) in [
        ("HP", "900"),
        // "A kind whose damage is 0 shows a dash."
        ("Damage", "-"),
        ("Range", "220"),
        ("Attacks/s", "0.25"),
        // Its DPS is a dash as well, and its canister flies at 250.
        ("DPS", "-"),
        ("Projectile speed", "250"),
        ("Move speed", "70"),
        ("Armour", "0"),
        ("Splash radius", "40"),
    ] {
        assert!(shows(&harness, name), "{name}");
        assert!(shows(&harness, value), "{name} {value}");
    }
    assert!(!shows(&harness, "Minimum range"), "only where not 0");
    assert!(!shows(&harness, "Barrier HP"), "only where not 0");
    let techs = techs_for(UnitKind::Seeder);
    assert_eq!(techs.len(), 8);
    for tech in techs {
        assert!(shows(&harness, tech_name(*tech)), "{tech:?}");
    }
    assert!(shows(&harness, "Its ground lasts 2 seconds longer."));
}

/// Section 10.15: the pressed icon closes the guide; Escape is the
/// router's (its test is in the router's tests).
#[test]
fn section_10_15_the_pressed_icon_closes() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    harness
        .get_all_by_label("Units")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("the pressed icon")
        .click();
    harness.run_ok();
    assert_eq!(
        harness.state().state.screens,
        [crate::base::context::ScreenRequest::Close]
    );
}

/// Section 10.15: the range chart lists the kinds by range, then in the
/// order of section 12.2: Chaff first, Sniper last, and the three kinds of
/// range 100 as the packs table lists them.
#[test]
fn section_10_15_the_range_chart_order() {
    let order = range_order();
    assert_eq!(order.len(), UnitKind::COUNT);
    assert_eq!(order.first(), Some(&UnitKind::Chaff));
    assert_eq!(order.last(), Some(&UnitKind::Sniper));
    let hundred: Vec<UnitKind> = order
        .iter()
        .copied()
        .filter(|kind| unit_stats(*kind).range == Fx::from_int(100))
        .collect();
    assert_eq!(
        hundred,
        [UnitKind::Scout, UnitKind::Bruiser, UnitKind::Shield]
    );
}

/// Section 10.15: the summary and playstyle of every kind are the spec's
/// table, word for word, in the order of section 12.2.
#[test]
fn section_10_15_the_texts_are_the_specs() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../SPECS.md");
    let spec = std::fs::read_to_string(path).expect("SPECS.md");
    let start = spec.find("### 10.15 Units").expect("section 10.15");
    let section = &spec[start..];
    let section = &section[..section.find("\n## ").unwrap_or(section.len())];
    let rows: Vec<Vec<&str>> = section
        .lines()
        .filter(|line| line.starts_with("| ") && line.matches(" | ").count() == 2)
        .map(|line| {
            line.trim_matches('|')
                .split(" | ")
                .map(str::trim)
                .collect::<Vec<_>>()
        })
        .filter(|cells| packs().iter().any(|row| kind_name(row.kind) == cells[0]))
        .collect();
    assert_eq!(rows.len(), UnitKind::COUNT);
    for (index, row) in packs().iter().enumerate() {
        assert_eq!(rows[index][0], kind_name(row.kind));
        assert_eq!(rows[index][1], text(&SUMMARIES[index]), "{:?}", row.kind);
        assert_eq!(rows[index][2], text(&PLAYSTYLES[index]), "{:?}", row.kind);
        assert_eq!(summary(row.kind), text(&SUMMARIES[index]));
    }
}

/// Section 10.15 with 10.1, "Numbers" (Q294): attacks per second has at
/// least one decimal in the guide too: the Skirmisher's 2 reads "2.0".
#[test]
fn q294_the_guide_writes_attacks_per_second_with_a_decimal() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Skirmisher);
    assert!(shows(&harness, "Attacks/s"));
    assert!(shows(&harness, "2.0"));
    assert!(!shows(&harness, "2"));
}

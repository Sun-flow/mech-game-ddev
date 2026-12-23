//! Tests of the Units guide against SPECS.md section 10.15 (with 10.1 and
//! R11.8): its contents, its keys, its texts against the spec's table, and
//! the checks every screen passes.

use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::base::access::harness::{Fixture, check_screen, menu_view, press};
use crate::base::access::harness::{driven_harness, focused_label, has_text, shows, shows_part};

mod cards;

/// Whether the chosen kind has a stat line of this name: a text of that
/// name above the group "What the stats mean", which names all twelve
/// stats whatever the kind (R18.9).
fn has_stat_line<S>(harness: &egui_kittest::Harness<'_, S>, name: &str) -> bool {
    let group = harness.get_by_label("What the stats mean").rect().top();
    harness
        .query_all_by_label(name)
        .any(|node| node.rect().bottom() <= group)
}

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
        ("Range", "400"),
        ("Minimum range", "150"),
        ("Attacks/s", "0.4"),
        ("Splash radius", "45"),
    ] {
        assert!(has_stat_line(&harness, name), "{name}");
        assert!(shows(&harness, value), "{name} {value}");
    }
    assert!(!has_stat_line(&harness, "Barrier HP"), "only where not 0");
    for tech in techs_for(UnitKind::Artillery) {
        assert!(shows(&harness, tech_name(*tech)), "{tech:?}");
    }
    assert!(shows_part(
        &harness,
        "the dashed part is too close to fire at"
    ));
}

/// Section 10.15 (R21.12, R21.13; AC145): the Summoner is the last kind of
/// the list; it has dashes for what it does not do, and under its stats
/// stand those of the Thralls it summons, which have no page of their own.
#[test]
fn section_10_15_the_summoners_page_shows_its_thralls() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "Summons a Thrall every 7 s"));
    for _ in 0..UnitKind::COUNT {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Summoner);
    assert!(shows(
        &harness,
        "Summoner pack · 1 unit · 300 gold · tier 3"
    ));
    let line = harness.get_by_label("Summons a Thrall every 7 s").rect();
    // Damage, attacks per second and DPS.
    let dashes: Vec<f32> = harness
        .query_all_by_label("-")
        .map(|node| node.rect().top())
        .collect();
    assert_eq!(dashes.len(), 3);
    assert!(dashes.iter().all(|top| *top < line.top()));
    for value in ["1,200", "200", "60"] {
        let above = harness
            .query_all_by_label(value)
            .any(|node| node.rect().bottom() <= line.top());
        assert!(above, "the Summoner's {value}");
    }
    let chart = harness.get_by_label_contains("against every kind").rect();
    for value in ["300", "45", "1.0", "45.0", "30", "130"] {
        let below = harness
            .query_all_by_label(value)
            .any(|node| node.rect().top() >= line.bottom() && node.rect().bottom() < chart.top());
        assert!(below, "the Thrall's {value}");
    }
    assert!(!has_stat_line(&harness, "Projectile speed"));
    for tech in techs_for(UnitKind::Summoner) {
        assert!(shows(&harness, tech_name(*tech)), "{tech:?}");
    }
}

/// Section 10.15 (A171, A172): the guide lists DPS, damage x attacks per
/// second, and a projectile speed for every kind that is not melee: the
/// Artillery's rockets 300, the Sniper's "instant"; Chaff, melee, has none.
#[test]
fn a172_the_guide_lists_dps_and_projectile_speed() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Chaff);
    assert!(!has_stat_line(&harness, "Projectile speed"));
    assert!(has_stat_line(&harness, "DPS"));
    for _ in 0..3 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Sniper);
    for words in ["DPS", "240.0", "Projectile speed", "instant"] {
        assert!(shows(&harness, words), "{words}");
    }
    for name in ["DPS", "Projectile speed"] {
        assert!(has_stat_line(&harness, name), "{name}");
    }
    for _ in 0..10 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Artillery);
    // 450 x 0.4.
    for words in ["DPS", "180.0", "Projectile speed", "300"] {
        assert!(shows(&harness, words), "{words}");
    }
    for name in ["DPS", "Projectile speed"] {
        assert!(has_stat_line(&harness, name), "{name}");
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
        "Clears swarms from behind a front line. Fast units that reach it win."
    ));
    assert_eq!(
        summary(UnitKind::Echo),
        "A slow shot that bursts over an area."
    );
    for (name, value) in [
        ("HP", "1,800"),
        ("Damage", "280"),
        ("Range", "200"),
        ("Attacks/s", "1.0"),
        ("Move speed", "75"),
        ("Splash radius", "25"),
    ] {
        assert!(has_stat_line(&harness, name), "{name}");
        assert!(shows(&harness, value), "{name} {value}");
    }
    // Its damage is 280 and its range 200 (section 12.1), so the damage's
    // value stands once.
    assert_eq!(harness.query_all_by_label("280").count(), 1);
    assert!(
        !has_stat_line(&harness, "Minimum range"),
        "only where not 0"
    );
    assert!(!has_stat_line(&harness, "Barrier HP"), "only where not 0");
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
/// where its damage would stand, and its nine techs.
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
        assert!(has_stat_line(&harness, name), "{name}");
        assert!(shows(&harness, value), "{name} {value}");
    }
    assert!(
        !has_stat_line(&harness, "Minimum range"),
        "only where not 0"
    );
    assert!(!has_stat_line(&harness, "Barrier HP"), "only where not 0");
    let techs = techs_for(UnitKind::Seeder);
    assert_eq!(techs.len(), 9);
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

/// R18.9 (A197): the chosen kind's column ends with the group "What the
/// stats mean": all twelve stats in the order of section 10.5's table,
/// each its name and its text on one line, also those the kind lacks
/// (Chaff, a melee kind, has no projectile speed and no barrier).
#[test]
fn r18_9_the_guide_lists_what_all_twelve_stats_mean() {
    let view = menu_view();
    let harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Chaff);
    let heading = harness.get_by_label("What the stats mean").rect();
    let techs = harness.get_by_label("Techs").rect();
    assert!(heading.top() > techs.bottom());
    let meanings = stat_meanings();
    assert_eq!(
        meanings.map(|(name, _)| name),
        [
            "HP",
            "Damage",
            "Attacks per second",
            "DPS",
            "Armour",
            "Move speed",
            "Range",
            "Minimum range",
            "Projectile speed",
            "Splash radius",
            "Barrier radius",
            "Barrier HP",
        ]
    );
    let mut above = heading.bottom();
    for (name, means) in meanings {
        // Once: no card is showing.
        let text = harness.get_by_label(means).rect();
        assert!(text.top() >= above - 1.0, "{name}: {text:?}");
        above = text.top() + 1.0;
        let named = harness
            .query_all_by_label(name)
            .map(|node| node.rect())
            .any(|rect| (rect.top() - text.top()).abs() < 4.0 && rect.left() <= text.left());
        assert!(named, "{name} stands before its text");
    }
    // It is the same for every kind.
    let mut harness = harness;
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(harness.state().state.state.chosen(), UnitKind::Skirmisher);
    for (_, means) in meanings {
        assert!(has_text(&harness, means));
    }
}

/// R18.9: the group is reached without a pointer: with focus on the right
/// column, Down scrolls to its last line.
#[test]
fn r18_9_the_group_scrolls_into_view_by_keyboard() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let last = stat_meanings()[11].1;
    let window = harness.ctx.content_rect();
    assert!(harness.get_by_label(last).rect().bottom() > window.bottom());
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("About Chaff"));
    for _ in 0..40 {
        press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    }
    let shown = harness.get_by_label(last).rect();
    assert!(shown.bottom() <= window.bottom(), "{shown:?}");
    assert!(shown.top() >= window.top());
}

/// R18.9: a stat line of the chosen kind, its name and its value together,
/// shows the stat's card while the pointer is on it: the name as a heading
/// and the text, to the right of the stats with its top level with the
/// line (P58.1). Off the stats it goes.
#[test]
fn r18_9_a_stat_line_of_the_guide_shows_its_card() {
    let view = menu_view();
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let meanings = stat_meanings();
    let top_most = |harness: &egui_kittest::Harness<'_, _>, label: &str| {
        harness
            .query_all_by_label(label)
            .map(|node| node.rect())
            .min_by(|a, b| a.top().total_cmp(&b.top()))
            .expect("shown")
    };
    // (the line's name, the line's value, the table's row)
    for (name, value, row) in [
        ("HP", "110", 0),
        ("Attacks/s", "1.5", 2),
        ("DPS", "45.0", 3),
    ] {
        let (heading, means) = meanings[row];
        assert!(has_text(&harness, means), "{name}: no card yet");
        let line = top_most(&harness, name);
        let number = top_most(&harness, value);
        for at in [line.center(), number.center()] {
            harness.event(egui::Event::PointerMoved(at));
            harness.run_ok();
            assert_eq!(harness.query_all_by_label(means).count(), 2, "{name}");
            let card = top_most(&harness, means);
            assert!(card.left() > number.right(), "{name}: {card:?}");
            let title = harness
                .query_all_by_label(heading)
                .map(|node| node.rect())
                .find(|rect| rect.left() > number.right() && rect.top() < card.top())
                .expect("the heading");
            assert!((title.top() - line.top()).abs() < 12.0, "{name}: {title:?}");
            assert!(title.bottom() <= card.top() + 1.0, "{name}");
            // Only this stat's card.
            let cards = meanings
                .iter()
                .filter(|(_, other)| harness.query_all_by_label(other).count() == 2)
                .count();
            assert_eq!(cards, 1, "{name}");
        }
    }
    let heading = harness.get_by_label("Stats").rect();
    harness.event(egui::Event::PointerMoved(heading.center()));
    harness.run_ok();
    harness.step();
    for (_, means) in meanings {
        assert!(has_text(&harness, means));
    }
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

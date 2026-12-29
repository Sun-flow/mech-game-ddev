//! Tests of the stats' cards in the info box against SPECS.md section 10.5,
//! "What a stat means" (R18.9, A197; package 58): the twelve texts against
//! the spec's table, the card of each stat's cell, and the shop's stat
//! block without one.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use session::view::{BuildStage, BuildView, OnlineView, PhaseView, View};
use sim::{Fx, PackId, PlacedPack, RoundPlan, Slot, UnitId, UnitKind, Vec2};

use super::icons::Stat;
use super::*;
use crate::base::access::harness::{
    Driven, Fixture, SampleMatch, Shown, driven_harness_from, shows, stops,
};

/// The local player's packs in the match these tests play, each with its
/// counter: between them they show all twelve stats.
const OWN: [(UnitKind, u32); 3] = [
    (UnitKind::Striker, 1),
    (UnitKind::Artillery, 10),
    (UnitKind::Shield, 20),
];
/// The other player's pack.
const THEIRS: (UnitKind, u32) = (UnitKind::Sentinel, 1);

fn pack_id(slot: u8, counter: u32) -> PackId {
    PackId(UnitId::from_parts(Slot(slot), counter).0)
}

/// The sample match at round 3 with the packs above, bought in round 1.
fn sample() -> SampleMatch {
    let placed = |kind, slot: u8, counter, x: i32, y: i32| PlacedPack {
        kind,
        centre: Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        },
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
        round: 1,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    };
    let mut sample = SampleMatch::new();
    for (index, (kind, counter)) in OWN.into_iter().enumerate() {
        let y = 400 + 300 * i32::try_from(index).expect("small");
        sample.state.players[0]
            .packs
            .push(placed(kind, 0, counter, 300, y));
    }
    sample.state.players[0].next_unit_counter = 30;
    sample.state.players[1]
        .packs
        .push(placed(THEIRS.0, 1, THEIRS.1, 700, 600));
    sample.state.players[1].next_unit_counter = 10;
    sample
}

/// The view of the build phase of `sample` at `stage`.
fn view<'a>(sample: &'a SampleMatch, plan: &'a RoundPlan, stage: BuildStage) -> View<'a> {
    sample.view(
        PhaseView::Build(BuildView {
            round: 3,
            timer_left_ms: Some(41_000),
            stage,
            plan,
            skip_clicked: false,
            own_sold: 0,
            can_undo: false,
            sells_left: 1,
            moves_left: 0,
            planning: None,
        }),
        OnlineView::default(),
    )
}

type Screen<'a> = Harness<'a, Shown<Driven<State>>>;

/// The screen with `selection` selected.
fn started<'a>(view: &'a View<'a>, selection: Vec<PackId>) -> Screen<'a> {
    let state = State {
        selection,
        ..State::default()
    };
    driven_harness_from(view, Fixture::default(), state, show)
}

/// Whether a stat's card showed in the last frame.
fn card_shown(harness: &Screen<'_>) -> bool {
    let layer = egui::LayerId::new(egui::Order::Tooltip, info_box::stat_card_id());
    harness
        .ctx
        .memory(|memory| memory.areas().visible_last_frame(&layer))
}

/// Puts the pointer at `at` and lets the screen settle.
fn point_at(harness: &mut Screen<'_>, at: egui::Pos2) {
    harness.event(egui::Event::PointerMoved(at));
    harness.run_ok();
}

/// The label of a stat's icon for R11.8: its short name, and for the
/// letters "DPS" the words "Damage per second".
fn icon_label(line: &info_box::StatLine) -> &'static str {
    if line.stat == Stat::Dps {
        "Damage per second"
    } else {
        line.name
    }
}

/// Where the icon of a stat of the box stands.
fn icon_rect(harness: &Screen<'_>, line: &info_box::StatLine) -> egui::Rect {
    harness
        .get_by_role_and_label(Role::Image, icon_label(line))
        .rect()
}

/// The table "What a stat means" of a section of SPECS.md: each row's
/// name and text.
fn spec_table(heading: &str) -> Vec<(String, String)> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../SPECS.md");
    let spec = std::fs::read_to_string(path).expect("SPECS.md");
    let start = spec.find(heading).expect("the section");
    let section = &spec[start..];
    let section = &section[..section[1..]
        .find("\n### ")
        .map_or(section.len(), |at| at + 1)];
    let after = section
        .lines()
        .skip_while(|line| line.trim() != "| Stat | Text |")
        .skip(2);
    after
        .take_while(|line| line.starts_with("| "))
        .map(|line| {
            let cells: Vec<&str> = line.trim().trim_matches('|').split(" | ").collect();
            assert_eq!(cells.len(), 2, "{line}");
            (cells[0].trim().to_string(), cells[1].trim().to_string())
        })
        .collect()
}

/// R18.9 (A197): the twelve names and texts are the table "What a stat
/// means" of section 10.5, word for word and in its order, and that table
/// is the one of section 18.6, which the decision wrote.
#[test]
fn r18_9_the_twelve_texts_are_the_specs() {
    let table = spec_table("### 10.5 Build");
    assert_eq!(table.len(), 12);
    assert_eq!(table, spec_table("### 18.6 What a stat means"));
    let meanings = info_box::stat_meanings();
    for (index, (name, means)) in table.iter().enumerate() {
        assert_eq!(meanings[index].0, name);
        assert_eq!(meanings[index].1, means, "{name}");
        assert!(
            TEXT.iter().any(|entry| entry.english == means),
            "{name}: in the text table"
        );
    }
    // Armour's has its example, and the spelling is the spec's.
    let armour = meanings[4];
    assert_eq!(armour.0, "Armour");
    assert!(armour.1.contains("a hit of 100 on 30 armour removes 70"));
    // The heading is the table's name, in full where the box's own name
    // for the stat is short (P58.2).
    assert_eq!(meanings[2].0, "Attacks per second");
    assert_eq!(meanings[3].0, "DPS");
}

/// R18.9: the cell of each stat of the info box shows that stat's card
/// while the pointer is on it, on the icon or on the value: the name as a
/// heading and the text. Between them the three packs show all twelve
/// stats. The card stands to the left of the box, its foot level with the
/// foot of the stats (P58.1), and the icon has no tooltip beside it.
#[test]
fn r18_9_each_stat_cell_shows_its_card() {
    let sample = sample();
    let plan = RoundPlan::default();
    let view = view(&sample, &plan, BuildStage::Planning);
    let meanings = info_box::stat_meanings();
    let mut seen = Vec::new();
    for (kind, counter) in OWN {
        let mut harness = started(&view, vec![pack_id(0, counter)]);
        assert!(!card_shown(&harness), "{kind:?}: none before the pointer");
        let box_rect = harness.state().out.arena_covers[0];
        let lines = info_box::box_stats(kind, &[], 1);
        let stats_foot = lines
            .iter()
            .map(|line| icon_rect(&harness, line).bottom())
            .fold(f32::NEG_INFINITY, f32::max);
        for line in &lines {
            let icon = icon_rect(&harness, line);
            let (name, means) = meanings
                .iter()
                .copied()
                .find(|(name, _)| match line.stat {
                    Stat::Attacks => *name == "Attacks per second",
                    _ => *name == line.name,
                })
                .expect("a row of the table");
            // On the icon, and on the value to its right.
            for at in [icon.center(), icon.right_center() + egui::vec2(12.0, 0.0)] {
                point_at(&mut harness, at);
                assert!(card_shown(&harness), "{kind:?} {name}");
                let text = harness.get_by_label(means).rect();
                assert!(text.right() < box_rect.x, "{name}: {text:?}");
                assert!(text.bottom() < stats_foot + 20.0, "{name}: {text:?}");
                assert!(text.bottom() > stats_foot - 40.0, "{name}: {text:?}");
                let heading = harness
                    .query_all_by_label(name)
                    .map(|node| node.rect())
                    .find(|rect| rect.right() < box_rect.x)
                    .expect("the heading");
                assert!(heading.bottom() <= text.top() + 1.0, "{name}");
                // The icon's label and nothing else names the stat inside
                // the box: no tooltip opened with the card.
                let label = icon_label(line);
                let named = harness.query_all_by_label(label).count();
                let on_card = usize::from(label == name);
                let other = usize::from(label == "Damage");
                assert_eq!(named, 1 + on_card + other, "{kind:?} {label}");
            }
            // The other eleven texts are not shown.
            for (_, other) in meanings.iter().filter(|(other, _)| *other != name) {
                assert!(!shows(&harness, other), "{name}: {other}");
            }
            seen.push(name);
        }
        // Off the stats the card goes.
        point_at(
            &mut harness,
            egui::pos2(box_rect.x - 300.0, box_rect.y - 100.0),
        );
        harness.step();
        assert!(!card_shown(&harness), "{kind:?}: gone");
    }
    for (name, _) in meanings {
        assert!(seen.contains(&name), "{name} was shown by no pack");
    }
}

/// P58.1: a clicked tile keeps the keyboard focus and so its card open at
/// the box's foot, and a stat's card shown with it stands clear of it, for
/// every tile and every stat of the three packs.
#[test]
fn p58_1_a_stats_card_stands_clear_of_a_tiles_card() {
    let sample = sample();
    let plan = RoundPlan::default();
    let view = view(&sample, &plan, BuildStage::Planning);
    let area = |harness: &Screen<'_>, id: egui::Id| {
        let layer = egui::LayerId::new(egui::Order::Tooltip, id);
        harness.ctx.memory(|memory| {
            assert!(memory.areas().visible_last_frame(&layer), "{id:?}");
            memory.area_rect(id).expect("the card's place")
        })
    };
    for (kind, counter) in OWN {
        let lines = info_box::box_stats(kind, &[], 1);
        for tech in sim::data::techs_for(kind) {
            let mut harness = started(&view, vec![pack_id(0, counter)]);
            let name = texts::tech_name(*tech);
            let box_left = harness.state().out.arena_covers[0].x;
            let tile = harness
                .query_all_by_role(Role::Button)
                .find(|node| {
                    // The shop has "Rangers" beside the tile "Range I".
                    let label = node.accesskit_node().label();
                    node.rect().left() > box_left
                        && label.is_some_and(|label| label.starts_with(name))
                })
                .expect("the tile")
                .rect()
                .center();
            point_at(&mut harness, tile);
            for pressed in [true, false] {
                harness.event(egui::Event::PointerButton {
                    pos: tile,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            harness.run_ok();
            for line in &lines {
                let at = icon_rect(&harness, line).center();
                point_at(&mut harness, at);
                let stat = area(&harness, info_box::stat_card_id());
                let tile = area(&harness, egui::Id::unique("build_info_box_tech_card"));
                assert!(
                    stat.bottom() <= tile.top(),
                    "{kind:?} {name} {}: {stat:?} {tile:?}",
                    line.name
                );
            }
        }
    }
}

/// R18.9: a level's gain and a changed stat's base value stand in the
/// stat's cell, so the cell reaches from one column of the grid to the
/// next: the pointer anywhere in the row of the stats is on some cell.
#[test]
fn r18_9_a_cell_is_the_icon_the_value_and_the_room_beside_them() {
    let sample = sample();
    let plan = RoundPlan::default();
    let view = view(&sample, &plan, BuildStage::Planning);
    let mut harness = started(&view, vec![pack_id(0, OWN[0].1)]);
    let lines = info_box::box_stats(UnitKind::Striker, &[], 1);
    let damage = icon_rect(&harness, &lines[0]);
    let attacks = icon_rect(&harness, &lines[1]);
    // Just left of the second column's icon is still the first cell.
    point_at(&mut harness, attacks.left_center() - egui::vec2(4.0, 0.0));
    assert!(shows(
        &harness,
        "What one attack takes from its target's HP, before armour."
    ));
    point_at(&mut harness, attacks.center());
    assert!(shows(&harness, "How often the unit attacks."));
    assert!(damage.right() < attacks.left());
}

/// R18.9 with section 10.5, "The info box for other selections" and
/// "Locked in": another player's pack shows the cards too, and so does the
/// box once the plan is locked; a cell is no stop of the keyboard.
#[test]
fn r18_9_the_cards_show_for_another_players_pack_and_locked_in() {
    let sample = sample();
    let plan = RoundPlan::default();
    for stage in [BuildStage::Planning, BuildStage::LockedIn] {
        let view = view(&sample, &plan, stage);
        let mut harness = started(&view, vec![pack_id(1, THEIRS.1)]);
        let lines = info_box::box_stats(THEIRS.0, &[], 1);
        let armour = lines
            .iter()
            .find(|line| line.stat == Stat::Armour)
            .expect("armour");
        let at = icon_rect(&harness, armour).center();
        point_at(&mut harness, at);
        assert!(card_shown(&harness), "{stage:?}");
        assert!(shows(&harness, info_box::stat_meanings()[4].1), "{stage:?}");
    }
    let view = view(&sample, &plan, BuildStage::Planning);
    let mut harness = started(&view, vec![pack_id(0, OWN[0].1)]);
    let visited = stops(&mut harness);
    for line in info_box::box_stats(UnitKind::Striker, &[], 1) {
        assert!(!visited.iter().any(|stop| stop == icon_label(&line)));
    }
}

/// R18.9: the shop's stat block follows the pointer and takes none, so it
/// has no cards.
#[test]
fn r18_9_the_shops_stat_block_has_no_cards() {
    let sample = sample();
    let plan = RoundPlan::default();
    let view = view(&sample, &plan, BuildStage::Planning);
    let mut harness = started(&view, Vec::new());
    harness
        .get_by_role_and_label(Role::Button, "Strikers")
        .hover();
    harness.run_ok();
    let block = egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::unique("build_shop_stat_block"),
    );
    assert!(
        harness
            .ctx
            .memory(|memory| memory.areas().visible_last_frame(&block)),
        "the stat block shows"
    );
    assert!(!card_shown(&harness));
    for (_, means) in info_box::stat_meanings() {
        assert!(!shows(&harness, means));
    }
}

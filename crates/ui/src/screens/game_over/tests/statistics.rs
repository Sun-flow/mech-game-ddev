//! Tests of the Game over screen's statistics of the fourth milestone
//! (SPECS.md section 10.8, UI11; AC113 of section 18.12): the "Spending"
//! chart (R18.12; Q436, A199) and the measure switch above "Damage by unit
//! kind" (R18.14; Q437), with the reading P59.1.

use egui::epaint::ClippedShape;
use egui::{Color32, Key, Modifiers, Rect, Shape};
use egui_kittest::kittest::Queryable;
use session::view::{DamageRow, OnlineView, PackDamage, PlayerRoundStatistics, RoundStatistics};
use sim::{Slot, UnitKind};

use super::super::spending::{Spending, shares, spending_caption, spending_of, spending_rows};
use super::super::*;
use super::{
    Shown, game_over, in_match, kestrel_wins, over, pack_id, points, rounds, sample, tab_to,
};
use crate::base::access::harness::{
    Fixture, check_screen, click, driven_harness, driven_harness_from, focused_label,
    painted_texts, press, shows, shows_part, stops,
};
use crate::base::theme::{COLOURS, colour};
use crate::screens::round_result::measure::MeasureSwitch;

type Harness<'a> = egui_kittest::Harness<'a, Shown>;

// ---------------------------------------------------------------------------
// A match to show.
// ---------------------------------------------------------------------------

/// One player's spending up to a round: units, techs, levels.
fn bar(slot: u8, units: u32, techs: u32, levels: u32) -> PlayerRoundStatistics {
    PlayerRoundStatistics {
        slot: Slot(slot),
        army_value: units,
        unit_gold: units,
        tech_gold: techs,
        level_gold: levels,
        card_gold: 0,
        gold_from_cards: 0,
    }
}

/// A row of one pack with every statistic, the damage in whole points.
fn row(owner: u8, kind: UnitKind, counter: u32, stats: (i64, i64, u32)) -> DamageRow {
    DamageRow {
        owner: Slot(owner),
        kind,
        packs: vec![PackDamage {
            pack: pack_id(owner, counter),
            damage_dealt: points(stats.0),
            damage_soaked: points(stats.1),
            kills: stats.2,
        }],
    }
}

/// The spending of the scripted match of `session`'s test of AC113
/// (`crates/session/tests/spending.rs`), whose plans cost, summed by hand:
///
/// | Round | Kestrel: units, techs, levels | Halcyon: units, techs, levels |
/// | --- | --- | --- |
/// | 1 | 200, 0, 0 | 100, 200, 0 |
/// | 2 | 0, 200, 0 | 0, 0, 100 |
/// | 3 | 100, 400, 0 | 100, 400, 0 |
/// | 4 | 0, 0, 0 | 0, 0, 0 |
///
/// so that the bars, each the sums up to its round, are those below. The
/// damage is Kestrel's Strikers' and Sentinels' in rounds 1 and 2:
///
/// | Kind, round | Dealt | Soaked | Kills |
/// | --- | --- | --- | --- |
/// | Striker, 1 | 1,200 | 1,000 | 12 |
/// | Sentinel, 1 | 450 | 4,000 | 0 |
/// | Striker, 2 | 800 | 500 | 6 |
/// | Sentinel, 2 | 300 | 2,000 | 3 |
fn statistics() -> Vec<RoundStatistics> {
    let round = |round, kestrel, halcyon, damage| RoundStatistics {
        round,
        players: vec![kestrel, halcyon],
        damage: Some(damage),
    };
    vec![
        round(
            1,
            bar(0, 200, 0, 0),
            bar(1, 100, 200, 0),
            vec![
                row(0, UnitKind::Striker, 1, (1_200, 1_000, 12)),
                row(0, UnitKind::Sentinel, 4, (450, 4_000, 0)),
            ],
        ),
        round(
            2,
            bar(0, 200, 200, 0),
            bar(1, 100, 200, 100),
            vec![
                row(0, UnitKind::Striker, 1, (800, 500, 6)),
                row(0, UnitKind::Sentinel, 4, (300, 2_000, 3)),
            ],
        ),
        round(3, bar(0, 300, 600, 0), bar(1, 200, 600, 100), Vec::new()),
        round(4, bar(0, 300, 600, 0), bar(1, 200, 600, 100), Vec::new()),
    ]
}

/// Every shape the last frame painted, each with the rectangle it is
/// clipped to.
fn painted_shapes(harness: &Harness<'_>) -> Vec<(Rect, Shape)> {
    fn walk(clip: Rect, shape: &Shape, out: &mut Vec<(Rect, Shape)>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(clip, shape, out)),
            other => out.push((clip, other.clone())),
        }
    }
    let mut shapes = Vec::new();
    for ClippedShape {
        clip_rect, shape, ..
    } in &harness.output().shapes
    {
        walk(*clip_rect, shape, &mut shapes);
    }
    shapes
}

/// The rectangle of the stop named `label`: the largest node of that name,
/// since a chart's heading has the name too.
fn stop_rect(harness: &Harness<'_>, label: &str) -> Rect {
    harness
        .query_all_by_label(label)
        .map(|node| node.rect())
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .unwrap_or_else(|| panic!("no `{label}`"))
}

/// How a part of a bar is filled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fill {
    /// Filled in the text colour: units.
    Filled,
    /// An outline in the text colour crossed by diagonal lines: techs.
    Hatched,
    /// An outline in the text colour only: levels.
    Outline,
}

/// The parts of the bars painted inside `chart`, right of its scale: each
/// part's rectangle and fill.
fn bar_parts(harness: &Harness<'_>, chart: Rect) -> Vec<(Rect, Fill)> {
    let ink = colour(COLOURS.text);
    let shapes = painted_shapes(harness);
    // The lines of a hatching are clipped to their part.
    let hatched = |part: Rect| {
        shapes.iter().any(|(clip, shape)| {
            matches!(shape, Shape::LineSegment { stroke, .. }
                if stroke.color == ink && (stroke.width - 2.0).abs() < 0.01)
                && (clip.min - part.min).length() < 0.6
                && (clip.max - part.max).length() < 0.6
        })
    };
    shapes
        .iter()
        .filter_map(|(_, shape)| {
            let Shape::Rect(rect) = shape else {
                return None;
            };
            let part = rect.rect;
            // Each row's swatch stands where the bars' room starts, 52
            // points in, past the scale; a bar starts right of that.
            if !chart.contains_rect(part) || part.left() < chart.left() + 53.0 {
                return None;
            }
            if rect.fill == ink {
                Some((part, Fill::Filled))
            } else if rect.fill == Color32::TRANSPARENT && rect.stroke.color == ink {
                let fill = if hatched(part) {
                    Fill::Hatched
                } else {
                    Fill::Outline
                };
                Some((part, fill))
            } else {
                None
            }
        })
        .collect()
}

/// The bars of "Spending" as painted: for each row of the chart, top to
/// bottom, and each round, left to right, the heights of the bar's parts
/// from the bottom, each with its fill.
fn bars_painted(harness: &Harness<'_>, rows: usize, rounds: usize) -> Vec<Vec<Vec<(f32, Fill)>>> {
    let chart = stop_rect(harness, "Spending");
    let parts = bar_parts(harness, chart);
    // The round numbers take the last 18 points; the rows share the rest.
    let row_height = (chart.height() - 18.0) / rows as f32;
    let column_width = (chart.width() - 60.0) / rounds as f32;
    let mut bars = vec![vec![Vec::new(); rounds]; rows];
    for (part, fill) in parts {
        let row = ((part.center().y - chart.top()) / row_height) as usize;
        let round = ((part.center().x - chart.left() - 52.0) / column_width) as usize;
        bars[row][round].push((part, fill));
    }
    bars.into_iter()
        .map(|row| {
            row.into_iter()
                .map(|mut bar: Vec<(Rect, Fill)>| {
                    bar.sort_by(|a, b| b.0.bottom().total_cmp(&a.0.bottom()));
                    // Stacked: each part stands on the one below it.
                    for pair in bar.windows(2) {
                        assert!((pair[1].0.bottom() - pair[0].0.top()).abs() < 0.6);
                        assert!((pair[1].0.center().x - pair[0].0.center().x).abs() < 0.6);
                    }
                    bar.into_iter()
                        .map(|(part, fill)| (part.height(), fill))
                        .collect()
                })
                .collect()
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Spending (R18.12).
// ---------------------------------------------------------------------------

/// Section 10.8: a bar's parts are the player's three sums up to the round;
/// the focused or hovered bar "shows its values as text, as "Round 5 ·
/// NAME: units 1,000 (63%), techs 400 (25%), levels 200 (13%)", each share
/// rounded to the nearest whole per cent of that bar's total; a bar of
/// nothing reads "Round 1 · NAME: nothing spent"".
#[test]
fn r18_12_a_bars_values_as_text() {
    // The spec's own example.
    let example = Spending {
        units: 1_000,
        techs: 400,
        levels: 200,
        cards: 0,
    };
    assert_eq!(example.total(), 1_600);
    assert_eq!(shares(example), [63, 25, 13, 0]);
    assert_eq!(shares(Spending::default()), [0, 0, 0, 0]);
    // A half rounds up; a third down.
    let halves = Spending {
        units: 1,
        techs: 1,
        levels: 0,
        cards: 0,
    };
    assert_eq!(shares(halves), [50, 50, 0, 0]);
    let thirds = Spending {
        units: 100,
        techs: 100,
        levels: 100,
        cards: 0,
    };
    assert_eq!(shares(thirds), [33, 33, 33, 0]);

    let sample = sample();
    let mut all = statistics();
    all.push(RoundStatistics {
        round: 5,
        players: vec![bar(0, 1_000, 400, 200), bar(1, 0, 0, 0)],
        damage: None,
    });
    let view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    let (in_match, _) = game_over(&view);
    assert_eq!(
        spending_of(&all[2], Slot(1)),
        Spending {
            units: 200,
            techs: 600,
            levels: 100,
            cards: 0,
        }
    );
    assert_eq!(
        spending_caption(in_match, &all, 4, Slot(0)),
        "Round 5 · Kestrel: units 1,000 (63%), techs 400 (25%), levels 200 (13%)"
    );
    assert_eq!(
        spending_caption(in_match, &all, 4, Slot(1)),
        "Round 5 · Halcyon: nothing spent"
    );
    // 200 + 600 + 100 = 900: 22.2%, 66.7%, 11.1%.
    assert_eq!(
        spending_caption(in_match, &all, 2, Slot(1)),
        "Round 3 · Halcyon: units 200 (22%), techs 600 (67%), levels 100 (11%)"
    );
    assert_eq!(
        spending_caption(in_match, &all, 0, Slot(0)),
        "Round 1 · Kestrel: units 200 (100%), techs 0 (0%), levels 0 (0%)"
    );
    // In a match with cards theirs is the fourth part.
    let mut sample = sample.clone();
    sample.state.rules.cards = true;
    all[4].players[0].card_gold = 400;
    let view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    assert_eq!(
        spending_caption(game_over(&view).0, &all, 4, Slot(0)),
        "Round 5 · Kestrel: units 1,000 (50%), techs 400 (20%), levels 200 (10%), \
         reinforcements 400 (20%)"
    );
    // A player the round does not hold spent nothing.
    assert_eq!(spending_of(&all[0], Slot(5)), Spending::default());
}

/// Section 10.8: "The chart has one row for each player, in slot order, the
/// local player first".
#[test]
fn r18_12_one_row_for_each_player_the_local_player_first() {
    let sample = sample();
    let mut view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    assert_eq!(spending_rows(game_over(&view).0), [Slot(0), Slot(1)]);
    in_match(&mut view).local_slot = Slot(1);
    assert_eq!(spending_rows(game_over(&view).0), [Slot(1), Slot(0)]);

    let (larger, _) = super::round_robin_over();
    let mut view = larger.view(
        super::larger_over(super::osprey_wins(), &[], &[]),
        OnlineView::default(),
    );
    in_match(&mut view).local_slot = Slot(4);
    let slots: Vec<u8> = spending_rows(game_over(&view).0)
        .iter()
        .map(|slot| slot.0)
        .collect();
    assert_eq!(slots, [4, 0, 1, 2, 3, 5, 6, 7]);
}

/// AC113: "the Spending chart's bars equal the plans' costs summed by hand
/// for units, techs and levels". Section 10.8: "A bar's height is that
/// player's total spending up to that round, on one scale for the whole
/// chart ...; it is stacked, from the bottom: units, techs, levels. The
/// parts differ by fill, in the text colour, never by the player's colour:
/// units filled, techs crossed by diagonal lines ..., levels an outline
/// only".
#[test]
fn ac113_the_bars_are_the_spending_stacked_on_one_scale() {
    let sample = sample();
    let (all_rounds, all) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    let bars = bars_painted(&harness, 2, 4);

    // One scale for the whole chart: the points a bar is high for each
    // gold, from the tallest bars, Kestrel's and Halcyon's 900 of round 3.
    let height =
        |bar: &Vec<(f32, Fill)>| -> f32 { bar.iter().map(|(height, _)| *height).sum::<f32>() };
    let per_gold = height(&bars[0][2]) / 900.0;
    assert!(per_gold > 0.01);
    use Fill::{Filled, Hatched, Outline};
    // Each bar: its parts from the bottom, in gold, summed by hand in the
    // table of `statistics`.
    let expected: [[&[(u32, Fill)]; 4]; 2] = [
        // Kestrel, the local player, first.
        [
            &[(200, Filled)],
            &[(200, Filled), (200, Hatched)],
            &[(300, Filled), (600, Hatched)],
            &[(300, Filled), (600, Hatched)],
        ],
        [
            &[(100, Filled), (200, Hatched)],
            &[(100, Filled), (200, Hatched), (100, Outline)],
            &[(200, Filled), (600, Hatched), (100, Outline)],
            &[(200, Filled), (600, Hatched), (100, Outline)],
        ],
    ];
    for (row, rounds) in expected.iter().enumerate() {
        for (round, parts) in rounds.iter().enumerate() {
            let painted = &bars[row][round];
            let fills: Vec<Fill> = painted.iter().map(|(_, fill)| *fill).collect();
            let wanted: Vec<Fill> = parts.iter().map(|(_, fill)| *fill).collect();
            assert_eq!(fills, wanted, "row {row}, round {}", round + 1);
            for ((height, _), (gold, fill)) in painted.iter().zip(parts.iter()) {
                assert!(
                    (height - *gold as f32 * per_gold).abs() < 0.6,
                    "row {row}, round {}, {fill:?}: {height} for {gold}",
                    round + 1
                );
            }
        }
    }

    // "Marked as the army value chart's is": 900 at the most gives three
    // steps of 500 (Q201), written beside each row; a legend names the
    // parts.
    assert_eq!(axis(900), (1_500, 500));
    let chart = stop_rect(&harness, "Spending");
    let marks = |words: &str| {
        painted_texts(&harness)
            .iter()
            .filter(|text| text.words == words && chart.contains_rect(text.rect))
            .count()
    };
    for mark in ["500", "1,000", "1,500"] {
        assert_eq!(marks(mark), 2, "`{mark}` beside each row");
    }
    // Each row is headed by its player's name.
    assert_eq!((marks("Kestrel"), marks("Halcyon")), (1, 1));
    for part in ["Units", "Techs", "Levels"] {
        assert!(shows(&harness, part), "the legend names `{part}`");
    }
    assert!(!shows_part(&harness, "Tech share"));
}

/// Section 10.8: "The chart is one stop in the Tab order: Left and Right
/// move from round to round, Up and Down between players, and the focused
/// or hovered bar shows its values as text"; "A round that did not count
/// still has its bar, since its plans were bought."
#[test]
fn r18_12_the_chart_by_keyboard() {
    let sample = sample();
    let (all_rounds, mut all) = (rounds(), statistics());
    // Round 2 did not count: a gap in the army value chart, a bar here.
    all[1].damage = None;
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let all_stops = stops(&mut harness);
    assert_eq!(
        all_stops.iter().filter(|stop| *stop == "Spending").count(),
        1,
        "{all_stops:?}"
    );
    assert_eq!(all_stops[1], "Spending", "where Tech share stood");
    tab_to(&mut harness, "Spending");
    harness.run_ok();
    let k1 = "Round 1 · Kestrel: units 200 (100%), techs 0 (0%), levels 0 (0%)";
    let k2 = "Round 2 · Kestrel: units 200 (50%), techs 200 (50%), levels 0 (0%)";
    let h2 = "Round 2 · Halcyon: units 100 (25%), techs 200 (50%), levels 100 (25%)";
    let h1 = "Round 1 · Halcyon: units 100 (33%), techs 200 (67%), levels 0 (0%)";
    let k4 = "Round 4 · Kestrel: units 300 (33%), techs 600 (67%), levels 0 (0%)";
    assert!(shows(&harness, k1));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert!(
        shows(&harness, k2),
        "a round that did not count has its bar"
    );
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert!(shows(&harness, h2));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert!(shows(&harness, h2), "the last player holds");
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert!(shows(&harness, h1));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert!(shows(&harness, h1), "the first round holds");
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert!(shows(&harness, k1));
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert!(shows(&harness, k1), "the first player holds");
    for _ in 0..6 {
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    }
    assert!(shows(&harness, k4), "the last round holds");
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Spending"),
        "the keys stay inside"
    );
    // The bars of round 2 are painted like any other's.
    let bars = bars_painted(&harness, 2, 4);
    assert_eq!(bars[0][1].len(), 2);
    assert_eq!(bars[1][1].len(), 3);
    // The army value chart still shows that round as a gap.
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert!(shows(&harness, "Round 2: did not count"));

    // The local player's row is first: for Halcyon the keys start there.
    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    in_match(&mut view).local_slot = Slot(1);
    let mut harness = driven_harness(&view, Fixture::default(), show);
    tab_to(&mut harness, "Spending");
    harness.run_ok();
    assert!(shows(&harness, h1));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert!(shows(&harness, k1));
}

/// Section 10.8: "the focused or hovered bar shows its values as text":
/// the pointer over a bar of the second player's row, with no stop
/// focused by the keys.
#[test]
fn r18_12_a_hovered_bar_shows_its_values() {
    let sample = sample();
    let (all_rounds, all) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let h2 = "Round 2 · Halcyon: units 100 (25%), techs 200 (50%), levels 100 (25%)";
    let k3 = "Round 3 · Kestrel: units 300 (33%), techs 600 (67%), levels 0 (0%)";
    assert!(!shows_part(&harness, "Round 2 ·") && !shows_part(&harness, "Round 3 ·"));
    let chart = stop_rect(&harness, "Spending");
    let parts = bar_parts(&harness, chart);
    // Only Halcyon, in the second row, bought levels: the outlined parts,
    // of which the leftmost is round 2's.
    let levels = parts
        .iter()
        .filter(|(_, fill)| *fill == Fill::Outline)
        .map(|(part, _)| *part)
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .expect("a part of levels");
    assert!(levels.center().y > chart.center().y, "in the second row");
    harness.hover_at(levels.center());
    harness.run_ok();
    assert!(shows(&harness, h2));
    // And a bar of the first row: Kestrel's tallest hatched part is round
    // 3's (round 4's is as tall, and further right).
    let techs = parts
        .iter()
        .filter(|(part, fill)| *fill == Fill::Hatched && part.center().y < chart.center().y)
        .map(|(part, _)| *part)
        .max_by(|a, b| {
            a.height()
                .total_cmp(&b.height())
                .then(b.left().total_cmp(&a.left()))
        })
        .expect("a part of techs");
    harness.hover_at(techs.center());
    harness.run_ok();
    assert!(shows(&harness, k3));
    assert!(!shows(&harness, h2));
}

/// Section 10.8: techs are "crossed by diagonal lines 2 points wide and 4
/// apart": the lines of one part as painted, the room between two
/// neighbours measured across them.
#[test]
fn r18_12_the_hatching_is_2_points_wide_and_4_apart() {
    let sample = sample();
    let (all_rounds, all) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    let chart = stop_rect(&harness, "Spending");
    // The tallest part of techs: 600 of gold.
    let part = bar_parts(&harness, chart)
        .into_iter()
        .filter(|(_, fill)| *fill == Fill::Hatched)
        .map(|(part, _)| part)
        .max_by(|a, b| a.height().total_cmp(&b.height()))
        .expect("a part of techs");
    let ink = colour(COLOURS.text);
    // Each line of the part: the sum of x and y, the same all along a
    // line that runs up to the right, and its width. The lines are clipped
    // to their part.
    let mut lines: Vec<(f32, f32)> = painted_shapes(&harness)
        .into_iter()
        .filter_map(|(clip, shape)| match shape {
            Shape::LineSegment { points, stroke }
                if stroke.color == ink
                    && (clip.min - part.min).length() < 0.6
                    && (clip.max - part.max).length() < 0.6 =>
            {
                let [from, to] = points;
                // Diagonal, up to the right.
                assert!(((to.x - from.x) + (to.y - from.y)).abs() < 0.01);
                Some((from.x + from.y, stroke.width))
            }
            _ => None,
        })
        .collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines.dedup_by(|a, b| (a.0 - b.0).abs() < 0.01);
    assert!(lines.len() >= 4, "{lines:?}");
    for pair in lines.windows(2) {
        let (width, next_width) = (pair[0].1, pair[1].1);
        assert!((width - 2.0).abs() < 0.01 && (next_width - 2.0).abs() < 0.01);
        // Two lines whose sums of x and y differ by d are d / √2 apart,
        // centre to centre; the room between them is that less a width.
        let apart = (pair[1].0 - pair[0].0) / std::f32::consts::SQRT_2 - width;
        assert!((apart - 4.0).abs() < 0.05, "{apart} apart: {lines:?}");
    }
}

/// Section 10.8: a bar of nothing reads "nothing spent", and paints
/// nothing.
#[test]
fn r18_12_a_bar_of_nothing() {
    let sample = sample();
    let all_rounds = rounds();
    let mut all = statistics();
    all[0].players[0] = bar(0, 0, 0, 0);
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    tab_to(&mut harness, "Spending");
    harness.run_ok();
    assert!(shows(&harness, "Round 1 · Kestrel: nothing spent"));
    assert!(bars_painted(&harness, 2, 4)[0][0].is_empty());
}

// ---------------------------------------------------------------------------
// The measure switch (R18.14).
// ---------------------------------------------------------------------------

/// The bars of the grid "Damage by unit kind" as painted: each bar's
/// height, by rows top to bottom and rounds left to right.
fn grid_bars(harness: &Harness<'_>, name: &str) -> Vec<f32> {
    let grid = stop_rect(harness, name);
    let ink = colour(COLOURS.text);
    let mut bars: Vec<Rect> = painted_shapes(harness)
        .into_iter()
        .filter_map(|(_, shape)| match shape {
            Shape::Rect(rect) if rect.fill == ink && grid.contains_rect(rect.rect) => {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect();
    bars.sort_by(|a, b| {
        a.bottom()
            .total_cmp(&b.bottom())
            .then(a.left().total_cmp(&b.left()))
    });
    bars.into_iter().map(|bar| bar.height()).collect()
}

/// Each height as a share of the tallest.
fn of_the_tallest(heights: &[f32]) -> Vec<f32> {
    let tallest = heights.iter().copied().fold(0.0, f32::max);
    heights.iter().map(|height| height / tallest).collect()
}

fn close(painted: &[f32], expected: &[f32]) -> bool {
    painted.len() == expected.len()
        && painted
            .iter()
            .zip(expected)
            .all(|(painted, expected)| (painted - expected).abs() < 0.04)
}

/// Section 10.8: "Above the grid stands the measure switch of section 10.7
/// (R18.14), one stop in the Tab order after the player buttons: with
/// "Soaked" or "Kills" chosen the cells hold that measure, scaled by it,
/// and the focused round's text gives its values. The grid's heading names
/// the measure ... followed by "by unit kind" (P59.1); every kind fielded
/// keeps its row, also with a measure of 0."
#[test]
fn r18_14_the_grid_holds_and_scales_by_the_chosen_measure() {
    let sample = sample();
    let (all_rounds, all) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    let all_stops = stops(&mut harness);
    let place = |name: &str| {
        all_stops
            .iter()
            .position(|stop| stop == name)
            .unwrap_or_else(|| panic!("no stop `{name}` in {all_stops:?}"))
    };
    assert_eq!(place("Dealt"), place("Kestrel") + 1, "after the players");
    assert_eq!(place("Damage dealt by unit kind"), place("Dealt") + 1);
    let switch = harness.get_by_label("Dealt").rect();
    assert!(switch.bottom() <= stop_rect(&harness, "Damage dealt by unit kind").top());

    // Dealt: Striker 1,200 and 800, Sentinel 450 and 300, of 1,200.
    assert!(close(
        &of_the_tallest(&grid_bars(&harness, "Damage dealt by unit kind")),
        &[1.0, 800.0 / 1_200.0, 450.0 / 1_200.0, 300.0 / 1_200.0]
    ));
    tab_to(&mut harness, "Damage dealt by unit kind");
    harness.run_ok();
    assert!(shows(&harness, "Round 1: Striker 1,200 · Sentinel 450"));

    // Soaked: Striker 1,000 and 500, Sentinel 4,000 and 2,000, of 4,000.
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Dealt"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Soaked"));
    assert!(shows(&harness, "Damage soaked by unit kind"));
    assert!(!shows(&harness, "Damage dealt by unit kind"));
    assert!(close(
        &of_the_tallest(&grid_bars(&harness, "Damage soaked by unit kind")),
        &[0.25, 0.125, 1.0, 0.5]
    ));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage soaked by unit kind")
    );
    assert!(shows(&harness, "Round 1: Striker 1,000 · Sentinel 4,000"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert!(shows(&harness, "Round 2: Striker 500 · Sentinel 2,000"));

    // Kills, whole numbers: Striker 12 and 6, Sentinel 0 and 3, of 12. The
    // Sentinels' 0 has no bar, and they keep their row.
    click(&mut harness, "Kills");
    assert!(shows(&harness, "Kills by unit kind"));
    assert!(close(
        &of_the_tallest(&grid_bars(&harness, "Kills by unit kind")),
        &[1.0, 0.5, 0.25]
    ));
    let grid = stop_rect(&harness, "Kills by unit kind");
    let named = |kind: &str| {
        painted_texts(&harness)
            .iter()
            .any(|text| text.words == kind && grid.contains_rect(text.rect))
    };
    assert!(named("Striker") && named("Sentinel"));
    tab_to(&mut harness, "Kills by unit kind");
    harness.run_ok();
    assert!(shows(&harness, "Round 2: Striker 6 · Sentinel 3"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert!(shows(&harness, "Round 1: Striker 12 · Sentinel 0"));

    // The pure values behind the cells.
    let value = |round: usize, kind, measure| kind_damage(&all[round], Slot(0), kind, measure);
    assert_eq!(
        value(0, UnitKind::Sentinel, Measure::Soaked),
        Some(points(4_000))
    );
    assert_eq!(value(0, UnitKind::Sentinel, Measure::Kills), Some(0));
    assert_eq!(value(1, UnitKind::Striker, Measure::Kills), Some(6));
    assert_eq!(
        [Measure::Dealt, Measure::Soaked, Measure::Kills].map(kind_heading),
        [
            "Damage dealt by unit kind",
            "Damage soaked by unit kind",
            "Kills by unit kind"
        ]
    );
}

/// Section 10.7, which section 10.8's switch follows: "It starts on "Dealt"
/// each time the screen opens, and the choice is not kept."
#[test]
fn r18_14_the_switch_starts_on_dealt_each_time_the_screen_opens() {
    let sample = sample();
    let (all_rounds, all) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    let left_on_kills = State {
        measure: MeasureSwitch::on(Measure::Kills),
        ..State::default()
    };
    assert_eq!(left_on_kills.measure.chosen(), Measure::Kills);
    // The frame in which the screen comes back on top, as after Settings,
    // is not an opening (the harness's first frame has `opened` set, as
    // that frame does): the choice is kept.
    let harness = driven_harness_from(&view, Fixture::default(), left_on_kills, show);
    assert_eq!(harness.state().state.state.measure.chosen(), Measure::Kills);
    assert!(shows(&harness, "Kills by unit kind"));
    // The router says when the screen opens: for a match that has ended.
    let mut opening = State {
        measure: MeasureSwitch::on(Measure::Kills),
        ..State::default()
    };
    opening.opens();
    assert_eq!(opening.measure.chosen(), Measure::Dealt);
    let harness = driven_harness_from(&view, Fixture::default(), opening, show);
    assert!(shows(&harness, "Damage dealt by unit kind"));
}

/// R11.8: Game over with its Spending chart and its switch passes the
/// checks at every measure, in a duel and with eight players' rows.
#[test]
fn r11_8_the_statistics_pass_the_checks() {
    let mut sample = sample();
    sample.state.rules.cards = true;
    let (all_rounds, all) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all, true),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show);
    for measure in [Measure::Soaked, Measure::Kills] {
        // The screen as it stands with the measure chosen.
        let chosen = || State {
            measure: MeasureSwitch::on(measure),
            ..State::default()
        };
        check_screen(&view, chosen, show);
    }

    let (larger, placings) = super::round_robin_over();
    let eight: Vec<RoundStatistics> = (1..=6)
        .map(|round| RoundStatistics {
            round,
            players: (0..8)
                .map(|slot| bar(slot, 300 * round, 200 * round, 100 * u32::from(slot)))
                .collect(),
            damage: None,
        })
        .collect();
    let view = larger.view(
        super::larger_over(super::osprey_wins(), &eight, &placings),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show);
    let harness = driven_harness(&view, Fixture::default(), show);
    // Eight rows of six bars: the local player's, who bought no level, of
    // two parts, the others' of three.
    let bars = bars_painted(&harness, 8, 6);
    assert!(bars[0].iter().all(|bar| bar.len() == 2));
    assert!(bars[1..].iter().flatten().all(|bar| bar.len() == 3));
}

/// Section 20.10, "Statistics" (P71.15): in a match with cards the legend
/// names a fourth part, and the gold from reinforcements stands beside the
/// name of a player who got some; in one without, neither shows.
#[test]
fn section_20_10_the_reinforcements_in_spending() {
    let mut all = statistics();
    for round in &mut all {
        round.players[0].card_gold = 100 * round.round;
        round.players[1].gold_from_cards = 50 * round.round;
    }
    let all_rounds = rounds();
    let last = all.last().expect("rounds").round;
    let given = format!("From reinforcements: +{}", 50 * last);
    for cards in [false, true] {
        let mut sample = sample();
        sample.state.rules.cards = cards;
        let view = sample.view(
            over(kestrel_wins(), &all_rounds, &all, true),
            OnlineView::default(),
        );
        let harness = driven_harness(&view, Fixture::default(), show);
        assert_eq!(shows(&harness, "Reinforcements"), cards);
        let painted: Vec<String> = painted_texts(&harness)
            .into_iter()
            .map(|text| text.words)
            .filter(|words| words.starts_with("From reinforcements"))
            .collect();
        let expected = if cards { vec![given.clone()] } else { vec![] };
        assert_eq!(painted, expected);
    }
}

//! Tests of the Round result screen's statistics of the fourth milestone
//! (SPECS.md section 10.7; AC113 of section 18.12): "Spent this round"
//! (R18.13) and the measure switch (R18.14; Q437), with the readings P59.1
//! to P59.3.

use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use session::view::{
    Confirmation, DamageRow, OnlineView, PackDamage, PhaseView, ResultView, RoundSpending,
};
use sim::{PackId, Slot, UnitKind};

use super::super::measure::{Measure, MeasureSwitch, ranked};
use super::super::*;
use super::{
    APPLIED, RUNNING, UNCHANGED, free_for_all_phase, free_for_all_timeout, halcyon_wins, raw,
    round_robin_over, round_robin_phase,
};
use crate::base::access::harness::{
    LargerMatch, SampleMatch, check_screen, click, commands, driven_harness, driven_harness_from,
    focused_label, painted_texts, press, shows, stops,
};
use crate::base::theme::{COLOURS, ITEM_SPACING_POINTS, colour};
use crate::screens::battle::tests::{fixture, sample_battle};

type Shown = crate::base::access::harness::Shown<crate::base::access::harness::Driven<State>>;
type Harness<'a> = egui_kittest::Harness<'a, Shown>;

// ---------------------------------------------------------------------------
// A round to show: the mockup's round 3 with every statistic of its packs.
// ---------------------------------------------------------------------------

/// A row whose packs are (pack, damage dealt, damage soaked, kills), the
/// damage in whole points.
fn row(owner: u8, kind: UnitKind, packs: &[(u32, i32, i32, u32)]) -> DamageRow {
    DamageRow {
        owner: Slot(owner),
        kind,
        packs: packs
            .iter()
            .map(|(pack, dealt, soaked, kills)| PackDamage {
                pack: PackId(*pack),
                damage_dealt: raw(*dealt),
                damage_soaked: raw(*soaked),
                kills: *kills,
            })
            .collect(),
    }
}

/// Ranked as the session gives them, by damage dealt:
///
/// | Kind | Dealt | Soaked | Kills |
/// | --- | --- | --- | --- |
/// | Halcyon's Artillery | 5,850 | 0 | 9 |
/// | Kestrel's Strikers, two packs | 1,200 + 1,920 = 3,120 | 2,000 + 500 = 2,500 | 3 + 1 = 4 |
/// | Kestrel's Chaff | 2,460 | 4,400 | 0 |
fn rows() -> Vec<DamageRow> {
    vec![
        row(1, UnitKind::Artillery, &[(1, 5850, 0, 9)]),
        row(
            0,
            UnitKind::Striker,
            &[(1, 1200, 2000, 3), (7, 1920, 500, 1)],
        ),
        row(0, UnitKind::Chaff, &[(4, 2460, 4400, 0)]),
    ]
}

/// The most a line holds: large numbers, a card and gold from cards.
fn much_spent(slot: u8) -> RoundSpending {
    RoundSpending {
        cards: 1_800,
        from_cards: 250,
        ..spent(slot, 12_300, 1_800, 2_400)
    }
}

fn spent(slot: u8, units: u32, techs: u32, levels: u32) -> RoundSpending {
    RoundSpending {
        slot: Slot(slot),
        units,
        techs,
        levels,
        cards: 0,
        from_cards: 0,
    }
}

/// A Result phase with these "Spent" entries.
fn with_spent<'a>(phase: PhaseView<'a>, spent: &'a [RoundSpending]) -> PhaseView<'a> {
    match phase {
        PhaseView::Result(result) => PhaseView::Result(ResultView { spent, ..result }),
        other => other,
    }
}

/// The mockup's round, counted, with these rows and "Spent" entries.
fn phase<'a>(
    battle: &'a sim::BattleState,
    result: &'a sim::RoundResult,
    confirmation: Confirmation,
    rows: Option<&'a [DamageRow]>,
    spent: &'a [RoundSpending],
) -> PhaseView<'a> {
    let lp = match confirmation {
        Confirmation::Verified | Confirmation::ComputedLocally => &APPLIED,
        _ => &UNCHANGED,
    };
    PhaseView::Result(ResultView {
        round: 3,
        attempt: 0,
        battle,
        result,
        lp,
        points: None,
        confirmation,
        damage: rows,
        spent,
        clock: RUNNING,
    })
}

/// How far down the lowest node with this label is.
fn top_of(harness: &Harness<'_>, label: &str) -> f32 {
    harness
        .query_all_by_label(label)
        .map(|node| node.rect().top())
        .fold(f32::MIN, f32::max)
}

/// The "Spent" lines on screen, top to bottom.
fn spent_lines(harness: &Harness<'_>) -> Vec<String> {
    let mut lines: Vec<(f32, f32, String)> = harness
        .query_all_by_label_contains("Spent:")
        .map(|node| {
            let rect = node.rect();
            (rect.top(), rect.left(), {
                let node = node.accesskit_node();
                node.label().or_else(|| node.value()).unwrap_or_default()
            })
        })
        .collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    lines.into_iter().map(|(_, _, words)| words).collect()
}

/// The kinds of the chart's rows, top to bottom, each with the number
/// beside its bar: both are painted on the chart, which is one stop.
fn chart_rows_painted(harness: &Harness<'_>) -> Vec<(String, String)> {
    let texts = painted_texts(harness);
    let mut names: Vec<_> = texts
        .iter()
        .filter(|text| ["Artillery", "Striker", "Chaff"].contains(&text.words.as_str()))
        .collect();
    names.sort_by(|a, b| a.rect.top().total_cmp(&b.rect.top()));
    names
        .into_iter()
        .map(|name| {
            // The number is the text furthest right on the name's line.
            let number = texts
                .iter()
                .filter(|text| (text.rect.center().y - name.rect.center().y).abs() < 4.0)
                .max_by(|a, b| a.rect.right().total_cmp(&b.rect.right()))
                .map(|text| text.words.clone())
                .unwrap_or_default();
            (name.words.clone(), number)
        })
        .collect()
}

fn painted(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(kind, number)| ((*kind).to_string(), (*number).to_string()))
        .collect()
}

// ---------------------------------------------------------------------------
// Spent this round (R18.13).
// ---------------------------------------------------------------------------

/// Section 10.7: "Under each player's line, in small muted text: "Spent:
/// units N · techs N · levels N", the costs of that player's plan of the
/// round".
#[test]
fn r18_13_what_each_player_spent_stands_under_the_players_line() {
    let mut sample = SampleMatch::new();
    sample.state.rules.cards = false;
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let all = rows();
    let spending = [spent(0, 1_000, 400, 200), spent(1, 300, 0, 0)];
    let view = sample.view(
        phase(
            &battle,
            &result,
            Confirmation::Verified,
            Some(&all),
            &spending,
        ),
        OnlineView::default(),
    );
    assert_eq!(
        spent_words(result_of(&view), Slot(0), false).as_deref(),
        Some("Spent: units 1,000 · techs 400 · levels 200")
    );
    let harness = driven_harness(&view, fixture(), show);
    assert_eq!(
        spent_lines(&harness),
        [
            "Spent: units 1,000 · techs 400 · levels 200",
            "Spent: units 300 · techs 0 · levels 0",
        ]
    );
    // Kestrel's line (2,602, -730, 1,872), what is under it, Kestrel's
    // spending; then Halcyon's line (2,868) and Halcyon's spending.
    let kestrel = top_of(&harness, "Spent: units 1,000 · techs 400 · levels 200");
    let halcyon = top_of(&harness, "Spent: units 300 · techs 0 · levels 0");
    assert!(top_of(&harness, "-730") < kestrel);
    assert!(top_of(&harness, "survivors worth 730") < kestrel);
    assert!(kestrel < top_of(&harness, "2,868"));
    assert!(top_of(&harness, "2,868") < halcyon);
    assert!(halcyon < top_of(&harness, "Damage dealt"));
    // Small muted text.
    let muted = crate::base::theme::colour(crate::base::theme::COLOURS.muted_text);
    let line = painted_texts(&harness)
        .into_iter()
        .find(|text| text.words == "Spent: units 300 · techs 0 · levels 0")
        .expect("painted");
    assert_eq!(line.colour, muted);
    assert!(line.rect.height() < crate::base::theme::BODY_POINTS * 1.3);
}

/// The Result view inside a view.
fn result_of<'a>(view: &'a session::view::View<'a>) -> &'a ResultView<'a> {
    match &view.place {
        session::view::Place::Match(in_match) => match &in_match.phase {
            PhaseView::Result(result) => result,
            _ => unreachable!("the Result phase"),
        },
        _ => unreachable!("a match view"),
    }
}

/// Section 10.7: "The line shows in every state of the status line, since
/// the plan was bought whether or not the round counts."
#[test]
fn r18_13_the_spending_shows_in_every_state_of_the_status_line() {
    let mut sample = SampleMatch::new();
    sample.state.rules.cards = false;
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let all = rows();
    let spending = [spent(0, 200, 0, 100), spent(1, 0, 600, 0)];
    for confirmation in [
        Confirmation::Checking,
        Confirmation::Verified,
        Confirmation::ComputedLocally,
        Confirmation::NotVerified,
        Confirmation::NotConfirmed,
    ] {
        let rows = matches!(
            confirmation,
            Confirmation::Checking | Confirmation::Verified | Confirmation::ComputedLocally
        )
        .then_some(all.as_slice());
        let view = sample.view(
            phase(&battle, &result, confirmation, rows, &spending),
            OnlineView::default(),
        );
        let harness = driven_harness(&view, fixture(), show);
        assert_eq!(
            spent_lines(&harness),
            [
                "Spent: units 200 · techs 0 · levels 100",
                "Spent: units 0 · techs 600 · levels 0",
            ],
            "{confirmation:?}"
        );
    }
}

/// Section 10.7 (P59.2): "A player who was out when the battle started made
/// no plan and has no such line", and no line of zeros stands in for it; a
/// free-for-all's lines carry the others' spending in the same way.
#[test]
fn p59_2_a_player_with_no_plan_has_no_spending_line() {
    let mut sample = SampleMatch::new();
    sample.state.rules.cards = false;
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let spending = [spent(1, 300, 200, 0)];
    let view = sample.view(
        phase(&battle, &result, Confirmation::Verified, None, &spending),
        OnlineView::default(),
    );
    assert_eq!(spent_words(result_of(&view), Slot(0), false), None);
    let harness = driven_harness(&view, fixture(), show);
    assert_eq!(
        spent_lines(&harness),
        ["Spent: units 300 · techs 200 · levels 0"]
    );

    // A free-for-all of four (section 16.8), Marlin (slot 2) out before
    // the round: lines of points, highest first, each with its spending.
    let mut larger = LargerMatch::free_for_all();
    larger.state.rules.cards = false;
    let battle = sim::state::create_battle(&larger.state, 1);
    let result = free_for_all_timeout();
    let points: Vec<protocol::event::PointsChange> = [(0, 900), (1, 2_100), (2, 400), (3, 1_500)]
        .into_iter()
        .map(|(slot, before)| protocol::event::PointsChange {
            player: Slot(slot),
            before,
            after: before,
        })
        .collect();
    let spending = [
        spent(0, 500, 0, 0),
        spent(1, 0, 400, 0),
        spent(3, 100, 0, 300),
    ];
    let view = larger.view(
        with_spent(
            free_for_all_phase(&battle, &result, &points, Confirmation::Verified),
            &spending,
        ),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert_eq!(
        spent_lines(&harness),
        [
            // Halcyon 2,100, Anvil 1,500, Kestrel 900; Marlin, 400, none.
            "Spent: units 0 · techs 400 · levels 0",
            "Spent: units 100 · techs 0 · levels 300",
            "Spent: units 500 · techs 0 · levels 0",
        ]
    );
}

/// Sections 10.7 and 16.8 (P59.2): on each board of a round robin the line
/// stands under each player's line; "neither has a copy on a round robin's
/// board", whose plan is the copied player's and shows on that player's
/// own board.
#[test]
fn r18_13_a_round_robins_boards_show_the_spending_and_a_copy_has_none() {
    let (mut sample, lp) = round_robin_over();
    sample.state.rules.cards = false;
    // Every player in the round planned: each spends 100 x (slot + 1) on
    // units, so each line is its player's alone. Juniper (slot 3) is out.
    let real: Vec<u8> = sample
        .pairs
        .iter()
        .flat_map(|pair| {
            [pair.seat0, pair.seat1]
                .into_iter()
                .filter(|slot| !pair.has_copy_of(*slot))
                .map(|slot| slot.0)
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(real.len(), 7, "four boards, one of them against a copy");
    let mut spending: Vec<RoundSpending> = real
        .iter()
        .map(|slot| spent(*slot, 100 * (u32::from(*slot) + 1), 0, 0))
        .collect();
    spending.sort_by_key(|spent| spent.slot);
    let view = sample.view(
        with_spent(
            round_robin_phase(&sample, &lp, Confirmation::Verified),
            &spending,
        ),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    let mut lines = spent_lines(&harness);
    lines.sort();
    let mut expected: Vec<String> = real
        .iter()
        .map(|slot| {
            format!(
                "Spent: units {} · techs 0 · levels 0",
                100 * (u32::from(*slot) + 1)
            )
        })
        .collect();
    expected.sort();
    // Seven lines for eight sides: the copy of Osprey has none, and
    // Osprey's own stands once, on Osprey's board.
    assert_eq!(lines, expected);
    // Under the player's line in its block: Kestrel's (slot 0) is below
    // Kestrel's change and above the next block.
    let kestrel = top_of(&harness, "Spent: units 100 · techs 0 · levels 0");
    assert!(top_of(&harness, "-730") < kestrel);
    assert!(kestrel < top_of(&harness, "-410"), "above the next block");
}

// ---------------------------------------------------------------------------
// The measure switch (R18.14).
// ---------------------------------------------------------------------------

/// Section 10.7: "Rows are ranked by it with the same tie rule, bars and
/// segments are as long as their share of it, and the number beside a bar
/// and a segment's "Pack k: N" are its values, kills as whole numbers.
/// Every kind fielded keeps its row, also with a measure of 0."
#[test]
fn r18_14_the_rows_rank_and_scale_by_the_chosen_measure() {
    let all = rows();
    let kinds = |measure| -> Vec<(UnitKind, i64)> {
        ranked(&all, measure)
            .iter()
            .map(|row| (row.kind, measure.of_row(row)))
            .collect()
    };
    assert_eq!(
        kinds(Measure::Dealt),
        [
            (UnitKind::Artillery, raw(5850)),
            (UnitKind::Striker, raw(3120)),
            (UnitKind::Chaff, raw(2460)),
        ]
    );
    assert_eq!(ranked(&all, Measure::Dealt), all, "as the session ranks");
    assert_eq!(
        kinds(Measure::Soaked),
        [
            (UnitKind::Chaff, raw(4400)),
            (UnitKind::Striker, raw(2500)),
            (UnitKind::Artillery, 0),
        ]
    );
    assert_eq!(
        kinds(Measure::Kills),
        [
            (UnitKind::Artillery, 9),
            (UnitKind::Striker, 4),
            (UnitKind::Chaff, 0),
        ]
    );

    // The longest bar is the highest row's, the others in proportion.
    let soaked = ranked(&all, Measure::Soaked);
    let fractions = bar_fractions(&soaked, Measure::Soaked);
    assert_eq!(fractions[0], 1.0);
    assert!((fractions[1] - 2500.0 / 4400.0).abs() < 1e-6);
    assert_eq!(fractions[2], 0.0, "a row of 0 keeps its place, with no bar");
    let kills = ranked(&all, Measure::Kills);
    let fractions = bar_fractions(&kills, Measure::Kills);
    assert_eq!(fractions[0], 1.0);
    assert!((fractions[1] - 4.0 / 9.0).abs() < 1e-6);
    assert_eq!(fractions[2], 0.0);

    // The Strikers' two packs in a bar 102 points long, 2 for the gap:
    // 2,000 and 500 soaked; 3 kills and 1.
    let strikers = &all[1];
    let parts = segments(strikers, 102.0, Measure::Soaked);
    assert!((parts[0].1 - 80.0).abs() < 1e-3);
    assert!((parts[1].1 - 20.0).abs() < 1e-3);
    let parts = segments(strikers, 102.0, Measure::Kills);
    assert!((parts[0].1 - 75.0).abs() < 1e-3);
    assert!((parts[1].0 - 77.0).abs() < 1e-3);
    assert!((parts[1].1 - 25.0).abs() < 1e-3);
    assert_eq!(
        pack_words(strikers, 0, Measure::Soaked).as_deref(),
        Some("Pack 1: 2,000")
    );
    assert_eq!(
        pack_words(strikers, 1, Measure::Kills).as_deref(),
        Some("Pack 2: 1")
    );
    assert_eq!(
        pack_words(&all[2], 0, Measure::Kills).as_deref(),
        Some("Pack 1: 0")
    );

    // The tie rule: the lower slot first, then the order of section 12.1
    // (Striker before Sniper).
    let tied = vec![
        row(1, UnitKind::Sniper, &[(1, 10, 70, 2)]),
        row(1, UnitKind::Striker, &[(2, 20, 70, 2)]),
        row(0, UnitKind::Sniper, &[(3, 30, 70, 2)]),
        row(0, UnitKind::Chaff, &[(4, 40, 90, 1)]),
    ];
    for (measure, first) in [
        (Measure::Soaked, UnitKind::Chaff),
        (Measure::Kills, UnitKind::Sniper),
    ] {
        let order: Vec<(u8, UnitKind)> = ranked(&tied, measure)
            .iter()
            .map(|row| (row.owner.0, row.kind))
            .collect();
        let tie = [
            (0, UnitKind::Sniper),
            (1, UnitKind::Striker),
            (1, UnitKind::Sniper),
        ];
        let chaff = (0, UnitKind::Chaff);
        let expected: Vec<(u8, UnitKind)> = if first == UnitKind::Chaff {
            std::iter::once(chaff).chain(tie).collect()
        } else {
            tie.into_iter().chain(std::iter::once(chaff)).collect()
        };
        assert_eq!(order, expected, "{measure:?}");
    }
}

/// The segments of the chart's bars as painted, by rows top to bottom:
/// each segment's left edge and length. A segment is outlined in the text
/// colour (UI10); one of no length is not painted.
fn bars_painted(harness: &Harness<'_>, name: &str) -> Vec<Vec<(f32, f32)>> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            egui::Shape::Rect(rect)
                if rect.fill == egui::Color32::TRANSPARENT
                    && rect.stroke.color == colour(COLOURS.text) =>
            {
                out.push(rect.rect);
            }
            _ => {}
        }
    }
    let chart = harness.get_by_label(name).rect();
    let bars_left =
        chart.left() + 2.0 * crate::base::pieces::SWATCH_POINTS + 16.0 + CHART_NAME_POINTS;
    let mut outlines = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut outlines);
    }
    let mut rows = vec![Vec::new(); (chart.height() / CHART_ROW_POINTS).round() as usize];
    for outline in outlines {
        if chart.contains_rect(outline) && outline.left() > bars_left - 0.6 {
            let row = ((outline.center().y - chart.top()) / CHART_ROW_POINTS) as usize;
            rows[row].push((outline.left(), outline.width()));
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    rows
}

/// Section 10.7 (R18.14): "The chart then ranks its rows by the chosen
/// measure and scales by it": the bars as painted. The longest bar fills
/// the room and belongs to the highest row by the measure, the others are
/// in proportion, and a bar's segments are its packs' shares of the
/// measure with 2 points between them (UI10).
#[test]
fn r18_14_the_painted_bars_scale_by_the_chosen_measure() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let all = rows();
    let view = sample.view(
        phase(&battle, &result, Confirmation::Verified, Some(&all), &[]),
        OnlineView::default(),
    );
    let near = |painted: f32, expected: f32| (painted - expected).abs() < 0.6;
    // Each row's bar by its packs' values of the measure, top to bottom.
    let check = |measure: Measure, name: &str, expected: &[&[f32]]| {
        let state = State {
            measure: MeasureSwitch::on(measure),
            measure_for: Some((3, 0)),
            ..State::default()
        };
        let harness = driven_harness_from(&view, fixture(), state, show);
        let chart = harness.get_by_label(name).rect();
        let bars = bars_painted(&harness, name);
        let left =
            chart.left() + 2.0 * crate::base::pieces::SWATCH_POINTS + 16.0 + CHART_NAME_POINTS;
        let room = chart.right() - CHART_NUMBER_POINTS - ITEM_SPACING_POINTS - left;
        assert!(room > 100.0, "{room}");
        let highest: f32 = expected[0].iter().sum();
        assert_eq!(bars.len(), expected.len(), "{measure:?}: {bars:?}");
        for (row, (painted, packs)) in bars.iter().zip(expected).enumerate() {
            let at = format!("{measure:?}, row {row}: {painted:?}");
            let total: f32 = packs.iter().sum();
            if total == 0.0 {
                assert!(painted.is_empty(), "{at}");
                continue;
            }
            assert_eq!(painted.len(), packs.len(), "{at}");
            let length = room * total / highest;
            let shared = length - 2.0 * (packs.len() - 1) as f32;
            let mut start = left;
            for ((painted_left, painted_length), pack) in painted.iter().zip(*packs) {
                assert!(near(*painted_left, start), "{at}: starts at {start}");
                let expected_length = shared * pack / total;
                assert!(near(*painted_length, expected_length), "{at}");
                start += expected_length + 2.0;
            }
        }
    };
    // The table of `rows`. Soaked: Chaff 4,400; Strikers 2,000 + 500;
    // Artillery 0, a row without a bar.
    check(
        Measure::Soaked,
        "Damage soaked this round",
        &[&[4_400.0], &[2_000.0, 500.0], &[0.0]],
    );
    // Kills: Artillery 9; Strikers 3 + 1; Chaff 0.
    check(
        Measure::Kills,
        "Kills this round",
        &[&[9.0], &[3.0, 1.0], &[0.0]],
    );
    check(
        Measure::Dealt,
        "Damage dealt this round",
        &[&[5_850.0], &[1_200.0, 1_920.0], &[2_460.0]],
    );
}

/// Section 10.7: the switch is "a row of three choices, "Dealt", "Soaked"
/// and "Kills", one stop in the Tab order, before the chart's, whose Left
/// and Right keys choose"; it "starts on "Dealt""; the chart's heading
/// names the measure, "each followed by "this round" in small muted text"
/// (P59.1); the rows, the numbers and "Pack k: N" follow the choice.
#[test]
fn r18_14_the_switch_by_keyboard() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let all = rows();
    let view = sample.view(
        phase(&battle, &result, Confirmation::Verified, Some(&all), &[]),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    for label in ["Dealt", "Soaked", "Kills", "Damage dealt", "this round"] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert_eq!(
        chart_rows_painted(&harness),
        painted(&[
            ("Artillery", "5,850"),
            ("Striker", "3,120"),
            ("Chaff", "2,460")
        ])
    );
    assert_eq!(
        stops(&mut harness),
        ["Continue", "Dealt", "Damage dealt this round"],
        "one stop, before the chart's"
    );

    // Right chooses "Soaked": the Chaff soaked the most; the Artillery
    // soaked nothing and keeps its row.
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Dealt"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Soaked"));
    assert!(shows(&harness, "Damage soaked"));
    assert!(shows(&harness, "this round"));
    assert!(!shows(&harness, "Damage dealt"));
    assert_eq!(
        chart_rows_painted(&harness),
        painted(&[("Chaff", "4,400"), ("Striker", "2,500"), ("Artillery", "0")])
    );
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage soaked this round")
    );
    assert!(shows(&harness, "Pack 1: 4,400"));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert!(shows(&harness, "Pack 1: 2,000"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert!(shows(&harness, "Pack 2: 500"));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert!(shows(&harness, "Pack 1: 0"));

    // Right again chooses "Kills", and stops there; Left goes back.
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Soaked"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(focused_label(&harness).as_deref(), Some("Kills"));
    assert_eq!(
        harness.query_all_by_label("Kills").count(),
        2,
        "the choice and the heading"
    );
    assert!(shows(&harness, "this round"));
    assert_eq!(
        chart_rows_painted(&harness),
        painted(&[("Artillery", "9"), ("Striker", "4"), ("Chaff", "0")])
    );
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Kills this round"));
    // The keys start at the top row after a change of measure.
    assert!(shows(&harness, "Pack 1: 9"));
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(focused_label(&harness).as_deref(), Some("Dealt"));
    assert!(shows(&harness, "Damage dealt"));
    assert!(commands(&harness).is_empty());
}

/// Section 10.7: "a click chooses too".
#[test]
fn r18_14_a_click_chooses() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let all = rows();
    let view = sample.view(
        phase(&battle, &result, Confirmation::Verified, Some(&all), &[]),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    click(&mut harness, "Kills");
    assert_eq!(harness.state().state.state.measure.chosen(), Measure::Kills);
    assert_eq!(
        chart_rows_painted(&harness),
        painted(&[("Artillery", "9"), ("Striker", "4"), ("Chaff", "0")])
    );
    click(&mut harness, "Soaked");
    assert!(shows(&harness, "Damage soaked"));
    assert_eq!(
        chart_rows_painted(&harness),
        painted(&[("Chaff", "4,400"), ("Striker", "2,500"), ("Artillery", "0")])
    );
}

/// Section 10.7: "It starts on "Dealt" each time the screen opens, and the
/// choice is not kept": a screen that was left on "Kills" opens on "Dealt"
/// for the next round. The chart is not shown for a round that does not
/// count, and then neither is the switch.
#[test]
fn r18_14_the_switch_starts_on_dealt_each_time_the_screen_opens() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let all = rows();
    let view = sample.view(
        phase(&battle, &result, Confirmation::Verified, Some(&all), &[]),
        OnlineView::default(),
    );
    assert_eq!(State::default().measure.chosen(), Measure::Dealt);
    let left_on_kills = State {
        measure: MeasureSwitch::on(Measure::Kills),
        ..State::default()
    };
    assert_eq!(left_on_kills.measure.chosen(), Measure::Kills);
    let harness = driven_harness_from(&view, fixture(), left_on_kills, show);
    assert_eq!(harness.state().state.state.measure.chosen(), Measure::Dealt);
    assert!(shows(&harness, "Damage dealt"));
    assert_eq!(
        chart_rows_painted(&harness),
        painted(&[
            ("Artillery", "5,850"),
            ("Striker", "3,120"),
            ("Chaff", "2,460")
        ])
    );

    // The choice belongs to one round's result, attempt by attempt: left
    // on "Kills" for round 2, or for round 3's first attempt when this is
    // its replay, the screen opens on "Dealt"; for this very result it is
    // kept, also in the frame the screen comes back on top (the harness's
    // first frame has `opened` set, as that frame does).
    let kills_for = |key| State {
        measure: MeasureSwitch::on(Measure::Kills),
        measure_for: Some(key),
        ..State::default()
    };
    let harness = driven_harness_from(&view, fixture(), kills_for((2, 0)), show);
    assert_eq!(harness.state().state.state.measure.chosen(), Measure::Dealt);
    let harness = driven_harness_from(&view, fixture(), kills_for((3, 1)), show);
    assert_eq!(harness.state().state.state.measure.chosen(), Measure::Dealt);
    let harness = driven_harness_from(&view, fixture(), kills_for((3, 0)), show);
    assert_eq!(harness.state().state.state.measure.chosen(), Measure::Kills);
    assert!(shows(&harness, "Kills this round"));
    // The router's word that the screen opens anew forgets whose it was.
    let mut state = kills_for((3, 0));
    state.opens();
    let harness = driven_harness_from(&view, fixture(), state, show);
    assert_eq!(harness.state().state.state.measure.chosen(), Measure::Dealt);

    let view = sample.view(
        phase(&battle, &result, Confirmation::NotVerified, None, &[]),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    for absent in ["Dealt", "Soaked", "Kills", "Damage dealt"] {
        assert!(!shows(&harness, absent), "`{absent}` is shown");
    }
}

/// Section 10.7 (P59.3): "In a round robin the one choice holds for every
/// board's chart": the board in view changes and the measure stays.
#[test]
fn p59_3_a_round_robins_boards_share_the_one_choice() {
    let (mut sample, lp) = round_robin_over();
    sample.boards[1].damage = Some(rows());
    // Board 1, Osprey (slot 4) against Bastion: one row.
    sample.boards[0].damage = Some(vec![row(4, UnitKind::Striker, &[(1, 2400, 310, 6)])]);
    let view = sample.view(
        round_robin_phase(&sample, &lp, Confirmation::Verified),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, fixture(), show);
    assert!(shows(&harness, "Board 2, the board in view"));
    // A round robin's panel takes a few frames to come to rest, and a
    // click goes to where a control stood in the last frame.
    for _ in 0..4 {
        harness.step();
    }
    click(&mut harness, "Soaked");
    assert_eq!(
        chart_rows_painted(&harness),
        painted(&[("Chaff", "4,400"), ("Striker", "2,500"), ("Artillery", "0")])
    );
    click(&mut harness, "1 Osprey v Bastion");
    assert!(shows(&harness, "Board 1, the board in view"));
    assert!(shows(&harness, "Damage soaked"));
    assert_eq!(
        harness.state().state.state.measure.chosen(),
        Measure::Soaked
    );
    assert_eq!(chart_rows_painted(&harness), painted(&[("Striker", "310")]));
}

/// R11.8: the screen with its "Spent" lines and its switch passes the
/// checks, in a duel and in a round robin, at every measure.
#[test]
fn r11_8_the_statistics_pass_the_checks() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let all = rows();
    let spending = [much_spent(0), spent(1, 300, 0, 0)];
    let view = sample.view(
        phase(
            &battle,
            &result,
            Confirmation::Verified,
            Some(&all),
            &spending,
        ),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show);
    for measure in [Measure::Soaked, Measure::Kills] {
        // The screen as it stands with the measure chosen for this
        // round's result: a new opening would put the switch back on
        // "Dealt".
        let chosen = || State {
            measure: MeasureSwitch::on(measure),
            measure_for: Some((3, 0)),
            ..State::default()
        };
        check_screen(&view, chosen, show);
    }

    let (sample, lp) = round_robin_over();
    let spending: Vec<RoundSpending> = (0..8).filter(|slot| *slot != 3).map(much_spent).collect();
    let view = sample.view(
        with_spent(
            round_robin_phase(&sample, &lp, Confirmation::Verified),
            &spending,
        ),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show);
    // A block is wide enough for the line with large numbers: of the
    // lines in view, none is cut short. A text drawn with an ellipsis
    // still gives its whole words, so the galley is asked.
    let harness = driven_harness(&view, fixture(), show);
    let lines: Vec<_> = painted_texts(&harness)
        .into_iter()
        .filter(|text| text.words.starts_with("Spent:"))
        .collect();
    assert!(lines.len() >= 2, "{lines:?}");
    for line in &lines {
        // What does not fit goes on below.
        assert_eq!(
            line.words,
            "Spent: units 12,300 · techs 1,800 · levels 2,400"
        );
        assert!(!line.elided, "cut short: {line:?}");
    }
    assert!(shows(
        &harness,
        "reinforcements 1,800 · From reinforcements: +250"
    ));
}

/// Section 20.10, "Statistics" (P71.15): in a match with cards the line has
/// what the card cost, and ends in the gold skips and cards gave, left out
/// at 0.
#[test]
fn section_20_10_the_reinforcements_in_the_spent_line() {
    let sample = SampleMatch::new();
    let battle = sample_battle(&sample);
    let result = halcyon_wins();
    let took = RoundSpending {
        cards: 200,
        ..spent(0, 500, 200, 0)
    };
    let skipped = RoundSpending {
        from_cards: 50,
        ..spent(1, 600, 0, 400)
    };
    let spending = [took, skipped];
    let view = sample.view(
        phase(&battle, &result, Confirmation::Verified, None, &spending),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, fixture(), show);
    assert_eq!(
        spent_lines(&harness),
        [
            "Spent: units 500 · techs 200 · levels 0 · reinforcements 200",
            "Spent: units 600 · techs 0 · levels 400 · reinforcements 0 \
             · From reinforcements: +50",
        ]
    );
}

//! Tests of the Game over screen against SPECS.md section 10.8 (with UI11,
//! R7.16, 10.1, 11 and 13.4).

use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use session::Command;
use session::view::{
    DamageRow, GameOverView, MatchEnd, OnlineView, PackDamage, PhaseView, Place, PlayMode,
    PlayerRoundStatistics, RoundStatistics, RoundSummary, View,
};
use settings::Action;
use sim::{
    MatchState, PackId, PackTotals, PlacedPack, RoundOutcome, Slot, StatTotals, TeamId, UnitId,
    UnitKind,
};

use super::*;
use crate::Screen;
use crate::base::access::harness::{
    Driven, at_top_centre, click, commands, driven_harness, focused_label, requests, shows,
    shows_part, stops, with_debug_tools,
};
use crate::base::access::harness::{
    Fixture, LargerMatch, SampleMatch, arrow_walk_across, arrow_walk_showing, ban_phase,
    check_screen, press,
};
use crate::base::context::ScreenRequest;
use crate::frame::AppRequest;

mod share;
mod statistics;

// ---------------------------------------------------------------------------
// A match to show: Kestrel (slot 0, the local player) against Halcyon
// (slot 1), four rounds, Kestrel wins on life points in round 4.
// ---------------------------------------------------------------------------

/// A whole number of points as a raw `Fx` sum.
fn points(whole: i64) -> i64 {
    whole << 16
}

fn pack_id(slot: u8, counter: u32) -> PackId {
    PackId(UnitId::from_parts(Slot(slot), counter).0)
}

fn placed(slot: u8, counter: u32, kind: UnitKind, round: u32) -> PlacedPack {
    PlacedPack {
        kind,
        centre: sim::Vec2::default(),
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
        round,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    }
}

fn totals(pack: PackId, dealt: i64, soaked: i64, kills: u32) -> PackTotals {
    PackTotals {
        pack,
        last_round: StatTotals::default(),
        whole_match: StatTotals {
            damage_dealt: points(dealt),
            damage_soaked: points(soaked),
            kills,
        },
    }
}

/// The sample match with packs placed and the match totals of R8.16.
fn sample() -> SampleMatch {
    let mut sample = SampleMatch::new();
    sample.state.rules.cards = false;
    let state = &mut sample.state;
    state.round = 4;
    state.players[0].packs = vec![
        placed(0, 1, UnitKind::Striker, 1),
        placed(0, 4, UnitKind::Sentinel, 1),
    ];
    state.players[1].packs = vec![
        placed(1, 1, UnitKind::Artillery, 1),
        placed(1, 3, UnitKind::Striker, 2),
    ];
    state.pack_totals = vec![
        totals(pack_id(0, 1), 5_000, 200, 64),
        totals(pack_id(0, 4), 3_000, 18_900, 10),
        totals(pack_id(1, 1), 21_450, 0, 30),
        totals(pack_id(1, 3), 300, 700, 2),
    ];
    sample
}

fn summary(round: u32, outcome: RoundOutcome, winner: Option<u8>) -> RoundSummary {
    RoundSummary {
        round,
        outcome: Some(outcome),
        winner_team: winner.map(TeamId),
        status: AttemptStatus::Verified,
    }
}

fn rounds() -> Vec<RoundSummary> {
    vec![
        summary(1, RoundOutcome::Win, Some(0)),
        summary(2, RoundOutcome::Win, Some(1)),
        summary(3, RoundOutcome::Timeout, None),
        summary(4, RoundOutcome::Win, Some(0)),
    ]
}

fn point(slot: u8, army_value: u32, tech_gold: u32) -> PlayerRoundStatistics {
    PlayerRoundStatistics {
        slot: Slot(slot),
        army_value,
        unit_gold: army_value,
        tech_gold,
        level_gold: 0,
        card_gold: 0,
        gold_from_cards: 0,
    }
}

fn row(owner: u8, kind: UnitKind, pack: PackId, dealt: i64) -> DamageRow {
    DamageRow {
        owner: Slot(owner),
        kind,
        packs: vec![PackDamage {
            pack,
            damage_dealt: points(dealt),
            damage_soaked: 0,
            kills: 0,
        }],
    }
}

fn statistics() -> Vec<RoundStatistics> {
    let round = |round, kestrel: (u32, u32), halcyon: (u32, u32), damage| RoundStatistics {
        round,
        players: vec![
            point(0, kestrel.0, kestrel.1),
            point(1, halcyon.0, halcyon.1),
        ],
        damage: Some(damage),
    };
    vec![
        round(
            1,
            (600, 0),
            (500, 100),
            vec![
                row(0, UnitKind::Striker, pack_id(0, 1), 1_200),
                row(1, UnitKind::Artillery, pack_id(1, 1), 900),
                row(0, UnitKind::Sentinel, pack_id(0, 4), 450),
            ],
        ),
        round(
            2,
            (1_100, 100),
            (1_000, 300),
            vec![
                row(1, UnitKind::Artillery, pack_id(1, 1), 2_000),
                row(0, UnitKind::Striker, pack_id(0, 1), 800),
                row(1, UnitKind::Striker, pack_id(1, 3), 300),
            ],
        ),
        round(
            3,
            (1_500, 300),
            (1_600, 300),
            vec![row(0, UnitKind::Striker, pack_id(0, 1), 2_000)],
        ),
        round(
            4,
            (2_000, 500),
            (2_100, 400),
            vec![row(0, UnitKind::Sentinel, pack_id(0, 4), 2_550)],
        ),
    ]
}

fn kestrel_wins() -> MatchEnd {
    MatchEnd {
        outcome: MatchOutcome::Won,
        winner_team: Some(TeamId(0)),
        reason: FileEndReason::LifePoints,
        out_slot: None,
        out_reason: OutReason::None,
        round: 4,
    }
}

fn over<'a>(
    end: MatchEnd,
    rounds: &'a [RoundSummary],
    statistics: &'a [RoundStatistics],
    rematch_available: bool,
) -> PhaseView<'a> {
    PhaseView::GameOver(GameOverView {
        end,
        rounds,
        statistics,
        rematch_available,
        placings: &[],
    })
}

/// The match view inside a view, to change.
fn in_match<'a, 'v>(view: &'a mut View<'v>) -> &'a mut session::view::MatchView<'v> {
    match &mut view.place {
        Place::Match(in_match) => in_match,
        _ => unreachable!("a match view"),
    }
}

/// The game-over view of a view.
fn game_over<'a>(view: &'a View<'a>) -> (&'a session::view::MatchView<'a>, &'a GameOverView<'a>) {
    match &view.place {
        Place::Match(in_match) => match &in_match.phase {
            PhaseView::GameOver(over) => (in_match, over),
            _ => unreachable!("the game-over phase"),
        },
        _ => unreachable!("a match view"),
    }
}

type Shown = crate::base::access::harness::Shown<Driven<State>>;

/// Presses Tab until the stop named `label` has focus.
fn tab_to(harness: &mut egui_kittest::Harness<'_, Shown>, label: &str) {
    for _ in 0..12 {
        if focused_label(harness).as_deref() == Some(label) {
            return;
        }
        press(harness, Modifiers::NONE, Key::Tab);
    }
    panic!("Tab never reached `{label}`");
}

// ---------------------------------------------------------------------------
// What the screen says.
// ---------------------------------------------------------------------------

/// Section 10.8: the headline, the same on every client apart from
/// wording: "You win" on the winner's, "NAME wins the match" with the swatch
/// elsewhere and in a replay, "Draw", or "Match ended: results could not be
/// verified" with the warning icon.
#[test]
fn section_10_8_the_headline() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let end = kestrel_wins();
    let mut view = sample.view(
        over(end, &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    {
        let (in_match, over) = game_over(&view);
        assert_eq!(
            headline(in_match, over, false),
            ("You win".to_string(), None, false)
        );
    }
    in_match(&mut view).local_slot = Slot(1);
    {
        let (in_match, over) = game_over(&view);
        assert_eq!(
            headline(in_match, over, false),
            ("Kestrel wins the match".to_string(), Some(Slot(0)), false)
        );
    }
    in_match(&mut view).local_slot = Slot(0);
    in_match(&mut view).mode = PlayMode::Replay;
    {
        let (in_match, over) = game_over(&view);
        assert_eq!(headline(in_match, over, false).0, "Kestrel wins the match");
    }
    for (outcome, debug_tools, words, alert) in [
        (MatchOutcome::Draw, false, "Draw", false),
        (MatchOutcome::Draw, true, "Draw", false),
        // Q214: without the debug tools nothing is said about verification.
        (
            MatchOutcome::NotVerified,
            false,
            "Match ended: it could not be completed",
            true,
        ),
        (
            MatchOutcome::NotVerified,
            true,
            "Match ended: results could not be verified",
            true,
        ),
    ] {
        let end = MatchEnd {
            outcome,
            winner_team: None,
            reason: FileEndReason::None,
            ..kestrel_wins()
        };
        let view = sample.view(
            over(end, &all_rounds, &all_statistics, true),
            OnlineView::default(),
        );
        let (in_match, over) = game_over(&view);
        assert_eq!(
            headline(in_match, over, debug_tools),
            (words.to_string(), None, alert)
        );
    }
}

/// Section 10.8: every reason, word for word; none when the results could
/// not be verified.
#[test]
fn section_10_8_the_reason() {
    let sample = sample();
    let ended = |winner: Option<u8>, reason, out_slot: Option<u8>, out_reason| MatchEnd {
        outcome: if winner.is_some() {
            MatchOutcome::Won
        } else {
            MatchOutcome::Draw
        },
        winner_team: winner.map(TeamId),
        reason,
        out_slot: out_slot.map(Slot),
        out_reason,
        round: 9,
    };
    let cases = [
        (
            ended(Some(0), FileEndReason::LifePoints, None, OutReason::None),
            Some(("Halcyon reached 0 LP in round 9", Some(1))),
        ),
        (
            ended(Some(1), FileEndReason::Surrender, Some(0), OutReason::None),
            Some(("Kestrel surrendered", Some(0))),
        ),
        (
            ended(Some(0), FileEndReason::Forfeit, Some(1), OutReason::Left),
            Some(("Halcyon left the match", Some(1))),
        ),
        (
            ended(
                Some(0),
                FileEndReason::Forfeit,
                Some(1),
                OutReason::ConnectionLost,
            ),
            Some(("Halcyon disconnected", Some(1))),
        ),
        (
            ended(Some(0), FileEndReason::Forfeit, Some(1), OutReason::Overdue),
            Some(("Halcyon ran out of waiting time", Some(1))),
        ),
        (
            ended(
                Some(0),
                FileEndReason::Forfeit,
                Some(1),
                OutReason::ProtocolError,
            ),
            Some(("Halcyon was disconnected: protocol error", Some(1))),
        ),
        (
            ended(
                Some(1),
                FileEndReason::Forfeit,
                Some(0),
                OutReason::InvalidPlan,
            ),
            Some(("Kestrel sent a plan that breaks the rules", Some(0))),
        ),
        (
            ended(None, FileEndReason::BothOut, None, OutReason::None),
            Some(("Both players reached 0 LP in round 9", None)),
        ),
        (
            ended(None, FileEndReason::BothInvalid, None, OutReason::None),
            Some(("Both players sent a plan that breaks the rules", None)),
        ),
        (
            ended(None, FileEndReason::None, None, OutReason::None),
            None,
        ),
    ];
    for (end, expected) in cases {
        let view = sample.view(over(end, &[], &[], true), OnlineView::default());
        let (in_match, over) = game_over(&view);
        let expected = expected.map(|(words, slot)| (words.to_string(), slot.map(Slot)));
        assert_eq!(reason(in_match, over), expected, "{end:?}");
    }
}

/// Section 10.8: a line naming the rounds that were not verified or not
/// confirmed, only when there are some (A94: a verified match says nothing).
#[test]
fn section_10_8_the_rounds_that_did_not_count() {
    let mut all = rounds();
    assert_eq!(did_not_count(&all, false), None);
    assert_eq!(did_not_count(&all, true), None);
    all[1].status = AttemptStatus::NotVerified;
    // Q214: without the debug tools, the round numbers alone.
    assert_eq!(
        did_not_count(&all, false).as_deref(),
        Some("Did not count: round 2")
    );
    assert_eq!(
        did_not_count(&all, true).as_deref(),
        Some("Did not count: round 2 (not verified)")
    );
    all[3].status = AttemptStatus::NotConfirmed;
    assert_eq!(
        did_not_count(&all, false).as_deref(),
        Some("Did not count: rounds 2, 4")
    );
    assert_eq!(
        did_not_count(&all, true).as_deref(),
        Some("Did not count: rounds 2 (not verified), 4 (not confirmed)")
    );
    // A battle cut short by a surrender is not a round that did not count.
    all[1].status = AttemptStatus::NotFinished;
    all[3].status = AttemptStatus::NotFinished;
    assert_eq!(did_not_count(&all, false), None);
    assert_eq!(did_not_count(&all, true), None);
}

/// Section 10.8: the table of rounds names each round's winner.
#[test]
fn section_10_8_each_rounds_winner() {
    let sample = sample();
    let view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    let (in_match, _) = game_over(&view);
    let all = rounds();
    let winners: Vec<(String, Option<Slot>)> = all
        .iter()
        .map(|summary| battle_winner(in_match, &summary.into()))
        .collect();
    assert_eq!(
        winners,
        vec![
            ("Kestrel".to_string(), Some(Slot(0))),
            ("Halcyon".to_string(), Some(Slot(1))),
            ("Time ran out: draw".to_string(), None),
            ("Kestrel".to_string(), Some(Slot(0))),
        ]
    );
    let draw = summary(5, RoundOutcome::Draw, None);
    assert_eq!(battle_winner(in_match, &(&draw).into()).0, "Draw");
    let unfinished = RoundSummary {
        outcome: None,
        status: AttemptStatus::NotFinished,
        ..draw
    };
    assert_eq!(
        battle_winner(in_match, &(&unfinished).into()).0,
        "Not finished"
    );
    assert_eq!(round_status(unfinished.status, false), None);
    assert_eq!(round_status(unfinished.status, true), None);
    // Q214: "Did not count", with the debug tools on followed by the
    // verification words in brackets.
    let not_confirmed = RoundSummary {
        status: AttemptStatus::NotConfirmed,
        ..draw
    };
    assert_eq!(
        round_status(not_confirmed.status, false),
        Some("Did not count")
    );
    assert_eq!(
        round_status(not_confirmed.status, true),
        Some("Did not count (not confirmed)")
    );
    let not_verified = RoundSummary {
        status: AttemptStatus::NotVerified,
        ..draw
    };
    assert_eq!(
        round_status(not_verified.status, false),
        Some("Did not count")
    );
    assert_eq!(
        round_status(not_verified.status, true),
        Some("Did not count (not verified)")
    );
}

/// Section 10.8: the best packs of the match by damage dealt, damage soaked
/// and kills, from the whole-match totals (R8.16), with each pack's name
/// (section 12.2) and owner. A tie goes to the lower pack ID; nothing
/// counts as best with nothing to show.
#[test]
fn section_10_8_the_best_packs() {
    let sample = sample();
    let state = &sample.state;
    assert_eq!(
        best_pack(state, &[], Measure::Dealt),
        Some(Best {
            pack: pack_id(1, 1),
            kind: Some(UnitKind::Artillery),
            owner: Slot(1),
            value: "21,450".to_string(),
        })
    );
    let soaked = best_pack(state, &[], Measure::Soaked).expect("a best pack");
    assert_eq!(
        (soaked.kind, soaked.owner, soaked.value.as_str()),
        (Some(UnitKind::Sentinel), Slot(0), "18,900")
    );
    let kills = best_pack(state, &[], Measure::Kills).expect("a best pack");
    assert_eq!(
        (kills.kind, kills.owner, kills.value.as_str()),
        (Some(UnitKind::Striker), Slot(0), "64")
    );
    assert_eq!(pack_name(UnitKind::Striker), "Strikers");
    assert_eq!(pack_name(UnitKind::Artillery), "Artillery");
    assert_eq!(pack_name(UnitKind::Sniper), "Sniper");

    // R20.24: a pack that was sold is still best, with the kind its damage
    // rows give; the match state no longer knows it.
    let mut sold = state.clone();
    sold.players[1]
        .packs
        .retain(|placed| placed.first_unit_id.0 != pack_id(1, 1).0);
    let rounds = [RoundStatistics {
        round: 1,
        players: Vec::new(),
        damage: Some(vec![DamageRow {
            owner: Slot(1),
            kind: UnitKind::Artillery,
            packs: vec![PackDamage {
                pack: pack_id(1, 1),
                damage_dealt: 1,
                damage_soaked: 0,
                kills: 0,
            }],
        }]),
    }];
    assert_eq!(
        best_pack(&sold, &rounds, Measure::Dealt),
        best_pack(state, &[], Measure::Dealt)
    );

    let mut tied: MatchState = state.clone();
    tied.pack_totals[1].whole_match.kills = 64;
    tied.pack_totals.swap(0, 1);
    assert_eq!(
        best_pack(&tied, &[], Measure::Kills).map(|best| best.pack),
        Some(pack_id(0, 1))
    );
    let mut empty = state.clone();
    for pack in &mut empty.pack_totals {
        pack.whole_match = StatTotals::default();
    }
    assert_eq!(best_pack(&empty, &[], Measure::Dealt), None);
    empty.pack_totals.clear();
    assert_eq!(best_pack(&empty, &[], Measure::Kills), None);
}

/// UI11 (Q201): the scale of the army value chart, which "Spending" is
/// marked as, starts at 0 and has three steps of 1, 2 or 5 times a power of
/// ten.
#[test]
fn ui11_the_scales() {
    assert_eq!(axis(2_100), (3_000, 1_000));
    assert_eq!(axis(4_500), (6_000, 2_000));
    assert_eq!(axis(0), (300, 100));
}

/// UI11: the focused or hovered round shows its values as text; a round that
/// did not count shows as a gap.
#[test]
fn ui11_the_values_of_a_round_as_text() {
    let sample = sample();
    let mut all = statistics();
    let view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    let (in_match, _) = game_over(&view);
    assert_eq!(
        line_caption(in_match, &all, 1),
        "Round 2: Kestrel 1,100 · Halcyon 1,000"
    );
    let kinds = kinds_fielded(&sample.state, Slot(0), &all);
    assert_eq!(kinds, vec![UnitKind::Striker, UnitKind::Sentinel]);
    assert_eq!(
        damage_caption(Slot(0), &kinds, &all, 0, Measure::Dealt),
        "Round 1: Striker 1,200 · Sentinel 450"
    );
    all[2].damage = None;
    assert_eq!(line_caption(in_match, &all, 2), "Round 3: did not count");
    assert_eq!(
        damage_caption(Slot(0), &kinds, &all, 2, Measure::Dealt),
        "Round 3: did not count"
    );
    assert_eq!(
        kind_damage(&all[2], Slot(0), UnitKind::Striker, Measure::Dealt),
        None
    );
}

/// UI11: the grid has one row per kind the player fielded, in the order of
/// section 12.1, also a kind that only shows in the damage.
#[test]
fn ui11_the_kinds_fielded_in_the_order_of_12_1() {
    let sample = sample();
    let mut all = statistics();
    assert_eq!(
        kinds_fielded(&sample.state, Slot(1), &all),
        vec![UnitKind::Striker, UnitKind::Artillery]
    );
    all[0]
        .damage
        .as_mut()
        .expect("counted")
        .push(row(1, UnitKind::Chaff, pack_id(1, 9), 40));
    assert_eq!(
        kinds_fielded(&sample.state, Slot(1), &all),
        vec![UnitKind::Striker, UnitKind::Artillery, UnitKind::Chaff]
    );
}

/// Section 10.8: "NAME wants a rematch" for each other player who asked.
#[test]
fn section_10_8_the_rematch_banner() {
    let sample = sample();
    let mut view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    let (in_match_now, _) = game_over(&view);
    assert!(rematch_banners(in_match_now).is_empty());
    in_match(&mut view).players[0].wants_rematch = true;
    in_match(&mut view).players[1].wants_rematch = true;
    let (in_match_now, _) = game_over(&view);
    assert_eq!(
        rematch_banners(in_match_now),
        vec!["Halcyon wants a rematch"]
    );
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// R11.8 and section 10.13: the screen passes the checks at every scale: in
/// the mockup's state, with a player gone, in a replay, with no round, with
/// rounds that did not count, and with many rounds and every kind fielded.
#[test]
fn r11_8_game_over_passes_the_checks() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let show_it = |context: &mut ScreenContext<'_, '_>, state: &mut State| show(context, state);

    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    in_match(&mut view).players[1].wants_rematch = true;
    check_screen(&view, State::default, show_it);

    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, false),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show_it);

    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    in_match(&mut view).mode = PlayMode::Replay;
    check_screen(&view, State::default, show_it);

    let surrendered = MatchEnd {
        winner_team: Some(TeamId(1)),
        reason: FileEndReason::Surrender,
        out_slot: Some(Slot(0)),
        round: 0,
        ..kestrel_wins()
    };
    let view = sample.view(over(surrendered, &[], &[], true), OnlineView::default());
    check_screen(&view, State::default, show_it);

    let mut not_counted_rounds = rounds();
    not_counted_rounds[3].status = AttemptStatus::NotVerified;
    let mut not_counted = statistics();
    not_counted[3].damage = None;
    let not_verified = MatchEnd {
        outcome: MatchOutcome::NotVerified,
        winner_team: None,
        reason: FileEndReason::None,
        ..kestrel_wins()
    };
    let view = sample.view(
        over(not_verified, &not_counted_rounds, &not_counted, true),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show_it);

    let mut crowded = sample.clone();
    crowded.state.players[0].packs = UnitKind::ALL
        .iter()
        .enumerate()
        .map(|(index, kind)| placed(0, 1 + 20 * index as u32, *kind, 1))
        .collect();
    let many_rounds: Vec<RoundSummary> = (1..=20)
        .map(|round| summary(round, RoundOutcome::Win, Some((round % 2) as u8)))
        .collect();
    let many_statistics: Vec<RoundStatistics> = (1..=20)
        .map(|round| RoundStatistics {
            round,
            players: vec![point(0, 300 * round, 50 * round), point(1, 250 * round, 0)],
            damage: Some(
                UnitKind::ALL
                    .iter()
                    .map(|kind| row(0, *kind, pack_id(0, 1), i64::from(round) * 10))
                    .collect(),
            ),
        })
        .collect();
    let view = crowded.view(
        over(kestrel_wins(), &many_rounds, &many_statistics, true),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show_it);
}

/// Section 10.8 with 10.1 (Q198): the screen shows its contents; focus
/// starts on the first control in reading order, the first chart, not on
/// Rematch; Tab goes through the charts, the chooser and the buttons in
/// reading order; the measure switch stands after the player buttons and
/// before the grid (R18.14).
#[test]
fn section_10_8_contents_focus_and_order() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    for words in [
        "Match over",
        "You win",
        "Halcyon reached 0 LP in round 4",
        "Rounds",
        "Time ran out: draw",
        "Best packs of the match",
        "Most damage dealt",
        "Artillery",
        "21,450",
        "Sentinels",
        "18,900",
        "Strikers",
        "64",
        "Match statistics",
        "Army value",
        "Spending",
        "Damage dealt by unit kind",
    ] {
        assert!(shows(&harness, words), "shows `{words}`");
    }
    assert!(!shows_part(&harness, "Did not count"));
    assert!(!shows_part(&harness, "verified"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Army value"));
    assert_eq!(
        stops(&mut harness),
        vec![
            "Army value",
            "Spending",
            "Kestrel",
            "Dealt",
            "Damage dealt by unit kind",
            "Rematch",
            "Save match file",
            "Send feedback",
            "Settings",
            "Main menu",
        ]
    );
}

/// Section 10.8, "Not verified": the headline, the warning line and the
/// table's word, with and without the debug tools (Q214).
#[test]
fn section_10_8_not_verified() {
    let sample = sample();
    let mut all_rounds = rounds();
    all_rounds[3].status = AttemptStatus::NotVerified;
    let mut all_statistics = statistics();
    all_statistics[3].damage = None;
    let end = MatchEnd {
        outcome: MatchOutcome::NotVerified,
        winner_team: None,
        reason: FileEndReason::None,
        ..kestrel_wins()
    };
    let view = sample.view(
        over(end, &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    // Q214: without the debug tools, nothing about verification.
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Match ended: it could not be completed"));
    assert!(shows(&harness, "Did not count: round 4"));
    assert!(shows(&harness, "Did not count"));
    assert!(!shows_part(&harness, "verified"));
    assert!(!shows_part(&harness, "not confirmed"));
    assert!(!shows_part(&harness, "reached 0 LP"));
    // With the debug tools on, the verification words as before.
    let harness = driven_harness(&view, with_debug_tools(Fixture::default()), show);
    assert!(shows(
        &harness,
        "Match ended: results could not be verified"
    ));
    assert!(shows(&harness, "Did not count: round 4 (not verified)"));
    assert!(shows(&harness, "Did not count (not verified)"));
    assert!(!shows_part(&harness, "reached 0 LP"));
}

/// Section 10.8 and R7.16: Rematch sends the request, by button and by
/// `gameover.rematch`; once asked, the button takes it back and the key
/// sends nothing more.
#[test]
fn section_10_8_rematch() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    {
        let mut harness = driven_harness(&view, Fixture::default(), show);
        click(&mut harness, "Rematch");
        assert_eq!(commands(&harness), vec![Command::SetRematch(true)]);
        harness.state_mut().state.actions = vec![Action::GameoverRematch];
        harness.run_ok();
        assert_eq!(
            commands(&harness),
            vec![Command::SetRematch(true), Command::SetRematch(true)]
        );
    }
    in_match(&mut view).players[0].wants_rematch = true;
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "Kestrel wants a rematch"));
    harness.state_mut().state.actions = vec![Action::GameoverRematch];
    harness.run_ok();
    assert!(commands(&harness).is_empty());
    click(&mut harness, "Cancel rematch");
    assert_eq!(commands(&harness), vec![Command::SetRematch(false)]);
}

/// Section 10.8: with a player gone Rematch is disabled (R7.16), the key does
/// nothing, and focus starts on the first control (Q198).
#[test]
fn section_10_8_rematch_disabled_when_a_player_is_gone() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, false),
        OnlineView::default(),
    );
    in_match(&mut view).players[1].gone = true;
    in_match(&mut view).players[1].wants_rematch = true;
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert_eq!(focused_label(&harness).as_deref(), Some("Army value"));
    assert!(!shows(&harness, "Halcyon wants a rematch"));
    click(&mut harness, "Rematch");
    harness.state_mut().state.actions = vec![Action::GameoverRematch];
    harness.run_ok();
    assert!(commands(&harness).is_empty());
    assert!(!stops(&mut harness).contains(&"Rematch".to_string()));
}

/// Section 10.8 (Q194, Q199): another player's request shows at the top
/// centre, where the banner goes; there is no match top bar.
#[test]
fn section_10_8_the_banner_on_screen() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    in_match(&mut view).players[1].wants_rematch = true;
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Halcyon wants a rematch"));
    at_top_centre(&harness, "Halcyon wants a rematch");
    let title = harness.get_by_label("Match over").rect();
    let line = harness.get_by_label("Halcyon wants a rematch").rect();
    assert!(line.bottom() <= title.top(), "above the title");
}

/// Section 10.8 and 10.1 (Q194): Game over has no match top bar, so no LP
/// strip; a connection banner keeps its place at the top centre.
#[test]
fn q194_no_top_bar_and_the_banner_at_the_top_centre() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let online = OnlineView {
        banner: Some(session::view::Banner::Disconnected { slot: Slot(1) }),
        ..OnlineView::default()
    };
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, false),
        online,
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(!shows(&harness, "2,602 LP"), "no LP strip");
    assert!(!shows(&harness, "2,868 LP"), "no LP strip");
    at_top_centre(&harness, "Halcyon disconnected");
}

/// Section 10.8 with 10.1 (Q198): when no round reached a battle there are
/// no charts, and the first control is Rematch.
#[test]
fn q198_with_no_charts_focus_starts_on_rematch() {
    let sample = sample();
    let view = sample.view(over(kestrel_wins(), &[], &[], true), OnlineView::default());
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "No round reached a battle."));
    assert_eq!(focused_label(&harness).as_deref(), Some("Rematch"));
}

/// Section 10.8: Save match file asks `game` to keep the file and the file
/// name shows; Settings opens Settings; Main menu, by button or Escape,
/// leaves the session at once.
#[test]
fn section_10_8_save_settings_and_main_menu() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    click(&mut harness, "Save match file");
    assert_eq!(requests(&harness), vec![AppRequest::KeepMatchFile]);
    click(&mut harness, "Settings");
    assert_eq!(
        harness.state().state.screens,
        vec![ScreenRequest::Open(Screen::Settings)]
    );
    // Section 10.8: Send feedback opens the Feedback screen (section 10.14).
    click(&mut harness, "Send feedback");
    assert_eq!(
        harness.state().state.screens,
        vec![
            ScreenRequest::Open(Screen::Settings),
            ScreenRequest::Open(Screen::Feedback)
        ]
    );
    click(&mut harness, "Main menu");
    assert_eq!(commands(&harness), vec![Command::Leave]);

    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(commands(&harness), vec![Command::Leave]);

    let mut fixture = Fixture::default();
    fixture.app.kept_match_file = Some("Kestrel_duel-vs-ai_2026-12-10_v0.7.0.mgm");
    let harness = driven_harness(&view, fixture, show);
    assert!(shows(
        &harness,
        "Saved as Kestrel_duel-vs-ai_2026-12-10_v0.7.0.mgm"
    ));
    // Section 10.8 (A155): the "Saved as" line does not change the buttons'
    // ids, so Save match file keeps focus after it is pressed.
    let saved_id = harness
        .get_by_label("Save match file")
        .accesskit_node()
        .id();
    let before = driven_harness(&view, Fixture::default(), show);
    assert_eq!(
        before.get_by_label("Save match file").accesskit_node().id(),
        saved_id
    );
}

/// Section 10.8 (A236): the longest name a match file can have stays on one
/// line above the buttons, in the smallest window too.
#[test]
fn section_10_8_a_long_file_name_stays_above_the_buttons() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    const NAME: &str = concat!(
        "WWWWWWWWWWWWWWWWWWWWWWWW-WWWWWWWWWWWWWWWWWWWWWWWW-",
        "WWWWWWWWWWWWWWWWWWWWWWWW-WWWWWWWWWWWWWWWWWWWWWWWW",
        "_free-for-all_2026-12-10_1015_v0.7.0.mgm"
    );
    let mut fixture = Fixture::default();
    fixture.app.kept_match_file = Some(NAME);
    let mut harness = driven_harness(&view, fixture, show);
    harness.set_size(egui::vec2(640.0, 480.0));
    harness.run_steps(3);
    let line = harness.get_by_label(&format!("Saved as {NAME}")).rect();
    let button = harness.get_by_label("Save match file").rect();
    assert!(line.bottom() <= button.top(), "{line:?} {button:?}");
    assert!(line.right() <= 640.0, "{line:?}");
}

/// Section 13.4: after a replay Game over has Main menu as its only button,
/// and names the winner.
#[test]
fn section_13_4_a_replay_has_main_menu_only() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    in_match(&mut view).mode = PlayMode::Replay;
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Kestrel wins the match"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Army value"));
    assert_eq!(
        stops(&mut harness),
        vec![
            "Army value",
            "Spending",
            "Kestrel",
            "Dealt",
            "Damage dealt by unit kind",
            "Main menu",
        ]
    );
    harness.state_mut().state.actions = vec![Action::GameoverRematch];
    harness.run_ok();
    assert!(commands(&harness).is_empty());
}

/// Section 13.3: a replay started from the Replays screen has "Back to
/// replays" as its one button, which leaves the replay as Main menu does
/// (`game` returns to the list); Escape does the same.
#[test]
fn section_13_3_a_replay_from_the_list_has_back_to_replays() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    in_match(&mut view).mode = PlayMode::Replay;
    let mut fixture = Fixture::default();
    fixture.app.replays.from_list = true;
    let mut harness = driven_harness(&view, fixture.clone(), show);
    assert!(shows(&harness, "Back to replays"));
    assert!(!shows(&harness, "Main menu"));
    assert_eq!(
        stops(&mut harness).last().map(String::as_str),
        Some("Back to replays")
    );
    click(&mut harness, "Back to replays");
    assert_eq!(commands(&harness), [Command::Leave]);
    let mut harness = driven_harness(&view, fixture, show);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(commands(&harness), [Command::Leave]);
}

/// UI11: each chart is one stop; the arrow keys move from round to round
/// and the focused round shows its values as text.
#[test]
fn ui11_the_charts_by_keyboard() {
    let sample = sample();
    let (all_rounds, mut all_statistics) = (rounds(), statistics());
    all_statistics[2].damage = None;
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    // Focus starts on the first chart (Q198); its first round shows once
    // the keyboard is in use (A155).
    assert_eq!(focused_label(&harness).as_deref(), Some("Army value"));
    harness.run_ok();
    assert!(!shows(&harness, "Round 1: Kestrel 600 · Halcyon 500"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    harness.run_ok();
    assert!(shows(&harness, "Round 1: Kestrel 600 · Halcyon 500"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    harness.run_ok();
    assert!(shows(&harness, "Round 2: Kestrel 1,100 · Halcyon 1,000"));
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    harness.run_ok();
    assert!(shows(&harness, "Round 3: did not count"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Army value"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    harness.run_ok();
    assert!(shows(&harness, "Round 2: Kestrel 1,100 · Halcyon 1,000"));

    tab_to(&mut harness, "Spending");
    harness.run_ok();
    assert!(shows(
        &harness,
        "Round 1 · Kestrel: units 600 (100%), techs 0 (0%), levels 0 (0%)"
    ));
    assert!(!shows_part(&harness, "Kestrel 1,100"));

    tab_to(&mut harness, "Damage dealt by unit kind");
    harness.run_ok();
    assert!(shows(&harness, "Round 1: Striker 1,200 · Sentinel 450"));
    for _ in 0..5 {
        press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    }
    harness.run_ok();
    assert!(shows(&harness, "Round 4: Striker 0 · Sentinel 2,550"));
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage dealt by unit kind")
    );
}

/// R11.8 (b) with section 10.1 and UI11: inside each chart Left and Right
/// reach every round, a round that did not count included, and stop at the
/// first and the last; inside the row of player buttons they reach both
/// players.
#[test]
fn r11_8_b_the_arrow_keys_reach_every_round_and_player() {
    let sample = sample();
    let (all_rounds, mut all_statistics) = (rounds(), statistics());
    all_statistics[2].damage = None;
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let mut harness = driven_harness(&view, Fixture::default(), show);
    // As a keyboard player sees it (A155).
    crate::base::focus::set_keyboard_in_use(&harness.ctx, true);
    harness.run_ok();
    let is_caption = |label: &str| label.starts_with("Round ") && label.contains(": ");
    let first_caption = |chart: &str| {
        if chart == "Spending" {
            "Round 1 · "
        } else {
            "Round 1: "
        }
    };
    let rounds_shown = all_statistics.len();
    for chart in ["Army value", "Spending", "Damage dealt by unit kind"] {
        tab_to(&mut harness, chart);
        harness.run_ok();
        let captions =
            arrow_walk_showing(&mut harness, Key::ArrowLeft, Key::ArrowRight, is_caption)
                .unwrap_or_else(|problem| panic!("{chart}: {problem}"));
        assert_eq!(captions.len(), rounds_shown, "{chart}: {captions:?}");
        assert!(
            captions[0].starts_with(first_caption(chart)),
            "{chart}: {captions:?}"
        );
        assert_eq!(focused_label(&harness).as_deref(), Some(chart));
    }
    tab_to(&mut harness, "Kestrel");
    assert_eq!(
        arrow_walk_across(&mut harness).expect("a sound group"),
        ["Kestrel", "Halcyon"]
    );
}

/// UI11: the chooser of "Damage dealt by unit kind" starts on the local player and
/// the arrow keys choose another.
#[test]
fn ui11_the_chooser_starts_on_the_local_player() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let mut view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    in_match(&mut view).local_slot = Slot(1);
    let mut harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "Kestrel wins the match"));
    tab_to(&mut harness, "Damage dealt by unit kind");
    harness.run_ok();
    assert!(shows(&harness, "Round 1: Striker 0 · Artillery 900"));
    // Back over the measure switch to the player buttons.
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    press(&mut harness, Modifiers::SHIFT, Key::Tab);
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Halcyon"));
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    harness.run_ok();
    assert_eq!(focused_label(&harness).as_deref(), Some("Kestrel"));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    harness.run_ok();
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Damage dealt by unit kind")
    );
    assert!(shows(&harness, "Round 1: Striker 1,200 · Sentinel 450"));
}

/// W6 through the router: Back from Settings returns focus to Settings, and
/// Cancel from the Feedback screen to Send feedback.
#[test]
fn section_10_8_settings_returns_here() {
    let sample = sample();
    let (all_rounds, all_statistics) = (rounds(), statistics());
    let view = sample.view(
        over(kestrel_wins(), &all_rounds, &all_statistics, true),
        OnlineView::default(),
    );
    let fixture = Fixture::default();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(crate::base::scale::window_in_points(
            crate::base::scale::SMALLEST_WINDOW,
            100,
        ))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, interface: &mut crate::Ui| {
                let input = crate::frame::UiInput {
                    view: &view,
                    settings: &fixture.settings,
                    camera: &fixture.camera,
                    actions: &[],
                    events: &[],
                    now_ms: 0,
                    app: &fixture.app,
                };
                let _ = interface.frame_in(ui, &input);
            },
            crate::Ui::new(),
        );
    harness.run_ok();
    assert_eq!(
        focused_label(&harness).as_deref(),
        Some("Army value"),
        "Q198"
    );
    click(&mut harness, "Settings");
    press(&mut harness, Modifiers::NONE, Key::Escape);
    harness.run_ok();
    assert!(shows(&harness, "Match over"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Settings"));
    // The same back from the Feedback screen (section 10.14: Cancel "leads
    // back where it was opened").
    click(&mut harness, "Send feedback");
    assert!(shows(&harness, "Feedback"));
    press(&mut harness, Modifiers::NONE, Key::Escape);
    harness.run_ok();
    assert!(shows(&harness, "Match over"));
    assert_eq!(focused_label(&harness).as_deref(), Some("Send feedback"));
}

/// The screen draws and asks nothing outside the game-over phase.
#[test]
fn nothing_outside_game_over() {
    let sample = sample();
    let view = sample.view(ban_phase(), OnlineView::default());
    let mut harness = driven_harness(&view, Fixture::default(), show);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    harness.state_mut().state.actions = vec![Action::GameoverRematch];
    harness.run_ok();
    assert!(!shows(&harness, "Match over"));
    assert!(commands(&harness).is_empty());
    assert!(requests(&harness).is_empty());
}

// ---------------------------------------------------------------------------
// Section 16.8: the larger battles.
// ---------------------------------------------------------------------------

/// The round robin of the mockups, over: Osprey wins; Halcyon out on LP in
/// round 7, Kestrel and Bastion in round 6 (both third), Talon surrendered
/// in round 5, Marlin and Anvil out on LP, Juniper in round 4.
fn round_robin_over() -> (LargerMatch, Vec<protocol::event::Placing>) {
    use session::view::{BoardOutcome, OutHow, RoundBoards, WentOut};
    let mut sample = LargerMatch::round_robin();
    let out = |round, how| Some(WentOut { round, how });
    sample.went_out = vec![
        out(6, OutHow::LifePoints),
        out(7, OutHow::LifePoints),
        out(5, OutHow::LifePoints),
        out(4, OutHow::LifePoints),
        None,
        out(5, OutHow::Surrender),
        out(5, OutHow::LifePoints),
        out(6, OutHow::LifePoints),
    ];
    for (player, lp) in sample
        .state
        .players
        .iter_mut()
        .zip([0, 0, 0, 0, 1180, 1040, 0, 0])
    {
        player.lp = lp;
        player.out = player.slot != Slot(4);
    }
    let board = |board, seat0, seat1, copy, outcome, winner: Option<u8>| BoardOutcome {
        pair: protocol::event::PairingBoard {
            board,
            seat0: Slot(seat0),
            seat1: Slot(seat1),
            copy,
        },
        outcome: Some(outcome),
        winner_team: winner.map(TeamId),
    };
    sample.rounds = vec![
        RoundBoards {
            round: 1,
            status: AttemptStatus::Verified,
            boards: vec![
                board(1, 4, 7, false, RoundOutcome::Win, Some(4)),
                board(2, 0, 1, false, RoundOutcome::Win, Some(1)),
                board(3, 2, 5, false, RoundOutcome::Timeout, None),
                board(4, 6, 3, false, RoundOutcome::Win, Some(3)),
            ],
        },
        RoundBoards {
            round: 2,
            status: AttemptStatus::Verified,
            boards: vec![
                board(1, 0, 2, false, RoundOutcome::Win, Some(0)),
                board(2, 1, 5, false, RoundOutcome::Win, Some(5)),
                board(3, 3, 4, false, RoundOutcome::Win, Some(4)),
                board(4, 6, 4, true, RoundOutcome::Win, Some(4)),
            ],
        },
    ];
    let placings = [
        (4, 1),
        (1, 2),
        (0, 3),
        (7, 3),
        (5, 5),
        (2, 6),
        (6, 7),
        (3, 8),
    ]
    .into_iter()
    .map(|(slot, place)| protocol::event::Placing {
        player: Slot(slot),
        place,
    })
    .collect();
    (sample, placings)
}

fn osprey_wins() -> MatchEnd {
    MatchEnd {
        outcome: MatchOutcome::Won,
        winner_team: Some(TeamId(4)),
        reason: FileEndReason::LifePoints,
        out_slot: None,
        out_reason: OutReason::None,
        round: 7,
    }
}

/// Two rounds of statistics for every player of `players`.
fn larger_statistics(players: u8) -> Vec<RoundStatistics> {
    (1..=2)
        .map(|round| RoundStatistics {
            round,
            players: (0..players)
                .map(|slot| point(slot, 400 * round + 50 * u32::from(slot), 100))
                .collect(),
            damage: Some(vec![row(0, UnitKind::Striker, pack_id(0, 1), 900)]),
        })
        .collect()
}

fn larger_over<'a>(
    end: MatchEnd,
    statistics: &'a [RoundStatistics],
    placings: &'a [protocol::event::Placing],
) -> PhaseView<'a> {
    PhaseView::GameOver(GameOverView {
        end,
        rounds: &[],
        statistics,
        rematch_available: true,
        placings,
    })
}

/// Section 16.8 (Q279, Q284, Q286): a round robin's Game over has the
/// placings table at the top with how each player finished and their LP at
/// the end, the charts below it, and below those the Rounds panel with
/// every board's winner, or "Draw".
#[test]
fn section_16_8_the_placings_and_the_rounds_of_a_round_robin() {
    let (sample, placings) = round_robin_over();
    let statistics = larger_statistics(8);
    let view = sample.view(
        larger_over(osprey_wins(), &statistics, &placings),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    for label in [
        "Osprey wins the match",
        "Placings",
        "Place",
        "How",
        "LP at the end",
        "winner",
        "0 LP in round 7",
        "surrendered in round 5",
        "0 LP in round 4",
        "1,180",
        "1,040",
        "you",
        "Rounds",
        "Board 1 winner",
        "Board 4 winner",
        "copy of Osprey",
        "Draw",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert_eq!(harness.query_all_by_label("0 LP in round 6").count(), 2);
    assert!(!shows_part(&harness, "reached 0 LP"), "the placings say it");
    let top = |label: &str| {
        harness
            .query_all_by_label(label)
            .map(|node| node.rect().top())
            .fold(f32::MAX, f32::min)
    };
    assert!(
        top("Placings") < top("Army value"),
        "the placings above the charts"
    );
    assert!(
        top("Rounds") > top("Army value"),
        "the Rounds panel below them"
    );
    assert!(top("Best packs of the match") < top("Army value"));
}

/// Section 16.8: a free-for-all's placings show each player's points; the
/// reason names who reached 3,000 points; the local winner reads "You win".
#[test]
fn section_16_8_the_placings_of_a_free_for_all() {
    let mut sample = LargerMatch::free_for_all();
    sample.points = vec![2450, 1580, 3120, 2690];
    let placings: Vec<protocol::event::Placing> = [(2, 1), (3, 2), (0, 3), (1, 4)]
        .into_iter()
        .map(|(slot, place)| protocol::event::Placing {
            player: Slot(slot),
            place,
        })
        .collect();
    let statistics = larger_statistics(4);
    let marlin_wins = MatchEnd {
        winner_team: Some(TeamId(2)),
        ..osprey_wins()
    };
    let view = sample.view(
        larger_over(marlin_wins, &statistics, &placings),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    for label in [
        "Marlin wins the match",
        "Marlin reached 3,000 points in round 7",
        "Points",
        "3,120",
        "2,690",
        "2,450",
        "1,580",
    ] {
        assert!(shows(&harness, label), "no `{label}`");
    }
    assert!(!shows(&harness, "How"));
    let rows: Vec<f32> = ["3,120", "2,690", "2,450", "1,580"]
        .iter()
        .map(|label| harness.get_by_label(label).rect().top())
        .collect();
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "{rows:?}");

    let kestrel_wins = MatchEnd {
        winner_team: Some(TeamId(0)),
        ..osprey_wins()
    };
    let view = sample.view(
        larger_over(kestrel_wins, &statistics, &placings),
        OnlineView::default(),
    );
    let harness = driven_harness(&view, Fixture::default(), show);
    assert!(shows(&harness, "You win"));
}

/// R11.8: the larger battles' Game over passes the checks, and the buttons
/// stay at the bottom while the rest scrolls.
#[test]
fn r11_8_the_larger_game_overs_pass_the_checks() {
    let (sample, placings) = round_robin_over();
    let statistics = larger_statistics(8);
    let view = sample.view(
        larger_over(osprey_wins(), &statistics, &placings),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show);
    let harness = driven_harness(&view, Fixture::default(), show);
    let window = harness.ctx.content_rect();
    let rematch = harness.get_by_label("Rematch").rect();
    assert!(
        rematch.bottom() <= window.bottom() + 0.5,
        "{rematch:?} in {window:?}"
    );

    let sample = LargerMatch::free_for_all();
    let placings: Vec<protocol::event::Placing> = (0..4)
        .map(|slot| protocol::event::Placing {
            player: Slot(slot),
            place: slot + 1,
        })
        .collect();
    let statistics = larger_statistics(4);
    let view = sample.view(
        larger_over(osprey_wins(), &statistics, &placings),
        OnlineView::default(),
    );
    check_screen(&view, State::default, show);
}

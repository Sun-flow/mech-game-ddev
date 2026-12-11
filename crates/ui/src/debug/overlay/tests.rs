//! SPECS.md section 13.7, the debug overlay: what each line says.

use protocol::StateDigest;
use protocol::event::PathKind;
use protocol::match_file::AttemptStatus;
use session::view::{
    BattleView, ConnectionStatus, MatchCheck, OnlineView, PhaseView, Place, RoundCheck, TickDigest,
    TickFraction, View,
};
use sim::Slot;

use super::{State, lines, show};
use crate::base::access::harness::{Fixture, SampleMatch, screen_harness};
use crate::frame::DebugTimings;
use crate::screens::battle::tests::sample_battle;
use crate::screens::draft_ban::tests::shows;

const TIMINGS: DebugTimings = DebugTimings {
    tick_last_us: 1_250,
    tick_average_us: 980,
    frame_us: 16_667,
};

fn digest(first: u8) -> StateDigest {
    let mut bytes = [0x11; 16];
    bytes[0] = first;
    bytes[1] = 0x2b;
    bytes[2] = 0x3c;
    bytes[3] = 0x4d;
    StateDigest(bytes)
}

#[test]
fn section_13_7_at_the_main_menu_the_overlay_has_its_times_and_no_match() {
    let view = View {
        place: Place::Menu,
        online: OnlineView::default(),
    };
    assert_eq!(
        lines(&view, &TIMINGS),
        [
            "Tick time: last 1.250 ms, average 0.980 ms",
            "Units: -  Projectiles: -",
            "Tick: -",
            "Last digest: -",
            "Last round: -",
            "Match: -",
            "Frame time: 16.667 ms",
            "Connection: none",
        ]
    );
}

/// Every line of section 13.7 in an online battle: counts, the tick, the
/// last digest as 32 digits, the status and result code (R6.27: the first
/// 8 digits as two groups of four) of the last round and of the match, the
/// connection path and the last Ping's round trip.
#[test]
fn section_13_7_in_a_battle_every_line_reads_from_the_view() {
    let sample = SampleMatch::new();
    let mut battle = sample_battle(&sample);
    battle.tick = 345;
    if let Some(unit) = battle.units.first_mut() {
        unit.alive = false;
    }
    let living = battle.units.iter().filter(|unit| unit.alive).count();
    let online = OnlineView {
        connections: vec![
            ConnectionStatus {
                slot: Slot(1),
                path: PathKind::Relay,
                round_trip_ms: Some(42),
            },
            ConnectionStatus {
                slot: Slot(2),
                path: PathKind::Direct,
                round_trip_ms: None,
            },
        ],
        ..OnlineView::default()
    };
    let mut view = sample.view(
        PhaseView::Battle(BattleView {
            round: 2,
            attempt: 0,
            battle: &battle,
            previous_positions: &[],
            tick_fraction: TickFraction {
                numerator: 0,
                denominator: 1,
            },
            speed_in_use: protocol::message::BattleSpeed::X1,
        }),
        online,
    );
    if let Place::Match(in_match) = &mut view.place {
        in_match.last_digest = Some(TickDigest {
            tick: 330,
            digest: digest(0xa1),
        });
        in_match.last_round = Some(RoundCheck {
            round: 1,
            attempt: 1,
            status: AttemptStatus::NotVerified,
            digest: digest(0xf0),
        });
        in_match.match_check = Some(MatchCheck {
            status: AttemptStatus::NotConfirmed,
            digest: digest(0xf0),
        });
    }
    let shown = lines(&view, &TIMINGS);
    assert_eq!(shown[1], format!("Units: {living}  Projectiles: 0"));
    assert_eq!(shown[2], "Tick: 345");
    assert_eq!(
        shown[3],
        "Last digest: tick 330 a12b3c4d111111111111111111111111"
    );
    assert_eq!(
        shown[4],
        "Last round: round 1 attempt 1, not verified, result code f02b-3c4d"
    );
    assert_eq!(shown[5], "Match: not confirmed, result code f02b-3c4d");
    assert_eq!(shown[6], "Frame time: 16.667 ms");
    assert_eq!(
        &shown[7..],
        [
            "Connection to player 1: relayed, last Ping round trip 42 ms",
            "Connection to player 2: direct, last Ping round trip -",
        ]
    );
}

/// The overlay draws its lines and takes no focus.
#[test]
fn section_13_7_the_overlay_draws_its_lines() {
    let view = View {
        place: Place::Menu,
        online: OnlineView::default(),
    };
    let mut fixture = Fixture::default();
    fixture.app.timings = TIMINGS;
    let mut harness = screen_harness(
        &view,
        fixture,
        100,
        egui::vec2(1280.0, 720.0),
        State::default(),
        show,
    );
    harness.run_ok();
    assert!(shows(&harness, "Frame time: 16.667 ms"));
    assert!(shows(&harness, "Connection: none"));
    assert!(harness.state().out.requests.is_empty());
}

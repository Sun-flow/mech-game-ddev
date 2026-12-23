//! The game events (section 13.2) and the mismatch report's file name
//! (section 13.4).

use protocol::event::{
    ConnectionLostReason, DisplayModeName, DisplayOutcome, EventKind, EventLevel, JoinFailure,
    MatchEndReason, Os, PairingBoard, PathKind, PhaseName, PlanInvalidReason, SettingsResetReason,
};
use protocol::hash::{Commitment, MatchId, StateDigest};
use protocol::match_file::{AttemptStatus, MatchOutcome, OutReason};
use protocol::message::BattleSpeed;
use protocol::plan::PlanDecodeError;
use protocol::report::report_file_name;
use sim::{
    BeaconFault, Card, LevelFault, MoveFault, OfferedCard, PlacementFault, PlanFault, RoundOutcome,
    RoundPlan, SellFault, Slot, TechFault, UnitId, UnitKind,
};

/// One event of every kind with the name section 13.2 gives it, in the
/// order of its table, then the four detail events.
fn every_event() -> Vec<(EventKind, &'static str)> {
    let player = Slot(1);
    let digest = StateDigest([0; 16]);
    vec![
        (
            EventKind::AppStarted {
                version: "0.2.0".to_string(),
                protocol: 1,
                os: Os::Linux,
            },
            "app_started",
        ),
        (
            EventKind::SettingsReset {
                reason: SettingsResetReason::NewerVersion,
            },
            "settings_reset",
        ),
        (
            EventKind::DisplayChanged {
                mode: DisplayModeName::Borderless,
                width: 1_920,
                height: 1_080,
                outcome: DisplayOutcome::Applied,
            },
            "display_changed",
        ),
        (EventKind::SessionHosted, "session_hosted"),
        (EventKind::JoinAttempt, "join_attempt"),
        (
            EventKind::JoinFailed {
                reason: JoinFailure::Unreachable,
            },
            "join_failed",
        ),
        (
            EventKind::ConnectionOpened {
                player: None,
                path: PathKind::Direct,
            },
            "connection_opened",
        ),
        (
            EventKind::ConnectionPathChanged {
                player: Some(player),
                path: PathKind::Relay,
            },
            "connection_path_changed",
        ),
        (
            EventKind::ConnectionLost {
                player: Some(player),
                reason: ConnectionLostReason::Silent,
            },
            "connection_lost",
        ),
        (
            EventKind::PlayerLate {
                player,
                late: true,
                allowance_ms: 30_000,
            },
            "player_late",
        ),
        (
            EventKind::ProtocolError {
                player: Some(player),
                detail: "a fixed phrase",
            },
            "protocol_error",
        ),
        (
            EventKind::MatchStarted {
                layout: 0,
                walls: 6,
                walls_in_use: 2,
                draft_ban: false,
                settings: protocol::message::MatchSettings {
                    walls: 6,
                    draft_ban: false,
                    ..protocol::message::MatchSettings::online_start()
                },
                seats: vec![],
            },
            "match_started",
        ),
        (
            EventKind::PhaseStarted {
                phase: PhaseName::GameOver,
            },
            "phase_started",
        ),
        (
            EventKind::PlanCommitted {
                player,
                commitment: Commitment([0; 32]),
            },
            "plan_committed",
        ),
        (
            EventKind::PlanRevealed {
                player,
                plan: RoundPlan::default(),
                gold_after: 100,
            },
            "plan_revealed",
        ),
        (
            EventKind::PlanInvalid {
                player,
                reason: PlanInvalidReason::Gold,
                index: None,
            },
            "plan_invalid",
        ),
        (
            EventKind::CardOffered {
                cards: vec![OfferedCard {
                    card: Card::SwarmDrop,
                    kind: None,
                }],
            },
            "card_offered",
        ),
        (
            EventKind::CardTaken {
                player,
                card: None,
                kind: None,
            },
            "card_taken",
        ),
        (
            EventKind::BansRevealed {
                banned: vec![UnitKind::Sniper],
            },
            "bans_revealed",
        ),
        (
            EventKind::Pairings {
                boards: vec![PairingBoard {
                    board: 1,
                    seat0: Slot(0),
                    seat1: Slot(4),
                    copy: false,
                }],
            },
            "pairings",
        ),
        (
            EventKind::BattleStarted {
                board: 0,
                seed: 1,
                units: vec![],
                digest,
            },
            "battle_started",
        ),
        (
            EventKind::DigestSent {
                board: 0,
                last: false,
                digest,
            },
            "digest_sent",
        ),
        (
            EventKind::DigestReceived {
                board: 0,
                player,
                last: true,
                digest,
                same: true,
            },
            "digest_received",
        ),
        (
            EventKind::BattleEnded {
                board: 0,
                survivors: vec![],
                digest,
            },
            "battle_ended",
        ),
        (
            EventKind::RoundResult {
                board: 0,
                outcome: RoundOutcome::Timeout,
                winner_team: None,
                lp: vec![],
                status: AttemptStatus::Verified,
                points: None,
            },
            "round_result",
        ),
        (
            EventKind::Mismatch {
                board: 0,
                report: "mismatch-00000000-r1-a0.json".to_string(),
            },
            "mismatch",
        ),
        (
            EventKind::SpeedChanged {
                player,
                speed: BattleSpeed::X4,
                in_use: BattleSpeed::X1,
            },
            "speed_changed",
        ),
        (EventKind::Surrender { player }, "surrender"),
        (
            EventKind::Forfeit {
                player,
                reason: OutReason::Overdue,
            },
            "forfeit",
        ),
        (
            EventKind::Rematch {
                player,
                wanted: true,
            },
            "rematch",
        ),
        (
            EventKind::MatchEnded {
                outcome: MatchOutcome::Draw,
                winner_team: None,
                reason: MatchEndReason::BothOut,
                rounds: 7,
                placings: Vec::new(),
            },
            "match_ended",
        ),
        (
            EventKind::MatchFileSaved {
                file: "match-20261210-120000-00000000.mgm".to_string(),
            },
            "match_file_saved",
        ),
        (
            EventKind::UnitDied {
                unit: UnitId(0x0100_0001),
                kind: UnitKind::Chaff,
                killer: UnitId(0x0000_0002),
            },
            "unit_died",
        ),
        (
            EventKind::UnitSpawned {
                unit: UnitId(0x0080_0001),
                kind: UnitKind::Chaff,
            },
            "unit_spawned",
        ),
        (
            EventKind::BarrierBroken {
                unit: UnitId(0x0000_0003),
            },
            "barrier_broken",
        ),
        (
            EventKind::RocketIntercepted {
                unit: UnitId(0x0000_0004),
            },
            "rocket_intercepted",
        ),
        (
            EventKind::InterceptionMissed {
                unit: UnitId(0x0000_0005),
            },
            "interception_missed",
        ),
    ]
}

#[test]
fn section_13_2_event_names() {
    let events = every_event();
    // 29 events in the table, `pairings` of section 16.9, `card_offered`
    // and `card_taken` (R20.4, R20.6), 5 at the detail level.
    assert_eq!(events.len(), 37);
    for (event, name) in events {
        assert_eq!(event.name(), name, "{event:?}");
    }
}

#[test]
fn section_13_2_the_last_five_are_detail_events() {
    let detail = [
        "unit_died",
        "unit_spawned",
        "barrier_broken",
        "rocket_intercepted",
        "interception_missed",
    ];
    for (event, name) in every_event() {
        let expected = if detail.contains(&name) {
            EventLevel::Detail
        } else {
            EventLevel::Normal
        };
        assert_eq!(event.level(), expected, "{name}");
    }
    assert!(EventLevel::Normal < EventLevel::Detail);
}

#[test]
fn r7_11_plan_faults_name_the_failed_check() {
    let cases = [
        (PlanFault::PackCount, PlanInvalidReason::PackCount),
        (PlanFault::Kind, PlanInvalidReason::Kind),
        (PlanFault::UnitId, PlanInvalidReason::UnitId),
        (
            PlanFault::Placement(PlacementFault::OutsideDeployZone),
            PlanInvalidReason::Placement,
        ),
        (
            PlanFault::Placement(PlacementFault::OverlapsPack),
            PlanInvalidReason::Placement,
        ),
        (
            PlanFault::Placement(PlacementFault::OverlapsWall),
            PlanInvalidReason::Placement,
        ),
        (
            PlanFault::Tech(TechFault::NotForKind),
            PlanInvalidReason::Tech,
        ),
        (
            PlanFault::Tech(TechFault::AlreadyOwned),
            PlanInvalidReason::Tech,
        ),
        // Section 13.2: `plan_invalid` has the reason `level` (R17.10).
        (
            PlanFault::Level(LevelFault::NoSuchPack),
            PlanInvalidReason::Level,
        ),
        (
            PlanFault::Level(LevelFault::NotEnoughXp),
            PlanInvalidReason::Level,
        ),
        (PlanFault::Gold, PlanInvalidReason::Gold),
        (PlanFault::BanList, PlanInvalidReason::BanList),
        // Section 13.2: the reasons of R8.22 step 0 (R20.10).
        (PlanFault::Card, PlanInvalidReason::Card),
        (
            PlanFault::Sell(SellFault::NoneLeft),
            PlanInvalidReason::Sell,
        ),
        (
            PlanFault::Move(MoveFault::NoneLeft),
            PlanInvalidReason::Move,
        ),
        (PlanFault::Drop, PlanInvalidReason::Drop),
        (
            PlanFault::Beacon(BeaconFault::NoCard),
            PlanInvalidReason::Beacon,
        ),
    ];
    assert_eq!(PlanInvalidReason::Level.name(), "level");
    assert_eq!(PlanInvalidReason::Card.name(), "card");
    assert_eq!(PlanInvalidReason::Sell.name(), "sell");
    assert_eq!(PlanInvalidReason::Move.name(), "move");
    assert_eq!(PlanInvalidReason::Drop.name(), "drop");
    assert_eq!(PlanInvalidReason::Beacon.name(), "beacon");
    for (fault, reason) in cases {
        assert_eq!(PlanInvalidReason::from(fault), reason, "{fault:?}");
    }
}

#[test]
fn r7_11_decoding_failures_are_decode_and_leftover() {
    assert_eq!(
        PlanInvalidReason::from(PlanDecodeError::Decode),
        PlanInvalidReason::Decode
    );
    assert_eq!(
        PlanInvalidReason::from(PlanDecodeError::Leftover),
        PlanInvalidReason::Leftover
    );
}

#[test]
fn section_13_4_report_file_name() {
    let match_id = MatchId([
        0x9F, 0x3A, 0xC2, 0xE1, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55,
        0x55,
    ]);
    assert_eq!(
        report_file_name(&match_id, 3, 1, 0),
        "mismatch-9f3ac2e1-r3-a1.json"
    );
    assert_eq!(
        report_file_name(&MatchId([0; 16]), 12, 0, 0),
        "mismatch-00000000-r12-a0.json"
    );
}

/// Section 16.9: "In a round robin its file name gains the board,
/// `reports/mismatch-XXXXXXXX-rN-aM-bB.json`, so that two boards of one round
/// do not write the same file; in the other modes the name is that of
/// section 13.4."
#[test]
fn section_16_9_report_file_name_gains_the_board_in_a_round_robin() {
    let match_id = MatchId([
        0x9F, 0x3A, 0xC2, 0xE1, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55, 0x55,
        0x55,
    ]);
    assert_eq!(
        report_file_name(&match_id, 3, 1, 2),
        "mismatch-9f3ac2e1-r3-a1-b2.json"
    );
    assert_eq!(
        report_file_name(&match_id, 3, 1, 4),
        "mismatch-9f3ac2e1-r3-a1-b4.json"
    );
    assert_ne!(
        report_file_name(&match_id, 3, 1, 1),
        report_file_name(&match_id, 3, 1, 2)
    );
}

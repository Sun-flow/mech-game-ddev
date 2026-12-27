//! The JSON form of every game event (SPECS.md section 13.2): field names,
//! the context fields, hexadecimal widths, `null` for values that do not
//! apply, per-player lists, kind names, tech identifiers and the fixed
//! strings of every enumerated field. Expected values are typed from the
//! table of section 13.2 and the names of sections 12.1 and 12.3.

use gamelog::event_to_json;
use protocol::event::{
    ConnectionLostReason, DisplayModeName, DisplayOutcome, EventSeat, JoinFailure, LpChange,
    MatchEndReason, Os, PairingBoard, PhaseName, Placing, PlanInvalidReason, PlayerCount,
    PointsChange, SettingsResetReason,
};
use protocol::match_file::{AttemptStatus, MatchOutcome, OutReason};
use protocol::message::{BattleSpeed, SeatKind};
use protocol::{Commitment, EventContext, EventKind, GameEvent, MatchId, PathKind, StateDigest};
use serde_json::{Value, json};
use sim::{
    Card, Fx, OfferedCard, PlannedPack, PlannedTech, RoundOutcome, RoundPlan, Slot, TeamId, UnitId,
    UnitKind, Vec2,
};

const MATCH_HEX: &str = "000102030405060708090a0b0c0d0e0f";
const DIGEST_HEX: &str = "00112233445566778899aabbccddeeff";

fn match_id() -> MatchId {
    MatchId([
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f,
    ])
}

fn digest() -> StateDigest {
    StateDigest([
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff,
    ])
}

/// Outside a match: no context fields.
fn no_context() -> EventContext {
    EventContext::default()
}

/// Inside a match, outside a round.
fn match_context() -> EventContext {
    EventContext {
        match_id: Some(match_id()),
        ..EventContext::default()
    }
}

/// Inside a round, outside a battle.
fn round_context() -> EventContext {
    EventContext {
        match_id: Some(match_id()),
        round: Some(3),
        attempt: Some(1),
        tick: None,
    }
}

/// Inside a battle, at tick 250.
fn battle_context() -> EventContext {
    EventContext {
        tick: Some(250),
        ..round_context()
    }
}

fn json_of(context: EventContext, kind: EventKind) -> Value {
    Value::Object(event_to_json(&GameEvent { context, kind }))
}

/// Adds the expected context fields of a battle event to an expected object.
fn with_battle_context(mut expected: Value) -> Value {
    let object = expected.as_object_mut().unwrap();
    object.insert("match".into(), json!(MATCH_HEX));
    object.insert("round".into(), json!(3));
    object.insert("attempt".into(), json!(1));
    object.insert("tick".into(), json!(250));
    expected
}

/// Adds the expected context fields of a round event to an expected object.
fn with_round_context(mut expected: Value) -> Value {
    let object = expected.as_object_mut().unwrap();
    object.insert("match".into(), json!(MATCH_HEX));
    object.insert("round".into(), json!(3));
    object.insert("attempt".into(), json!(1));
    expected
}

#[test]
fn app_started_has_version_protocol_and_os() {
    let event = EventKind::AppStarted {
        version: "0.2.0".into(),
        protocol: 1,
        os: Os::Linux,
    };
    assert_eq!(
        json_of(no_context(), event),
        json!({"ev": "app_started", "version": "0.2.0", "protocol": 1, "os": "linux"})
    );
    let event = EventKind::AppStarted {
        version: "0.2.0".into(),
        protocol: 1,
        os: Os::Windows,
    };
    assert_eq!(json_of(no_context(), event)["os"], json!("windows"));
}

#[test]
fn settings_reset_names_its_reason() {
    for (reason, text) in [
        (SettingsResetReason::Unreadable, "unreadable"),
        (SettingsResetReason::NewerVersion, "newer_version"),
    ] {
        assert_eq!(
            json_of(no_context(), EventKind::SettingsReset { reason }),
            json!({"ev": "settings_reset", "reason": text})
        );
    }
}

#[test]
fn display_changed_has_mode_size_and_outcome() {
    let modes = [
        (DisplayModeName::Windowed, "windowed"),
        (DisplayModeName::Borderless, "borderless"),
        (DisplayModeName::Exclusive, "exclusive"),
    ];
    let outcomes = [
        (DisplayOutcome::Applied, "applied"),
        (DisplayOutcome::Kept, "kept"),
        (DisplayOutcome::Reverted, "reverted"),
    ];
    for (mode, mode_text) in modes {
        for (outcome, outcome_text) in outcomes {
            let event = EventKind::DisplayChanged {
                mode,
                width: 1920,
                height: 1080,
                outcome,
            };
            assert_eq!(
                json_of(no_context(), event),
                json!({
                    "ev": "display_changed",
                    "mode": mode_text,
                    "width": 1920,
                    "height": 1080,
                    "outcome": outcome_text,
                })
            );
        }
    }
}

#[test]
fn session_hosted_and_join_attempt_have_no_extra_fields() {
    assert_eq!(
        json_of(no_context(), EventKind::SessionHosted),
        json!({"ev": "session_hosted"})
    );
    assert_eq!(
        json_of(no_context(), EventKind::JoinAttempt),
        json!({"ev": "join_attempt"})
    );
}

#[test]
fn join_failed_names_every_failure() {
    for (reason, text) in [
        (JoinFailure::InvalidInvite, "invalid_invite"),
        (JoinFailure::Unreachable, "unreachable"),
        (JoinFailure::Version, "version"),
        (JoinFailure::Full, "full"),
        (JoinFailure::Started, "started"),
        (JoinFailure::Closed, "closed"),
        (JoinFailure::Lost, "lost"),
    ] {
        assert_eq!(
            json_of(no_context(), EventKind::JoinFailed { reason }),
            json!({"ev": "join_failed", "reason": text})
        );
    }
}

#[test]
fn connection_events_carry_player_or_null_and_path() {
    for (path, text) in [(PathKind::Direct, "direct"), (PathKind::Relay, "relay")] {
        assert_eq!(
            json_of(
                no_context(),
                EventKind::ConnectionOpened {
                    player: Some(Slot(1)),
                    path
                }
            ),
            json!({"ev": "connection_opened", "player": 1, "path": text})
        );
        assert_eq!(
            json_of(
                no_context(),
                EventKind::ConnectionOpened { player: None, path }
            ),
            json!({"ev": "connection_opened", "player": null, "path": text})
        );
        assert_eq!(
            json_of(
                no_context(),
                EventKind::ConnectionPathChanged {
                    player: Some(Slot(0)),
                    path
                }
            ),
            json!({"ev": "connection_path_changed", "player": 0, "path": text})
        );
    }
}

#[test]
fn connection_lost_names_every_reason() {
    for (reason, text) in [
        (ConnectionLostReason::Left, "left"),
        (ConnectionLostReason::Closed, "closed"),
        (ConnectionLostReason::TimedOut, "timed_out"),
        (ConnectionLostReason::Silent, "silent"),
        (ConnectionLostReason::Overdue, "overdue"),
        (ConnectionLostReason::ProtocolError, "protocol_error"),
        (ConnectionLostReason::Version, "version"),
    ] {
        assert_eq!(
            json_of(
                no_context(),
                EventKind::ConnectionLost {
                    player: Some(Slot(1)),
                    reason
                }
            ),
            json!({"ev": "connection_lost", "player": 1, "reason": text})
        );
    }
    assert_eq!(
        json_of(
            no_context(),
            EventKind::ConnectionLost {
                player: None,
                reason: ConnectionLostReason::Closed
            }
        )["player"],
        Value::Null
    );
}

#[test]
fn player_late_has_late_and_allowance() {
    for late in [true, false] {
        let event = EventKind::PlayerLate {
            player: Slot(1),
            late,
            allowance_ms: 45_000,
        };
        assert_eq!(
            json_of(round_context(), event),
            with_round_context(json!({
                "ev": "player_late",
                "player": 1,
                "late": late,
                "allowance_ms": 45000,
            }))
        );
    }
}

#[test]
fn protocol_error_has_player_and_fixed_detail() {
    let event = EventKind::ProtocolError {
        player: Some(Slot(1)),
        detail: "unknown message type",
    };
    assert_eq!(
        json_of(no_context(), event),
        json!({"ev": "protocol_error", "player": 1, "detail": "unknown message type"})
    );
    let event = EventKind::ProtocolError {
        player: None,
        detail: "header",
    };
    assert_eq!(json_of(no_context(), event)["player"], Value::Null);
}

#[test]
fn match_started_lists_seats_with_player_team_and_kind() {
    let event = EventKind::MatchStarted {
        layout: 1,
        walls: 6,
        walls_in_use: 4,
        draft_ban: true,
        settings: protocol::message::MatchSettings {
            walls: 6,
            draft_ban: true,
            ..protocol::message::MatchSettings::online_start()
        },
        seats: vec![
            EventSeat {
                player: Slot(0),
                team: TeamId(0),
                kind: SeatKind::Person,
            },
            EventSeat {
                player: Slot(1),
                team: TeamId(1),
                kind: SeatKind::Ai,
            },
        ],
    };
    assert_eq!(
        json_of(match_context(), event),
        json!({
            "ev": "match_started",
            "match": MATCH_HEX,
            "layout": 1,
            "walls": 6,
            "walls_in_use": 4,
            "draft_ban": true,
            "build_timer_s": 60,
            "last_player_timer": false,
            "starting_lp": 3000,
            "points_to_win": 3000,
            "bans_per_player": 2,
            "gold_per_round": 200,
            "packs_per_round": 3,
            "longest_battle_s": 180,
            "seats": [
                {"player": 0, "team": 0, "kind": "person"},
                {"player": 1, "team": 1, "kind": "ai"},
            ],
        })
    );
}

#[test]
fn phase_started_names_every_phase() {
    for (phase, text) in [
        (PhaseName::Ban, "ban"),
        (PhaseName::Build, "build"),
        (PhaseName::Reveal, "reveal"),
        (PhaseName::Battle, "battle"),
        (PhaseName::Result, "result"),
        (PhaseName::GameOver, "game_over"),
    ] {
        assert_eq!(
            json_of(match_context(), EventKind::PhaseStarted { phase }),
            json!({"ev": "phase_started", "match": MATCH_HEX, "phase": text})
        );
    }
}

#[test]
fn plan_committed_writes_the_commitment_as_64_digits() {
    let event = EventKind::PlanCommitted {
        player: Slot(0),
        commitment: Commitment([0x0f; 32]),
    };
    let expected_commitment = "0f".repeat(32);
    assert_eq!(expected_commitment.len(), 64);
    assert_eq!(
        json_of(round_context(), event),
        with_round_context(json!({
            "ev": "plan_committed",
            "player": 0,
            "commitment": expected_commitment,
        }))
    );
}

#[test]
fn plan_revealed_lists_packs_and_techs_with_names_and_world_positions() {
    let plan = RoundPlan {
        packs: vec![
            PlannedPack {
                kind: 0,
                // 10.5 and 5 world units: raw values times 65,536.
                centre: Vec2 {
                    x: Fx::from_raw(688_128),
                    y: Fx::from_raw(327_680),
                },
                rotated: true,
                first_unit_id: UnitId(1),
            },
            PlannedPack {
                kind: 12,
                // 0.25 and 40.75 world units.
                centre: Vec2 {
                    x: Fx::from_raw(16_384),
                    y: Fx::from_raw(2_670_592),
                },
                rotated: false,
                first_unit_id: UnitId(0x0100_0007),
            },
        ],
        techs: vec![
            PlannedTech { kind: 2, tech: 1 },
            PlannedTech { kind: 12, tech: 31 },
        ],
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let event = EventKind::PlanRevealed {
        player: Slot(1),
        plan,
        gold_after: 150,
    };
    let json = json_of(round_context(), event);
    assert_eq!(
        json,
        with_round_context(json!({
            "ev": "plan_revealed",
            "player": 1,
            "packs": [
                {"kind": "striker", "x": 10.5, "y": 5.0, "rotated": true, "first_unit_id": 1},
                {"kind": "interceptor", "x": 0.25, "y": 40.75, "rotated": false,
                 "first_unit_id": 16777223},
            ],
            "techs": [
                {"kind": "ranger", "tech": "range_boost"},
                {"kind": "interceptor", "tech": "flak_burst"},
            ],
            "gold_after": 150,
        }))
    );
    assert_eq!(json["packs"][0]["x"].as_f64(), Some(10.5));
}

#[test]
fn tech_identifiers_are_those_of_section_12_3() {
    for (number, identifier) in [
        (1, "range_boost"),
        (2, "armour_boost"),
        (10, "barrier"),
        (16, "evasion"),
        (24, "taunt_aura"),
        (30, "reflective_barrier"),
        (31, "flak_burst"),
    ] {
        let plan = RoundPlan {
            packs: vec![],
            techs: vec![PlannedTech {
                kind: 0,
                tech: number,
            }],
            levels: Vec::new(),
            ..RoundPlan::default()
        };
        let json = json_of(
            round_context(),
            EventKind::PlanRevealed {
                player: Slot(0),
                plan,
                gold_after: 0,
            },
        );
        assert_eq!(json["techs"][0]["tech"], json!(identifier));
    }
}

#[test]
fn plan_invalid_names_every_reason_and_index_or_null() {
    for (reason, text) in [
        (PlanInvalidReason::Commitment, "commitment"),
        (PlanInvalidReason::Decode, "decode"),
        (PlanInvalidReason::Leftover, "leftover"),
        (PlanInvalidReason::PackCount, "pack_count"),
        (PlanInvalidReason::Kind, "kind"),
        (PlanInvalidReason::UnitId, "unit_id"),
        (PlanInvalidReason::Placement, "placement"),
        (PlanInvalidReason::Tech, "tech"),
        (PlanInvalidReason::Level, "level"),
        (PlanInvalidReason::Gold, "gold"),
        (PlanInvalidReason::BanList, "ban_list"),
        (PlanInvalidReason::Card, "card"),
        (PlanInvalidReason::Sell, "sell"),
        (PlanInvalidReason::Move, "move"),
        (PlanInvalidReason::Drop, "drop"),
        (PlanInvalidReason::Beacon, "beacon"),
    ] {
        assert_eq!(
            json_of(
                round_context(),
                EventKind::PlanInvalid {
                    player: Slot(1),
                    reason,
                    index: Some(2)
                }
            ),
            with_round_context(json!({
                "ev": "plan_invalid",
                "player": 1,
                "reason": text,
                "index": 2,
            }))
        );
    }
    let json = json_of(
        round_context(),
        EventKind::PlanInvalid {
            player: Slot(0),
            reason: PlanInvalidReason::Commitment,
            index: None,
        },
    );
    assert_eq!(json["index"], Value::Null);
}

/// Section 13.2: `card_offered` lists each card by "its number of section
/// 12.17" with "the kind a template was drawn with, or `null`".
#[test]
fn card_offered_lists_each_card_by_its_number_with_its_kind_or_null() {
    let event = EventKind::CardOffered {
        cards: vec![
            OfferedCard {
                card: Card::SwarmDrop,
                kind: None,
            },
            OfferedCard {
                card: Card::Reinforced,
                kind: Some(UnitKind::Striker),
            },
            OfferedCard {
                card: Card::Mastery,
                kind: None,
            },
        ],
    };
    assert_eq!(
        json_of(round_context(), event),
        with_round_context(json!({
            "ev": "card_offered",
            "cards": [
                { "card": 1, "kind": null },
                { "card": 11, "kind": "striker" },
                { "card": 72, "kind": null },
            ],
        }))
    );
}

/// Section 13.2: `card_taken` has the card's number, "or 0 for a skip", and
/// the held card's kind or `null`.
#[test]
fn card_taken_has_the_cards_number_or_0_for_a_skip() {
    assert_eq!(
        json_of(
            round_context(),
            EventKind::CardTaken {
                player: Slot(1),
                card: Some(Card::Elite),
                kind: Some(UnitKind::Chaff),
            }
        ),
        with_round_context(json!({
            "ev": "card_taken",
            "player": 1,
            "card": 18,
            "kind": "chaff",
        }))
    );
    assert_eq!(
        json_of(
            round_context(),
            EventKind::CardTaken {
                player: Slot(0),
                card: None,
                kind: None,
            }
        ),
        with_round_context(json!({
            "ev": "card_taken",
            "player": 0,
            "card": 0,
            "kind": null,
        }))
    );
}

#[test]
fn bans_revealed_lists_every_kind_by_its_lower_case_name() {
    let event = EventKind::BansRevealed {
        banned: UnitKind::ALL.to_vec(),
    };
    assert_eq!(
        json_of(match_context(), event),
        json!({
            "ev": "bans_revealed",
            "match": MATCH_HEX,
            "banned": [
                "striker", "sentinel", "ranger", "scout", "bruiser", "artillery", "chaff",
                "sniper", "skirmisher", "dragoon", "berserker", "shield", "interceptor", "echo",
                "seeder", "summoner",
            ],
        })
    );
}

#[test]
fn battle_started_writes_seed_as_16_digits_and_units_per_player() {
    let event = EventKind::BattleStarted {
        board: 0,
        seed: 0x0123_4567_89ab_cdef,
        units: vec![
            PlayerCount {
                player: Slot(0),
                count: 120,
            },
            PlayerCount {
                player: Slot(1),
                count: 118,
            },
        ],
        digest: digest(),
    };
    let context = EventContext {
        tick: Some(0),
        ..round_context()
    };
    let mut expected = with_round_context(json!({
        "ev": "battle_started",
        "board": 0,
        "seed": "0123456789abcdef",
        "units": [{"player": 0, "count": 120}, {"player": 1, "count": 118}],
        "digest": DIGEST_HEX,
    }));
    expected
        .as_object_mut()
        .unwrap()
        .insert("tick".into(), json!(0));
    assert_eq!(json_of(context, event), expected);

    let small_seed = EventKind::BattleStarted {
        board: 0,
        seed: 1,
        units: vec![],
        digest: StateDigest([0; 16]),
    };
    let json = json_of(round_context(), small_seed);
    assert_eq!(json["seed"], json!("0000000000000001"));
    assert_eq!(json["digest"], json!("0".repeat(32)));
}

#[test]
fn digest_sent_and_received_carry_tick_last_and_digest() {
    assert_eq!(
        json_of(
            battle_context(),
            EventKind::DigestSent {
                board: 0,
                last: false,
                digest: digest()
            }
        ),
        with_battle_context(json!({
            "ev": "digest_sent",
            "board": 0,
            "last": false,
            "digest": DIGEST_HEX,
        }))
    );
    assert_eq!(
        json_of(
            battle_context(),
            EventKind::DigestReceived {
                board: 0,
                player: Slot(1),
                last: true,
                digest: digest(),
                same: false,
            }
        ),
        with_battle_context(json!({
            "ev": "digest_received",
            "board": 0,
            "player": 1,
            "last": true,
            "digest": DIGEST_HEX,
            "same": false,
        }))
    );
}

#[test]
fn battle_ended_lists_survivors_per_player() {
    let event = EventKind::BattleEnded {
        board: 0,
        survivors: vec![
            PlayerCount {
                player: Slot(0),
                count: 0,
            },
            PlayerCount {
                player: Slot(1),
                count: 17,
            },
        ],
        digest: digest(),
    };
    assert_eq!(
        json_of(battle_context(), event),
        with_battle_context(json!({
            "ev": "battle_ended",
            "board": 0,
            "survivors": [{"player": 0, "count": 0}, {"player": 1, "count": 17}],
            "digest": DIGEST_HEX,
        }))
    );
}

#[test]
fn round_result_names_outcome_and_status_and_lists_lp_per_player() {
    let outcomes = [
        (RoundOutcome::Win, "win"),
        (RoundOutcome::Draw, "draw"),
        (RoundOutcome::Timeout, "timeout"),
    ];
    let statuses = [
        (AttemptStatus::Verified, "verified"),
        (AttemptStatus::NotVerified, "not_verified"),
        (AttemptStatus::NotConfirmed, "not_confirmed"),
    ];
    for (outcome, outcome_text) in outcomes {
        for (status, status_text) in statuses {
            let event = EventKind::RoundResult {
                board: 0,
                outcome,
                winner_team: Some(TeamId(1)),
                lp: vec![
                    LpChange {
                        player: Slot(0),
                        before: 100,
                        after: 97,
                    },
                    LpChange {
                        player: Slot(1),
                        before: 100,
                        after: 100,
                    },
                ],
                status,
                points: None,
            };
            assert_eq!(
                json_of(round_context(), event),
                with_round_context(json!({
                    "ev": "round_result",
                    "board": 0,
                    "outcome": outcome_text,
                    "winner_team": 1,
                    "lp": [
                        {"player": 0, "before": 100, "after": 97},
                        {"player": 1, "before": 100, "after": 100},
                    ],
                    "status": status_text,
                    "points": null,
                }))
            );
        }
    }
    let draw = EventKind::RoundResult {
        board: 0,
        outcome: RoundOutcome::Draw,
        winner_team: None,
        lp: vec![],
        status: AttemptStatus::Verified,
        points: None,
    };
    assert_eq!(json_of(round_context(), draw)["winner_team"], Value::Null);
}

#[test]
fn mismatch_has_first_bad_tick_and_report_name() {
    let context = EventContext {
        tick: Some(42),
        ..round_context()
    };
    let mut expected = with_round_context(json!({
        "ev": "mismatch",
        "board": 0,
        "report": "mismatch-00010203-r3-a1.json",
    }));
    expected
        .as_object_mut()
        .unwrap()
        .insert("tick".into(), json!(42));
    assert_eq!(
        json_of(
            context,
            EventKind::Mismatch {
                board: 0,
                report: "mismatch-00010203-r3-a1.json".into()
            }
        ),
        expected
    );
}

#[test]
fn speed_changed_writes_speeds_as_their_multiplier() {
    let event = EventKind::SpeedChanged {
        player: Slot(1),
        speed: BattleSpeed::X4,
        in_use: BattleSpeed::X2,
    };
    assert_eq!(
        json_of(battle_context(), event),
        with_battle_context(json!({
            "ev": "speed_changed",
            "player": 1,
            "speed": 4,
            "in_use": 2,
        }))
    );
    let event = EventKind::SpeedChanged {
        player: Slot(0),
        speed: BattleSpeed::X1,
        in_use: BattleSpeed::X1,
    };
    assert_eq!(json_of(battle_context(), event)["speed"], json!(1));
}

#[test]
fn surrender_forfeit_and_rematch_carry_the_player() {
    assert_eq!(
        json_of(match_context(), EventKind::Surrender { player: Slot(1) }),
        json!({"ev": "surrender", "match": MATCH_HEX, "player": 1})
    );
    for (reason, text) in [
        (OutReason::Left, "left"),
        (OutReason::ConnectionLost, "connection_lost"),
        (OutReason::Overdue, "overdue"),
        (OutReason::ProtocolError, "protocol_error"),
        (OutReason::InvalidPlan, "invalid_plan"),
    ] {
        assert_eq!(
            json_of(
                match_context(),
                EventKind::Forfeit {
                    player: Slot(0),
                    reason
                }
            ),
            json!({"ev": "forfeit", "match": MATCH_HEX, "player": 0, "reason": text})
        );
    }
    for wanted in [true, false] {
        assert_eq!(
            json_of(
                match_context(),
                EventKind::Rematch {
                    player: Slot(1),
                    wanted
                }
            ),
            json!({"ev": "rematch", "match": MATCH_HEX, "player": 1, "wanted": wanted})
        );
    }
}

#[test]
fn match_ended_names_outcome_and_reason() {
    let outcomes = [
        (MatchOutcome::Won, "win"),
        (MatchOutcome::Draw, "draw"),
        (MatchOutcome::NotVerified, "not_verified"),
    ];
    let reasons = [
        (MatchEndReason::Lp, "lp"),
        (MatchEndReason::Surrender, "surrender"),
        (MatchEndReason::Forfeit, "forfeit"),
        (MatchEndReason::BothOut, "both_out"),
        (MatchEndReason::BothInvalid, "both_invalid"),
        (MatchEndReason::NotVerified, "not_verified"),
    ];
    for (outcome, outcome_text) in outcomes {
        for (reason, reason_text) in reasons {
            let event = EventKind::MatchEnded {
                outcome,
                winner_team: Some(TeamId(0)),
                reason,
                rounds: 7,
                placings: Vec::new(),
            };
            assert_eq!(
                json_of(match_context(), event),
                json!({
                    "ev": "match_ended",
                    "match": MATCH_HEX,
                    "outcome": outcome_text,
                    "winner_team": 0,
                    "reason": reason_text,
                    "rounds": 7,
                    "placings": [],
                })
            );
        }
    }
    let event = EventKind::MatchEnded {
        outcome: MatchOutcome::Draw,
        winner_team: None,
        reason: MatchEndReason::BothOut,
        rounds: 4,
        placings: Vec::new(),
    };
    assert_eq!(json_of(match_context(), event)["winner_team"], Value::Null);
}

#[test]
fn match_file_saved_names_the_match_and_not_the_file() {
    // Section 13.2, A236: a match file's name holds display names.
    for kept in [false, true] {
        let event = EventKind::MatchFileSaved { kept };
        assert_eq!(
            json_of(match_context(), event),
            json!({
                "ev": "match_file_saved",
                "match": MATCH_HEX,
                "kept": kept,
            })
        );
    }
}

#[test]
fn detail_events_carry_tick_unit_and_kind() {
    assert_eq!(
        json_of(
            battle_context(),
            EventKind::UnitDied {
                unit: UnitId(0x0100_0005),
                kind: UnitKind::Sniper,
                killer: UnitId(2),
            }
        ),
        with_battle_context(json!({
            "ev": "unit_died",
            "unit": 16777221,
            "kind": "sniper",
            "killer": 2,
        }))
    );
    assert_eq!(
        json_of(
            battle_context(),
            EventKind::UnitSpawned {
                unit: UnitId(0x0080_0001),
                kind: UnitKind::Chaff,
            }
        ),
        with_battle_context(json!({"ev": "unit_spawned", "unit": 8388609, "kind": "chaff"}))
    );
    assert_eq!(
        json_of(
            battle_context(),
            EventKind::BarrierBroken {
                unit: UnitId(0x0100_0003)
            }
        ),
        with_battle_context(json!({"ev": "barrier_broken", "unit": 16777219}))
    );
    assert_eq!(
        json_of(
            battle_context(),
            EventKind::RocketIntercepted { unit: UnitId(9) }
        ),
        with_battle_context(json!({"ev": "rocket_intercepted", "unit": 9}))
    );
    assert_eq!(
        json_of(
            battle_context(),
            EventKind::InterceptionMissed { unit: UnitId(9) }
        ),
        with_battle_context(json!({"ev": "interception_missed", "unit": 9}))
    );
}

/// R6.19: ID 0 means "no unit", a killer that does not apply.
#[test]
fn a_death_with_no_killer_writes_null() {
    let json = json_of(
        battle_context(),
        EventKind::UnitDied {
            unit: UnitId(4),
            kind: UnitKind::Striker,
            killer: UnitId::NONE,
        },
    );
    assert_eq!(json["killer"], Value::Null);
}

#[test]
fn context_fields_appear_only_where_the_context_has_them() {
    let json = json_of(no_context(), EventKind::SessionHosted);
    for key in ["match", "round", "attempt", "tick", "t", "instance"] {
        assert!(json.get(key).is_none(), "{key} should be absent");
    }
    let json = json_of(
        match_context(),
        EventKind::PhaseStarted {
            phase: PhaseName::Ban,
        },
    );
    assert_eq!(json["match"], json!(MATCH_HEX));
    for key in ["round", "attempt", "tick"] {
        assert!(json.get(key).is_none(), "{key} should be absent");
    }
}

#[test]
fn every_event_writes_its_name_as_ev() {
    let events = [
        EventKind::SessionHosted,
        EventKind::JoinAttempt,
        EventKind::Surrender { player: Slot(0) },
        EventKind::BarrierBroken { unit: UnitId(1) },
    ];
    for kind in events {
        let name = kind.name();
        assert_eq!(json_of(battle_context(), kind)["ev"], json!(name));
    }
}

// ---------------------------------------------------------------------------
// Section 16.7 and 16.9: the second milestone's events and fields

/// Section 16.9: `pairings`, at the start of a round-robin build phase,
/// lists every board with its two slots and whether seat 1 is a copy.
#[test]
fn section_16_9_pairings_lists_every_board() {
    let event = EventKind::Pairings {
        boards: vec![
            PairingBoard {
                board: 1,
                seat0: Slot(2),
                seat1: Slot(5),
                copy: false,
            },
            PairingBoard {
                board: 2,
                seat0: Slot(0),
                seat1: Slot(7),
                copy: false,
            },
            PairingBoard {
                board: 3,
                seat0: Slot(1),
                seat1: Slot(3),
                copy: false,
            },
            PairingBoard {
                board: 4,
                seat0: Slot(6),
                seat1: Slot(3),
                copy: true,
            },
        ],
    };
    assert_eq!(event.name(), "pairings");
    assert_eq!(event.level(), protocol::EventLevel::Normal);
    assert_eq!(
        json_of(round_context(), event),
        with_round_context(json!({
            "ev": "pairings",
            "boards": [
                {"board": 1, "seat0": 2, "seat1": 5, "copy": false},
                {"board": 2, "seat0": 0, "seat1": 7, "copy": false},
                {"board": 3, "seat0": 1, "seat1": 3, "copy": false},
                {"board": 4, "seat0": 6, "seat1": 3, "copy": true},
            ],
        }))
    );
}

/// Section 16.9: in a round robin `battle_started`, `digest_sent`,
/// `mismatch` and `round_result` carry the board number 1 to 4.
#[test]
fn section_16_9_round_robin_events_carry_their_board() {
    for board in 1..=4 {
        let started = EventKind::BattleStarted {
            board,
            seed: 7,
            units: vec![],
            digest: digest(),
        };
        assert_eq!(json_of(round_context(), started)["board"], json!(board));
        let sent = EventKind::DigestSent {
            board,
            last: true,
            digest: digest(),
        };
        assert_eq!(json_of(battle_context(), sent)["board"], json!(board));
        let mismatch = EventKind::Mismatch {
            board,
            report: "mismatch-00010203-r3-a1.json".into(),
        };
        assert_eq!(json_of(battle_context(), mismatch)["board"], json!(board));
        let result = EventKind::RoundResult {
            board,
            outcome: RoundOutcome::Win,
            winner_team: Some(TeamId(4)),
            lp: vec![],
            status: AttemptStatus::Verified,
            points: None,
        };
        let json = json_of(round_context(), result);
        assert_eq!(json["board"], json!(board));
        assert_eq!(json["points"], Value::Null);
        // "`digest_received` and `battle_ended` gain `board` in the same
        // way".
        let received = EventKind::DigestReceived {
            board,
            player: Slot(1),
            last: false,
            digest: digest(),
            same: true,
        };
        assert_eq!(json_of(battle_context(), received)["board"], json!(board));
        let ended = EventKind::BattleEnded {
            board,
            survivors: vec![],
            digest: digest(),
        };
        assert_eq!(json_of(battle_context(), ended)["board"], json!(board));
    }
}

/// Section 16.9: in a free-for-all `round_result` lists every player's
/// points before and after the round; its `board` is 0.
#[test]
fn section_16_9_free_for_all_round_result_lists_points_per_player() {
    let event = EventKind::RoundResult {
        board: 0,
        outcome: RoundOutcome::Win,
        winner_team: Some(TeamId(2)),
        lp: vec![],
        status: AttemptStatus::Verified,
        points: Some(vec![
            PointsChange {
                player: Slot(0),
                before: 0,
                after: 0,
            },
            PointsChange {
                player: Slot(1),
                before: 1_200,
                after: 1_200,
            },
            PointsChange {
                player: Slot(2),
                before: 2_150,
                after: 3_040,
            },
            PointsChange {
                player: Slot(3),
                before: 900,
                after: 900,
            },
        ]),
    };
    assert_eq!(
        json_of(round_context(), event),
        with_round_context(json!({
            "ev": "round_result",
            "board": 0,
            "outcome": "win",
            "winner_team": 2,
            "lp": [],
            "status": "verified",
            "points": [
                {"player": 0, "before": 0, "after": 0},
                {"player": 1, "before": 1_200, "after": 1_200},
                {"player": 2, "before": 2_150, "after": 3_040},
                {"player": 3, "before": 900, "after": 900},
            ],
        }))
    );
}

/// Section 16.7: `match_ended` lists every player's place; players who
/// share a place share its number (R16.11).
#[test]
fn section_16_7_match_ended_lists_placings() {
    let placings = [(3, 1), (0, 2), (1, 2), (2, 4)]
        .into_iter()
        .map(|(player, place)| Placing {
            player: Slot(player),
            place,
        })
        .collect();
    let event = EventKind::MatchEnded {
        outcome: MatchOutcome::Won,
        winner_team: Some(TeamId(3)),
        reason: MatchEndReason::Lp,
        rounds: 9,
        placings,
    };
    assert_eq!(
        json_of(match_context(), event),
        json!({
            "ev": "match_ended",
            "match": MATCH_HEX,
            "outcome": "win",
            "winner_team": 3,
            "reason": "lp",
            "rounds": 9,
            "placings": [
                {"player": 3, "place": 1},
                {"player": 0, "place": 2},
                {"player": 1, "place": 2},
                {"player": 2, "place": 4},
            ],
        })
    );
}

//! An online match, headless (SPECS.md sections 7.1 to 7.3, 7.5, 7.6, 7.8 to
//! 7.11 and 13.8): hosting and joining, lobby messages, confirmation between
//! clients, late and gone players, surrender, leaving, rematch and chat; and
//! the two-client test (DV2).
//!
//! Sessions are driven through their public interface on the in-memory
//! transport, with a seeded random source and a fake clock (R5.2, R5.3).
//! Where a test needs something no session would say (R7.3, R7.19), or reads
//! what a session sends, the other end is a bare transport end. Expected
//! values come from the spec; where two clients must agree, they are
//! compared with each other, and no test depends on who wins a battle that
//! has units on both sides.
//!
//! The tests that need more than two seats (relaying to "every other
//! client", and the eight-client test of section 7.12) are inside the
//! crate, in `src/online/traffic/tests.rs`, because no command opens a
//! lobby on the test layout.

mod api {
    pub use session::*;
}
mod support;

use net::{ConnectionId, HostError, Transport};
use protocol::event::{ConnectionLostReason, EventKind, JoinFailure, PhaseName, PlanInvalidReason};
use protocol::hash::plan_commitment;
use protocol::invite::{encode_invite, parse_invite};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use protocol::message::{
    self as wire, BattleSpeed, GoneReason, LobbyState, MatchSettings, PhaseKind, RefuseReason,
    Seat, encode_message,
};
use protocol::plan::encode_round_plan;
use protocol::report::report_file_name;
use protocol::{CloseCode, Invite, MatchId, Message, MessageType, Nonce, PathKind, StateDigest};
use session::view::{
    Banner, Confirmation, ConnectionStatus, HostingState, JoinState, MatchEnd, OnlineView,
    PhaseView, Place, PlayMode, ResultClock, SyncLine,
};
use session::{
    Command, Refusal, Session, SessionConfig, StartBlocked, SurrenderBlocked, TransportInput,
    TransportRequest,
};
use sim::data::rule_constants;
use sim::{LayoutId, PlannedPack, RoundPlan, Slot, TeamId, UnitId, UnitKind};

use support::{
    FRAME_MS, LOSSY, PLAIN, SLOW, Seeded, Table, VERSION, Wire, config, empty_seat, first_phase,
    fixed_delay, in_zone, late_events, life_points, person_seat, run_alive, types,
};

/// Another game version than [`VERSION`], whatever the build's version is,
/// and within the 32 bytes a version may have (section 7.2, "Text").
const OTHER_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "-other");
const _: () = assert!(OTHER_VERSION.len() <= protocol::envelope::MAX_VERSION_BYTES);

// ---------------------------------------------------------------------------
// Helpers.
// ---------------------------------------------------------------------------

/// No delay at all.
const NONE: net::DelayModel = fixed_delay(0);

/// The Result screen's 10 s (Q325), in milliseconds.
const RESULT_MS: u64 = session::FLOW_CONSTANTS.result_screen_ms as u64;

/// The plain settings with draft/ban on.
const WITH_BANS: MatchSettings = MatchSettings {
    walls: 0,
    draft_ban: true,
    ..MatchSettings::online_start()
};

/// The lobby of a duel with `settings` and these two seats.
fn duel_lobby(settings: MatchSettings, seats: [Seat; 2]) -> LobbyState {
    LobbyState {
        layout: LayoutId::Duel as u8,
        settings,
        seats: seats.to_vec(),
    }
}

/// The lobby of a duel as it stands when "Player 2" has joined "Player 1".
fn joined_lobby(ready: bool) -> LobbyState {
    duel_lobby(
        PLAIN,
        [
            person_seat(0, "Player 1", 1, ready),
            person_seat(1, "Player 2", 2, ready),
        ],
    )
}

/// A match that ended because the player in `out` surrendered.
fn surrendered(out: u8, round: u32) -> MatchEnd {
    MatchEnd {
        outcome: MatchOutcome::Won,
        winner_team: Some(TeamId(1 - out)),
        reason: FileEndReason::Surrender,
        out_slot: Some(Slot(out)),
        out_reason: OutReason::None,
        round,
    }
}

/// A match that ended because the player in `out` forfeited for `reason`.
fn forfeited(out: u8, reason: OutReason, round: u32) -> MatchEnd {
    MatchEnd {
        outcome: MatchOutcome::Won,
        winner_team: Some(TeamId(1 - out)),
        reason: FileEndReason::Forfeit,
        out_slot: Some(Slot(out)),
        out_reason: reason,
        round,
    }
}

/// A lobby hosted by a session (client 0, "Player 1") that a bare client
/// has joined as "Player 2" in slot 1; its `Welcome` is already taken.
fn lobby_with_wire() -> (Table, Wire) {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.hello("Player 2");
    table.step(FRAME_MS);
    assert_eq!(
        wire.take(),
        vec![Message::Welcome(wire::Welcome {
            from: 0,
            your_slot: 1,
            lobby: joined_lobby(false),
        })]
    );
    (table, wire)
}

/// A match with `settings` between a session (the host, client 0) and a
/// bare client in slot 1, just started; `Start` and the first `Phase` are
/// already taken. Answers the match ID too.
fn match_with_wire(settings: MatchSettings) -> (Table, Wire, MatchId) {
    let (mut table, mut wire) = lobby_with_wire();
    if settings != PLAIN {
        table.ok(0, Command::SetMatchSettings(settings));
    }
    table.ok(0, Command::SetReady(true));
    wire.say(Message::SetReady(wire::SetReady {
        from: 1,
        ready: true,
    }));
    table.step(FRAME_MS);
    table.ok(0, Command::StartMatch);
    table.step(FRAME_MS);
    let heard = wire.take();
    let match_id = table.match_id(0);
    assert!(
        heard
            .iter()
            .any(|message| matches!(message, Message::Start(start) if start.match_id == match_id)),
        "{heard:?}"
    );
    (table, wire, match_id)
}

/// A bare host and a session (client 0) that has connected to it and said
/// `Hello` as "Player 2"; nothing was answered yet.
fn joiner_with_wire_host() -> (Table, Wire) {
    let mut table = Table::new(2);
    let (mut host, invite) = Wire::host(&table.network);
    let joiner = table.add();
    table.ok(
        joiner,
        Command::Join {
            invite,
            name: "Player 2".to_string(),
        },
    );
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(types(&host.take()), vec![MessageType::Hello]);
    (table, host)
}

/// A session (client 0) in the lobby of a bare host, in slot 1.
fn lobby_of_wire_host() -> (Table, Wire) {
    let (mut table, mut host) = joiner_with_wire_host();
    host.say(Message::Welcome(wire::Welcome {
        from: 0,
        your_slot: 1,
        lobby: joined_lobby(false),
    }));
    table.step(FRAME_MS);
    assert_eq!(table.lobby(0), Some((Slot(1), joined_lobby(false))));
    (table, host)
}

/// A session (client 0, slot 1) in Build 1 of a match that a bare host
/// started with this match ID.
fn match_of_wire_host() -> (Table, Wire, MatchId) {
    let (mut table, mut host) = lobby_of_wire_host();
    let match_id = MatchId([0x4D; 16]);
    host.say(Message::Start(wire::Start {
        from: 0,
        match_id,
        lobby: joined_lobby(true),
    }));
    host.say(phase(1, 0, PhaseKind::Build));
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    assert_eq!(table.match_id(0), match_id);
    (table, host, match_id)
}

/// The host's `Phase`.
fn phase(round: u32, attempt: u8, phase: PhaseKind) -> Message {
    Message::Phase(wire::Phase {
        from: 0,
        round,
        attempt,
        phase,
    })
}

/// A plan that buys nothing.
fn no_plan() -> RoundPlan {
    RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    }
}

/// R7.8 and R7.9 by hand: the `Commit` and the `Reveal` of `plan` for the
/// player in `slot`, in the build phase of `round`.
fn commit_and_reveal(
    match_id: &MatchId,
    round: u32,
    slot: u8,
    plan: &RoundPlan,
) -> (Message, Message) {
    let nonce = Nonce([slot.wrapping_add(0xA0); 32]);
    let bytes = encode_round_plan(plan);
    let commitment = plan_commitment(match_id, round, 0, PhaseKind::Build, slot, &nonce, &bytes);
    (
        Message::Commit(wire::Commit {
            from: slot,
            round,
            attempt: 0,
            phase: PhaseKind::Build,
            commitment,
        }),
        Message::Reveal(wire::Reveal {
            from: slot,
            round,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce,
            plan: bytes,
        }),
    )
}

/// A `Digest` of round 1, attempt 0.
fn digest(from: u8, tick: u32, last: bool, bytes: u8) -> Message {
    Message::Digest(wire::Digest {
        from,
        round: 1,
        attempt: 0,
        board: 0,
        tick,
        last,
        digest: StateDigest([bytes; 16]),
    })
}

/// The bare end in `slot` goes through the plan exchange of round 1 with
/// the session at the table, both buying nothing, so that the session's
/// battle has no units and is over after one tick. The session is client 0.
fn exchange_nothing(table: &mut Table, wire: &mut Wire, match_id: &MatchId, slot: u8) {
    let (commit, reveal) = commit_and_reveal(match_id, 1, slot, &no_plan());
    wire.say(commit);
    wire.say(reveal);
    table.ok(0, Command::LockIn);
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(table.battle_of(0), Some((1, 0)));
}

/// The bare end says back every `Digest` it heard as its own: the two
/// battles then agree, whatever the digests are.
fn echo_digests(wire: &mut Wire, slot: u8) {
    for message in wire.take() {
        if let Message::Digest(heard) = message {
            wire.say(Message::Digest(wire::Digest {
                from: slot,
                ..heard
            }));
        }
    }
}

/// The events of this kind's name that a client wrote.
fn events_named<'a>(table: &'a Table, client: usize, name: &str) -> Vec<&'a EventKind> {
    table.clients[client]
        .events
        .iter()
        .map(|event| &event.kind)
        .filter(|kind| kind.name() == name)
        .collect()
}

/// Both clients of a duel buy one Sniper far from the other's and lock in:
/// a battle that lasts well over 300 ticks, because the two must walk into
/// range first (section 12.1: range 500, speed 45). The two stand in
/// opposite corners of the arena: each zone's own corners are read from the
/// layout data.
fn long_battle(seed: u64, delay: net::DelayModel) -> Table {
    let mut table = Table::duel(seed, delay, PLAIN);
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.buy_far(1, UnitKind::Sniper, 100, 100);
    table.lock_in_all();
    assert_eq!(table.phase(0), Some(PhaseName::Battle));
    assert_eq!(table.phase(1), Some(PhaseName::Battle));
    table
}

/// Client 0 of a duel buys one Sniper and client 1 nothing, and both lock
/// in: a battle that is over after one tick (R8.15), which player 0 wins.
/// Both are stepped to a Result screen whose status is final.
fn quick_round(table: &mut Table) {
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.lock_in_all();
    table.until_results_final(10_000);
}

// ---------------------------------------------------------------------------
// Hosting (section 7.3).
// ---------------------------------------------------------------------------

/// "Main menu, Host match: the client starts a session, opens the lobby with
/// the host in seat 0, shows the invite ... One action." R7.5: without a
/// relay address the invite is 55 characters.
#[test]
fn section_7_3_hosting_opens_the_lobby_with_the_host_in_seat_0_and_shows_the_invite() {
    let mut table = Table::new(1);
    let host = table.add();
    table.online(host, |online| assert_eq!(*online, OnlineView::default()));

    table.ok(
        host,
        Command::Host {
            name: "Player 1".to_string(),
        },
    );
    assert!(table.at_menu(host));
    table.online(host, |online| {
        assert_eq!(online.hosting, HostingState::Starting);
    });
    table.step(FRAME_MS);
    assert_eq!(
        table.clients[host].requests,
        vec![TransportRequest::StartHosting]
    );
    table.step(FRAME_MS);

    match table.clients[host].session.view().place {
        Place::Lobby(view) => {
            assert_eq!(view.mode, PlayMode::Online);
            assert_eq!(view.local_slot, Slot(0));
            assert_eq!(
                *view.lobby,
                duel_lobby(PLAIN, [person_seat(0, "Player 1", 1, false), empty_seat(1)])
            );
            assert_eq!(view.start, Err(StartBlocked::SeatsNotFilled));
        }
        other => panic!("no lobby: {other:?}"),
    }
    let invite = table.online(host, |online| {
        assert_eq!(online.hosting, HostingState::Idle);
        assert!(online.chat.is_some(), "chat works in the lobby (NE7)");
        online.invite.expect("the invite").to_string()
    });
    assert!(invite.starts_with("MG1"));
    assert_eq!(invite.len(), 55);
    // It is the invite of the host's own transport: hosting again returns
    // the same one.
    let own = table.clients[host]
        .transport
        .as_mut()
        .expect("a transport")
        .start_hosting()
        .expect("hosting in memory");
    assert_eq!(parse_invite(&invite), Ok(own));
    assert!(table.clients[host].wrote(&EventKind::SessionHosted));
}

/// "If the session cannot start, the main menu shows 'Could not start a
/// session. Check your connection.' with Retry."
#[test]
fn section_7_3_hosting_that_cannot_start_shows_the_failure_with_retry() {
    let mut session = Session::new(config(), Box::new(Seeded(1)));
    session.update(0, Vec::new());
    let host = Command::Host {
        name: "Player 1".to_string(),
    };
    assert_eq!(session.command(host.clone()), Ok(()));
    let output = session.update(16, Vec::new());
    assert_eq!(output.transport, vec![TransportRequest::StartHosting]);
    session.update(
        32,
        vec![TransportInput::HostingStarted(Err(HostError::Unavailable))],
    );
    assert_eq!(session.view().place, Place::Menu);
    assert_eq!(session.view().online.hosting, HostingState::Failed);
    assert_eq!(session.view().online.invite, None);

    // Retry.
    assert_eq!(session.command(host), Ok(()));
    assert_eq!(session.view().online.hosting, HostingState::Starting);
    let output = session.update(48, Vec::new());
    assert_eq!(output.transport, vec![TransportRequest::StartHosting]);
}

/// Hosting and joining are commands of the main menu.
#[test]
fn hosting_and_joining_are_refused_outside_the_main_menu() {
    let mut table = Table::duel_lobby(1, NONE);
    let host = Command::Host {
        name: "Player 1".to_string(),
    };
    let join = Command::Join {
        invite: table.online(0, |online| online.invite.expect("the invite").to_string()),
        name: "Player 2".to_string(),
    };
    for client in 0..2 {
        assert_eq!(table.refused(client, host.clone()), Refusal::NotNow);
        assert_eq!(table.refused(client, join.clone()), Refusal::NotNow);
        assert_eq!(
            table.refused(
                client,
                Command::PlayAgainstAi {
                    name: "Player 1".to_string()
                }
            ),
            Refusal::NotNow
        );
    }
}

// ---------------------------------------------------------------------------
// Joining (section 7.3, R7.5, R7.6).
// ---------------------------------------------------------------------------

/// "The client connects, sends Hello, and on Welcome opens the lobby."
/// R7.17: of personal information the messages carry the display name and
/// nothing else. R7.5: white space and case in a pasted invite do not
/// matter.
#[test]
fn section_7_3_joining_sends_hello_and_opens_the_lobby_on_welcome() {
    let mut table = Table::new(1);
    let (mut host, invite) = Wire::host(&table.network);
    let joiner = table.add();
    let pasted = format!(" {} \n{}\t", invite[..20].to_uppercase(), &invite[20..]);
    table.ok(
        joiner,
        Command::Join {
            invite: pasted,
            name: "Player 2".to_string(),
        },
    );
    table.online(joiner, |online| {
        assert_eq!(online.joining, JoinState::Connecting);
    });
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(
        host.take_all(),
        vec![Message::Hello(wire::Hello {
            from: 255,
            game_version: VERSION.to_string(),
            name: "Player 2".to_string(),
            shares: false,
        })]
    );
    assert!(table.at_menu(joiner));
    table.online(joiner, |online| {
        assert_eq!(online.joining, JoinState::Connecting);
    });

    host.say(Message::Welcome(wire::Welcome {
        from: 0,
        your_slot: 1,
        lobby: joined_lobby(false),
    }));
    table.step(FRAME_MS);
    assert_eq!(table.lobby(joiner), Some((Slot(1), joined_lobby(false))));
    table.online(joiner, |online| {
        assert_eq!(online.joining, JoinState::Idle);
        assert_eq!(online.invite, None, "the invite is the host's to show");
        assert!(online.chat.is_some());
    });
    let names = table.clients[joiner].event_names();
    assert_eq!(names.first(), Some(&"join_attempt"));
    assert!(names.contains(&"connection_opened"), "{names:?}");
    assert!(!names.contains(&"join_failed"), "{names:?}");
}

/// The name a joiner sends: "the sender applies the limits" (section 7.2):
/// trimmed, control characters removed, at most 24 characters.
#[test]
fn section_7_2_the_joiner_sends_its_name_within_the_limits() {
    let mut table = Table::new(1);
    let (mut host, invite) = Wire::host(&table.network);
    let joiner = table.add();
    table.ok(
        joiner,
        Command::Join {
            invite,
            name: format!("  \u{7}{}\t ", "N".repeat(30)),
        },
    );
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(
        host.take_all(),
        vec![Message::Hello(wire::Hello {
            from: 255,
            game_version: VERSION.to_string(),
            name: "N".repeat(24),
            shares: false,
        })]
    );
}

/// R7.6: "otherwise Welcome with the lowest empty slot and the lowest free
/// colour entry". "The name is trimmed and stripped of control characters".
#[test]
fn r7_6_welcome_gives_the_lowest_empty_slot_and_the_lowest_free_colour() {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    // The host takes entry 2, so entry 1 is the lowest free one.
    table.ok(host, Command::SetColour(2));
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.hello(" \u{7}Player 2\t ");
    table.step(FRAME_MS);

    let lobby = duel_lobby(
        PLAIN,
        [
            person_seat(0, "Player 1", 2, false),
            person_seat(1, "Player 2", 1, false),
        ],
    );
    assert_eq!(
        wire.take(),
        vec![Message::Welcome(wire::Welcome {
            from: 0,
            your_slot: 1,
            lobby: lobby.clone(),
        })]
    );
    assert_eq!(table.lobby(host), Some((Slot(0), lobby)));
    table.online(host, |online| {
        assert_eq!(
            online.connections,
            vec![ConnectionStatus {
                slot: Slot(1),
                path: PathKind::Direct,
                round_trip_ms: None,
            }]
        );
    });
}

/// R7.6: "an empty name becomes 'Player' and the slot number plus 1".
#[test]
fn r7_6_an_empty_name_becomes_player_and_the_slot_number_plus_1() {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.hello(" \u{0} ");
    table.step(FRAME_MS);
    let (_, lobby) = table.lobby(host).expect("the lobby");
    assert_eq!(lobby.seats[1], person_seat(1, "Player 2", 2, false));
}

/// R7.6: "Refuse 1 if game_version differs from its own ... After a Refuse
/// the host closes the connection (code 0)."
#[test]
fn r7_6_refuse_1_when_the_game_version_differs() {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.say(Message::Hello(wire::Hello {
        from: 255,
        game_version: OTHER_VERSION.to_string(),
        name: "Player 2".to_string(),
        shares: false,
    }));
    table.step(FRAME_MS);
    assert_eq!(
        wire.take(),
        vec![Message::Refuse(wire::Refuse {
            from: 0,
            reason: RefuseReason::VersionDiffers,
            host_version: VERSION.to_string(),
        })]
    );
    assert_eq!(wire.closed_with(), Some(0));
    let (_, lobby) = table.lobby(host).expect("the lobby");
    assert_eq!(lobby.seats[1], empty_seat(1));
}

/// Section 7.3, failures: "Refuse 1 ...: 'The host is on version X and you
/// are on version Y.' Join panel".
#[test]
fn section_7_3_a_joiner_on_another_game_version_is_shown_the_hosts_version() {
    let mut table = Table::new(1);
    let host = table.add();
    let joiner = table.add_with(SessionConfig {
        game_version: OTHER_VERSION.to_string(),
        corrupt_tick: None,
    });
    let invite = table.host(host, "Player 1");
    table.ok(
        joiner,
        Command::Join {
            invite,
            name: "Player 2".to_string(),
        },
    );
    table.run(FRAME_MS, 5 * FRAME_MS);
    assert!(table.at_menu(joiner));
    table.online(joiner, |online| {
        assert_eq!(
            online.joining,
            JoinState::Failed {
                failure: JoinFailure::Version,
                host_version: Some(VERSION),
            }
        );
        assert_eq!(online.notice, None);
    });
    assert!(table.clients[joiner].wrote(&EventKind::JoinFailed {
        reason: JoinFailure::Version
    }));
}

/// R7.6: "Refuse 2 if no seat is empty": "That match is full."
#[test]
fn r7_6_refuse_2_when_no_seat_is_empty() {
    let mut table = Table::duel_lobby(1, NONE);
    let invite = table.online(0, |online| online.invite.expect("the invite").to_string());
    let third = table.add();
    table.ok(
        third,
        Command::Join {
            invite: invite.clone(),
            name: "Player 3".to_string(),
        },
    );
    table.run(FRAME_MS, 5 * FRAME_MS);
    assert!(table.at_menu(third));
    table.online(third, |online| {
        assert!(matches!(
            online.joining,
            JoinState::Failed {
                failure: JoinFailure::Full,
                ..
            }
        ));
    });
    assert_eq!(table.lobby(0), Some((Slot(0), joined_lobby(false))));

    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.hello("Player 3");
    table.step(FRAME_MS);
    assert_eq!(
        wire.take(),
        vec![Message::Refuse(wire::Refuse {
            from: 0,
            reason: RefuseReason::MatchFull,
            host_version: VERSION.to_string(),
        })]
    );
    assert_eq!(wire.closed_with(), Some(0));
}

/// R7.6: "Refuse 3 from Start until the players are back in the lobby (Game
/// over included)": "That match has already started."
#[test]
fn r7_6_refuse_3_from_start_until_the_players_are_back_in_the_lobby() {
    let mut table = Table::duel_lobby(1, NONE);
    let invite = table.online(0, |online| online.invite.expect("the invite").to_string());
    table.start();
    let refused_as_started = |table: &mut Table| {
        let mut wire = Wire::joiner(&table.network, &invite);
        table.step(FRAME_MS);
        wire.hello("Player 3");
        table.step(FRAME_MS);
        assert_eq!(
            wire.take(),
            vec![Message::Refuse(wire::Refuse {
                from: 0,
                reason: RefuseReason::AlreadyStarted,
                host_version: VERSION.to_string(),
            })]
        );
        assert_eq!(wire.closed_with(), Some(0));
    };
    refused_as_started(&mut table);
    table.ok(0, Command::Surrender);
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert!(table.end(0).is_some());
    refused_as_started(&mut table);

    let third = table.add();
    table.ok(
        third,
        Command::Join {
            invite: invite.clone(),
            name: "Player 3".to_string(),
        },
    );
    table.run(FRAME_MS, 5 * FRAME_MS);
    table.online(third, |online| {
        assert!(matches!(
            online.joining,
            JoinState::Failed {
                failure: JoinFailure::Started,
                ..
            }
        ));
    });
}

/// R7.6: "A connection that has not sent Hello within 10 s is closed."
#[test]
fn r7_6_a_connection_that_has_not_sent_hello_within_10_s_is_closed() {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    let mut wire = Wire::joiner(&table.network, &invite);
    table.run(100, 9_800);
    wire.poll();
    assert_eq!(wire.closed, None);
    table.run(100, 500);
    assert_eq!(wire.closed_with(), Some(0));
    assert!(table.lobby(host).is_some());
}

/// Section 7.3, failures: "The text is not a valid invite: 'That code is not
/// valid.' Join panel".
#[test]
fn section_7_3_a_text_that_is_not_an_invite_fails_on_the_join_panel() {
    let mut table = Table::new(1);
    let joiner = table.add();
    table.ok(
        joiner,
        Command::Join {
            invite: "not an invite".to_string(),
            name: "Player 2".to_string(),
        },
    );
    table.step(FRAME_MS);
    assert!(table.at_menu(joiner));
    table.online(joiner, |online| {
        assert_eq!(
            online.joining,
            JoinState::Failed {
                failure: JoinFailure::InvalidInvite,
                host_version: None,
            }
        );
    });
    assert!(table.clients[joiner].requests.is_empty());
    assert_eq!(
        table.clients[joiner].event_names(),
        vec!["join_attempt", "join_failed"]
    );
    assert!(table.clients[joiner].wrote(&EventKind::JoinFailed {
        reason: JoinFailure::InvalidInvite
    }));
}

/// Section 7.3, failures: "No connection ...: 'Could not reach the host.'
/// Join panel; Connect reads 'Retry'".
#[test]
fn section_7_3_an_invite_nobody_hosts_fails_as_unreachable_and_can_be_retried() {
    let mut table = Table::new(1);
    let joiner = table.add();
    let join = Command::Join {
        invite: encode_invite(&Invite {
            endpoint_id: [7; 32],
            relay: None,
        }),
        name: "Player 2".to_string(),
    };
    table.ok(joiner, join.clone());
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert!(table.at_menu(joiner));
    table.online(joiner, |online| {
        assert_eq!(
            online.joining,
            JoinState::Failed {
                failure: JoinFailure::Unreachable,
                host_version: None,
            }
        );
    });
    assert!(table.clients[joiner].wrote(&EventKind::JoinFailed {
        reason: JoinFailure::Unreachable
    }));

    table.ok(joiner, join);
    table.online(joiner, |online| {
        assert_eq!(online.joining, JoinState::Connecting);
    });
}

/// Section 7.3, failures: "no Welcome within 20 s: 'Could not reach the
/// host.'"
#[test]
fn section_7_3_no_welcome_within_20_s_fails_as_unreachable() {
    let (mut table, mut host) = joiner_with_wire_host();
    // The attempt began three frames ago.
    table.run(100, 19_800);
    table.online(0, |online| {
        assert_eq!(online.joining, JoinState::Connecting);
    });
    table.run(100, 400);
    assert!(table.at_menu(0));
    table.online(0, |online| {
        assert_eq!(
            online.joining,
            JoinState::Failed {
                failure: JoinFailure::Unreachable,
                host_version: None,
            }
        );
    });
    assert_eq!(host.closed_with(), Some(0));
}

/// Section 10.2, Join panel, Cancel: "cancels a connection attempt".
#[test]
fn section_7_3_cancel_ends_a_connection_attempt() {
    let (mut table, mut host) = joiner_with_wire_host();
    table.ok(0, Command::CancelJoin);
    table.online(0, |online| assert_eq!(online.joining, JoinState::Idle));
    table.step(FRAME_MS);
    assert_eq!(host.closed_with(), Some(0));
    // A Welcome that was already on its way opens nothing.
    host.say(Message::Welcome(wire::Welcome {
        from: 0,
        your_slot: 1,
        lobby: joined_lobby(false),
    }));
    table.step(FRAME_MS);
    assert!(table.at_menu(0));
}

/// Section 7.3, failures: "Refuse 4 ...: 'The host closed the lobby.' Main
/// menu". Section 10.2: the next key press or click clears the line.
#[test]
fn section_7_3_refuse_4_leads_to_the_main_menu_with_the_host_closed_the_lobby() {
    let (mut table, mut host) = joiner_with_wire_host();
    host.say(Message::Refuse(wire::Refuse {
        from: 0,
        reason: RefuseReason::LobbyClosed,
        host_version: VERSION.to_string(),
    }));
    table.step(FRAME_MS);
    assert!(table.at_menu(0));
    table.online(0, |online| {
        assert_eq!(online.joining, JoinState::Idle);
        assert_eq!(online.notice, Some(JoinFailure::Closed));
    });
    assert!(table.clients[0].wrote(&EventKind::JoinFailed {
        reason: JoinFailure::Closed
    }));
    table.ok(0, Command::DismissNotice);
    table.online(0, |online| assert_eq!(online.notice, None));
}

/// Section 7.3, "A different protocol version": "A host whose first message
/// from a joiner has another protocol version in its envelope answers with
/// Refuse 1 and closes with code 2."
#[test]
fn section_7_3_the_host_refuses_another_protocol_version_and_closes_with_code_2() {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    let mut hello = encode_message(&Message::Hello(wire::Hello {
        from: 255,
        game_version: VERSION.to_string(),
        name: "Player 2".to_string(),
        shares: false,
    }));
    // R7.2: the protocol version is the `u16` after the four magic bytes;
    // version 1 is the first milestone's (section 16.5).
    hello[4] = 1;
    wire.say_bytes(&hello);
    table.step(FRAME_MS);
    assert_eq!(
        wire.take(),
        vec![Message::Refuse(wire::Refuse {
            from: 0,
            reason: RefuseReason::VersionDiffers,
            host_version: VERSION.to_string(),
        })]
    );
    assert_eq!(wire.closed_with(), Some(2));
    let (_, lobby) = table.lobby(host).expect("the lobby");
    assert_eq!(lobby.seats[1], empty_seat(1));
}

/// Section 7.3, "A different protocol version": "A joiner that receives a
/// message with another protocol version reads it as a Refuse if its type is
/// 3 (that layout never changes) and closes with code 2 otherwise. In both
/// cases, and when it sees the connection closed with code 2, it shows the
/// version message ..., with 'another version' in place of X when it has no
/// host_version."
#[test]
fn section_7_3_a_joiner_shows_the_version_message_for_another_protocol_version() {
    let version_failure = |table: &Table, host_version: Option<&str>| {
        assert!(table.at_menu(0));
        table.online(0, |online| {
            assert_eq!(
                online.joining,
                JoinState::Failed {
                    failure: JoinFailure::Version,
                    host_version,
                }
            );
        });
    };

    // A Refuse of another protocol version.
    let (mut table, mut host) = joiner_with_wire_host();
    let mut refuse = encode_message(&Message::Refuse(wire::Refuse {
        from: 0,
        reason: RefuseReason::MatchFull,
        host_version: OTHER_VERSION.to_string(),
    }));
    refuse[4] = 1;
    host.say_bytes(&refuse);
    table.step(FRAME_MS);
    version_failure(&table, Some(OTHER_VERSION));

    // Any other message of another protocol version.
    let (mut table, mut host) = joiner_with_wire_host();
    let mut welcome = encode_message(&Message::Welcome(wire::Welcome {
        from: 0,
        your_slot: 1,
        lobby: joined_lobby(false),
    }));
    welcome[4] = 1;
    host.say_bytes(&welcome);
    table.step(FRAME_MS);
    version_failure(&table, None);
    assert_eq!(host.closed_with(), Some(2));

    // The connection closed with code 2.
    let (mut table, mut host) = joiner_with_wire_host();
    host.close(CloseCode::Version);
    table.step(FRAME_MS);
    version_failure(&table, None);
}

// ---------------------------------------------------------------------------
// The lobby (section 7.3).
// ---------------------------------------------------------------------------

/// "The host's client owns the lobby: it applies SetColour (only an entry no
/// other seat holds) and SetReady, and sends Lobby after every change,
/// including its own edits of the match settings. Changing a setting clears
/// every ready."
#[test]
fn section_7_3_the_host_applies_colour_and_ready_and_sends_lobby_after_every_change() {
    let (mut table, mut wire) = lobby_with_wire();
    let mut lobby = joined_lobby(false);
    let said = |lobby: &LobbyState| {
        vec![Message::Lobby(wire::Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    };

    wire.say(Message::SetColour(wire::SetColour { from: 1, colour: 4 }));
    table.step(FRAME_MS);
    lobby.seats[1].colour = 4;
    assert_eq!(wire.take(), said(&lobby));
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));

    // R7.19: "SetColour for an entry another seat holds" is ignored.
    wire.say(Message::SetColour(wire::SetColour { from: 1, colour: 1 }));
    table.step(FRAME_MS);
    assert_eq!(wire.take(), Vec::new());
    assert_eq!(wire.closed, None);

    wire.say(Message::SetReady(wire::SetReady {
        from: 1,
        ready: true,
    }));
    table.step(FRAME_MS);
    lobby.seats[1].ready = true;
    assert_eq!(wire.take(), said(&lobby));

    table.ok(0, Command::SetColour(7));
    table.step(FRAME_MS);
    lobby.seats[0].colour = 7;
    assert_eq!(wire.take(), said(&lobby));

    table.ok(0, Command::SetMatchSettings(WITH_BANS));
    table.step(FRAME_MS);
    lobby.settings = WITH_BANS;
    lobby.seats[1].ready = false;
    assert_eq!(wire.take(), said(&lobby));
    assert_eq!(table.lobby(0), Some((Slot(0), lobby)));
}

/// The same between two sessions: a joiner's colour and ready go to the
/// host and take effect when its `Lobby` comes back.
#[test]
fn section_7_3_a_joiners_colour_and_ready_show_on_both_clients() {
    let mut table = Table::duel_lobby(1, fixed_delay(50));
    table.ok(1, Command::SetColour(5));
    table.ok(1, Command::SetReady(true));
    assert_eq!(table.lobby(1), Some((Slot(1), joined_lobby(false))));
    table.run(FRAME_MS, 200);
    let mut lobby = joined_lobby(false);
    lobby.seats[1].colour = 5;
    lobby.seats[1].ready = true;
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));
    assert_eq!(table.lobby(1), Some((Slot(1), lobby.clone())));
    // Section 10.3: an entry another seat holds is refused.
    assert_eq!(
        table.refused(1, Command::SetColour(1)),
        Refusal::ColourTaken
    );
    assert_eq!(
        table.refused(0, Command::SetColour(5)),
        Refusal::ColourTaken
    );

    table.ok(0, Command::SetReady(true));
    table.ok(0, Command::SetMatchSettings(WITH_BANS));
    table.run(FRAME_MS, 200);
    lobby.settings = WITH_BANS;
    lobby.seats[1].ready = false;
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));
    assert_eq!(table.lobby(1), Some((Slot(1), lobby)));
    // The match settings are the host's to edit.
    assert_eq!(
        table.refused(1, Command::SetMatchSettings(PLAIN)),
        Refusal::NotNow
    );
}

/// Section 7.3 (A190): the host gives a seat the name of its `SetName`,
/// cleaned as the name of a `Hello` is, and says the lobby; nobody's ready
/// changes; the host changes its own name the same way, with no message.
#[test]
fn section_7_3_the_host_applies_set_name_and_keeps_every_ready() {
    let (mut table, mut wire) = lobby_with_wire();
    let mut lobby = joined_lobby(false);
    let said = |lobby: &LobbyState| {
        vec![Message::Lobby(wire::Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    };
    let set_name = |name: &str| {
        Message::SetName(wire::SetName {
            from: 1,
            name: name.to_string(),
        })
    };
    wire.say(Message::SetReady(wire::SetReady {
        from: 1,
        ready: true,
    }));
    table.step(FRAME_MS);
    lobby.seats[1].ready = true;
    assert_eq!(wire.take(), said(&lobby));

    wire.say(set_name("  Wren\u{7} "));
    table.step(FRAME_MS);
    lobby.seats[1].name = "Wren".to_string();
    assert_eq!(wire.take(), said(&lobby));
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));

    // The name the seat holds already changes nothing.
    wire.say(set_name("Wren"));
    table.step(FRAME_MS);
    assert_eq!(wire.take(), Vec::new());

    // "An empty one becomes "Player" and the slot number plus 1."
    wire.say(set_name("   "));
    table.step(FRAME_MS);
    lobby.seats[1].name = "Player 2".to_string();
    assert_eq!(wire.take(), said(&lobby));

    // Two seats may hold the same name.
    wire.say(set_name("Player 1"));
    table.step(FRAME_MS);
    lobby.seats[1].name = "Player 1".to_string();
    assert_eq!(wire.take(), said(&lobby));

    table.ok(0, Command::SetName(" Kestrel ".to_string()));
    table.step(FRAME_MS);
    lobby.seats[0].name = "Kestrel".to_string();
    assert_eq!(wire.take(), said(&lobby));
    assert_eq!(table.lobby(0), Some((Slot(0), lobby)));
    assert_eq!(wire.closed, None);
}

/// The same between two sessions: a joiner's name goes to the host as
/// `SetName`, within the limits, and shows on both clients when the host's
/// `Lobby` comes back.
#[test]
fn section_7_3_a_joiners_new_name_shows_on_both_clients() {
    let mut table = Table::duel_lobby(1, fixed_delay(50));
    table.ok(1, Command::SetReady(true));
    table.ok(1, Command::SetName(format!(" Wren\n{} ", "x".repeat(40))));
    assert_eq!(table.lobby(1), Some((Slot(1), joined_lobby(false))));
    table.run(FRAME_MS, 200);
    let mut lobby = joined_lobby(false);
    lobby.seats[1].ready = true;
    lobby.seats[1].name = format!("Wren{}", "x".repeat(20));
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));
    assert_eq!(table.lobby(1), Some((Slot(1), lobby)));
}

/// "Start is possible when every seat of the layout is filled and ready,
/// the host's own included."
#[test]
fn section_7_3_start_needs_every_seat_filled_and_ready() {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    table.ok(host, Command::SetReady(true));
    assert_eq!(
        table.refused(host, Command::StartMatch),
        Refusal::Start(StartBlocked::SeatsNotFilled)
    );
    let joiner = table.add();
    table.join(joiner, &invite, "Player 2");
    assert_eq!(
        table.refused(host, Command::StartMatch),
        Refusal::Start(StartBlocked::NotAllReady)
    );
    // Start is the host's.
    assert_eq!(table.refused(joiner, Command::StartMatch), Refusal::NotNow);
    table.ok(joiner, Command::SetReady(true));
    table.run(FRAME_MS, 3 * FRAME_MS);
    table.ok(host, Command::StartMatch);
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(table.phase(host), Some(PhaseName::Build));
    assert_eq!(table.phase(joiner), Some(PhaseName::Build));
    assert_eq!(table.match_id(host), table.match_id(joiner));
    for client in [host, joiner] {
        table.in_match(client, |view| {
            assert_eq!(view.mode, PlayMode::Online);
            assert_eq!(view.local_slot, Slot(client as u8));
            // "Every player's battle speed is 1 at Start."
            assert!(
                view.players
                    .iter()
                    .all(|player| player.speed == BattleSpeed::X1)
            );
        });
    }
}

/// "Start carries a fresh match_id of 16 random bytes and is followed at
/// once by the first Phase: (0, 0, ban) with draft/ban on, otherwise (1, 0,
/// build)."
#[test]
fn section_7_3_start_carries_the_match_id_and_is_followed_by_the_first_phase() {
    for (settings, first) in [
        (PLAIN, (1, 0, PhaseKind::Build)),
        (WITH_BANS, (0, 0, PhaseKind::Ban)),
    ] {
        let (mut table, mut wire) = lobby_with_wire();
        if settings != PLAIN {
            table.ok(0, Command::SetMatchSettings(settings));
        }
        table.ok(0, Command::SetReady(true));
        wire.say(Message::SetReady(wire::SetReady {
            from: 1,
            ready: true,
        }));
        table.step(FRAME_MS);
        wire.take();
        table.ok(0, Command::StartMatch);
        table.step(FRAME_MS);

        let match_id = table.match_id(0);
        assert_ne!(match_id, MatchId([0; 16]));
        let mut lobby = joined_lobby(true);
        lobby.settings = settings;
        assert_eq!(
            wire.take(),
            vec![
                Message::Start(wire::Start {
                    from: 0,
                    match_id,
                    lobby,
                }),
                phase(first.0, first.1, first.2),
            ]
        );
    }
}

/// "A client that leaves the lobby sends Leave and closes; the host empties
/// the seat and sends Lobby."
#[test]
fn section_7_3_a_joiner_that_leaves_the_lobby_sends_leave_and_closes() {
    let (mut table, mut host) = lobby_of_wire_host();
    table.ok(0, Command::Leave);
    assert!(table.at_menu(0));
    table.step(FRAME_MS);
    assert_eq!(host.take(), vec![Message::Leave(wire::Leave { from: 1 })]);
    assert_eq!(host.closed_with(), Some(0));
    table.online(0, |online| assert_eq!(*online, OnlineView::default()));
}

/// The host's side of the same, and section 7.6: "in the lobby the new Lobby
/// message says it and no Gone is sent".
#[test]
fn section_7_3_the_host_empties_the_seat_of_a_joiner_that_left() {
    let mut table = Table::duel_lobby(1, NONE);
    table.ok(1, Command::Leave);
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert!(table.at_menu(1));
    assert_eq!(
        table.lobby(0),
        Some((
            Slot(0),
            duel_lobby(PLAIN, [person_seat(0, "Player 1", 1, false), empty_seat(1)])
        ))
    );
    assert!(
        !table.clients[0]
            .sent
            .iter()
            .any(|message| matches!(message, Message::Gone(_)))
    );
    table.online(0, |online| assert!(online.connections.is_empty()));

    // The seat can be taken again.
    let invite = table.online(0, |online| online.invite.expect("the invite").to_string());
    table.join(1, &invite, "Player 2");
    assert_eq!(table.lobby(0), Some((Slot(0), joined_lobby(false))));
}

/// "A host that leaves, in the lobby or in a match, first sends Gone naming
/// its own slot with reason 1 to every client, then closes."
#[test]
fn section_7_3_a_host_that_leaves_the_lobby_says_gone_and_closes() {
    let (mut table, mut wire) = lobby_with_wire();
    table.ok(0, Command::Leave);
    assert!(table.at_menu(0));
    table.step(FRAME_MS);
    assert_eq!(
        wire.take(),
        vec![Message::Gone(wire::Gone {
            from: 0,
            slot: 0,
            reason: GoneReason::Left,
        })]
    );
    assert_eq!(wire.closed_with(), Some(0));
    table.online(0, |online| assert_eq!(*online, OnlineView::default()));
}

/// Section 7.3, failures: "Gone naming the host with reason 1 while in the
/// lobby: 'The host closed the lobby.' Main menu".
#[test]
fn section_7_3_a_joiner_whose_host_left_the_lobby_returns_to_the_main_menu() {
    let mut table = Table::duel_lobby(1, NONE);
    table.ok(0, Command::Leave);
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert!(table.at_menu(1));
    table.online(1, |online| {
        assert_eq!(online.notice, Some(JoinFailure::Closed));
        assert_eq!(online.joining, JoinState::Idle);
        assert_eq!(online.chat, None);
    });
    table.ok(1, Command::DismissNotice);
    table.online(1, |online| assert_eq!(*online, OnlineView::default()));
}

/// Section 7.3, failures: "The connection closes in the lobby without such a
/// message: 'Connection lost.' Main menu".
#[test]
fn section_7_3_a_connection_that_closes_in_the_lobby_shows_connection_lost() {
    let mut table = Table::duel_lobby(1, NONE);
    table.unplug(0);
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert!(table.at_menu(1));
    table.online(1, |online| {
        assert_eq!(online.notice, Some(JoinFailure::Lost));
    });
    assert!(table.clients[1].wrote(&EventKind::JoinFailed {
        reason: JoinFailure::Lost
    }));
}

/// Section 7.6: "A player is also gone, at once, when their connection
/// closes ...; in the lobby, the seat is emptied".
#[test]
fn section_7_6_a_closed_connection_in_the_lobby_empties_the_seat() {
    let mut table = Table::duel_lobby(1, NONE);
    table.unplug(1);
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(
        table.lobby(0),
        Some((
            Slot(0),
            duel_lobby(PLAIN, [person_seat(0, "Player 1", 1, false), empty_seat(1)])
        ))
    );
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(1)),
        reason: ConnectionLostReason::Closed,
    }));
}

/// Section 7.6: "Outside a match (in the lobby and on Game over) there is no
/// allowance: a connection on which nothing has arrived for 30 s is closed,
/// and counts as a lost connection."
#[test]
fn section_7_6_silence_of_30_s_in_the_lobby_closes_the_connection() {
    let mut table = Table::duel_lobby(1, NONE);
    table.run(FRAME_MS, 2 * FRAME_MS);
    table.clients[1].frozen = true;
    // The joiner's last keep-alive was at most 2 s ago.
    table.run(500, 27_500);
    assert_eq!(table.lobby(0), Some((Slot(0), joined_lobby(false))));
    table.run(500, 3_000);
    let (_, lobby) = table.lobby(0).expect("the lobby");
    assert_eq!(lobby.seats[1], empty_seat(1));
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(1)),
        reason: ConnectionLostReason::Silent,
    }));

    // The same for a joiner whose host went silent.
    let mut table = Table::duel_lobby(1, NONE);
    table.run(FRAME_MS, 2 * FRAME_MS);
    table.clients[0].frozen = true;
    table.run(500, 27_500);
    assert!(table.lobby(1).is_some());
    table.run(500, 3_000);
    assert!(table.at_menu(1));
    table.online(1, |online| {
        assert_eq!(online.notice, Some(JoinFailure::Lost));
    });
}

/// Section 7.6: "From Welcome on, each side of a connection sends Ping every
/// 2 s, with n counting up from 0; the other answers Pong with the same n."
#[test]
fn section_7_6_keep_alive_pings_every_2_s_and_answers_with_pong() {
    let (mut table, mut wire) = lobby_with_wire();
    table.run(100, 1_900);
    assert_eq!(wire.take_all(), Vec::new());
    table.run(100, 200);
    assert_eq!(
        wire.take_all(),
        vec![Message::Ping(wire::Ping { from: 0, n: 0 })]
    );
    table.run(100, 2_000);
    assert_eq!(
        wire.take_all(),
        vec![Message::Ping(wire::Ping { from: 0, n: 1 })]
    );
    wire.say(Message::Ping(wire::Ping { from: 1, n: 41 }));
    table.step(100);
    assert_eq!(
        wire.take_all(),
        vec![Message::Pong(wire::Pong { from: 0, n: 41 })]
    );
}

/// Section 7.6: "The round trip is shown in the debug overlay." A joiner
/// has one connection, to the host; the host one per client.
#[test]
fn section_7_6_the_round_trip_of_the_keep_alive_is_measured() {
    let mut table = Table::duel_lobby(1, fixed_delay(50));
    table.run(FRAME_MS, 3_000);
    for (client, other) in [(0, 1), (1, 0)] {
        table.online(client, |online| {
            assert_eq!(online.connections.len(), 1);
            let status = online.connections[0];
            assert_eq!(status.slot, Slot(other));
            assert_eq!(status.path, PathKind::Direct);
            // 50 ms each way, taken in and answered at the next frame.
            let round_trip = status.round_trip_ms.expect("a round trip");
            assert!((100..=100 + 3 * FRAME_MS as u32).contains(&round_trip));
        });
        assert!(
            table.clients[client]
                .sent
                .contains(&Message::Ping(wire::Ping {
                    from: client as u8,
                    n: 0
                }))
        );
    }
}

// ---------------------------------------------------------------------------
// Chat (R7.15).
// ---------------------------------------------------------------------------

/// The client says `text` in chat, and after a few frames both clients of
/// the duel show it as the newest line.
fn says(table: &mut Table, client: usize, text: &str) {
    table.ok(client, Command::SendChat(text.to_string()));
    table.run(FRAME_MS, 4 * FRAME_MS);
    for reader in 0..2 {
        assert_eq!(
            table.chat(reader).last(),
            Some(&(client as u8, text.to_string())),
            "client {reader} in {:?}",
            table.phase(reader)
        );
    }
}

/// "Chat works in the lobby and in every match state (NE7)."
#[test]
fn r7_15_chat_works_in_the_lobby_and_in_every_match_state() {
    let mut table = Table::duel_lobby(1, NONE);
    says(&mut table, 1, "in the lobby");
    says(&mut table, 0, "hello");
    assert_eq!(
        table.chat(0),
        vec![(1, "in the lobby".to_string()), (0, "hello".to_string())]
    );

    table.set_settings(WITH_BANS);
    table.start();
    assert_eq!(table.phase(0), Some(PhaseName::Ban));
    says(&mut table, 1, "in the ban phase");
    table.ok(0, Command::ConfirmBans);
    table.ok(1, Command::ConfirmBans);
    table.until(FRAME_MS, 5_000, "build 1", |table| {
        table.phase(0) == Some(PhaseName::Build) && table.phase(1) == Some(PhaseName::Build)
    });
    says(&mut table, 0, "in the build phase");
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.buy_far(1, UnitKind::Sniper, 100, 100);
    table.lock_in_all();
    assert_eq!(table.phase(0), Some(PhaseName::Battle));
    says(&mut table, 1, "in the battle");
    table.until_results_final(120_000);
    assert_eq!(table.phase(0), Some(PhaseName::Result));
    says(&mut table, 0, "on the Result screen");
    table.continue_all();
    if table.end(0).is_none() {
        table.ok(0, Command::Surrender);
    }
    table.until(FRAME_MS, 5_000, "game over", |table| {
        table.end(0).is_some() && table.end(1).is_some()
    });
    says(&mut table, 1, "after the match");
    // The lines of the lobby are still there: one chat for the session.
    assert_eq!(table.chat(0).len(), 7);
    assert_eq!(table.chat(0), table.chat(1));
}

/// "A message is at most 200 characters after trimming ...; control
/// characters are removed; an empty message is not sent."
#[test]
fn r7_15_a_message_is_trimmed_stripped_and_cut_and_an_empty_one_is_not_sent() {
    let (mut table, mut host) = lobby_of_wire_host();
    let said = |table: &mut Table, host: &mut Wire, text: &str| {
        table.ok(0, Command::SendChat(text.to_string()));
        table.step(FRAME_MS);
        host.take()
    };
    let chat = |text: &str| {
        vec![Message::Chat(wire::Chat {
            from: 1,
            text: text.to_string(),
        })]
    };
    assert_eq!(
        said(&mut table, &mut host, "  hi\u{7} there\n "),
        chat("hi there")
    );
    assert_eq!(
        said(&mut table, &mut host, &"x".repeat(250)),
        chat(&"x".repeat(200))
    );
    assert_eq!(said(&mut table, &mut host, ""), Vec::new());
    assert_eq!(said(&mut table, &mut host, " \t\u{0} "), Vec::new());
    // The sender shows what it sent.
    assert_eq!(
        table.chat(0),
        vec![(1, "hi there".to_string()), (1, "x".repeat(200))]
    );
}

/// "/gg, /gl, /nice and /wow typed alone are sent as 'GG', 'Good Luck!',
/// 'Nice!' and 'Wow!'."
#[test]
fn r7_15_the_four_shortcuts_typed_alone_are_sent_as_their_texts() {
    let (mut table, mut host) = lobby_of_wire_host();
    for (typed, sent) in [
        ("/gg", "GG"),
        ("/gl", "Good Luck!"),
        (" /nice ", "Nice!"),
        ("/wow", "Wow!"),
        ("/gg now", "/gg now"),
    ] {
        table.ok(0, Command::SendChat(typed.to_string()));
        // One sender may say 5 in any 10 s.
        table.step(2_500);
        assert_eq!(
            host.take(),
            vec![Message::Chat(wire::Chat {
                from: 1,
                text: sent.to_string(),
            })],
            "{typed}"
        );
    }
}

/// "The host drops a sender's messages beyond 5 in any 10 s."
#[test]
fn r7_15_the_host_drops_a_senders_messages_beyond_5_in_any_10_s() {
    let (mut table, mut wire) = lobby_with_wire();
    for n in 0..7 {
        wire.say(Message::Chat(wire::Chat {
            from: 1,
            text: format!("message {n}"),
        }));
        table.step(100);
    }
    let shown: Vec<String> = (0..5).map(|n| format!("message {n}")).collect();
    assert_eq!(
        table.chat(0),
        shown
            .iter()
            .map(|text| (1, text.clone()))
            .collect::<Vec<_>>()
    );
    assert_eq!(wire.closed, None);
    // 10 s after the first of them the sender may speak again.
    table.run(100, 9_400);
    wire.say(Message::Chat(wire::Chat {
        from: 1,
        text: "later".to_string(),
    }));
    table.step(100);
    assert_eq!(table.chat(0).len(), 6);
    assert_eq!(table.chat(0).last(), Some(&(1, "later".to_string())));
}

/// A reading of R7.15: so that a player is not shown a line nobody else
/// gets, the sending client refuses a sixth message in 10 s itself; the
/// host's own messages follow the same limit.
#[test]
fn r7_15_a_sender_is_refused_its_sixth_message_in_10_s() {
    let mut table = Table::duel_lobby(1, NONE);
    for client in 0..2 {
        for n in 0..5 {
            table.ok(client, Command::SendChat(format!("message {n}")));
        }
        assert_eq!(
            table.refused(client, Command::SendChat("too many".to_string())),
            Refusal::NotNow
        );
    }
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(table.chat(0).len(), 10);
    assert_eq!(table.chat(0).len(), table.chat(1).len());
    table.run(1_000, 10_000);
    table.ok(0, Command::SendChat("later".to_string()));
}

/// "Each player can mute any other player; a muted player's messages are
/// dropped on arrival on the muting client only."
#[test]
fn r7_15_a_muted_players_messages_are_dropped_on_the_muting_client_only() {
    let mut table = Table::duel_lobby(1, NONE);
    says(&mut table, 1, "before");
    table.ok(
        0,
        Command::SetMuted {
            slot: Slot(1),
            muted: true,
        },
    );
    table.online(0, |online| {
        let chat = online.chat.expect("chat");
        let mut muted = [false; Slot::COUNT];
        muted[1] = true;
        assert_eq!(chat.muted, muted);
    });
    table.ok(1, Command::SendChat("while muted".to_string()));
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(table.chat(0), vec![(1, "before".to_string())]);
    assert_eq!(table.chat(1).len(), 2);
    // The muted player still hears the other.
    says(&mut table, 0, "I muted you");

    table.ok(
        0,
        Command::SetMuted {
            slot: Slot(1),
            muted: false,
        },
    );
    says(&mut table, 1, "after");
    table.online(0, |online| {
        assert_eq!(online.chat.expect("chat").muted, [false; Slot::COUNT]);
    });
    // "Any other player": not oneself.
    assert_eq!(
        table.refused(
            0,
            Command::SetMuted {
                slot: Slot(0),
                muted: true
            }
        ),
        Refusal::NotNow
    );
}

/// "Chat text is never written to a log, a match file or a mismatch
/// report." Section 13.2: nor are display names, but for the seats' names
/// in the match file (A133).
#[test]
fn r7_15_chat_text_and_names_are_never_written_to_events_nor_chat_to_the_match_file() {
    let mut table = Table::new(1);
    let host = table.add();
    let joiner = table.add();
    let invite = table.host(host, "Player 1");
    table.join(joiner, &invite, "Player 2");
    table.start();
    table.ok(0, Command::SendChat("xyzzy plugh".to_string()));
    table.ok(1, Command::SendChat("plover".to_string()));
    quick_round(&mut table);
    table.continue_all();
    table.ok(0, Command::Surrender);
    table.run(FRAME_MS, 5 * FRAME_MS);
    for (client, me) in table.clients.iter().enumerate() {
        assert!(!me.files.is_empty());
        let events = format!("{:?}", me.events);
        for secret in ["xyzzy", "plover", "Player 1", "Player 2"] {
            assert!(!events.contains(secret), "client {client} logged {secret}");
        }
        let files = format!("{:?}", me.files);
        for secret in ["xyzzy", "plover"] {
            assert!(!files.contains(secret), "client {client} recorded {secret}");
        }
        // A133: the match file keeps each seat's display name, and nothing
        // else of the players.
        for file in &me.files {
            let names: Vec<&str> = file.seats.iter().map(|seat| seat.name.as_str()).collect();
            assert_eq!(names, ["Player 1", "Player 2"], "client {client}");
        }
    }
}

/// Section 4.3: against the AI "there is no waiting, no allowance and no
/// chat".
#[test]
fn section_4_3_there_is_no_chat_and_no_online_view_against_the_ai() {
    let mut session = Session::new(config(), Box::new(Seeded(1)));
    session.update(0, Vec::new());
    assert_eq!(
        session.command(Command::SendChat("hello".to_string())),
        Err(Refusal::NotNow)
    );
    assert_eq!(
        session.command(Command::PlayAgainstAi {
            name: "Player 1".to_string()
        }),
        Ok(())
    );
    assert_eq!(
        session.command(Command::SendChat("hello".to_string())),
        Err(Refusal::NotNow)
    );
    assert_eq!(
        session.command(Command::SetMuted {
            slot: Slot(1),
            muted: true
        }),
        Err(Refusal::NotNow)
    );
    assert_eq!(session.command(Command::SetReady(true)), Ok(()));
    assert_eq!(session.command(Command::StartMatch), Ok(()));
    let output = session.update(16, Vec::new());
    assert_eq!(output.transport, Vec::new());
    assert_eq!(session.view().online, OnlineView::default());
    // Leaving a match against the AI asks nothing of a transport either.
    assert_eq!(session.command(Command::Leave), Ok(()));
    let output = session.update(32, Vec::new());
    assert_eq!(output.transport, Vec::new());
    assert_eq!(session.view().place, Place::Menu);
}

// ---------------------------------------------------------------------------
// The two-client test (DV2, sections 7.5, 7.8 and 13.8).
// ---------------------------------------------------------------------------

/// Two sessions play a scripted match to the end under `delay`: player 0
/// buys Snipers every round, and player 1 one Sniper in round 1, so that
/// the first battle has units on both sides. Every round must be verified
/// on both clients, and both must end with the same result.
fn plays_a_match_to_the_end(seed: u64, delay: net::DelayModel) {
    let mut table = Table::duel(seed, delay, PLAIN);
    let mut round = 0;
    while table.end(0).is_none() || table.end(1).is_none() {
        round += 1;
        assert!(round <= 12, "the match does not end");
        assert_eq!(table.phase(0), Some(PhaseName::Build));
        assert_eq!(table.phase(1), Some(PhaseName::Build));
        for _ in 0..rule_constants().packs_per_round {
            // As many as the round's gold buys; each drops into the deploy
            // zone at the free spot nearest its centre (R8.25).
            let _ = table.clients[0]
                .session
                .command(Command::Draft(session::DraftEdit::Buy {
                    kind: UnitKind::Sniper,
                }));
        }
        if round == 1 {
            table.buy_far(1, UnitKind::Sniper, 100, 100);
        }
        table.lock_in_all();
        table.until_results_final(200_000);
        for client in 0..2 {
            if let Some((confirmation, _)) = table.result(client) {
                assert_eq!(confirmation, Confirmation::Verified, "round {round}");
            }
        }
        table.continue_all();
    }

    // Both clients ended the match the same way, on life points.
    let end = table.end(0).expect("game over");
    assert_eq!(table.end(1), Some(end));
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.reason, FileEndReason::LifePoints);
    assert_eq!(table.rounds(0), table.rounds(1));
    assert_eq!(table.rounds(0).len() as u32, round);
    assert_eq!(life_points(&table, 0), life_points(&table, 1));
    for client in 0..2 {
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::Verified; round as usize]
        );
        let me = &table.clients[client];
        assert!(me.reports.is_empty());
        let names = me.event_names();
        assert!(!names.contains(&"mismatch"));
        // The delays of section 7.8 make nobody late.
        assert!(!names.contains(&"player_late"), "client {client}");
        assert!(!names.contains(&"connection_lost"), "client {client}");
    }

    // Every digest one client sent, the other received and found equal
    // (section 7.5).
    for (sender, receiver) in [(0, 1), (1, 0)] {
        let sent: Vec<_> = table.clients[sender]
            .events
            .iter()
            .filter_map(|event| match event.kind {
                EventKind::DigestSent { last, digest, .. } => Some((event.context, last, digest)),
                _ => None,
            })
            .collect();
        let received: Vec<_> = table.clients[receiver]
            .events
            .iter()
            .filter_map(|event| match event.kind {
                EventKind::DigestReceived {
                    board,
                    player,
                    last,
                    digest,
                    same,
                } => {
                    assert_eq!(board, 0);
                    assert_eq!(player, Slot(sender as u8));
                    assert!(same, "{event:?}");
                    Some((event.context, last, digest))
                }
                _ => None,
            })
            .collect();
        assert_eq!(sent, received);
        // The first battle had units on both sides: it was compared at tick
        // 0, at 30th ticks and at its end (R6.28).
        let of_round_1 = |tick: u32| {
            sent.iter().any(|(context, last, _)| {
                context.round == Some(1) && context.tick == Some(tick) && !last
            })
        };
        assert!(of_round_1(0) && of_round_1(30) && of_round_1(60));
    }

    // The match files hold the same match (section 13.3).
    let file = |client: usize| table.clients[client].files.last().expect("a file").clone();
    assert_eq!(file(0), file(1));
    assert_eq!(file(0).outcome, MatchOutcome::Won);
    assert!(
        file(0).rounds.iter().all(|round| round.attempts.len() == 1
            && round.attempts[0].status == AttemptStatus::Verified)
    );
}

/// Section 7.8: "a one-way delay drawn evenly from 20 to 150 ms per message;
/// 2% of messages delayed by a further 200 to 1,000 ms".
#[test]
fn dv2_a_whole_match_is_verified_under_delay_and_loss() {
    plays_a_match_to_the_end(0xD2, LOSSY);
}

/// Section 7.8: "and, in a second run, a fixed one-way delay of 500 ms".
#[test]
fn dv2_a_whole_match_is_verified_under_a_fixed_delay_of_500_ms() {
    plays_a_match_to_the_end(0xD3, SLOW);
}

/// Section 7.1: "During a battle the network carries only digests, chat,
/// speed choices and keep-alives". R7.17: "The only things a client sends
/// are the messages above."
#[test]
fn section_7_1_a_battle_sends_only_digests_and_keep_alives() {
    let mut table = long_battle(3, fixed_delay(50));
    let before = [table.clients[0].sent.len(), table.clients[1].sent.len()];
    table.run(FRAME_MS, 5_000);
    assert_eq!(table.phase(0), Some(PhaseName::Battle));
    for client in 0..2 {
        let sent = &table.clients[client].sent[before[client]..];
        assert!(
            sent.iter()
                .any(|message| matches!(message, Message::Digest(_)))
        );
        for message in sent {
            assert!(
                matches!(
                    message,
                    Message::Digest(_) | Message::Ping(_) | Message::Pong(_)
                ),
                "client {client} sent {message:?}"
            );
        }
    }
}

/// Section 7.5: the sync line shows "In sync (tick N)", N being the latest
/// tick at which every player's digest matched; "Waiting for the other
/// player's check" when another player's digests are more than 90 ticks
/// behind the local battle. "The battle never pauses for any of these."
#[test]
fn section_7_5_the_sync_line_follows_the_digests() {
    let mut table = long_battle(4, fixed_delay(50));
    table.until(
        FRAME_MS,
        5_000,
        "in sync at a 30th tick",
        |table| matches!(table.sync(0), Some(SyncLine::InSync { tick }) if tick >= 30),
    );
    for client in 0..2 {
        let Some(SyncLine::InSync { tick }) = table.sync(client) else {
            panic!("client {client} shows {:?}", table.sync(client));
        };
        assert_eq!(tick % 30, 0);
        assert!(tick <= table.battle_tick(client).expect("a battle"));
    }

    // The other client stops for 4 s: 120 ticks.
    table.clients[1].frozen = true;
    let tick_before = table.battle_tick(0).expect("a battle");
    table.run(FRAME_MS, 4_000);
    assert_eq!(table.sync(0), Some(SyncLine::WaitingForCheck));
    let tick_after = table.battle_tick(0).expect("a battle");
    assert!(tick_after >= tick_before + 115, "the battle paused");

    // It comes back, behind by those ticks: the digests it sends are still
    // compared, and the round is verified when both battles have ended.
    table.clients[1].frozen = false;
    table.until_results_final(200_000);
    for client in 0..2 {
        assert_eq!(
            table.result(client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::Verified)
        );
        assert_eq!(table.statuses(client), vec![AttemptStatus::Verified]);
    }
}

/// Section 4.2 and R8.28, online: the build phase has its 60 s, and when
/// they end the draft plan as it stands is locked in automatically. Against
/// the AI there is no build timer (section 4.3; tested in `match_flow.rs`).
#[test]
fn section_4_2_online_the_build_timer_runs_down_and_locks_in_when_it_ends() {
    let mut table = Table::duel(7, NONE, PLAIN);
    let timer = |table: &Table, client: usize| {
        table.in_match(client, |view| match &view.phase {
            PhaseView::Build(build) => build.timer_left_ms,
            other => panic!("not in a build phase: {other:?}"),
        })
    };
    for client in 0..2 {
        let left = timer(&table, client).expect("an online build phase has a timer");
        assert!((59_000..=60_000).contains(&left), "{left}");
    }
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.run(FRAME_MS, 55_000);
    for client in 0..2 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        let left = timer(&table, client).expect("still running");
        assert!((4_000..=5_000).contains(&left), "{left}");
    }
    // Nobody locked in: the timer's end does, for both, and the battle
    // starts with player 0's Sniper.
    table.until(
        FRAME_MS,
        10_000,
        "the battle, begun by the timer",
        |table| (0..2).all(|client| table.phase(client) == Some(PhaseName::Battle)),
    );
}

/// Section 13.2: `digest_received` is written for "every digest received,
/// once compared", with the round, the attempt and the tick.
#[test]
fn section_13_2_digest_received_carries_the_player_the_tick_and_the_verdict() {
    let mut table = Table::duel(5, NONE, PLAIN);
    quick_round(&mut table);
    let match_id = table.match_id(0);
    for (client, other) in [(0, 1), (1, 0)] {
        let received: Vec<_> = table.clients[client]
            .events
            .iter()
            .filter(|event| event.kind.name() == "digest_received")
            .collect();
        // A battle with units on one side only: tick 0, and tick 1 as the
        // last.
        assert_eq!(received.len(), 2);
        for (event, (tick, is_last)) in received.iter().zip([(0, false), (1, true)]) {
            assert_eq!(event.context.match_id, Some(match_id));
            assert_eq!(event.context.round, Some(1));
            assert_eq!(event.context.attempt, Some(0));
            assert_eq!(event.context.tick, Some(tick));
            let EventKind::DigestReceived {
                board: 0,
                player,
                last,
                digest,
                same,
            } = event.kind
            else {
                panic!("{event:?}");
            };
            assert_eq!(player, Slot(other as u8));
            assert_eq!(last, is_last);
            assert!(same);
            // It is what the other client wrote as sent.
            assert!(table.clients[other].events.iter().any(|sent| {
                sent.context == event.context
                    && sent.kind
                        == EventKind::DigestSent {
                            board: 0,
                            last,
                            digest,
                        }
            }));
        }
    }
}

/// R7.22: "While a client is still waiting for a last digest from a player
/// who is not gone, its Result screen shows 'Checking with the other
/// player...', ... Continue is disabled, and the screen's 10 s timer has not
/// started. The timer starts when the status is final ... The screen is done
/// when the timer ends, or earlier when the local player and every other
/// player who is not gone have sent Continue ... A client whose screen is
/// done before that message arrives shows 'Waiting for the host...'".
#[test]
fn r7_22_the_result_screen_waits_for_the_check_and_then_for_the_host() {
    let mut table = Table::duel(6, SLOW, PLAIN);
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.lock_in_all();
    table.until(FRAME_MS, 5_000, "the Result screens", |table| {
        table.result(0).is_some() && table.result(1).is_some()
    });
    for client in 0..2 {
        // The other's last digest is still on its way.
        assert_eq!(
            table.result(client),
            Some((Confirmation::Checking, ResultClock::NotStarted))
        );
        assert_eq!(table.refused(client, Command::Continue), Refusal::NotNow);
        // "Only then are the LP changes of R8.16 applied."
        assert_eq!(life_points(&table, client), vec![3_000, 3_000]);
    }
    table.until_results_final(2_000);
    for client in 0..2 {
        let (confirmation, clock) = table.result(client).expect("a Result screen");
        assert_eq!(confirmation, Confirmation::Verified);
        assert!(
            matches!(clock, ResultClock::Running { left_ms } if left_ms > 3_900),
            "{clock:?}"
        );
        // One Sniper of player 0 lives: player 1 loses its unit value, 100.
        assert_eq!(life_points(&table, client), vec![3_000, 2_900]);
    }

    table.ok(0, Command::Continue);
    table.ok(1, Command::Continue);
    table.until(FRAME_MS, 2_000, "the joiner's screen done", |table| {
        table.result(1) == Some((Confirmation::Verified, ResultClock::WaitingForHost))
    });
    table.until(FRAME_MS, 2_000, "build 2", |table| {
        (0..2).all(|client| {
            table.phase(client) == Some(PhaseName::Build)
                && table.in_match(client, |view| view.state.round) == 2
        })
    });
    // Well before the 10 s of the screen were over.
    assert_eq!(table.statuses(0), vec![AttemptStatus::Verified]);
}

/// R7.22: without Continue the screen ends after its 10 s, and the host's
/// `Phase` starts the next build phase on both.
#[test]
fn r7_22_the_result_screen_ends_after_10_s_and_the_host_starts_the_next_round() {
    let mut table = Table::duel(7, fixed_delay(50), PLAIN);
    quick_round(&mut table);
    table.run(FRAME_MS, RESULT_MS - 200);
    assert_eq!(table.phase(0), Some(PhaseName::Result));
    assert_eq!(table.phase(1), Some(PhaseName::Result));
    table.run(FRAME_MS, 400);
    for client in 0..2 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(table.in_match(client, |view| view.state.round), 2);
    }
    assert!(
        table.clients[0]
            .sent
            .contains(&phase(2, 0, PhaseKind::Build))
    );
}

/// Section 4.1 with draft/ban on: both confirm their bans, the host waits 2
/// s and sends `Phase` (1, 0, build) (R7.9).
#[test]
fn r7_9_the_ban_phase_is_exchanged_and_the_host_starts_build_1_after_2_s() {
    let mut table = Table::duel(8, fixed_delay(50), WITH_BANS);
    assert_eq!(table.phase(0), Some(PhaseName::Ban));
    assert_eq!(table.phase(1), Some(PhaseName::Ban));
    table.ok(0, Command::ToggleBan(UnitKind::Sniper));
    table.ok(1, Command::ToggleBan(UnitKind::Chaff));
    table.ok(0, Command::ConfirmBans);
    table.ok(1, Command::ConfirmBans);
    table.run(FRAME_MS, 500);
    for client in 0..2 {
        assert_eq!(table.phase(client), Some(PhaseName::Ban));
        let mut banned = table.in_match(client, |view| view.state.banned.clone());
        banned.sort_by_key(|kind| *kind as u8);
        assert_eq!(banned, vec![UnitKind::Chaff, UnitKind::Sniper]);
    }
    table.run(FRAME_MS, 1_400);
    assert_eq!(table.phase(0), Some(PhaseName::Ban));
    table.run(FRAME_MS, 400);
    for client in 0..2 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
    }
    assert!(
        table.clients[0]
            .sent
            .contains(&phase(1, 0, PhaseKind::Build))
    );
    // The round after the bans plays and verifies like any other.
    table.buy(0, UnitKind::Striker, 100, 100);
    table.lock_in_all();
    table.until_results_final(10_000);
    assert_eq!(table.statuses(0), vec![AttemptStatus::Verified]);
    assert_eq!(table.statuses(1), vec![AttemptStatus::Verified]);
}

/// R7.18: "Every client paces its battle at the lowest speed chosen by the
/// players ... A change applies on each client when the message arrives (on
/// the sender: when it is sent)". Nothing in the simulation changes, so the
/// round is verified.
#[test]
fn r7_18_speed_changes_reach_the_other_client_and_the_round_is_verified() {
    let mut table = long_battle(9, fixed_delay(50));
    let speeds = |table: &Table, client: usize| {
        table.in_match(client, |view| {
            let in_use = match &view.phase {
                PhaseView::Battle(battle) => battle.speed_in_use,
                other => panic!("not in a battle: {other:?}"),
            };
            (view.players[0].speed, view.players[1].speed, in_use)
        })
    };
    use BattleSpeed::{X1, X4};

    table.ok(1, Command::SetSpeed(X4));
    assert_eq!(speeds(&table, 1), (X1, X4, X1));
    table.run(FRAME_MS, 200);
    assert_eq!(speeds(&table, 0), (X1, X4, X1));

    table.ok(0, Command::SetSpeed(X4));
    assert_eq!(speeds(&table, 0), (X4, X4, X4));
    table.run(FRAME_MS, 200);
    assert_eq!(speeds(&table, 1), (X4, X4, X4));
    // 4 x 30 ticks per second.
    let before = table.battle_tick(1).expect("a battle");
    table.run(FRAME_MS, 60 * FRAME_MS);
    let after = table.battle_tick(1).expect("a battle");
    assert!(
        (110..=116).contains(&(after - before)),
        "{}",
        after - before
    );

    // "Any player can bring it back to 1x at once."
    table.ok(1, Command::SetSpeed(X1));
    assert_eq!(speeds(&table, 1), (X4, X1, X1));
    table.run(FRAME_MS, 200);
    assert_eq!(speeds(&table, 0), (X4, X1, X1));

    table.until_results_final(200_000);
    for client in 0..2 {
        assert_eq!(table.statuses(client), vec![AttemptStatus::Verified]);
    }
}

/// Section 13.8: "speed changes", "with the delays of section 7.8". R7.18
/// under the first run's delays: each change applies where it arrives, and
/// the round is verified.
#[test]
fn r7_18_speed_changes_reach_the_other_client_under_delay_and_loss() {
    let mut table = long_battle(0x56, LOSSY);
    let speeds = |table: &Table, client: usize| {
        table.in_match(client, |view| {
            let in_use = match &view.phase {
                PhaseView::Battle(battle) => battle.speed_in_use,
                other => panic!("not in a battle: {other:?}"),
            };
            (view.players[0].speed, view.players[1].speed, in_use)
        })
    };
    use BattleSpeed::{X1, X4};

    table.ok(1, Command::SetSpeed(X4));
    assert_eq!(speeds(&table, 1), (X1, X4, X1));
    table.until(FRAME_MS, 5_000, "the joiner's speed on the host", |table| {
        speeds(table, 0) == (X1, X4, X1)
    });

    table.ok(0, Command::SetSpeed(X4));
    assert_eq!(speeds(&table, 0), (X4, X4, X4));
    table.until(FRAME_MS, 5_000, "the host's speed on the joiner", |table| {
        speeds(table, 1) == (X4, X4, X4)
    });
    // Section 5.4: "After a speed change, time already accumulated counts
    // at the new speed": less than one tick of 1x, which the next frame
    // runs as up to four of 4x. It arrives at any moment here, so that
    // frame is not measured.
    table.step(FRAME_MS);
    // 4 x 30 ticks per second.
    let before = table.battle_tick(1).expect("a battle");
    table.run(FRAME_MS, 60 * FRAME_MS);
    let after = table.battle_tick(1).expect("a battle");
    assert!(
        (110..=116).contains(&(after - before)),
        "{}",
        after - before
    );

    // "Any player can bring it back to 1x at once."
    table.ok(1, Command::SetSpeed(X1));
    assert_eq!(speeds(&table, 1), (X4, X1, X1));
    table.until(FRAME_MS, 5_000, "1x on the host", |table| {
        speeds(table, 0) == (X4, X1, X1)
    });

    table.until_results_final(200_000);
    for client in 0..2 {
        assert_eq!(table.statuses(client), vec![AttemptStatus::Verified]);
        let names = table.clients[client].event_names();
        assert!(!names.contains(&"mismatch"), "client {client}");
        assert!(!names.contains(&"player_late"), "client {client}");
        assert!(!names.contains(&"connection_lost"), "client {client}");
    }
}

// ---------------------------------------------------------------------------
// Mismatch (R7.12) and an invalid plan (R7.11).
// ---------------------------------------------------------------------------

/// R7.12 with a corrupted client (section 13.7): "both sides report the
/// mismatch, the round is replayed, a second mismatch ends the match" with
/// no winner; "no LP changes"; a mismatch report per attempt (section 13.4).
#[test]
fn r7_12_a_corrupted_client_gives_a_replay_and_then_a_match_that_cannot_be_completed() {
    a_corrupted_client_gives_a_replay_and_then_no_result(10, NONE);
}

/// Section 13.8: "a corrupted client", "with the delays of section 7.8".
/// R7.12 under the first run's delays.
#[test]
fn r7_12_a_corrupted_client_gives_a_replay_and_then_no_result_under_delay_and_loss() {
    a_corrupted_client_gives_a_replay_and_then_no_result(0x57, LOSSY);
}

/// A duel under `delay` whose joiner's battle is corrupted at tick 0
/// (section 13.7), from its lobby to Game over.
fn a_corrupted_client_gives_a_replay_and_then_no_result(seed: u64, delay: net::DelayModel) {
    let mut table = Table::new(seed);
    table.network.set_delay(delay);
    let host = table.add();
    let joiner = table.add_with(SessionConfig {
        corrupt_tick: Some(0),
        ..config()
    });
    let invite = table.host(host, "Player 1");
    table.join(joiner, &invite, "Player 2");
    table.start();
    let match_id = table.match_id(0);
    // A unit for the fault to change: 1 raw unit of HP at tick 0.
    quick_round(&mut table);

    for attempt in 0..2u8 {
        let reports = usize::from(attempt) + 1;
        for client in 0..2 {
            assert_eq!(table.battle_of(client), Some((1, attempt)));
            assert_eq!(
                table.result(client).map(|(confirmation, _)| confirmation),
                Some(Confirmation::NotVerified)
            );
            assert_eq!(table.sync(client), Some(SyncLine::ResultsDiffer));
            assert_eq!(life_points(&table, client), vec![3_000, 3_000]);
            assert_eq!(
                table.statuses(client),
                vec![AttemptStatus::NotVerified; reports]
            );

            let me = &table.clients[client];
            assert_eq!(me.reports.len(), reports);
            let report = &me.reports[usize::from(attempt)];
            assert_eq!((report.round, report.attempt), (1, attempt));
            assert_eq!(report.player, Slot(client as u8));
            assert_eq!(report.corrupt_tick, [None, Some(0)][client]);
            // "Every digest sent (with the local slot) and received": tick
            // 0 and the last, of both players.
            assert_eq!(report.digests.len(), 4);
            for player in 0..2 {
                assert_eq!(
                    report
                        .digests
                        .iter()
                        .filter(|digest| digest.player == Slot(player))
                        .map(|digest| (digest.tick, digest.last))
                        .collect::<Vec<_>>(),
                    vec![(0, false), (1, true)]
                );
            }
            // "This attempt with the status it has (2 ...), and outcome 0."
            let file = &report.match_file;
            assert_eq!(file.match_id, match_id);
            assert_eq!(file.outcome, MatchOutcome::NotFinished);
            let attempts = &file.rounds.last().expect("round 1").attempts;
            assert_eq!(attempts.len(), reports);
            assert_eq!(
                attempts.last().expect("an attempt").status,
                AttemptStatus::NotVerified
            );

            // The `mismatch` event names the file; its tick is the first
            // bad tick, here 0.
            let mismatches: Vec<_> = me
                .events
                .iter()
                .filter(|event| event.kind.name() == "mismatch")
                .collect();
            assert_eq!(mismatches.len(), reports);
            let event = mismatches[usize::from(attempt)];
            assert_eq!(
                event.kind,
                EventKind::Mismatch {
                    board: 0,
                    report: report_file_name(&match_id, 1, attempt, 0)
                }
            );
            assert_eq!(event.context.round, Some(1));
            assert_eq!(event.context.attempt, Some(attempt));
            assert_eq!(event.context.tick, Some(0));
            assert!(me.events.iter().any(|event| matches!(
                event.kind,
                EventKind::DigestReceived { same: false, .. }
            ) && event.context.attempt == Some(attempt)));
        }
        if attempt == 0 {
            // "After the Result screen the host sends Phase (n, 1, replay)
            // and every client runs the battle again as attempt 1."
            table.continue_all();
            assert!(
                table.clients[0]
                    .sent
                    .contains(&phase(1, 1, PhaseKind::Replay))
            );
            table.until_results_final(10_000);
        }
    }

    table.continue_all();
    let end = MatchEnd {
        outcome: MatchOutcome::NotVerified,
        winner_team: None,
        reason: FileEndReason::None,
        out_slot: None,
        out_reason: OutReason::None,
        round: 1,
    };
    assert_eq!(table.end(0), Some(end));
    assert_eq!(table.end(1), Some(end));
    // "Rematch is available after every kind of ending, a match that could
    // not be verified included".
    assert!(table.rematch_available(0));
    assert!(table.rematch_available(1));
}

/// R7.11: "A revealed plan is invalid if it does not match its commitment
/// ...: every player whose plan is invalid forfeits, with the reason 'sent a
/// plan that breaks the rules' ... The battle is not run."
#[test]
fn r7_11_an_invalid_plan_forfeits_and_the_battle_is_not_run() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    let (commit, _) = commit_and_reveal(&match_id, 1, 1, &no_plan());
    // The plan revealed is another one than the plan committed.
    let other = RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: in_zone(LayoutId::Duel, Slot(1), 100, 100),
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(1), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    };
    let (_, reveal) = commit_and_reveal(&match_id, 1, 1, &other);
    wire.say(commit);
    table.ok(0, Command::LockIn);
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Reveal));
    wire.say(reveal);
    table.step(FRAME_MS);

    assert_eq!(table.end(0), Some(forfeited(1, OutReason::InvalidPlan, 1)));
    assert!(table.clients[0].wrote(&EventKind::PlanInvalid {
        player: Slot(1),
        reason: PlanInvalidReason::Commitment,
        index: None,
    }));
    assert!(!table.clients[0].event_names().contains(&"battle_started"));
    // The connection stays: an invalid plan is no protocol error (R7.20).
    assert_eq!(wire.closed_with(), None);
}

// ---------------------------------------------------------------------------
// Surrender, leaving and rematch (R7.16, R7.21).
// ---------------------------------------------------------------------------

/// R7.21: "The surrendering client sends Surrender to the host. ... A
/// surrender takes effect on a client when the message arrives from the host
/// (on the host: when it sends it): that player is out and, in a duel, the
/// match is over with the other player as winner."
#[test]
fn r7_21_a_surrender_takes_effect_when_it_comes_back_from_the_host() {
    let mut table = Table::duel(11, fixed_delay(50), PLAIN);
    table.ok(1, Command::Surrender);
    table.step(FRAME_MS);
    assert_eq!(table.phase(1), Some(PhaseName::Build));
    table.until(FRAME_MS, 2_000, "game over", |table| {
        table.end(0).is_some() && table.end(1).is_some()
    });
    assert_eq!(table.end(0), Some(surrendered(1, 1)));
    assert_eq!(table.end(1), Some(surrendered(1, 1)));
    // The host passed it on to every client, the sender included.
    assert!(
        table.clients[0]
            .sent
            .contains(&Message::Surrender(wire::Surrender { from: 1 }))
    );
    for client in 0..2 {
        assert!(table.clients[client].wrote(&EventKind::Surrender { player: Slot(1) }));
        assert!(table.rematch_available(client));
    }

    // The host's own takes effect when it sends it.
    let mut table = Table::duel(11, fixed_delay(50), PLAIN);
    table.ok(0, Command::Surrender);
    assert_eq!(table.end(0), Some(surrendered(0, 1)));
    assert_eq!(table.end(1), None);
    table.run(FRAME_MS, 200);
    assert_eq!(table.end(1), Some(surrendered(0, 1)));
}

/// R7.21: "The host takes Surrender messages one at a time, in the order it
/// receives or makes them ... In a duel the first one ends the match, so
/// later ones are ignored." Section 13.8: "both players surrendering at
/// once".
#[test]
fn r7_21_both_players_surrendering_at_once_agree_on_the_first_one() {
    let mut table = Table::duel(12, fixed_delay(100), PLAIN);
    table.ok(1, Command::Surrender);
    table.ok(0, Command::Surrender);
    table.until(FRAME_MS, 2_000, "game over", |table| {
        table.end(0).is_some() && table.end(1).is_some()
    });
    table.run(FRAME_MS, 500);
    // The host made its own before the joiner's arrived.
    for client in 0..2 {
        assert_eq!(table.end(client), Some(surrendered(0, 1)));
        assert_eq!(events_named(&table, client, "surrender").len(), 1);
        assert_eq!(events_named(&table, client, "match_ended").len(), 1);
    }
    assert!(
        !table.clients[0]
            .sent
            .contains(&Message::Surrender(wire::Surrender { from: 1 }))
    );

    // The other way round: the joiner's arrives before the host presses.
    let mut table = Table::duel(12, fixed_delay(100), PLAIN);
    table.ok(1, Command::Surrender);
    table.run(FRAME_MS, 160);
    assert_eq!(table.refused(0, Command::Surrender), Refusal::NotNow);
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(table.end(client), Some(surrendered(1, 1)));
    }
}

/// What a duel shows and wrote once it ended on one surrender, on both
/// clients: one `surrender`, one `match_ended`, and nobody late or lost.
fn assert_ended_on_one_surrender(table: &Table, out: u8) {
    for client in 0..2 {
        assert_eq!(
            table.end(client),
            Some(surrendered(out, 1)),
            "client {client}"
        );
        assert_eq!(
            events_named(table, client, "surrender"),
            vec![&EventKind::Surrender { player: Slot(out) }],
            "client {client}"
        );
        assert_eq!(events_named(table, client, "match_ended").len(), 1);
        let names = table.clients[client].event_names();
        assert!(!names.contains(&"player_late"), "client {client}");
        assert!(!names.contains(&"connection_lost"), "client {client}");
        assert!(table.rematch_available(client));
    }
}

/// Section 13.8: the two-client test runs "with the delays of section 7.8",
/// and its "variants cover a surrender". R7.21 under the first run's delays:
/// 20 to 150 ms per message, 2% delayed by a further 200 to 1,000 ms.
#[test]
fn r7_21_a_surrender_takes_effect_when_it_comes_back_from_the_host_under_delay_and_loss() {
    let mut table = Table::duel(0x51, LOSSY, PLAIN);
    table.ok(1, Command::Surrender);
    // No message is under way for less than 20 ms, there or back.
    table.step(FRAME_MS);
    assert_eq!(table.phase(1), Some(PhaseName::Build));
    table.until(FRAME_MS, 5_000, "game over", |table| {
        table.end(0).is_some() && table.end(1).is_some()
    });
    assert_ended_on_one_surrender(&table, 1);
    // The host passed it on to every client, the sender included.
    assert!(
        table.clients[0]
            .sent
            .contains(&Message::Surrender(wire::Surrender { from: 1 }))
    );

    // The host's own takes effect when it sends it.
    let mut table = Table::duel(0x52, LOSSY, PLAIN);
    table.ok(0, Command::Surrender);
    assert_eq!(table.end(0), Some(surrendered(0, 1)));
    assert_eq!(table.end(1), None);
    table.until(FRAME_MS, 5_000, "game over on the joiner", |table| {
        table.end(1).is_some()
    });
    assert_ended_on_one_surrender(&table, 0);
}

/// Section 13.8: "both players surrendering at once", "with the delays of
/// section 7.8". R7.21 under the first run's delays: both clients keep the
/// surrender the host took first.
#[test]
fn r7_21_both_players_surrendering_at_once_agree_on_the_first_one_under_delay_and_loss() {
    let mut table = Table::duel(0x53, LOSSY, PLAIN);
    table.ok(1, Command::Surrender);
    table.ok(0, Command::Surrender);
    table.until(FRAME_MS, 5_000, "game over", |table| {
        table.end(0).is_some() && table.end(1).is_some()
    });
    // What is still under way arrives: the joiner's own surrender, which
    // the host ignores.
    table.run(FRAME_MS, 3_000);
    // The host made its own before the joiner's arrived.
    assert_ended_on_one_surrender(&table, 0);
    assert!(
        !table.clients[0]
            .sent
            .contains(&Message::Surrender(wire::Surrender { from: 1 }))
    );

    // The other way round: the joiner's arrives before the host presses.
    let mut table = Table::duel(0x54, LOSSY, PLAIN);
    table.ok(1, Command::Surrender);
    table.until(
        FRAME_MS,
        5_000,
        "the joiner's surrender at the host",
        |table| table.end(0).is_some(),
    );
    assert_eq!(table.refused(0, Command::Surrender), Refusal::NotNow);
    table.until(FRAME_MS, 5_000, "game over on the joiner", |table| {
        table.end(1).is_some()
    });
    table.run(FRAME_MS, 3_000);
    assert_ended_on_one_surrender(&table, 1);
}

/// R7.21: "On the Result screen the escape menu's Surrender is disabled,
/// because the round is being confirmed."
#[test]
fn r7_21_there_is_no_surrender_on_the_result_screen() {
    let mut table = Table::duel(13, NONE, PLAIN);
    quick_round(&mut table);
    for client in 0..2 {
        assert_eq!(
            table.refused(client, Command::Surrender),
            Refusal::Surrender(SurrenderBlocked::RoundBeingConfirmed)
        );
    }
}

/// R7.21: "'Leave match' in the escape menu is otherwise a surrender
/// followed by leaving: the client sends Surrender, waits for it to come
/// back (at most 2 s), then sends Leave and closes."
#[test]
fn r7_21_leave_match_is_a_surrender_then_leave_and_close() {
    let mut table = Table::duel(14, fixed_delay(50), PLAIN);
    table.ok(1, Command::Leave);
    table.step(FRAME_MS);
    // Waiting for the surrender to come back.
    assert_eq!(table.phase(1), Some(PhaseName::Build));
    table.until(FRAME_MS, 1_000, "the joiner at the main menu", |table| {
        table.at_menu(1)
    });
    table.run(FRAME_MS, 300);
    assert_eq!(table.end(0), Some(surrendered(1, 1)));
    let sent = types(&table.clients[1].sent);
    let tail: Vec<_> = sent
        .iter()
        .filter(|kind| !matches!(kind, MessageType::Ping | MessageType::Pong))
        .rev()
        .take(2)
        .collect();
    assert_eq!(tail, vec![&MessageType::Leave, &MessageType::Surrender]);
    assert!(matches!(
        table.clients[1].requests.last(),
        Some(TransportRequest::Close {
            code: CloseCode::Normal,
            ..
        })
    ));
    // On Game over the player who left is gone: no rematch (section 7.6).
    assert!(!table.rematch_available(0));
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(1)),
        reason: ConnectionLostReason::Left,
    }));
    table.online(1, |online| assert_eq!(*online, OnlineView::default()));
}

/// The same when nothing comes back: "at most 2 s".
#[test]
fn r7_21_leave_match_waits_at_most_2_s_for_its_surrender() {
    let (mut table, mut host, _) = match_of_wire_host();
    table.ok(0, Command::Leave);
    run_alive(&mut table, &mut host, 0, 100, 1_900);
    assert_eq!(
        host.take(),
        vec![Message::Surrender(wire::Surrender { from: 1 })]
    );
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    run_alive(&mut table, &mut host, 0, 100, 300);
    assert!(table.at_menu(0));
    assert_eq!(host.take(), vec![Message::Leave(wire::Leave { from: 1 })]);
    assert_eq!(host.closed_with(), Some(0));
}

/// Section 7.3: "A host that leaves ... in a match, first sends Gone naming
/// its own slot with reason 1 to every client, then closes. In a match, see
/// R7.21": a surrender followed by leaving.
#[test]
fn r7_21_a_host_that_leaves_a_match_surrenders_says_gone_and_closes() {
    let (mut table, mut wire, _) = match_with_wire(PLAIN);
    table.ok(0, Command::Leave);
    assert!(table.at_menu(0));
    table.step(FRAME_MS);
    assert_eq!(
        wire.take(),
        vec![
            Message::Surrender(wire::Surrender { from: 0 }),
            Message::Gone(wire::Gone {
                from: 0,
                slot: 0,
                reason: GoneReason::Left,
            }),
        ]
    );
    assert_eq!(wire.closed_with(), Some(0));

    // And what the other client makes of it.
    let mut table = Table::duel(15, fixed_delay(50), PLAIN);
    table.ok(0, Command::Leave);
    table.run(FRAME_MS, 300);
    assert_eq!(table.end(1), Some(surrendered(0, 1)));
    assert!(!table.rematch_available(1));
    assert_eq!(table.refused(1, Command::SetRematch(true)), Refusal::NotNow);
}

/// R7.21: "On the Result screen, where there is no surrender, it sends Leave
/// only and the rules for a gone player apply." Section 7.6, in Result:
/// "otherwise they forfeit when the screen ends."
#[test]
fn r7_21_leaving_on_the_result_screen_sends_leave_only() {
    let mut table = Table::duel(16, fixed_delay(50), PLAIN);
    quick_round(&mut table);
    let sent_before = table.clients[1].sent.len();
    table.ok(1, Command::Leave);
    assert!(table.at_menu(1));
    table.run(FRAME_MS, 300);
    let sent: Vec<_> = types(&table.clients[1].sent[sent_before..])
        .into_iter()
        .filter(|kind| !matches!(kind, MessageType::Ping | MessageType::Pong))
        .collect();
    assert_eq!(sent, vec![MessageType::Leave]);
    // The host's Result screen goes on; the round stays verified.
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Verified)
    );
    assert_eq!(
        table.banner(0),
        Some(Banner::Disconnected { slot: Slot(1) })
    );
    table.run(FRAME_MS, RESULT_MS);
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Left, 1)));
}

/// R7.16: "On Game over each player may send Rematch with wanted yes (and
/// take it back with no). When every player has asked, the host sends Lobby
/// with the same seats, colours and settings and every ready cleared, and
/// all clients return to the lobby. A new Start gives a new match_id."
#[test]
fn r7_16_a_rematch_returns_both_clients_to_the_lobby_and_a_new_start_a_new_match_id() {
    let mut table = Table::duel_lobby(17, fixed_delay(50));
    table.ok(1, Command::SetColour(5));
    table.set_settings(WITH_BANS);
    table.start();
    let first_id = table.match_id(0);
    table.ok(0, Command::Surrender);
    table.run(FRAME_MS, 300);
    assert!(table.end(1).is_some());

    let wants = |table: &Table, client: usize| {
        table.in_match(client, |view| {
            (view.players[0].wants_rematch, view.players[1].wants_rematch)
        })
    };
    table.ok(0, Command::SetRematch(true));
    table.run(FRAME_MS, 300);
    assert_eq!(wants(&table, 0), (true, false));
    assert_eq!(wants(&table, 1), (true, false));
    // Taken back before the other asks: no rematch.
    table.ok(0, Command::SetRematch(false));
    table.ok(1, Command::SetRematch(true));
    table.run(FRAME_MS, 300);
    assert_eq!(wants(&table, 0), (false, true));
    assert_eq!(wants(&table, 1), (false, true));
    assert!(table.end(0).is_some());

    table.ok(0, Command::SetRematch(true));
    table.run(FRAME_MS, 300);
    let mut lobby = joined_lobby(false);
    lobby.settings = WITH_BANS;
    lobby.seats[1].colour = 5;
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));
    assert_eq!(table.lobby(1), Some((Slot(1), lobby)));
    for client in 0..2 {
        assert_eq!(table.banner(client), None);
        assert_eq!(table.sync(client), None);
    }

    table.start();
    assert_ne!(table.match_id(0), first_id);
    assert_eq!(table.match_id(0), table.match_id(1));
    assert_eq!(table.phase(1), Some(PhaseName::Ban));
}

/// Section 13.8: "a rematch", "with the delays of section 7.8". R7.16 under
/// the first run's delays.
#[test]
fn r7_16_a_rematch_returns_both_clients_to_the_lobby_under_delay_and_loss() {
    let mut table = Table::duel_lobby(0x55, LOSSY);
    table.ok(1, Command::SetColour(5));
    table.set_settings(WITH_BANS);
    table.start();
    let first_id = table.match_id(0);
    table.ok(0, Command::Surrender);
    table.until(FRAME_MS, 5_000, "game over on the joiner", |table| {
        table.end(1).is_some()
    });

    let wants = |table: &Table, client: usize| {
        table.in_match(client, |view| {
            (view.players[0].wants_rematch, view.players[1].wants_rematch)
        })
    };
    table.ok(0, Command::SetRematch(true));
    table.until(FRAME_MS, 5_000, "the host's wish on the joiner", |table| {
        wants(table, 1) == (true, false)
    });
    assert_eq!(wants(&table, 0), (true, false));
    // Taken back before the other asks: no rematch.
    table.ok(0, Command::SetRematch(false));
    table.ok(1, Command::SetRematch(true));
    table.until(FRAME_MS, 5_000, "both wishes on both", |table| {
        wants(table, 0) == (false, true) && wants(table, 1) == (false, true)
    });
    // Nothing more is under way.
    table.run(FRAME_MS, 3_000);
    assert_eq!(wants(&table, 0), (false, true));
    assert_eq!(wants(&table, 1), (false, true));

    table.ok(0, Command::SetRematch(true));
    table.until(FRAME_MS, 5_000, "both back in the lobby", |table| {
        table.lobby(0).is_some() && table.lobby(1).is_some()
    });
    let mut lobby = joined_lobby(false);
    lobby.settings = WITH_BANS;
    lobby.seats[1].colour = 5;
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));
    assert_eq!(table.lobby(1), Some((Slot(1), lobby)));
    for client in 0..2 {
        assert_eq!(table.banner(client), None);
        assert_eq!(table.sync(client), None);
        let names = table.clients[client].event_names();
        assert!(!names.contains(&"player_late"), "client {client}");
        assert!(!names.contains(&"connection_lost"), "client {client}");
        assert!(!names.contains(&"protocol_error"), "client {client}");
    }

    table.start();
    assert_ne!(table.match_id(0), first_id);
    assert_eq!(table.match_id(0), table.match_id(1));
    assert_eq!(table.phase(1), Some(PhaseName::Ban));
}

// ---------------------------------------------------------------------------
// A closed connection in each state (section 7.6, R7.13).
// ---------------------------------------------------------------------------

/// What the client that stays shows and writes when the other one of a duel
/// is gone because its connection closed: a banner and a `connection_lost`
/// event.
fn assert_other_is_gone(table: &Table, stays: usize) {
    assert_other_is_gone_with(table, stays, ConnectionLostReason::Closed);
}

/// [`assert_other_is_gone`], with the `connection_lost` event's `reason`.
fn assert_other_is_gone_with(table: &Table, stays: usize, reason: ConnectionLostReason) {
    let other = 1 - stays as u8;
    let banner = if stays == 0 {
        // The host lost one client.
        Banner::Disconnected { slot: Slot(other) }
    } else {
        // A client lost its connection to the host.
        Banner::ConnectionLost
    };
    assert_eq!(table.banner(stays), Some(banner));
    assert!(table.clients[stays].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(other)),
        reason,
    }));
    table.in_match(stays, |view| {
        assert!(view.players[usize::from(other)].gone);
        assert!(!view.players[stays].gone);
    });
}

/// Section 7.6: "In Ban, Build or Reveal, they forfeit at once", seen from
/// the host and from the joiner.
#[test]
fn section_7_6_a_closed_connection_in_ban_or_build_forfeits_at_once() {
    for (settings, state, round) in [(WITH_BANS, PhaseName::Ban, 0), (PLAIN, PhaseName::Build, 1)] {
        for stays in 0..2 {
            let goes = 1 - stays;
            let mut table = Table::duel(20, NONE, settings);
            assert_eq!(table.phase(stays), Some(state));
            table.unplug(goes);
            table.run(FRAME_MS, 2 * FRAME_MS);
            assert_eq!(
                table.end(stays),
                Some(forfeited(goes as u8, OutReason::ConnectionLost, round)),
                "{state:?}, client {stays} stays"
            );
            assert_other_is_gone(&table, stays);
            assert!(table.clients[stays].wrote(&EventKind::Forfeit {
                player: Slot(goes as u8),
                reason: OutReason::ConnectionLost,
            }));
            // "In Game over, the rematch button is disabled."
            assert!(!table.rematch_available(stays));
        }
    }
}

/// Section 7.6, in Reveal: the host holds every commitment, and the other
/// player's connection closes before its plan arrived.
#[test]
fn section_7_6_a_closed_connection_in_reveal_forfeits_at_once() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    let (commit, _) = commit_and_reveal(&match_id, 1, 1, &no_plan());
    wire.say(commit);
    table.ok(0, Command::LockIn);
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Reveal));
    // "A banner says 'Waiting for the other player' until the plans arrive."
    assert_eq!(table.banner(0), Some(Banner::WaitingForOthers));
    drop(wire);
    table.step(FRAME_MS);
    assert_eq!(
        table.end(0),
        Some(forfeited(1, OutReason::ConnectionLost, 1))
    );
}

/// R7.13: "If another player is gone before their last digest arrived, the
/// round is not confirmed: the Result screen shows the result this client
/// computed ..., no LP changes are applied, ... and that player forfeits
/// when the Result screen ends". Section 10.6: "other player disconnected
/// (banner; the battle continues)". R7.21: once the other player of a duel
/// is gone, Surrender is disabled with "The other player has left".
#[test]
fn r7_13_a_closed_connection_in_battle_leaves_the_round_not_confirmed() {
    for stays in 0..2 {
        let goes = 1 - stays;
        let mut table = long_battle(21, NONE);
        table.run(FRAME_MS, 1_000);
        table.unplug(goes);
        table.run(FRAME_MS, 2 * FRAME_MS);
        // The battle continues.
        assert_eq!(table.phase(stays), Some(PhaseName::Battle));
        assert_other_is_gone(&table, stays);
        assert_eq!(
            table.refused(stays, Command::Surrender),
            Refusal::Surrender(SurrenderBlocked::OtherPlayerLeft)
        );
        let tick = table.battle_tick(stays).expect("a battle");
        table.run(FRAME_MS, 1_000);
        assert!(table.battle_tick(stays).expect("a battle") >= tick + 29);

        table.until_results_final(200_000);
        let (confirmation, clock) = table.result(stays).expect("a Result screen");
        assert_eq!(confirmation, Confirmation::NotConfirmed);
        assert!(matches!(clock, ResultClock::Running { .. }));
        assert_eq!(life_points(&table, stays), vec![3_000, 3_000]);
        assert_eq!(table.statuses(stays), vec![AttemptStatus::NotConfirmed]);
        // No digest differed: no mismatch report.
        assert!(table.clients[stays].reports.is_empty());

        table.run(FRAME_MS, RESULT_MS - 100);
        assert_eq!(table.phase(stays), Some(PhaseName::Result));
        table.run(FRAME_MS, 200);
        assert_eq!(
            table.end(stays),
            Some(forfeited(goes as u8, OutReason::ConnectionLost, 1))
        );
        assert_eq!(table.rounds(stays)[0].status, AttemptStatus::NotConfirmed);
        let file = table.clients[stays].files.last().expect("a match file");
        assert_eq!(
            file.rounds[0].attempts[0].status,
            AttemptStatus::NotConfirmed
        );
    }
}

/// Section 7.6, in Result: "A player who is gone after their last digest
/// arrived changes nothing about the round" (R7.13); "otherwise they forfeit
/// when the screen ends."
#[test]
fn section_7_6_a_closed_connection_in_result_forfeits_when_the_screen_ends() {
    for stays in 0..2 {
        let goes = 1 - stays;
        let mut table = Table::duel(22, NONE, PLAIN);
        quick_round(&mut table);
        table.unplug(goes);
        table.run(FRAME_MS, 2 * FRAME_MS);
        assert_eq!(
            table.result(stays).map(|(confirmation, _)| confirmation),
            Some(Confirmation::Verified)
        );
        assert_other_is_gone(&table, stays);
        // The round counts: its LP change stays.
        assert_eq!(life_points(&table, stays), vec![3_000, 2_900]);
        table.run(FRAME_MS, RESULT_MS - 200);
        assert_eq!(table.phase(stays), Some(PhaseName::Result));
        table.run(FRAME_MS, 300);
        assert_eq!(
            table.end(stays),
            Some(forfeited(goes as u8, OutReason::ConnectionLost, 1))
        );
        assert_eq!(table.rounds(stays)[0].status, AttemptStatus::Verified);
        assert_eq!(life_points(&table, stays), vec![3_000, 2_900]);
    }
}

/// Section 7.6: "In Game over, the rematch button is disabled." R7.16:
/// rematch is available "but not once a player is gone".
#[test]
fn section_7_6_a_closed_connection_on_game_over_disables_the_rematch() {
    for stays in 0..2 {
        let goes = 1 - stays;
        let mut table = Table::duel(23, NONE, PLAIN);
        table.ok(0, Command::Surrender);
        table.run(FRAME_MS, 3 * FRAME_MS);
        assert!(table.rematch_available(stays));
        table.ok(stays, Command::SetRematch(true));
        table.unplug(goes);
        table.run(FRAME_MS, 2 * FRAME_MS);
        assert_eq!(table.end(stays), Some(surrendered(0, 1)));
        assert!(!table.rematch_available(stays));
        assert_eq!(
            table.refused(stays, Command::SetRematch(true)),
            Refusal::NotNow
        );
        assert_other_is_gone(&table, stays);
        // "Main menu" still works.
        table.ok(stays, Command::Leave);
        assert!(table.at_menu(stays));
    }
}

/// Section 7.6: "In a match the host tells the others with Gone (reason 1
/// after a Leave, otherwise 2)" is tested with three clients inside the
/// crate. Here: "a client that receives Gone naming itself goes to Game over
/// as the player who forfeited, with that reason, and expects the close
/// that follows."
#[test]
fn section_7_6_a_client_told_it_is_gone_forfeits_with_that_reason() {
    let (mut table, mut host, _) = match_of_wire_host();
    host.say(Message::Gone(wire::Gone {
        from: 0,
        slot: 1,
        reason: GoneReason::Overdue,
    }));
    host.close(CloseCode::Normal);
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Overdue, 1)));
    // It was told why: the host is not gone for it.
    table.in_match(0, |view| {
        assert!(view.players[1].gone);
        assert!(!view.players[0].gone);
    });
    assert_eq!(events_named(&table, 0, "forfeit").len(), 1);
}

/// Section 7.6, Outcome: "Every case shows a banner naming what happened and
/// writes a connection_lost or player_late event and, where they forfeit, a
/// forfeit event." A client that is told it is gone itself writes
/// `connection_lost` about its own slot with the reason it was given, as the
/// host and every other client do, and writes it once: "the close that
/// follows" is expected and adds nothing.
#[test]
fn section_7_6_a_client_told_it_is_gone_writes_connection_lost_once() {
    for (reason, lost, out) in [
        (
            GoneReason::Overdue,
            ConnectionLostReason::Overdue,
            OutReason::Overdue,
        ),
        (
            GoneReason::ProtocolError,
            ConnectionLostReason::ProtocolError,
            OutReason::ProtocolError,
        ),
    ] {
        let (mut table, mut host, _) = match_of_wire_host();
        let gone = Message::Gone(wire::Gone {
            from: 0,
            slot: 1,
            reason,
        });
        host.say(gone.clone());
        table.step(FRAME_MS);
        let written = EventKind::ConnectionLost {
            player: Some(Slot(1)),
            reason: lost,
        };
        assert_eq!(
            events_named(&table, 0, "connection_lost"),
            vec![&written],
            "{reason:?}"
        );
        // Said twice, it is still written once.
        host.say(gone);
        host.close(CloseCode::Normal);
        table.run(FRAME_MS, 3 * FRAME_MS);
        assert_eq!(
            events_named(&table, 0, "connection_lost"),
            vec![&written],
            "{reason:?}"
        );
        assert_eq!(table.end(0), Some(forfeited(1, out, 1)));
        assert_eq!(events_named(&table, 0, "forfeit").len(), 1);
    }
}

// ---------------------------------------------------------------------------
// The waiting allowance (R7.14).
// ---------------------------------------------------------------------------

/// A duel in Build 1 in which client `silent` has just been heard and is
/// then frozen: it says nothing from now on, and its connection stays.
fn duel_with_a_silent_client(silent: usize) -> Table {
    let mut table = Table::duel(30, NONE, PLAIN);
    table.ok(silent, Command::SendChat("still here".to_string()));
    table.run(FRAME_MS, 2 * FRAME_MS);
    table.clients[silent].frozen = true;
    table
}

/// R7.14: "A player is late while ... nothing has arrived from them for more
/// than 5 s ... While a player is late their allowance decreases in real
/// time. When it reaches 0 the player is gone: they forfeit. ... After a
/// player has been late for 2 s, every client that observes it shows the
/// banner 'Waiting for NAME' with the seconds of allowance left." The host
/// observes every other player; every client observes the host.
#[test]
fn r7_14_a_silent_player_is_late_after_5_s_and_gone_after_60_s_more() {
    for observer in 0..2 {
        let silent = 1 - observer;
        let mut table = duel_with_a_silent_client(silent);
        table.run(100, 4_800);
        assert_eq!(late_events(&table, observer, silent as u8), Vec::new());
        assert_eq!(table.banner(observer), None);

        table.run(100, 400);
        let late = late_events(&table, observer, silent as u8);
        assert_eq!(late.len(), 1);
        assert!(late[0].0);
        assert!((59_700..=60_000).contains(&late[0].1), "{late:?}");
        assert_eq!(table.banner(observer), None);

        // Late for 2 s at 7 s of silence.
        table.run(100, 1_600);
        assert_eq!(table.banner(observer), None);
        table.run(100, 400);
        let Some(Banner::WaitingFor {
            slot,
            allowance_left_ms,
        }) = table.banner(observer)
        else {
            panic!("no banner: {:?}", table.banner(observer));
        };
        assert_eq!(slot, Slot(silent as u8));
        // 7.2 s of silence: late for 2.2 s.
        assert!((57_600..=58_000).contains(&allowance_left_ms));

        // 64.7 s of silence: 59.7 s of the allowance are used up.
        table.run(100, 57_500);
        assert_eq!(table.end(observer), None);
        assert!(
            matches!(table.banner(observer), Some(Banner::WaitingFor { allowance_left_ms, .. }) if allowance_left_ms <= 500)
        );
        table.run(100, 600);
        assert_eq!(
            table.end(observer),
            Some(forfeited(silent as u8, OutReason::Overdue, 1)),
            "client {observer} observes"
        );
        let me = &table.clients[observer];
        assert!(me.wrote(&EventKind::ConnectionLost {
            player: Some(Slot(silent as u8)),
            reason: ConnectionLostReason::Overdue,
        }));
        assert!(me.wrote(&EventKind::Forfeit {
            player: Slot(silent as u8),
            reason: OutReason::Overdue,
        }));
        // The observer closed the connection.
        assert!(matches!(
            me.requests.last(),
            Some(TransportRequest::Close { .. })
        ));
    }
}

/// R7.14: the host "announces it with Gone (reason 3), sent to everyone,
/// the overdue player included, before closing that connection".
#[test]
fn r7_14_the_host_says_gone_with_reason_3_to_the_overdue_player_and_closes() {
    let (mut table, mut wire, _) = match_with_wire(PLAIN);
    wire.ping(1);
    table.run(500, 64_000);
    wire.poll();
    assert_eq!(wire.closed, None);
    table.run(500, 2_000);
    let heard = wire.take();
    assert_eq!(
        heard.last(),
        Some(&Message::Gone(wire::Gone {
            from: 0,
            slot: 1,
            reason: GoneReason::Overdue,
        }))
    );
    assert_eq!(wire.closed_with(), Some(0));
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Overdue, 1)));
}

/// R7.14: "every player has an allowance of 60 s for the whole match. It
/// only runs down, and only while the match is waiting on that player."
/// Section 13.2: `player_late` is written "when they stop being late" too.
#[test]
fn r7_14_the_allowance_only_runs_down_while_a_player_is_late() {
    let mut table = duel_with_a_silent_client(1);
    // 10 s of silence: late for 5 s.
    table.run(100, 10_000);
    assert!(matches!(
        table.banner(0),
        Some(Banner::WaitingFor { slot: Slot(1), .. })
    ));
    table.clients[1].frozen = false;
    table.run(FRAME_MS, 5 * FRAME_MS);
    assert_eq!(table.banner(0), None);
    let late = late_events(&table, 0, 1);
    assert_eq!(late.len(), 2);
    assert!(!late[1].0);
    assert!((54_700..=55_100).contains(&late[1].1), "{late:?}");

    // Not late: nothing runs down.
    table.run(100, 20_000);
    assert_eq!(late_events(&table, 0, 1).len(), 2);

    // Silent again: late after 5 s, with what was left.
    table.ok(1, Command::SendChat("back".to_string()));
    table.run(FRAME_MS, 2 * FRAME_MS);
    table.clients[1].frozen = true;
    table.run(100, 7_200);
    let Some(Banner::WaitingFor {
        allowance_left_ms, ..
    }) = table.banner(0)
    else {
        panic!("no banner: {:?}", table.banner(0));
    };
    assert!((52_300..=53_000).contains(&allowance_left_ms));
    let late = late_events(&table, 0, 1);
    assert_eq!(late.len(), 3);
    assert!(late[2].0);
}

/// R7.14: "While a player is late their allowance decreases in real time
/// ... When it reaches 0 the player is gone: they forfeit." That holds too
/// when the last of the allowance is counted in the very update in which the
/// player is heard again: the time they were late for is charged, it brings
/// the allowance to 0, and they are gone.
///
/// The player is late for silence only: after a digest of theirs differed,
/// their last one is not missed for 185 s (case 4), and the plans are in.
#[test]
fn r7_14_an_allowance_that_reaches_0_as_the_player_is_heard_again_makes_them_gone() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    exchange_nothing(&mut table, &mut wire, &match_id, 1);
    wire.say(digest(1, 0, false, 0xEE));
    table.until(100, 66_000, "200 ms of allowance left", |table| {
        matches!(
            table.banner(0),
            Some(Banner::WaitingFor { slot: Slot(1), allowance_left_ms }) if allowance_left_ms <= 200
        )
    });
    wire.poll();
    assert_eq!(wire.closed, None);
    assert_eq!(late_events(&table, 0, 1).len(), 1);

    // Heard again, 500 ms later: more than what was left.
    wire.take();
    wire.ping(1);
    table.step(500);
    assert_eq!(
        wire.take().last(),
        Some(&Message::Gone(wire::Gone {
            from: 0,
            slot: 1,
            reason: GoneReason::Overdue,
        }))
    );
    assert_eq!(wire.closed_with(), Some(0));
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(1)),
        reason: ConnectionLostReason::Overdue,
    }));
    // Gone, not "no longer late with nothing left".
    assert_eq!(late_events(&table, 0, 1).len(), 1);
    // R7.13: gone before their last digest, they forfeit when the Result
    // screen ends.
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::NotConfirmed)
    );
    table.run(500, RESULT_MS + 500);
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Overdue, 1)));
}

/// R7.14, case 2: "their Commit is missing and the phase's timer ended more
/// than 5 s ago". The player is alive: it keeps sending keep-alives.
#[test]
fn r7_14_a_missing_commit_makes_a_player_late_5_s_after_the_timer_ended() {
    let (mut table, mut wire, _) = match_with_wire(PLAIN);
    // The build phase lasts 60 s (section 4.2).
    run_alive(&mut table, &mut wire, 1, 500, 64_000);
    assert_eq!(late_events(&table, 0, 1), Vec::new());
    assert_eq!(table.banner(0), Some(Banner::WaitingForOthers));
    run_alive(&mut table, &mut wire, 1, 500, 2_000);
    assert_eq!(late_events(&table, 0, 1).len(), 1);
    run_alive(&mut table, &mut wire, 1, 500, 58_000);
    assert_eq!(table.end(0), None);
    run_alive(&mut table, &mut wire, 1, 500, 2_000);
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Overdue, 1)));
}

/// R7.14, case 3: "their Reveal is missing and every commitment has been in
/// for more than 5 s".
#[test]
fn r7_14_a_missing_reveal_makes_a_player_late_5_s_after_every_commitment() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    let (commit, _) = commit_and_reveal(&match_id, 1, 1, &no_plan());
    wire.say(commit);
    table.ok(0, Command::LockIn);
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Reveal));
    run_alive(&mut table, &mut wire, 1, 500, 4_500);
    assert_eq!(late_events(&table, 0, 1), Vec::new());
    run_alive(&mut table, &mut wire, 1, 500, 1_000);
    assert_eq!(late_events(&table, 0, 1).len(), 1);
    run_alive(&mut table, &mut wire, 1, 500, 59_000);
    assert_eq!(table.end(0), None);
    run_alive(&mut table, &mut wire, 1, 500, 1_500);
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Overdue, 1)));
}

/// R7.14, case 4: "their last digest is missing and the observer's own
/// battle ended more than 5 s ago". R7.13 then: the round is not confirmed,
/// and the player forfeits when the Result screen ends.
#[test]
fn r7_14_a_missing_last_digest_makes_a_player_late_5_s_after_the_battle_ended() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    exchange_nothing(&mut table, &mut wire, &match_id, 1);
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(
        table.result(0),
        Some((Confirmation::Checking, ResultClock::NotStarted))
    );
    run_alive(&mut table, &mut wire, 1, 500, 4_500);
    assert_eq!(late_events(&table, 0, 1), Vec::new());
    run_alive(&mut table, &mut wire, 1, 500, 1_000);
    assert_eq!(late_events(&table, 0, 1).len(), 1);
    run_alive(&mut table, &mut wire, 1, 500, 59_000);
    assert_eq!(
        table.result(0),
        Some((Confirmation::Checking, ResultClock::NotStarted))
    );
    run_alive(&mut table, &mut wire, 1, 500, 1_500);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::NotConfirmed)
    );
    table.run(500, RESULT_MS + 500);
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Overdue, 1)));
    assert!(table.clients[0].reports.is_empty());
}

/// R7.14, case 4: "(more than the match's longest battle plus 5 s ago, 185
/// s to start, if one of their digests already differed in this attempt
/// ...)". R7.13: "This also holds if that player's
/// earlier digests had differed (there is nobody left to replay with; the
/// mismatch report is still written)."
#[test]
fn r7_14_after_a_differing_digest_the_last_one_is_given_185_s() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    exchange_nothing(&mut table, &mut wire, &match_id, 1);
    wire.say(digest(1, 0, false, 0xEE));
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(table.sync(0), Some(SyncLine::ResultsDiffer));
    assert!(table.clients[0].events.iter().any(|event| matches!(
        event.kind,
        EventKind::DigestReceived {
            player: Slot(1),
            same: false,
            ..
        }
    )));
    run_alive(&mut table, &mut wire, 1, 500, 184_500);
    assert_eq!(late_events(&table, 0, 1), Vec::new());
    run_alive(&mut table, &mut wire, 1, 500, 1_000);
    assert_eq!(late_events(&table, 0, 1).len(), 1);
    run_alive(&mut table, &mut wire, 1, 500, 59_000);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Checking)
    );
    run_alive(&mut table, &mut wire, 1, 500, 1_500);
    // Not confirmed, not "not verified": there is nobody left to replay
    // with.
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::NotConfirmed)
    );
    let reports = &table.clients[0].reports;
    assert_eq!(reports.len(), 1);
    assert_eq!(
        reports[0]
            .match_file
            .rounds
            .last()
            .and_then(|round| round.attempts.last())
            .map(|attempt| attempt.status),
        Some(AttemptStatus::NotConfirmed)
    );
    assert_eq!(events_named(&table, 0, "mismatch").len(), 1);
    table.run(500, RESULT_MS + 500);
    assert_eq!(table.end(0), Some(forfeited(1, OutReason::Overdue, 1)));
}

/// R7.14, case 5: "they are the host, and a Phase it owes is missing more
/// than 5 s after it was due: ... the one after a Result screen (due when
/// the observer's screen was done, R7.22)."
#[test]
fn r7_14_a_host_that_owes_a_phase_is_late_5_s_after_it_was_due() {
    let (mut table, mut host, match_id) = match_of_wire_host();
    exchange_nothing(&mut table, &mut host, &match_id, 0);
    table.run(FRAME_MS, 4 * FRAME_MS);
    echo_digests(&mut host, 0);
    table.step(FRAME_MS);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Verified)
    );
    // The screen's 10 s, with no Continue from the host.
    run_alive(&mut table, &mut host, 0, 100, RESULT_MS + 100);
    assert_eq!(
        table.result(0),
        Some((Confirmation::Verified, ResultClock::WaitingForHost))
    );
    run_alive(&mut table, &mut host, 0, 100, 4_700);
    assert_eq!(late_events(&table, 0, 0), Vec::new());
    run_alive(&mut table, &mut host, 0, 100, 500);
    assert_eq!(late_events(&table, 0, 0).len(), 1);
    run_alive(&mut table, &mut host, 0, 500, 59_000);
    assert_eq!(table.end(0), None);
    run_alive(&mut table, &mut host, 0, 500, 1_500);
    // "Every client observes the host ..., decides by itself, and closes
    // its connection." The host is gone, as overdue.
    assert_eq!(host.closed_with(), Some(0));
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(0)),
        reason: ConnectionLostReason::Overdue,
    }));
    table.in_match(0, |view| assert!(view.players[0].gone));
    assert_eq!(table.banner(0), Some(Banner::ConnectionLost));
    // Section 7.6, Outcome, in Result: "otherwise they forfeit when the
    // screen ends." This client's screen had ended, and it was waiting for
    // the host: the host forfeits at once, which ends a duel with the
    // remaining player as winner (R7.13).
    assert!(table.clients[0].wrote(&EventKind::Forfeit {
        player: Slot(0),
        reason: OutReason::Overdue,
    }));
    assert_eq!(table.phase(0), Some(PhaseName::GameOver));
    assert_eq!(table.end(0), Some(forfeited(0, OutReason::Overdue, 1)));
    // The round counted, and the match file holds the outcome.
    assert_eq!(table.rounds(0)[0].status, AttemptStatus::Verified);
    let file = table.clients[0].files.last().expect("a match file");
    assert_eq!(file.outcome, MatchOutcome::Won);
    assert!(!table.rematch_available(0));
}

/// Section 7.6, Outcome, in Result: "otherwise they forfeit when the screen
/// ends." A joiner whose own screen has ended shows "Waiting for the
/// host..." (R7.22); when the host's connection closes in that window, the
/// host forfeits at once: the screen that would have applied the forfeit is
/// over, and nothing else is coming.
#[test]
fn section_7_6_a_host_gone_after_the_joiners_result_screen_ended_forfeits_at_once() {
    let mut table = Table::duel(24, NONE, PLAIN);
    quick_round(&mut table);
    // The host's game stalls: it says nothing more, and its connection
    // stays for now.
    table.clients[0].frozen = true;
    table.run(FRAME_MS, RESULT_MS + 100);
    assert_eq!(
        table.result(1),
        Some((Confirmation::Verified, ResultClock::WaitingForHost))
    );
    assert_eq!(table.end(1), None);
    table.unplug(0);
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_other_is_gone(&table, 1);
    assert!(table.clients[1].wrote(&EventKind::Forfeit {
        player: Slot(0),
        reason: OutReason::ConnectionLost,
    }));
    assert_eq!(
        table.end(1),
        Some(forfeited(0, OutReason::ConnectionLost, 1))
    );
    // The round counted: its LP change stays.
    assert_eq!(table.rounds(1)[0].status, AttemptStatus::Verified);
    assert_eq!(life_points(&table, 1), vec![3_000, 2_900]);
    assert_eq!(events_named(&table, 1, "forfeit").len(), 1);
}

/// The other half of case 5: a `Phase` that arrives in time starts the next
/// round, and the host was never late.
#[test]
fn r7_7_a_phase_from_the_host_starts_the_next_build_phase_on_a_joiner() {
    let (mut table, mut host, match_id) = match_of_wire_host();
    exchange_nothing(&mut table, &mut host, &match_id, 0);
    table.run(FRAME_MS, 4 * FRAME_MS);
    echo_digests(&mut host, 0);
    table.step(FRAME_MS);
    // "A Phase that arrives while the Result screen is still counting ends
    // the screen at once" (R7.22).
    assert!(matches!(
        table.result(0),
        Some((Confirmation::Verified, ResultClock::Running { .. }))
    ));
    host.say(phase(2, 0, PhaseKind::Build));
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    assert_eq!(table.in_match(0, |view| view.state.round), 2);
    assert_eq!(late_events(&table, 0, 0), Vec::new());
    assert_eq!(host.closed_with(), None);
}

// ---------------------------------------------------------------------------
// Bad input and unexpected messages at the host (R7.3, R7.4, R7.19, R7.20).
// ---------------------------------------------------------------------------

/// R7.19: "a first message to the host that is not Hello" is a protocol
/// error; R7.3: "the receiver closes that connection with the close code 1,
/// 'protocol error', logs it, and does not panic".
#[test]
fn r7_19_a_first_message_that_is_not_hello_closes_the_connection_with_code_1() {
    let mut table = Table::new(1);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.say(Message::SetReady(wire::SetReady {
        from: 1,
        ready: true,
    }));
    table.step(FRAME_MS);
    assert_eq!(wire.closed_with(), Some(1));
    assert_eq!(wire.take(), Vec::new());
    assert!(
        table.clients[host]
            .events
            .iter()
            .any(|event| matches!(event.kind, EventKind::ProtocolError { player: None, .. }))
    );
    let (_, lobby) = table.lobby(host).expect("the lobby");
    assert_eq!(lobby.seats[1], empty_seat(1));
}

/// R7.3: bytes that are no message: a wrong start, a reserved byte, an
/// unknown type, a truncated payload, bytes left over.
#[test]
fn r7_3_bytes_that_are_no_message_close_the_connection_with_code_1() {
    let hello = encode_message(&Message::Hello(wire::Hello {
        from: 255,
        game_version: VERSION.to_string(),
        name: "Player 2".to_string(),
        shares: false,
    }));
    let mut reserved = hello.clone();
    reserved[7] = 1;
    let mut unknown = hello.clone();
    unknown[6] = 99;
    let mut leftover = hello.clone();
    leftover.push(0);
    let inputs: Vec<Vec<u8>> = vec![
        Vec::new(),
        b"hello".to_vec(),
        vec![0; 12],
        vec![0xFF; 400],
        reserved,
        unknown,
        hello[..hello.len() - 1].to_vec(),
        leftover,
    ];
    for bytes in inputs {
        // As a first message, and from a seated player.
        let mut table = Table::new(1);
        let host = table.add();
        let invite = table.host(host, "Player 1");
        let mut wire = Wire::joiner(&table.network, &invite);
        table.step(FRAME_MS);
        wire.say_bytes(&bytes);
        table.step(FRAME_MS);
        assert_eq!(wire.closed_with(), Some(1), "{bytes:?}");

        let (mut table, mut wire) = lobby_with_wire();
        wire.say_bytes(&bytes);
        table.step(FRAME_MS);
        assert_eq!(wire.closed_with(), Some(1), "{bytes:?}");
        let (_, lobby) = table.lobby(0).expect("the lobby");
        assert_eq!(lobby.seats[1], empty_seat(1));
    }
}

/// R7.4: "The host checks that from on every message from a client is that
/// client's slot, and treats anything else as a protocol error." R7.19:
/// host-only types arriving at the host, and Hello a second time. In the
/// lobby the seat is emptied and no Gone is sent (section 7.6).
#[test]
fn r7_19_protocol_errors_of_a_seated_client_in_the_lobby() {
    let lobby = joined_lobby(false);
    let bad: Vec<Message> = vec![
        Message::SetReady(wire::SetReady {
            from: 0,
            ready: true,
        }),
        Message::Chat(wire::Chat {
            from: 2,
            text: "hello".to_string(),
        }),
        Message::Hello(wire::Hello {
            from: 255,
            game_version: VERSION.to_string(),
            name: "Player 2".to_string(),
            shares: false,
        }),
        Message::Welcome(wire::Welcome {
            from: 1,
            your_slot: 1,
            lobby: lobby.clone(),
        }),
        Message::Refuse(wire::Refuse {
            from: 1,
            reason: RefuseReason::MatchFull,
            host_version: VERSION.to_string(),
        }),
        Message::Lobby(wire::Lobby {
            from: 1,
            lobby: lobby.clone(),
        }),
        Message::Start(wire::Start {
            from: 1,
            match_id: MatchId([1; 16]),
            lobby,
        }),
        Message::Phase(wire::Phase {
            from: 1,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
        }),
        Message::Gone(wire::Gone {
            from: 1,
            slot: 0,
            reason: GoneReason::Left,
        }),
    ];
    for message in bad {
        let (mut table, mut wire) = lobby_with_wire();
        wire.say(message.clone());
        table.step(FRAME_MS);
        assert_eq!(wire.closed_with(), Some(1), "{message:?}");
        assert_eq!(wire.take(), Vec::new(), "{message:?}");
        assert_eq!(
            table.lobby(0),
            Some((
                Slot(0),
                duel_lobby(PLAIN, [person_seat(0, "Player 1", 1, false), empty_seat(1)])
            )),
            "{message:?}"
        );
        let me = &table.clients[0];
        assert!(me.events.iter().any(|event| matches!(
            event.kind,
            EventKind::ProtocolError {
                player: Some(Slot(1)),
                ..
            }
        )));
        assert!(me.wrote(&EventKind::ConnectionLost {
            player: Some(Slot(1)),
            reason: ConnectionLostReason::ProtocolError,
        }));
        // What the client said is not shown either.
        assert_eq!(table.chat(0), Vec::new());
    }
}

/// R7.20: "A client that commits a protocol error is disconnected by the
/// host, which sends Gone (reason 4) to everyone: that player forfeits."
/// The cases are the first row of the table of R7.19 that a client can
/// reach in a match.
#[test]
fn r7_20_a_protocol_error_in_a_match_forfeits_with_gone_reason_4() {
    let id = MatchId([0; 16]);
    let (commit, reveal) = commit_and_reveal(&id, 1, 1, &no_plan());
    let commit_of = |round: u32, attempt: u8| {
        let Message::Commit(commit) = commit.clone() else {
            unreachable!()
        };
        Message::Commit(wire::Commit {
            round,
            attempt,
            ..commit
        })
    };
    let reveal_of = |round: u32, attempt: u8| {
        let Message::Reveal(reveal) = reveal.clone() else {
            unreachable!()
        };
        Message::Reveal(wire::Reveal {
            round,
            attempt,
            ..reveal
        })
    };
    let digest_of = |round: u32, attempt: u8, tick: u32, last: bool| {
        Message::Digest(wire::Digest {
            board: 0,
            from: 1,
            round,
            attempt,
            tick,
            last,
            digest: StateDigest([3; 16]),
        })
    };
    // Each case: what is said first without offence, then the offence.
    let cases: Vec<(&str, Vec<Message>, Message)> = vec![
        (
            "a second Commit for the same round and phase",
            vec![commit_of(1, 0)],
            commit_of(1, 0),
        ),
        (
            "a second Reveal for the same round and phase",
            vec![commit_of(1, 0), reveal_of(1, 0)],
            reveal_of(1, 0),
        ),
        (
            "a second Digest for the same round, attempt and tick",
            vec![digest_of(1, 0, 30, false)],
            digest_of(1, 0, 30, false),
        ),
        (
            "a Digest whose tick is not a multiple of 30 and that is not last",
            Vec::new(),
            digest_of(1, 0, 31, false),
        ),
        (
            "a Digest whose tick is over 5,400",
            Vec::new(),
            digest_of(1, 0, 5_430, false),
        ),
        (
            "a last Digest whose tick is over 5,400",
            Vec::new(),
            digest_of(1, 0, 5_401, true),
        ),
        (
            "a Commit for a round that has not started",
            Vec::new(),
            commit_of(2, 0),
        ),
        (
            "a Reveal for a round that has not started",
            Vec::new(),
            reveal_of(2, 0),
        ),
        (
            "a Digest for a round that has not started",
            Vec::new(),
            digest_of(2, 0, 0, false),
        ),
        (
            "a Digest for an attempt that has not started",
            Vec::new(),
            digest_of(1, 1, 0, false),
        ),
        (
            "a Continue for a round that has not started",
            Vec::new(),
            Message::Continue(wire::Continue {
                from: 1,
                round: 2,
                attempt: 0,
            }),
        ),
        (
            "a Commit whose attempt is not 0",
            Vec::new(),
            commit_of(1, 1),
        ),
        (
            "a Reveal whose attempt is not 0",
            Vec::new(),
            reveal_of(1, 1),
        ),
        (
            "a from that is not the sender's slot",
            Vec::new(),
            Message::Speed(wire::Speed {
                from: 0,
                speed: BattleSpeed::X2,
            }),
        ),
        (
            "a host-only type",
            Vec::new(),
            Message::Phase(wire::Phase {
                from: 1,
                round: 2,
                attempt: 0,
                phase: PhaseKind::Build,
            }),
        ),
        (
            "SetColour with a colour outside 1 to 8",
            Vec::new(),
            Message::SetColour(wire::SetColour { from: 1, colour: 9 }),
        ),
    ];
    for (name, before, offence) in cases {
        let (mut table, mut wire, _) = match_with_wire(PLAIN);
        for message in before {
            wire.say(message);
        }
        table.step(FRAME_MS);
        assert_eq!(table.end(0), None, "{name}");
        wire.poll();
        assert_eq!(wire.closed, None, "{name}");
        wire.take();

        wire.say(offence);
        table.step(FRAME_MS);
        assert_eq!(
            wire.take(),
            vec![Message::Gone(wire::Gone {
                from: 0,
                slot: 1,
                reason: GoneReason::ProtocolError,
            })],
            "{name}"
        );
        assert_eq!(wire.closed_with(), Some(1), "{name}");
        assert_eq!(
            table.end(0),
            Some(forfeited(1, OutReason::ProtocolError, 1)),
            "{name}"
        );
        let me = &table.clients[0];
        assert!(me.wrote(&EventKind::Forfeit {
            player: Slot(1),
            reason: OutReason::ProtocolError,
        }));
        assert_eq!(events_named(&table, 0, "protocol_error").len(), 1, "{name}");
    }
}

/// R7.19, the second row: what is ignored. The connection stays, the match
/// goes on, and a keep-alive is still answered.
#[test]
fn r7_19_messages_about_something_over_are_ignored() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    let (_, reveal) = commit_and_reveal(&match_id, 1, 1, &no_plan());
    let Message::Reveal(reveal) = reveal else {
        unreachable!()
    };
    let ignored = vec![
        // "SetColour, SetReady or SetName after Start".
        Message::SetReady(wire::SetReady {
            from: 1,
            ready: false,
        }),
        Message::SetName(wire::SetName {
            from: 1,
            name: "Wren".to_string(),
        }),
        Message::SetColour(wire::SetColour { from: 1, colour: 6 }),
        // "Anything about a round, attempt or phase that is already over":
        // round 0 is the ban phase's.
        Message::Commit(wire::Commit {
            from: 1,
            round: 0,
            attempt: 0,
            phase: PhaseKind::Ban,
            commitment: protocol::Commitment([1; 32]),
        }),
        Message::Reveal(wire::Reveal {
            round: 0,
            phase: PhaseKind::Ban,
            ..reveal
        }),
        Message::Digest(wire::Digest {
            from: 1,
            round: 0,
            attempt: 0,
            board: 0,
            tick: 0,
            last: false,
            digest: StateDigest([1; 16]),
        }),
        Message::Continue(wire::Continue {
            from: 1,
            round: 0,
            attempt: 0,
        }),
    ];
    for message in ignored {
        wire.say(message);
    }
    wire.say(Message::Ping(wire::Ping { from: 1, n: 5 }));
    table.step(FRAME_MS);
    assert_eq!(
        wire.take_all(),
        vec![Message::Pong(wire::Pong { from: 0, n: 5 })]
    );
    assert_eq!(wire.closed, None);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    table.in_match(0, |view| assert_eq!(view.players[1].colour, 2));
    assert!(table.clients[0].events.iter().all(|event| !matches!(
        event.kind.name(),
        "protocol_error" | "plan_committed" | "digest_received"
    )));
}

/// R7.19, the second row: "a match message (Phase, Commit, Reveal, Digest,
/// Continue, Surrender, Speed) in the lobby or after the receiver reached
/// Game over" and "a Rematch that arrives when the receiver is back in the
/// lobby" are ignored. (`Phase` is the host's alone: from a client it is a
/// protocol error whatever else holds.)
#[test]
fn r7_19_match_messages_in_the_lobby_and_after_game_over_are_ignored() {
    let id = MatchId([0; 16]);
    let (commit, reveal) = commit_and_reveal(&id, 1, 1, &no_plan());
    let match_messages = vec![
        commit,
        reveal,
        digest(1, 0, false, 1),
        Message::Continue(wire::Continue {
            from: 1,
            round: 1,
            attempt: 0,
        }),
        Message::Surrender(wire::Surrender { from: 1 }),
        Message::Speed(wire::Speed {
            from: 1,
            speed: BattleSpeed::X2,
        }),
    ];

    let (mut table, mut wire) = lobby_with_wire();
    for message in &match_messages {
        wire.say(message.clone());
    }
    wire.say(Message::Rematch(wire::Rematch {
        from: 1,
        wanted: true,
    }));
    wire.say(Message::Ping(wire::Ping { from: 1, n: 5 }));
    table.step(FRAME_MS);
    assert_eq!(
        wire.take_all(),
        vec![Message::Pong(wire::Pong { from: 0, n: 5 })]
    );
    assert_eq!(wire.closed, None);
    assert_eq!(table.lobby(0), Some((Slot(0), joined_lobby(false))));

    let (mut table, mut wire, _) = match_with_wire(PLAIN);
    table.ok(0, Command::Surrender);
    table.step(FRAME_MS);
    wire.take_all();
    let events_before = table.clients[0].events.len();
    for message in &match_messages {
        wire.say(message.clone());
    }
    wire.say(Message::Ping(wire::Ping { from: 1, n: 5 }));
    table.step(FRAME_MS);
    assert_eq!(
        wire.take_all(),
        vec![Message::Pong(wire::Pong { from: 0, n: 5 })]
    );
    assert_eq!(wire.closed, None);
    assert_eq!(table.end(0), Some(surrendered(0, 1)));
    assert_eq!(table.clients[0].events.len(), events_before);
}

/// R7.19, the third row: "Reveal before the receiver has every Commit" is
/// "kept, and handled when the receiver gets there".
#[test]
fn r7_19_a_reveal_that_arrives_before_every_commit_is_kept() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    let (commit, reveal) = commit_and_reveal(&match_id, 1, 1, &no_plan());
    wire.say(commit);
    wire.say(reveal);
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    wire.poll();
    assert_eq!(wire.closed, None);
    table.ok(0, Command::LockIn);
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(table.battle_of(0), Some((1, 0)));
    assert!(table.clients[0].event_names().contains(&"battle_started"));
}

/// R7.19, the third row: "Digest for the current round and attempt at a
/// tick the receiver's battle has not reached (handled when it gets there,
/// or as a difference if its battle ends first, section 7.5)". Section 7.5:
/// a received digest that has no counterpart "counts as differing at the
/// lower of its own tick and the client's final tick, and is judged once
/// the client's own battle has ended". Section 13.2: it "is written with
/// same false once the local battle has ended".
#[test]
fn r7_19_a_digest_for_a_tick_not_reached_is_kept_and_one_with_no_counterpart_differs() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    // While the host is still building: kept.
    wire.say(digest(1, 60, false, 0xAB));
    table.step(FRAME_MS);
    wire.poll();
    assert_eq!(wire.closed, None);
    assert_eq!(events_named(&table, 0, "digest_received").len(), 0);

    // The host's battle has no units: it ends at tick 1, before tick 60.
    exchange_nothing(&mut table, &mut wire, &match_id, 1);
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Result));
    let received: Vec<_> = table.clients[0]
        .events
        .iter()
        .filter(|event| event.kind.name() == "digest_received")
        .collect();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].context.tick, Some(60));
    assert_eq!(
        received[0].kind,
        EventKind::DigestReceived {
            board: 0,
            player: Slot(1),
            last: false,
            digest: StateDigest([0xAB; 16]),
            same: false,
        }
    );
    assert_eq!(table.sync(0), Some(SyncLine::ResultsDiffer));

    // Its last digest, for another tick than the host's final one: with
    // every last digest in, the round is not verified, and the first bad
    // tick is the lower of 60 and the final tick 1.
    wire.say(digest(1, 90, true, 0xAC));
    table.step(FRAME_MS);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::NotVerified)
    );
    let mismatch = table.clients[0]
        .events
        .iter()
        .find(|event| event.kind.name() == "mismatch")
        .expect("a mismatch event");
    assert_eq!(mismatch.context.tick, Some(1));
    assert_eq!(table.clients[0].reports.len(), 1);
    assert_eq!(table.clients[0].reports[0].digests.len(), 4);
}

/// R7.19, the third row: "Rematch before the receiver reached Game over" is
/// kept.
#[test]
fn r7_19_a_rematch_that_arrives_before_game_over_is_kept() {
    let (mut table, mut wire, _) = match_with_wire(PLAIN);
    wire.say(Message::Rematch(wire::Rematch {
        from: 1,
        wanted: true,
    }));
    table.step(FRAME_MS);
    table.in_match(0, |view| assert!(!view.players[1].wants_rematch));
    wire.say(Message::Surrender(wire::Surrender { from: 1 }));
    table.step(FRAME_MS);
    assert_eq!(table.end(0), Some(surrendered(1, 1)));
    table.in_match(0, |view| assert!(view.players[1].wants_rematch));
    // The host passed the surrender on to the sender (R7.21).
    assert_eq!(
        wire.take(),
        vec![Message::Surrender(wire::Surrender { from: 1 })]
    );
}

/// Section 7.5 and R7.20: the bare client's digests that agree verify the
/// round, and the host's `Phase` follows its Result screen.
#[test]
fn section_7_5_a_round_is_verified_when_every_digest_agrees() {
    let (mut table, mut wire, match_id) = match_with_wire(PLAIN);
    exchange_nothing(&mut table, &mut wire, &match_id, 1);
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(
        table.result(0),
        Some((Confirmation::Checking, ResultClock::NotStarted))
    );
    echo_digests(&mut wire, 1);
    table.step(FRAME_MS);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Verified)
    );
    assert_eq!(table.sync(0), Some(SyncLine::InSync { tick: 1 }));
    wire.say(Message::Continue(wire::Continue {
        from: 1,
        round: 1,
        attempt: 0,
    }));
    table.ok(0, Command::Continue);
    table.step(FRAME_MS);
    let heard = wire.take();
    assert_eq!(first_phase(&heard), Some((2, 0, PhaseKind::Build)));
    assert_eq!(table.phase(0), Some(PhaseName::Build));
}

// ---------------------------------------------------------------------------
// Unexpected messages at a client (R7.19, R7.20).
// ---------------------------------------------------------------------------

/// R7.19: "Lobby before Welcome" is a protocol error; R7.20: "A client that
/// receives a malformed message from the host treats it as a protocol error
/// by the host and closes the connection".
#[test]
fn r7_19_lobby_before_welcome_is_a_protocol_error_of_the_host() {
    let (mut table, mut host) = joiner_with_wire_host();
    host.say(Message::Lobby(wire::Lobby {
        from: 0,
        lobby: joined_lobby(false),
    }));
    table.step(FRAME_MS);
    assert_eq!(host.closed_with(), Some(1));
    assert!(table.at_menu(0));
    table.online(0, |online| {
        assert_ne!(online.joining, JoinState::Connecting);
    });
    assert!(table.clients[0].event_names().contains(&"protocol_error"));
}

/// R7.19: "a host-only type whose from is not the host's slot 0" is a
/// protocol error, and `Refuse` is a host-only type: before `Welcome` too, a
/// `Refuse` that does not come from slot 0 is not the host's answer to
/// `Hello`. The joiner closes with code 1 and is not told "That match is
/// full."
#[test]
fn r7_19_a_refuse_before_welcome_whose_from_is_not_0_is_a_protocol_error_of_the_host() {
    let (mut table, mut host) = joiner_with_wire_host();
    host.say(Message::Refuse(wire::Refuse {
        from: 3,
        reason: RefuseReason::MatchFull,
        host_version: VERSION.to_string(),
    }));
    table.step(FRAME_MS);
    assert_eq!(host.closed_with(), Some(1));
    assert!(table.at_menu(0));
    table.online(0, |online| {
        assert!(
            matches!(
                online.joining,
                JoinState::Failed { failure, .. } if failure != JoinFailure::Full
            ),
            "{:?}",
            online.joining
        );
    });
    let me = &table.clients[0];
    assert_eq!(events_named(&table, 0, "protocol_error").len(), 1);
    assert!(!me.wrote(&EventKind::JoinFailed {
        reason: JoinFailure::Full,
    }));
}

/// R7.19 at a client in the lobby: a client-only type, a second Welcome, a
/// Refuse after Welcome, a host-only type whose from is not 0, and a first
/// Phase after Start that is not the one that follows (R7.7). The host is
/// then gone for the client, which in the lobby means the main menu.
#[test]
fn r7_19_protocol_errors_of_the_host_in_the_lobby() {
    let lobby = joined_lobby(false);
    let start = Message::Start(wire::Start {
        from: 0,
        match_id: MatchId([2; 16]),
        lobby: joined_lobby(true),
    });
    let cases: Vec<Vec<Message>> = vec![
        vec![Message::Hello(wire::Hello {
            from: 255,
            game_version: VERSION.to_string(),
            name: "Player 1".to_string(),
            shares: false,
        })],
        vec![Message::SetColour(wire::SetColour { from: 0, colour: 3 })],
        vec![Message::SetReady(wire::SetReady {
            from: 0,
            ready: true,
        })],
        vec![Message::SetName(wire::SetName {
            from: 0,
            name: "Wren".to_string(),
        })],
        vec![Message::Leave(wire::Leave { from: 0 })],
        vec![Message::Welcome(wire::Welcome {
            from: 0,
            your_slot: 1,
            lobby: lobby.clone(),
        })],
        vec![Message::Refuse(wire::Refuse {
            from: 0,
            reason: RefuseReason::MatchFull,
            host_version: VERSION.to_string(),
        })],
        vec![Message::Lobby(wire::Lobby {
            from: 1,
            lobby: lobby.clone(),
        })],
        vec![Message::Gone(wire::Gone {
            from: 1,
            slot: 0,
            reason: GoneReason::Left,
        })],
        // Without draft/ban the first Phase is (1, 0, build).
        vec![start.clone(), phase(0, 0, PhaseKind::Ban)],
        vec![start.clone(), phase(2, 0, PhaseKind::Build)],
        // "Lobby or Start arriving during a match": it began with Start.
        vec![start.clone(), start.clone()],
        vec![
            start,
            Message::Lobby(wire::Lobby {
                from: 0,
                lobby: lobby.clone(),
            }),
        ],
    ];
    for messages in cases {
        let (mut table, mut host) = lobby_of_wire_host();
        for message in &messages {
            host.say(message.clone());
        }
        table.step(FRAME_MS);
        assert_eq!(host.closed_with(), Some(1), "{messages:?}");
        assert!(table.at_menu(0), "{messages:?}");
        table.online(0, |online| {
            assert_eq!(online.notice, Some(JoinFailure::Lost));
        });
        assert_eq!(events_named(&table, 0, "protocol_error").len(), 1);
    }
}

/// R7.19 at a client in a match: "Lobby or Start arriving during a match
/// before Game over"; "a Phase that does not follow from the receiver's
/// match state (R7.7)"; a client-only type. R7.20: the client "closes the
/// connection, which makes the host gone for it": in Build, the host
/// forfeits at once.
#[test]
fn r7_19_protocol_errors_of_the_host_in_a_match() {
    let cases: Vec<Message> = vec![
        Message::Lobby(wire::Lobby {
            from: 0,
            lobby: joined_lobby(false),
        }),
        Message::Start(wire::Start {
            from: 0,
            match_id: MatchId([3; 16]),
            lobby: joined_lobby(true),
        }),
        phase(1, 0, PhaseKind::Build),
        phase(2, 0, PhaseKind::Build),
        phase(1, 1, PhaseKind::Replay),
        phase(0, 0, PhaseKind::Ban),
        Message::Phase(wire::Phase {
            from: 1,
            round: 2,
            attempt: 0,
            phase: PhaseKind::Build,
        }),
        Message::SetReady(wire::SetReady {
            from: 0,
            ready: true,
        }),
        Message::Welcome(wire::Welcome {
            from: 0,
            your_slot: 1,
            lobby: joined_lobby(false),
        }),
    ];
    for message in cases {
        let (mut table, mut host, _) = match_of_wire_host();
        host.say(message.clone());
        table.step(FRAME_MS);
        assert_eq!(host.closed_with(), Some(1), "{message:?}");
        assert_eq!(
            table.end(0),
            Some(forfeited(0, OutReason::ProtocolError, 1)),
            "{message:?}"
        );
        assert_eq!(events_named(&table, 0, "protocol_error").len(), 1);
        assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
            player: Some(Slot(0)),
            reason: ConnectionLostReason::ProtocolError,
        }));
    }
}

/// R7.19, the second row, at a client: match messages in the lobby are
/// ignored, a `Phase` with no `Start` before it included.
#[test]
fn r7_19_a_client_in_the_lobby_ignores_match_messages() {
    let (mut table, mut host) = lobby_of_wire_host();
    let (commit, reveal) = commit_and_reveal(&MatchId([0; 16]), 1, 0, &no_plan());
    for message in [
        phase(1, 0, PhaseKind::Build),
        commit,
        reveal,
        digest(0, 0, false, 1),
        Message::Continue(wire::Continue {
            from: 0,
            round: 1,
            attempt: 0,
        }),
        Message::Surrender(wire::Surrender { from: 0 }),
        Message::Speed(wire::Speed {
            from: 0,
            speed: BattleSpeed::X4,
        }),
        Message::Rematch(wire::Rematch {
            from: 0,
            wanted: true,
        }),
    ] {
        host.say(message);
    }
    table.step(FRAME_MS);
    assert_eq!(host.closed_with(), None);
    assert_eq!(table.lobby(0), Some((Slot(1), joined_lobby(false))));
    assert!(!table.clients[0].event_names().contains(&"protocol_error"));
}

/// The host is gone for a joiner whose connection closes in a match
/// (section 7.6): "A client whose connection to the host closes treats
/// every other player as gone". The connection of a bare host that closes
/// with the code of a protocol error is a lost connection like any other.
#[test]
fn section_7_6_a_joiner_whose_connection_closes_sees_the_host_forfeit() {
    let (mut table, mut host, _) = match_of_wire_host();
    host.close(CloseCode::ProtocolError);
    table.step(FRAME_MS);
    assert_eq!(
        table.end(0),
        Some(forfeited(0, OutReason::ConnectionLost, 1))
    );
    assert_eq!(table.banner(0), Some(Banner::ConnectionLost));
    // No chat without a connection.
    assert_eq!(
        table.refused(0, Command::SendChat("hello".to_string())),
        Refusal::NotNow
    );
}

/// Section 7.6: a player is gone "at once, when their connection closes:
/// they left, their game quit, or the transport gave up (its idle limit is
/// set to 90 s so that the rules above decide first)". The in-memory
/// transport never gives up, so the event is handed to the session as the
/// transport would report it. Section 13.2: such a close is "timed_out"
/// (Q297); "silent" is the 30 s limit outside a match.
#[test]
fn section_7_6_a_connection_the_transport_gave_up_on_makes_the_player_gone() {
    for stays in 0..2 {
        let goes = 1 - stays;
        let mut table = Table::duel(24, NONE, PLAIN);
        let connection = table.clients[stays].connection();
        table.clients[stays].inject(net::TransportEvent::Closed {
            connection,
            reason: net::CloseReason::TimedOut,
        });
        table.clients[goes].frozen = true;
        table.step(FRAME_MS);
        assert_eq!(
            table.end(stays),
            Some(forfeited(goes as u8, OutReason::ConnectionLost, 1))
        );
        // Q297: "timed_out", not "closed".
        assert_other_is_gone_with(&table, stays, ConnectionLostReason::TimedOut);
    }
}

/// Section 13.2: `connection_path_changed` is written when "the transport
/// reports a change", and the debug overlay shows the path (section 13.7).
/// The in-memory transport never changes its path, so the event is handed
/// to the session as the transport would report it.
#[test]
fn section_13_2_a_change_of_path_is_logged_and_shown() {
    let mut table = Table::duel_lobby(1, NONE);
    table.run(FRAME_MS, 2_100);
    for (client, other) in [(0, 1), (1, 0)] {
        let connection = table.clients[client].connection();
        table.clients[client].inject(net::TransportEvent::PathChanged {
            connection,
            path: PathKind::Relay,
        });
        table.step(FRAME_MS);
        assert!(
            table.clients[client].wrote(&EventKind::ConnectionPathChanged {
                player: Some(Slot(other)),
                path: PathKind::Relay,
            })
        );
        table.online(client, |online| {
            assert_eq!(online.connections.len(), 1);
            assert_eq!(online.connections[0].slot, Slot(other));
            assert_eq!(online.connections[0].path, PathKind::Relay);
        });
    }
}

/// What a transport reports about a connection the session does not know
/// changes nothing and does not panic (R5.5).
#[test]
fn r5_5_transport_input_about_unknown_connections_is_harmless() {
    let mut session = Session::new(config(), Box::new(Seeded(1)));
    session.update(0, Vec::new());
    let stray = ConnectionId(77);
    let output = session.update(
        16,
        vec![
            TransportInput::Event(net::TransportEvent::Message {
                connection: stray,
                bytes: vec![1, 2, 3],
            }),
            TransportInput::Event(net::TransportEvent::Closed {
                connection: stray,
                reason: net::CloseReason::TimedOut,
            }),
            TransportInput::Event(net::TransportEvent::PathChanged {
                connection: stray,
                path: PathKind::Relay,
            }),
            TransportInput::ConnectStarted(Ok(stray)),
            TransportInput::HostingStarted(Err(HostError::Unavailable)),
        ],
    );
    assert_eq!(session.view().place, Place::Menu);
    // A connection nobody asked for is closed.
    assert_eq!(
        output.transport,
        vec![TransportRequest::Close {
            connection: stray,
            code: CloseCode::Normal,
        }]
    );
    assert_eq!(session.view().online, OnlineView::default());
}

/// The build timer of the timer's phase on `client`.
fn build_timer(table: &Table, client: usize) -> Option<u32> {
    table.in_match(client, |view| match &view.phase {
        PhaseView::Build(build) => build.timer_left_ms,
        other => panic!("not in a build phase: {other:?}"),
    })
}

/// R4.1 (A142): the build timer is the host's setting, on both clients.
#[test]
fn r4_1_the_build_timer_follows_the_hosts_setting() {
    let table = Table::duel(
        11,
        NONE,
        MatchSettings {
            build_timer_s: 180,
            ..PLAIN
        },
    );
    for client in 0..2 {
        let left = build_timer(&table, client).expect("a timer of 3 min");
        assert!((179_000..=180_000).contains(&left), "{left}");
    }
}

/// R4.1 (A142): with No limit there is no build timer online either, and
/// the phase waits for every player to lock in.
#[test]
fn r4_1_no_limit_has_no_build_timer_online() {
    let mut table = Table::duel(
        12,
        NONE,
        MatchSettings {
            build_timer_s: 0,
            ..PLAIN
        },
    );
    for client in 0..2 {
        assert_eq!(build_timer(&table, client), None);
    }
    table.run(FRAME_MS, 200_000);
    for client in 0..2 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
    }
    table.ok(0, Command::LockIn);
    table.ok(1, Command::LockIn);
    table.until(FRAME_MS, 10_000, "the battle", |table| {
        (0..2).all(|client| table.phase(client) == Some(PhaseName::Battle))
    });
}

/// R4.2 (A142): with the last player timer on, once every other person has
/// locked in, the last one has at most 60 s left; when they end, the plan
/// is locked in.
#[test]
fn r4_2_the_last_player_has_60_s_once_every_other_person_locked_in() {
    let mut table = Table::duel(
        13,
        NONE,
        MatchSettings {
            build_timer_s: 180,
            last_player_timer: true,
            ..PLAIN
        },
    );
    table.run(FRAME_MS, 10_000);
    table.ok(1, Command::LockIn);
    table.run(FRAME_MS, 1_000);
    let left = build_timer(&table, 0).expect("the last player's timer");
    assert!((58_000..=60_000).contains(&left), "{left}");
    table.run(FRAME_MS, 55_000);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    table.until(
        FRAME_MS,
        10_000,
        "the battle, begun by the timer",
        |table| (0..2).all(|client| table.phase(client) == Some(PhaseName::Battle)),
    );
}

/// R4.2: without the setting, the last player keeps the whole build timer.
#[test]
fn r4_2_without_the_setting_the_last_player_keeps_the_build_timer() {
    let mut table = Table::duel(
        14,
        NONE,
        MatchSettings {
            build_timer_s: 180,
            ..PLAIN
        },
    );
    table.run(FRAME_MS, 10_000);
    table.ok(1, Command::LockIn);
    table.run(FRAME_MS, 1_000);
    let left = build_timer(&table, 0).expect("the build timer");
    assert!((168_000..=170_000).contains(&left), "{left}");
}

/// R4.3 (A142): the host's starting life points, gold and packs reach both
/// clients' match state.
#[test]
fn r4_3_the_hosts_numbers_are_in_both_match_states() {
    let table = Table::duel(
        15,
        NONE,
        MatchSettings {
            starting_lp: 4_321,
            gold_per_round: 300,
            packs_per_round: 5,
            longest_battle_s: 360,
            ..PLAIN
        },
    );
    for client in 0..2 {
        table.in_match(client, |view| {
            let rules = view.state.rules;
            assert_eq!(rules.packs_per_round, 5);
            assert_eq!(rules.longest_battle_ticks, 10_800);
            for player in &view.state.players {
                assert_eq!(player.lp, 4_321);
                // R17.13: the starting 100, and 300 x 1.
                assert_eq!(player.gold, 400);
            }
        });
    }
}

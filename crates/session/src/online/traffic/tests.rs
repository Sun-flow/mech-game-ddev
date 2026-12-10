//! Online play with more than two seats (SPECS.md sections 7.1, 7.6, 7.12,
//! 13.8 and rules R7.6, R7.20, R7.21): the host relaying to "every other
//! client", and the eight-client test (NE6).
//!
//! These tests are inside the crate because the first milestone offers the
//! duel layout only: no command opens a lobby on `test-8`, so the host of
//! these tests is told its layout through the crate. Everything else goes
//! through the public interface, on the table of `tests/support`.

mod api {
    pub(crate) use crate::{
        Command, RandomSource, Refusal, ReportRequest, Session, SessionConfig, TransportInput,
        TransportRequest, draft, view,
    };
}
#[path = "../../../tests/support/mod.rs"]
mod support;

use protocol::event::{EventKind, PhaseName};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome};
use protocol::message::{
    self as wire, AiBuilder, BattleSpeed, GoneReason, LobbyState, MatchSettings, PhaseKind, Seat,
    SeatKind,
};
use protocol::{Commitment, MatchId, Message, Nonce, StateDigest};
use sim::{LayoutId, Slot, TeamId, UnitKind};

use self::support::{FRAME_MS, Table, Wire, fixed_delay};
use crate::view::{Banner, Confirmation};
use crate::{Command, Refusal};

/// The seats of `test-8`.
const SEATS: u8 = 8;

/// The settings a lobby opens with.
const PLAIN: MatchSettings = MatchSettings {
    walls: 0,
    draft_ban: false,
    ai_builder: AiBuilder::Random,
};

/// The lobby of `test-8` with "Player 1" to "Player n" in the first
/// `people` seats, colours 1 to n, and the other seats empty.
fn lobby_of(people: u8, ready: bool) -> LobbyState {
    LobbyState {
        layout: LayoutId::Test8 as u8,
        settings: PLAIN,
        seats: (0..SEATS)
            .map(|slot| {
                if slot < people {
                    Seat {
                        slot,
                        kind: SeatKind::Person,
                        name: format!("Player {}", slot + 1),
                        colour: slot + 1,
                        ready,
                    }
                } else {
                    Seat {
                        slot,
                        kind: SeatKind::Empty,
                        name: String::new(),
                        colour: 0,
                        ready: false,
                    }
                }
            })
            .collect(),
    }
}

/// A table whose client 0 hosts a lobby on `test-8` as "Player 1", with the
/// invite.
fn test_8_host(seed: u64) -> (Table, String) {
    let mut table = Table::new(seed);
    let host = table.add();
    table.clients[host]
        .session
        .online
        .host_on_layout(LayoutId::Test8);
    let invite = table.host(host, "Player 1");
    (table, invite)
}

/// `count` bare clients join one after the other as "Player 2" onwards;
/// what they heard while joining is taken.
fn seat_wires(table: &mut Table, invite: &str, count: u8) -> Vec<Wire> {
    let mut wires: Vec<Wire> = Vec::new();
    for n in 0..count {
        let mut wire = Wire::joiner(&table.network, invite);
        table.step(FRAME_MS);
        wire.hello(&format!("Player {}", n + 2));
        table.step(FRAME_MS);
        wires.push(wire);
    }
    for wire in &mut wires {
        assert!(!wire.take().is_empty());
    }
    wires
}

/// A match on `test-8` between a session (the host, client 0) and seven
/// bare clients in slots 1 to 7 (`wires[n]` holds slot n + 1), in Build 1.
fn match_on_test_8() -> (Table, Vec<Wire>, MatchId) {
    let (mut table, invite) = test_8_host(8);
    let mut wires = seat_wires(&mut table, &invite, SEATS - 1);
    for (wire, slot) in wires.iter_mut().zip(1..) {
        wire.say(Message::SetReady(wire::SetReady {
            from: slot,
            ready: true,
        }));
    }
    table.ok(0, Command::SetReady(true));
    table.step(FRAME_MS);
    table.ok(0, Command::StartMatch);
    table.step(FRAME_MS);
    let match_id = table.match_id(0);
    for wire in &mut wires {
        let heard = wire.take();
        assert_eq!(
            heard.last(),
            Some(&Message::Phase(wire::Phase {
                from: 0,
                round: 1,
                attempt: 0,
                phase: PhaseKind::Build,
            }))
        );
    }
    (table, wires, match_id)
}

/// What every bare client heard since the last call, by slot minus 1.
fn heard_by_all(wires: &mut [Wire]) -> Vec<Vec<Message>> {
    wires.iter_mut().map(Wire::take).collect()
}

/// Section 7.12: "8 simulated clients on the in-memory transport join a
/// lobby on the test layout test-8, play two rounds with scripted plans,
/// and verify every round." Nothing in the lobby, the plan exchange or the
/// digests assumes two players: slots run from 0 to 7, the seats come from
/// the layout, and commitments, reveals and digests are collected from
/// every player still in the match.
#[test]
fn section_7_12_eight_clients_join_test_8_play_two_rounds_and_verify_every_round() {
    let (mut table, invite) = test_8_host(0x88);
    table.network.set_delay(fixed_delay(40));
    for n in 1..SEATS {
        let client = table.add();
        table.join(client, &invite, &format!("Player {}", n + 1));
    }
    table.run(FRAME_MS, 200);
    // R7.6: each got the lowest empty slot and the lowest free colour.
    for client in 0..SEATS {
        assert_eq!(
            table.lobby(usize::from(client)),
            Some((Slot(client), lobby_of(SEATS, false))),
            "client {client}"
        );
    }

    table.start();
    let match_id = table.match_id(0);
    for client in 0..usize::from(SEATS) {
        assert_eq!(table.match_id(client), match_id);
        assert_eq!(table.phase(client), Some(PhaseName::Build));
    }

    for round in 1..=2u32 {
        // The scripted plans: every player buys one Sniper a round, inside
        // its own deploy zone, which is read from the layout data.
        for client in 0..usize::from(SEATS) {
            let offset = 100 + 60 * round as i32;
            table.buy(client, UnitKind::Sniper, offset, offset);
        }
        table.lock_in_all();
        table.until_results_final(400_000);
        for client in 0..usize::from(SEATS) {
            assert_eq!(
                table.result(client).map(|(confirmation, _)| confirmation),
                Some(Confirmation::Verified),
                "client {client}, round {round}"
            );
        }
        table.continue_all();
    }

    let life_points = |client: usize| {
        table.in_match(client, |view| {
            view.state
                .players
                .iter()
                .map(|player| (player.slot, player.lp, player.out))
                .collect::<Vec<_>>()
        })
    };
    let file = |client: usize| table.clients[client].files.last().expect("a file").clone();
    for client in 0..usize::from(SEATS) {
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::Verified, AttemptStatus::Verified],
            "client {client}"
        );
        // Every client holds the same match, and nobody adopted anything:
        // each computed it (HR3).
        assert_eq!(life_points(client), life_points(0));
        assert_eq!(file(client), file(0));
        assert_eq!(file(client).rounds.len(), 2);
        assert_eq!(file(client).seats.len(), usize::from(SEATS));

        // It compared digests with each of the seven others, and all were
        // the same.
        let me = &table.clients[client];
        let mut senders = [0u32; Slot::COUNT];
        for event in &me.events {
            if let EventKind::DigestReceived { player, same, .. } = event.kind {
                assert!(same, "client {client}: {event:?}");
                senders[usize::from(player.0)] += 1;
            }
        }
        for other in 0..usize::from(SEATS) {
            // At least tick 0 and the last one of both rounds.
            assert_eq!(senders[other] >= 4, other != client, "{senders:?}");
        }
        let names = me.event_names();
        assert!(!names.contains(&"mismatch"));
        assert!(!names.contains(&"player_late"));
        assert!(me.reports.is_empty());
    }
    // Every round holds the plans of all eight players.
    assert!(file(0).rounds.iter().all(|round| round.plans.len() == 8));
}

/// R7.6: "Welcome with the lowest empty slot and the lowest free colour
/// entry, then Lobby to every other client." Section 7.3, leaving: "the
/// host empties the seat and sends Lobby"; section 7.6: "in the lobby the
/// new Lobby message says it and no Gone is sent".
#[test]
fn r7_6_welcome_goes_to_the_joiner_and_lobby_to_every_other_client() {
    let (mut table, invite) = test_8_host(1);
    let lobby = |lobby: &LobbyState| {
        vec![Message::Lobby(wire::Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    };
    let welcome = |slot: u8, lobby: &LobbyState| {
        vec![Message::Welcome(wire::Welcome {
            from: 0,
            your_slot: slot,
            lobby: lobby.clone(),
        })]
    };

    let mut a = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    a.hello("Player 2");
    table.step(FRAME_MS);
    assert_eq!(a.take(), welcome(1, &lobby_of(2, false)));

    let mut b = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    b.hello("Player 3");
    table.step(FRAME_MS);
    assert_eq!(b.take(), welcome(2, &lobby_of(3, false)));
    assert_eq!(a.take(), lobby(&lobby_of(3, false)));

    // The player in slot 1 leaves: its seat is empty again.
    a.say(Message::Leave(wire::Leave { from: 1 }));
    table.step(FRAME_MS);
    let mut without_1 = lobby_of(3, false);
    without_1.seats[1] = Seat {
        slot: 1,
        kind: SeatKind::Empty,
        name: String::new(),
        colour: 0,
        ready: false,
    };
    assert_eq!(b.take(), lobby(&without_1));
    assert_eq!(table.lobby(0), Some((Slot(0), without_1)));

    // The next joiner gets the lowest empty slot, 1, and the lowest free
    // colour, 2.
    let mut c = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    c.hello("Player 2");
    table.step(FRAME_MS);
    assert_eq!(c.take(), welcome(1, &lobby_of(3, false)));
    assert_eq!(b.take(), lobby(&lobby_of(3, false)));
}

/// R7.15: "The host relays it to the players of that match and nobody
/// else"; R7.1: "The host relays the messages marked 'relayed' ...,
/// unchanged, to every other client; its own messages of those types go to
/// every client."
#[test]
fn r7_15_the_host_relays_chat_to_every_other_client() {
    let (mut table, invite) = test_8_host(2);
    let mut wires = seat_wires(&mut table, &invite, 3);
    // A connection that has not said Hello is no player of the lobby.
    let mut stranger = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);

    let hello = Message::Chat(wire::Chat {
        from: 2,
        text: "hello".to_string(),
    });
    wires[1].say(hello.clone());
    table.step(FRAME_MS);
    assert_eq!(
        heard_by_all(&mut wires),
        vec![vec![hello.clone()], Vec::new(), vec![hello.clone()]]
    );
    assert_eq!(table.chat(0), vec![(2, "hello".to_string())]);

    table.ok(0, Command::SendChat("welcome".to_string()));
    table.step(FRAME_MS);
    let welcome = Message::Chat(wire::Chat {
        from: 0,
        text: "welcome".to_string(),
    });
    assert_eq!(heard_by_all(&mut wires), vec![vec![welcome]; 3]);
    assert_eq!(stranger.take(), Vec::new());

    // What the host drops (beyond 5 in 10 s) it does not relay.
    for n in 0..6 {
        wires[0].say(Message::Chat(wire::Chat {
            from: 1,
            text: format!("message {n}"),
        }));
    }
    table.step(FRAME_MS);
    let heard = heard_by_all(&mut wires);
    assert_eq!(heard[0], Vec::new());
    assert_eq!(heard[1].len(), 5);
    assert_eq!(heard[1], heard[2]);
}

/// R7.20: "A message that passes these checks is relayed at once, whatever
/// the host's own state then does with it (handles it, keeps it or ignores
/// it), because clients need not be in the same state." R7.4: "A relayed
/// message ... keeps the from of the player it came from".
#[test]
fn r7_20_relayed_messages_go_unchanged_to_every_other_client_at_once() {
    let (mut table, mut wires, _) = match_on_test_8();
    let relayed = vec![
        // Handled by the host.
        Message::Commit(wire::Commit {
            from: 3,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            commitment: Commitment([7; 32]),
        }),
        Message::Speed(wire::Speed {
            from: 3,
            speed: BattleSpeed::X2,
        }),
        Message::Chat(wire::Chat {
            from: 3,
            text: "hello".to_string(),
        }),
        // Kept by the host: it does not hold every Commit, has no battle
        // and is not on a Result screen or on Game over.
        Message::Reveal(wire::Reveal {
            from: 3,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce: Nonce([8; 32]),
            plan: vec![0, 0],
        }),
        Message::Digest(wire::Digest {
            from: 3,
            round: 1,
            attempt: 0,
            tick: 0,
            last: false,
            digest: StateDigest([9; 16]),
        }),
        Message::Continue(wire::Continue {
            from: 3,
            round: 1,
            attempt: 0,
        }),
        Message::Rematch(wire::Rematch {
            from: 3,
            wanted: true,
        }),
        // Ignored by the host: round 0 is over.
        Message::Continue(wire::Continue {
            from: 3,
            round: 0,
            attempt: 0,
        }),
    ];
    for message in relayed {
        wires[2].say(message.clone());
        table.step(FRAME_MS);
        let heard = heard_by_all(&mut wires);
        for (index, heard) in heard.iter().enumerate() {
            if index == 2 {
                assert_eq!(*heard, Vec::new(), "{message:?}");
            } else {
                assert_eq!(*heard, vec![message.clone()], "{message:?}");
            }
        }
    }
    // What goes to the host only is not relayed.
    wires[2].say(Message::SetReady(wire::SetReady {
        from: 3,
        ready: false,
    }));
    wires[2].say(Message::Ping(wire::Ping { from: 3, n: 0 }));
    table.step(FRAME_MS);
    assert_eq!(heard_by_all(&mut wires), vec![Vec::new(); 7]);
    wires[2].poll();
    assert_eq!(wires[2].closed, None);

    // The host's own relayed messages go to every client.
    table.ok(0, Command::LockIn);
    table.step(FRAME_MS);
    let heard = heard_by_all(&mut wires);
    assert!(matches!(heard[0][..], [Message::Commit(commit)] if commit.from == 0));
    assert_eq!(heard, vec![heard[0].clone(); 7]);
}

/// R7.21: "The host takes Surrender messages one at a time ... and sends
/// each to every client (the sender included), unless the match is already
/// over or that player is already out: those it ignores." Section 7.12: "a
/// surrender or a forfeit puts one player out and ends the match only when
/// one team is left".
#[test]
fn r7_21_a_surrender_puts_one_player_out_and_the_match_ends_when_one_team_is_left() {
    let (mut table, mut wires, _) = match_on_test_8();
    let out = |table: &Table| {
        table.in_match(0, |view| {
            view.state
                .players
                .iter()
                .filter(|player| player.out)
                .map(|player| player.slot.0)
                .collect::<Vec<_>>()
        })
    };
    let surrender = |from: u8| Message::Surrender(wire::Surrender { from });

    wires[2].say(surrender(3));
    table.step(FRAME_MS);
    assert_eq!(heard_by_all(&mut wires), vec![vec![surrender(3)]; 7]);
    assert_eq!(out(&table), vec![3]);
    assert_eq!(table.phase(0), Some(PhaseName::Build));

    // Already out: ignored.
    wires[2].say(surrender(3));
    table.step(FRAME_MS);
    assert_eq!(heard_by_all(&mut wires), vec![Vec::new(); 7]);

    // The host's own: out at once, and the match goes on without it.
    table.ok(0, Command::Surrender);
    assert_eq!(out(&table), vec![0, 3]);
    table.step(FRAME_MS);
    assert_eq!(heard_by_all(&mut wires), vec![vec![surrender(0)]; 7]);
    assert_eq!(table.end(0), None);
    assert_eq!(table.refused(0, Command::Surrender), Refusal::NotNow);

    for slot in [1u8, 2, 4, 5] {
        wires[usize::from(slot) - 1].say(surrender(slot));
    }
    table.step(FRAME_MS);
    assert_eq!(table.end(0), None);
    heard_by_all(&mut wires);
    // Two teams are left: 6 and 7.
    wires[5].say(surrender(6));
    table.step(FRAME_MS);
    let end = table.end(0).expect("game over");
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.winner_team, Some(TeamId(7)));
    assert_eq!(end.reason, FileEndReason::Surrender);
    assert_eq!(end.out_slot, Some(Slot(6)));
    assert_eq!(heard_by_all(&mut wires), vec![vec![surrender(6)]; 7]);
    // "Unless the match is already over".
    wires[6].say(surrender(7));
    table.step(FRAME_MS);
    assert_eq!(heard_by_all(&mut wires), vec![Vec::new(); 7]);
}

/// Section 7.6: "In a match the host tells the others with Gone (reason 1
/// after a Leave, otherwise 2)". R7.20: a protocol error gives "Gone
/// (reason 4) to everyone". In Build each of them forfeits at once, and
/// the match goes on while more than one team is left.
#[test]
fn section_7_6_in_a_match_the_host_tells_the_others_who_is_gone_and_why() {
    let (mut table, mut wires, _) = match_on_test_8();
    let gone = |slot: u8, reason: GoneReason| {
        Message::Gone(wire::Gone {
            from: 0,
            slot,
            reason,
        })
    };

    // The connection of slot 2 closes.
    wires[1].close(protocol::CloseCode::Normal);
    table.step(FRAME_MS);
    let heard = heard_by_all(&mut wires);
    for (index, heard) in heard.iter().enumerate() {
        if index != 1 {
            assert_eq!(*heard, vec![gone(2, GoneReason::ConnectionLost)]);
        }
    }
    assert_eq!(
        table.banner(0),
        Some(Banner::Disconnected { slot: Slot(2) })
    );

    // Slot 4 leaves.
    wires[3].say(Message::Leave(wire::Leave { from: 4 }));
    table.step(FRAME_MS);
    let heard = heard_by_all(&mut wires);
    for (index, heard) in heard.iter().enumerate() {
        if index != 1 && index != 3 {
            assert_eq!(*heard, vec![gone(4, GoneReason::Left)]);
        }
    }

    // Slot 5 commits a protocol error: everyone hears it, slot 5 included.
    wires[4].say(Message::Lobby(wire::Lobby {
        from: 5,
        lobby: lobby_of(8, true),
    }));
    table.step(FRAME_MS);
    let heard = heard_by_all(&mut wires);
    for (index, heard) in heard.iter().enumerate() {
        if index != 1 && index != 3 {
            assert_eq!(*heard, vec![gone(5, GoneReason::ProtocolError)]);
        }
    }
    assert_eq!(wires[4].closed_with(), Some(1));

    table.in_match(0, |view| {
        let out: Vec<u8> = view
            .state
            .players
            .iter()
            .filter(|player| player.out)
            .map(|player| player.slot.0)
            .collect();
        assert_eq!(out, vec![2, 4, 5]);
        let gone: Vec<u8> = view
            .players
            .iter()
            .filter(|player| player.gone)
            .map(|player| player.slot.0)
            .collect();
        assert_eq!(gone, vec![2, 4, 5]);
    });
    assert_eq!(table.end(0), None);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    assert_eq!(
        table.banner(0),
        Some(Banner::Disconnected { slot: Slot(5) })
    );
    table.online(0, |online| {
        let slots: Vec<u8> = online.connections.iter().map(|c| c.slot.0).collect();
        assert_eq!(slots, vec![1, 3, 6, 7]);
    });
}

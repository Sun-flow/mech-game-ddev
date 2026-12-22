//! Online play with more than two seats (SPECS.md sections 7.1, 7.6, 7.12,
//! 13.8 and rules R7.6, R7.11, R7.13, R7.20, R7.21): the host relaying to
//! "every other client", the eight-client test (NE6), and a match that goes
//! on after a player is out.
//!
//! These tests are inside the crate because the first milestone offers the
//! duel layout only: no command opens a lobby on `test-8`, so the lobby of
//! these tests is opened through the crate
//! (`match_flow::open_online_lobby_on`). Everything else goes through the
//! public interface, on the table of `tests/support`.

mod larger;
mod round_robin;

use protocol::event::{ConnectionLostReason, EventKind, PhaseName, PlanInvalidReason};
use protocol::hash::plan_commitment;
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use protocol::message::{
    self as wire, BattleSpeed, GoneReason, LobbyState, MatchSettings, PhaseKind, Seat, SeatKind,
};
use protocol::plan::encode_round_plan;
use protocol::{Commitment, GameEvent, MatchId, Message, Nonce, StateDigest};
use sim::{LayoutId, PlannedPack, RoundPlan, Slot, TeamId, UnitId, UnitKind};

use crate::support::{
    FRAME_MS, PLAIN, Table, Wire, empty_seat, fixed_delay, in_zone, late_events, life_points,
    person_seat, run_alive,
};
use crate::view::{Banner, Confirmation, PhaseView, ResultClock};
use crate::{Command, FLOW_CONSTANTS, Refusal, SessionConfig};

/// The Result screen's 10 s (Q325), in the unit of the clock.
const RESULT_MS: u64 = FLOW_CONSTANTS.result_screen_ms as u64;

/// The seats of `test-8`.
const SEATS: u8 = 8;

/// The lobby of `test-8` with "Player 1" to "Player n" in the first
/// `people` seats, colours 1 to n, and the other seats empty.
fn lobby_of(people: u8, ready: bool) -> LobbyState {
    LobbyState {
        layout: LayoutId::Test8 as u8,
        settings: PLAIN,
        seats: (0..SEATS)
            .map(|slot| {
                if slot < people {
                    person_seat(slot, &format!("Player {}", slot + 1), slot + 1, ready)
                } else {
                    empty_seat(slot)
                }
            })
            .collect(),
    }
}

/// A table whose client 0 hosts a lobby on `test-8` as "Player 1", with the
/// invite.
///
/// "Host match" opens its lobby on the duel when the transport answers. The
/// match flow opens the lobby of this test on `test-8` before that answer
/// (`open_online_lobby_on`, which exists for this test), and a lobby that
/// is open is left as it is when the answer comes.
fn test_8_host(seed: u64) -> (Table, String) {
    let mut table = Table::new(seed);
    let host = table.add();
    table.ok(
        host,
        Command::Host {
            name: "Player 1".to_string(),
        },
    );
    crate::match_flow::open_online_lobby_on(
        &mut table.clients[host].session,
        "Player 1",
        LayoutId::Test8,
    );
    table.until(FRAME_MS, 1_000, "the host's invite", |table| {
        table.online(host, |online| online.invite.is_some())
    });
    let invite = table.online(host, |online| {
        online.invite.expect("a host shows its invite").to_string()
    });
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

/// A table whose client 0 hosts a lobby on `test-8` as "Player 1", with
/// `sessions` more clients in it as "Player 2" onwards, in slots 1 onwards.
fn test_8_lobby(seed: u64, sessions: u8) -> (Table, String) {
    let (mut table, invite) = test_8_host(seed);
    for n in 1..=sessions {
        let client = table.add();
        table.join(client, &invite, &format!("Player {}", n + 1));
    }
    (table, invite)
}

/// Steps the table until `done` holds, for at most `most_ms`, with `wire`
/// saying a `Ping` from `from` at every step, as a client that is alive
/// does.
fn until_alive(
    table: &mut Table,
    wire: &mut Wire,
    from: u8,
    most_ms: u64,
    what: &str,
    done: impl Fn(&Table) -> bool,
) {
    let mut waited = 0;
    while !done(table) {
        assert!(waited < most_ms, "not reached within {most_ms} ms: {what}");
        run_alive(table, wire, from, FRAME_MS, FRAME_MS);
        waited += FRAME_MS;
    }
}

/// The slots of the players who are out, as a client's match state holds
/// them.
fn out_on(table: &Table, client: usize) -> Vec<u8> {
    table.in_match(client, |view| {
        view.state
            .players
            .iter()
            .filter(|player| player.out)
            .map(|player| player.slot.0)
            .collect()
    })
}

/// The build phases the host started with `Phase`, by round: each once,
/// however many clients it went to.
fn build_phases_said(table: &Table) -> Vec<u32> {
    let mut rounds: Vec<u32> = table.clients[0]
        .sent
        .iter()
        .filter_map(|message| match message {
            Message::Phase(phase) if phase.phase == PhaseKind::Build => Some(phase.round),
            _ => None,
        })
        .collect();
    rounds.dedup();
    rounds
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

/// R7.11 with three or more players: "If it leaves two or more teams (only
/// possible with three or more players), the plans that passed stay applied
/// and the round goes on without the players who forfeited (Q86, A176) ...:
/// after a build phase Battle n follows as after any reveal, with no units
/// of a player who forfeited (R8.14) ..., and the round counts like any
/// other". R7.7: the host sends `Phase` to start each build phase, the one
/// after such a round too. Section 7.12: digests are collected from "every
/// player still in the match".
#[test]
fn r7_11_with_eight_players_an_invalid_plan_puts_one_out_and_the_round_is_fought_without_them() {
    // Seven sessions in slots 0 to 6, and a bare client in slot 7.
    let people = usize::from(SEATS - 1);
    let (mut table, invite) = test_8_lobby(0x11, SEATS - 2);
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.hello("Player 8");
    table.step(FRAME_MS);
    wire.say(Message::SetReady(wire::SetReady {
        from: 7,
        ready: true,
    }));
    table.start();
    let match_id = table.match_id(0);

    // Round 1: every session buys one Sniper. The bare client commits to
    // one plan and reveals another. Its `Reveal` comes before every
    // `Commit` is in, and is kept (R7.19).
    for client in 0..people {
        table.buy(client, UnitKind::Sniper, 160, 160);
    }
    let said = |plan: &RoundPlan| {
        let nonce = Nonce([0xA7; 32]);
        let bytes = encode_round_plan(plan);
        let commitment = plan_commitment(&match_id, 1, 0, PhaseKind::Build, 7, &nonce, &bytes);
        let commit = Message::Commit(wire::Commit {
            from: 7,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            commitment,
        });
        let reveal = Message::Reveal(wire::Reveal {
            from: 7,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce,
            plan: bytes,
        });
        (commit, reveal)
    };
    let (commit, _) = said(&RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    let (_, reveal) = said(&RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: in_zone(LayoutId::Test8, Slot(7), 160, 160),
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(7), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    wire.say(commit);
    wire.say(reveal);
    wire.take();
    for client in 0..people {
        table.ok(client, Command::LockIn);
    }
    let results_final = |table: &Table| {
        (0..people).all(|client| {
            table
                .result(client)
                .is_some_and(|(confirmation, _)| confirmation != Confirmation::Checking)
        })
    };
    until_alive(&mut table, &mut wire, 7, 400_000, "result 1", results_final);

    // Every client reached the same verdict: the player in slot 7 is out,
    // the plans that passed are applied, and the battle of round 1 was
    // fought by the seven who are left and is verified among them.
    for client in 0..people {
        assert_eq!(table.battle_of(client), Some((1, 0)), "client {client}");
        assert_eq!(out_on(&table, client), vec![7], "client {client}");
        assert_eq!(table.end(client), None);
        table.in_match(client, |view| {
            for player in &view.state.players {
                let packs = usize::from(player.slot != Slot(7));
                assert_eq!(player.packs.len(), packs, "{:?}", player.slot);
            }
            // "With no units of a player who forfeited" (R8.14).
            let PhaseView::Result(result) = &view.phase else {
                panic!("client {client} is not on the Result screen");
            };
            assert!(!result.battle.units.is_empty());
            assert!(result.battle.units.iter().all(|unit| unit.owner != Slot(7)));
        });
        let me = &table.clients[client];
        assert!(me.wrote(&EventKind::PlanInvalid {
            player: Slot(7),
            reason: PlanInvalidReason::Commitment,
            index: None,
        }));
        assert!(me.wrote(&EventKind::Forfeit {
            player: Slot(7),
            reason: OutReason::InvalidPlan,
        }));
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::Verified],
            "client {client}"
        );
        assert_eq!(count_named(&table, client, "battle_started"), 1);
        assert!(!me.event_names().contains(&"protocol_error"));
        assert!(!me.event_names().contains(&"player_late"));
        assert!(!me.event_names().contains(&"mismatch"));
    }
    // The next build phase is started by the host's `Phase`, as after any
    // round that counted (R7.7).
    assert_eq!(build_phases_said(&table), vec![1]);
    for client in 0..people {
        table.ok(client, Command::Continue);
    }
    until_alive(&mut table, &mut wire, 7, 10_000, "build 2", |table| {
        (0..people).all(|client| table.in_match(client, |view| view.state.round) == 2)
    });
    assert_eq!(build_phases_said(&table), vec![1, 2]);
    // Section 13.3: the round has its plans, the invalid one too, and its
    // attempt "like any other"; every client holds the same round (HR3).
    for client in 0..people {
        let file = table.clients[client].files.last().expect("a match file");
        assert_eq!(file.rounds[0].plans.len(), 8);
        let attempts: Vec<(u8, AttemptStatus)> = file.rounds[0]
            .attempts
            .iter()
            .map(|attempt| (attempt.attempt, attempt.status))
            .collect();
        assert_eq!(attempts, vec![(0, AttemptStatus::Verified)]);
        assert_eq!(Some(file), table.clients[0].files.last(), "client {client}");
    }
    // Breaking the rules of the game is no protocol error (R7.20): the
    // player is out, and its connection stays.
    let heard = wire.take();
    assert!(
        heard
            .iter()
            .all(|message| !matches!(message, Message::Gone(_))),
        "{heard:?}"
    );
    assert_eq!(wire.closed, None);

    // Round 2 is played by the seven who are left, and verified: nobody
    // waits for a plan or a digest of the player who is out.
    for client in 0..people {
        table.ok(client, Command::LockIn);
    }
    until_alive(&mut table, &mut wire, 7, 400_000, "result 2", results_final);
    for client in 0..people {
        assert_eq!(table.battle_of(client), Some((2, 0)));
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::Verified, AttemptStatus::Verified],
            "client {client}"
        );
        let names = table.clients[client].event_names();
        assert!(!names.contains(&"player_late"), "client {client}");
        assert!(!names.contains(&"mismatch"), "client {client}");
    }
    assert_eq!(wire.closed, None);
}

/// A match of eight sessions on `test-8` in the battle of round 1, in which
/// the players in opposite corners of the arena (slots 0 and 7) and the
/// player in slot 3 each have one Sniper in the far corner of their zone:
/// a battle in which they must walk into range first. The game of the
/// player in slot 3 is corrupted from tick 0 on when `corrupted` says so
/// (section 13.7).
fn eight_in_a_long_battle(seed: u64, corrupted: bool) -> Table {
    let (mut table, invite) = test_8_host(seed);
    for n in 1..SEATS {
        let config = SessionConfig {
            corrupt_tick: (corrupted && n == 3).then_some(0),
            ..crate::support::config()
        };
        let client = table.add_with(config);
        table.join(client, &invite, &format!("Player {}", n + 1));
    }
    table.start();
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.buy_far(3, UnitKind::Sniper, 100, 100);
    table.buy_far(7, UnitKind::Sniper, 100, 100);
    table.lock_in_all();
    for client in 0..usize::from(SEATS) {
        assert_eq!(table.phase(client), Some(PhaseName::Battle));
    }
    table
}

/// R7.13 with three or more players: "no round is "not confirmed" (A177
/// ...): a player who is gone in Battle before their `last` digest arrived
/// ... forfeits at once, as a player who surrenders in Battle is out at
/// once (R7.21). The battle goes on with their units in it, their digests
/// are no longer compared, and the round is verified or not by the digests
/// of the players still in the match". R7.7: the `Phase` (n + 1, 0, build)
/// follows from "the Result screen of a round n that was verified and did
/// not decide the match".
#[test]
fn r7_13_with_eight_players_a_player_gone_in_battle_forfeits_at_once_and_the_round_counts() {
    let mut table = eight_in_a_long_battle(0x13, false);

    // The game of the player in slot 3 quits before its battle has ended.
    let gone = 3;
    table.unplug(gone);
    let left: Vec<usize> = (0..usize::from(SEATS)).filter(|c| *c != gone).collect();
    table.until(FRAME_MS, 1_000, "the forfeit on every client", |table| {
        left.iter().all(|client| out_on(table, *client) == vec![3])
    });
    for client in &left {
        // At once: the battle still runs, with their unit in it.
        assert_eq!(table.phase(*client), Some(PhaseName::Battle));
        assert_eq!(table.end(*client), None);
        table.in_match(*client, |view| {
            let PhaseView::Battle(battle) = &view.phase else {
                panic!("client {client} is not in the battle");
            };
            assert!(battle.battle.units.iter().any(|unit| unit.owner == Slot(3)));
        });
        let me = &table.clients[*client];
        assert!(me.wrote(&EventKind::Forfeit {
            player: Slot(3),
            reason: OutReason::ConnectionLost,
        }));
    }

    // The round is verified by the seven who are left, and counts.
    table.until_results_final(400_000);
    for client in &left {
        assert_eq!(
            table.result(*client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::Verified),
            "client {client}"
        );
        assert_eq!(table.statuses(*client), vec![AttemptStatus::Verified]);
        assert_eq!(life_points(&table, *client), life_points(&table, 0));
        assert_eq!(count_named(&table, *client, "forfeit"), 1);
        assert_eq!(count_named(&table, *client, "mismatch"), 0);
        assert_eq!(count_named(&table, *client, "player_late"), 0);
    }
    assert_eq!(build_phases_said(&table), vec![1]);

    // The Result screen ends, and the host starts the next build phase for
    // the seven teams that are left.
    table.continue_all();
    for client in &left {
        assert_eq!(
            table.phase(*client),
            Some(PhaseName::Build),
            "client {client}"
        );
        assert_eq!(table.in_match(*client, |view| view.state.round), 2);
        assert_eq!(out_on(&table, *client), vec![3], "client {client}");
        assert_eq!(table.end(*client), None);
        let me = &table.clients[*client];
        assert_eq!(count_named(&table, *client, "forfeit"), 1);
        assert!(!me.event_names().contains(&"protocol_error"));
        // Section 13.3: "with three or more players no attempt has status
        // 3"; the attempt's status is the round's.
        let file = me.files.last().expect("a match file");
        let statuses: Vec<AttemptStatus> = file.rounds[0]
            .attempts
            .iter()
            .map(|attempt| attempt.status)
            .collect();
        assert_eq!(statuses, vec![AttemptStatus::Verified], "client {client}");
        // Every client holds the same round (HR3).
        assert_eq!(Some(file), table.clients[0].files.last(), "client {client}");
    }
    assert_eq!(build_phases_said(&table), vec![1, 2]);
}

/// R7.13 with three or more players: "If a digest of theirs had differed
/// before they were gone, the mismatch report and the `mismatch` event are
/// still written for that board (Q180), and the round is judged without
/// them all the same."
///
/// The game of the player in slot 3 is corrupted from tick 0 on, so its
/// first digest differs from everybody's; then it quits during the battle.
#[test]
fn r7_13_with_eight_players_a_mismatch_with_a_player_gone_in_battle_is_still_reported() {
    let mut table = eight_in_a_long_battle(0x31, true);
    let gone = 3;
    let left: Vec<usize> = (0..usize::from(SEATS)).filter(|c| *c != gone).collect();
    // The corrupted game's tick-0 digest arrives everywhere, and differs.
    let differed = |table: &Table, client: usize| {
        table.clients[client].events.iter().any(|event| {
            matches!(
                event.kind,
                EventKind::DigestReceived {
                    player: Slot(3),
                    same: false,
                    ..
                }
            )
        })
    };
    table.until(FRAME_MS, 1_000, "the digest that differs", |table| {
        left.iter().all(|client| differed(table, *client))
    });
    for client in &left {
        assert_eq!(table.phase(*client), Some(PhaseName::Battle));
    }
    table.unplug(gone);
    table.until_results_final(400_000);
    for client in &left {
        assert_eq!(out_on(&table, *client), vec![3], "client {client}");
        assert_eq!(
            table.result(*client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::Verified),
            "client {client}"
        );
        assert_eq!(table.statuses(*client), vec![AttemptStatus::Verified]);
        assert_eq!(mismatches_on(&table, *client).len(), 1, "client {client}");
        assert_eq!(reports_asked_on(&table, *client), vec![(1, 0)]);
        assert_eq!(table.end(*client), None);
    }
}

/// R7.13 with three or more players: "A player who is gone after their
/// `last` digest arrived changes nothing about the round: it is verified or
/// not as usual, and the rule for a player gone in Result applies (section
/// 7.6)": they forfeit when the Result screen ends.
#[test]
fn r7_13_with_eight_players_a_player_gone_after_their_last_digest_forfeits_when_the_screen_ends() {
    let mut table = eight_in_a_long_battle(0x32, false);
    table.until_results_final(400_000);
    let gone = 3;
    table.unplug(gone);
    let left: Vec<usize> = (0..usize::from(SEATS)).filter(|c| *c != gone).collect();
    table.run(FRAME_MS, 10 * FRAME_MS);
    for client in &left {
        table.in_match(*client, |view| assert!(view.players[3].gone));
        assert_eq!(out_on(&table, *client), Vec::<u8>::new(), "client {client}");
        assert_eq!(table.statuses(*client), vec![AttemptStatus::Verified]);
    }
    table.continue_all();
    for client in &left {
        assert_eq!(table.phase(*client), Some(PhaseName::Build));
        assert_eq!(out_on(&table, *client), vec![3], "client {client}");
        assert!(table.clients[*client].wrote(&EventKind::Forfeit {
            player: Slot(3),
            reason: OutReason::ConnectionLost,
        }));
        assert_eq!(table.end(*client), None);
    }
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
    without_1.seats[1] = empty_seat(1);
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
            board: 0,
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

/// The slots a client shows as muted (section 10.11).
fn muted_on(table: &Table, client: usize) -> Vec<u8> {
    table.online(client, |online| {
        let muted = online.chat.expect("chat").muted;
        (0u8..)
            .zip(muted)
            .filter(|(_, muted)| *muted)
            .map(|(slot, _)| slot)
            .collect()
    })
}

/// The client mutes the players in `slots`.
fn mute(table: &mut Table, client: usize, slots: &[u8]) {
    for slot in slots {
        table.ok(
            client,
            Command::SetMuted {
                slot: Slot(*slot),
                muted: true,
            },
        );
    }
}

/// A session (client 0) in the lobby of a bare host on `test-8`, in slot 1,
/// with "Player 1" to "Player n" in the first `people` seats.
fn test_8_lobby_of_wire_host(people: u8) -> (Table, Wire) {
    let mut table = Table::new(0x3B);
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
    assert!(!host.take().is_empty());
    host.say(Message::Welcome(wire::Welcome {
        from: 0,
        your_slot: 1,
        lobby: lobby_of(people, false),
    }));
    table.step(FRAME_MS);
    assert_eq!(table.lobby(0), Some((Slot(1), lobby_of(people, false))));
    (table, host)
}

/// Section 10.11: "A mute lasts as long as the session with that player
/// (the lobby, the match and its rematches)". On a client in the lobby the
/// host's `Lobby` says who left (section 7.6): the mute of a player whose
/// seat is emptied ends there, and the next player in that seat is muted by
/// nobody. A `Lobby` that says something else leaves a mute as it is.
#[test]
fn section_10_11_on_a_client_a_mute_ends_when_the_lobby_shows_the_seat_emptied() {
    let (mut table, invite) = test_8_lobby(0x3A, 2);
    mute(&mut table, 1, &[0, 2]);

    table.ok(2, Command::SetReady(true));
    table.until(FRAME_MS, 1_000, "the ready on client 1", |table| {
        table
            .lobby(1)
            .is_some_and(|(_, lobby)| lobby.seats[2].ready)
    });
    assert_eq!(muted_on(&table, 1), vec![0, 2]);

    table.ok(2, Command::Leave);
    table.until(FRAME_MS, 1_000, "the empty seat on client 1", |table| {
        table
            .lobby(1)
            .is_some_and(|(_, lobby)| lobby.seats[2].kind == SeatKind::Empty)
    });
    assert_eq!(muted_on(&table, 1), vec![0]);

    // The next player in seat 2 is heard.
    let next = table.add();
    table.join(next, &invite, "Player 4");
    assert_eq!(table.lobby(next).map(|(slot, _)| slot), Some(Slot(2)));
    table.ok(next, Command::SendChat("hello".to_string()));
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(table.chat(1), vec![(2, "hello".to_string())]);
    assert_eq!(muted_on(&table, 1), vec![0]);
}

/// Section 10.11: the session with a player is over, too, when one `Lobby`
/// shows another player in their seat: the mute does not pass to whoever
/// sits there next. A seat whose player only changed colour and ready keeps
/// its mute.
#[test]
fn section_10_11_on_a_client_a_mute_ends_when_the_lobby_shows_another_player_in_the_seat() {
    let (mut table, mut host) = test_8_lobby_of_wire_host(4);
    mute(&mut table, 0, &[2, 3]);
    let mut lobby = lobby_of(4, false);
    lobby.seats[2].name = "Player 9".to_string();
    lobby.seats[3].colour = 8;
    lobby.seats[3].ready = true;
    host.say(Message::Lobby(wire::Lobby {
        from: 0,
        lobby: lobby.clone(),
    }));
    table.step(FRAME_MS);
    assert_eq!(table.lobby(0), Some((Slot(1), lobby)));
    assert_eq!(muted_on(&table, 0), vec![3]);
}

/// Section 10.11 in a match: the host's `Gone` says whose session is over
/// (section 7.6), and that player's mute ends on a client as it does on the
/// host. When the host itself is gone, "a client ... treats every other
/// player as gone": no mute is left.
#[test]
fn section_10_11_on_a_client_a_mute_ends_when_the_player_is_gone_from_the_match() {
    let (mut table, mut host) = test_8_lobby_of_wire_host(SEATS);
    host.say(Message::Start(wire::Start {
        from: 0,
        match_id: MatchId([0x4D; 16]),
        lobby: lobby_of(SEATS, true),
    }));
    host.say(Message::Phase(wire::Phase {
        from: 0,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
    }));
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    mute(&mut table, 0, &[0, 2, 3]);

    host.say(Message::Gone(wire::Gone {
        from: 0,
        slot: 2,
        reason: GoneReason::Left,
    }));
    table.step(FRAME_MS);
    table.in_match(0, |view| assert!(view.players[2].gone));
    assert_eq!(muted_on(&table, 0), vec![0, 3]);

    host.say(Message::Gone(wire::Gone {
        from: 0,
        slot: 0,
        reason: GoneReason::Left,
    }));
    host.close(protocol::CloseCode::Normal);
    table.run(FRAME_MS, 2 * FRAME_MS);
    table.in_match(0, |view| assert!(view.players[0].gone));
    assert_eq!(muted_on(&table, 0), Vec::<u8>::new());
}

/// R7.8 and R7.9 by hand: the `Commit` and the `Reveal` of a plan that buys
/// nothing, for the player in `slot`, in the build phase of `round`.
fn commit_and_reveal_nothing(match_id: &MatchId, round: u32, slot: u8) -> (Message, Message) {
    let nonce = Nonce([slot.wrapping_add(0xA0); 32]);
    let bytes = encode_round_plan(&RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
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

/// A session (client 0, slot 1) in Build 1 of a match on `test-8` that a
/// bare host started, with a person in every seat. Answers the match ID
/// too.
fn test_8_match_of_wire_host() -> (Table, Wire, MatchId) {
    let (mut table, mut host) = test_8_lobby_of_wire_host(SEATS);
    let match_id = MatchId([0x4D; 16]);
    host.say(Message::Start(wire::Start {
        from: 0,
        match_id,
        lobby: lobby_of(SEATS, true),
    }));
    host.say(Message::Phase(wire::Phase {
        from: 0,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
    }));
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    (table, host, match_id)
}

/// The session in slot 1 (client 0) and the bare host, which speaks for
/// every player in `others`, go through the plan exchange of `round` with
/// nobody buying anything, and through its battle, which has no units and
/// is over after one tick (R8.15): the host says back every `Digest` of the
/// session as each other player's, so the round is verified. The session
/// is left on the Result screen, with its status final.
fn play_a_round_of_nothing(
    table: &mut Table,
    host: &mut Wire,
    match_id: &MatchId,
    round: u32,
    others: &[u8],
) {
    a_round_of_nothing(table, host, match_id, round, others, true);
}

/// [`play_a_round_of_nothing`] for a session whose player is out: it locks
/// nothing in, and watches the round of the players in `others`.
fn watch_a_round_of_nothing(
    table: &mut Table,
    host: &mut Wire,
    match_id: &MatchId,
    round: u32,
    others: &[u8],
) {
    a_round_of_nothing(table, host, match_id, round, others, false);
}

/// The round of [`play_a_round_of_nothing`]; `local_plays` says whether the
/// session's player is in the match and locks in.
fn a_round_of_nothing(
    table: &mut Table,
    host: &mut Wire,
    match_id: &MatchId,
    round: u32,
    others: &[u8],
    local_plays: bool,
) {
    host.take();
    let said: Vec<(Message, Message)> = others
        .iter()
        .map(|slot| commit_and_reveal_nothing(match_id, round, *slot))
        .collect();
    for (commit, _) in &said {
        host.say(commit.clone());
    }
    if local_plays {
        table.ok(0, Command::LockIn);
    }
    for (_, reveal) in &said {
        host.say(reveal.clone());
    }
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(table.battle_of(0), Some((round, 0)));
    for message in host.take() {
        if let Message::Digest(heard) = message {
            for slot in others {
                host.say(Message::Digest(wire::Digest {
                    from: *slot,
                    ..heard
                }));
            }
        }
    }
    table.step(FRAME_MS);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Verified),
        "round {round}"
    );
}

/// R7.13 with three or more players, player by player: "a player who is
/// gone in Battle before their `last` digest arrived ... forfeits at once",
/// and "a player who is gone after their `last` digest arrived changes
/// nothing about the round". The round is "verified or not by the digests
/// of the players still in the match": it waits for those who are neither.
#[test]
fn r7_13_with_eight_players_only_a_player_whose_last_digest_is_missing_forfeits_at_once() {
    let others = [0u8, 2, 3, 4, 5, 6, 7];
    let (mut table, mut host, match_id) = test_8_match_of_wire_host();
    host.take();
    let said: Vec<(Message, Message)> = others
        .iter()
        .map(|slot| commit_and_reveal_nothing(&match_id, 1, *slot))
        .collect();
    for (commit, _) in &said {
        host.say(commit.clone());
    }
    table.ok(0, Command::LockIn);
    for (_, reveal) in &said {
        host.say(reveal.clone());
    }
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(table.battle_of(0), Some((1, 0)));
    let digests: Vec<wire::Digest> = host
        .take()
        .into_iter()
        .filter_map(|message| match message {
            Message::Digest(digest) => Some(digest),
            _ => None,
        })
        .collect();
    assert!(digests.iter().any(|digest| digest.last));
    let say_digests_of = |host: &mut Wire, slots: &[u8]| {
        for digest in &digests {
            for slot in slots {
                host.say(Message::Digest(wire::Digest {
                    from: *slot,
                    ..*digest
                }));
            }
        }
    };
    let gone = |slot: u8| {
        Message::Gone(wire::Gone {
            from: 0,
            slot,
            reason: GoneReason::ConnectionLost,
        })
    };

    // The digests of slots 0, 2 and 3 arrive, the `last` one too. Then
    // slots 3 and 5 are gone: slot 5 before its `last` digest, slot 3
    // after it.
    say_digests_of(&mut host, &[0, 2, 3]);
    host.say(gone(3));
    host.say(gone(5));
    table.step(FRAME_MS);
    assert_eq!(out_on(&table, 0), vec![5]);
    assert!(table.clients[0].wrote(&EventKind::Forfeit {
        player: Slot(5),
        reason: OutReason::ConnectionLost,
    }));
    table.in_match(0, |view| assert!(view.players[3].gone));
    assert_eq!(table.end(0), None);
    // Slots 4, 6 and 7 are still in the match, and awaited.
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Checking)
    );

    say_digests_of(&mut host, &[4, 6, 7]);
    table.step(FRAME_MS);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Verified)
    );
    assert_eq!(table.statuses(0), vec![AttemptStatus::Verified]);
    assert_eq!(out_on(&table, 0), vec![5]);

    // The rule for Result applies to slot 3: out when the screen ends.
    run_alive(&mut table, &mut host, 0, 100, RESULT_MS + 100);
    assert_eq!(out_on(&table, 0), vec![3, 5]);
    assert_eq!(table.end(0), None);
    assert_eq!(count_named(&table, 0, "protocol_error"), 0);
}

/// R7.13 with three or more players, on a client that loses the host in
/// Battle: it "treats every other player as gone" (section 7.6), none of
/// whose `last` digests arrived, so all forfeit at once, and "if the
/// forfeit leaves one team in the match, the match is over at once, as
/// after a surrender". Section 13.3: the attempt's status "never became
/// final", so it is 4.
#[test]
fn r7_13_with_eight_players_a_client_that_loses_the_host_in_battle_is_left_as_the_winner() {
    let others = [0u8, 2, 3, 4, 5, 6, 7];
    let (mut table, mut host, match_id) = test_8_match_of_wire_host();
    let said: Vec<(Message, Message)> = others
        .iter()
        .map(|slot| commit_and_reveal_nothing(&match_id, 1, *slot))
        .collect();
    for (commit, _) in &said {
        host.say(commit.clone());
    }
    table.ok(0, Command::LockIn);
    for (_, reveal) in &said {
        host.say(reveal.clone());
    }
    table.run(FRAME_MS, 4 * FRAME_MS);
    assert_eq!(table.battle_of(0), Some((1, 0)));
    assert_eq!(table.end(0), None);

    host.close(protocol::CloseCode::Normal);
    table.run(FRAME_MS, 2 * FRAME_MS);
    let end = table.end(0).expect("game over at once");
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.winner_team, Some(TeamId(1)));
    assert_eq!(end.reason, FileEndReason::Forfeit);
    assert_eq!(out_on(&table, 0), others.to_vec());
    assert_eq!(count_named(&table, 0, "forfeit"), others.len());
    assert_eq!(table.statuses(0), Vec::new());
    let file = table.clients[0].files.last().expect("a match file");
    let statuses: Vec<AttemptStatus> = file.rounds[0]
        .attempts
        .iter()
        .map(|attempt| attempt.status)
        .collect();
    assert_eq!(statuses, vec![AttemptStatus::NotFinished]);
}

/// Section 7.6, Outcome, in Result: "otherwise they forfeit when the screen
/// ends." Section 4.1, Forfeit: "With three or more players a player who
/// leaves or forfeits is out like a player at 0 LP, from wherever the match
/// stood, and the match goes on while two or more teams are left (Q86)."
/// A client whose own Result screen has ended, and which waits for the
/// host's `Phase` (R7.22), is told that another player is gone: that player
/// forfeits at once, and the host's next build phase follows as usual.
#[test]
fn section_7_6_with_eight_players_a_player_gone_after_the_result_screen_ended_is_out_at_once() {
    let (mut table, mut host, match_id) = test_8_match_of_wire_host();
    play_a_round_of_nothing(&mut table, &mut host, &match_id, 1, &[0, 2, 3, 4, 5, 6, 7]);
    // The screen's 10 s, with no Continue from anybody.
    run_alive(&mut table, &mut host, 0, 100, RESULT_MS + 100);
    assert_eq!(
        table.result(0),
        Some((Confirmation::Verified, ResultClock::WaitingForHost))
    );
    assert_eq!(out_on(&table, 0), Vec::<u8>::new());

    host.say(Message::Gone(wire::Gone {
        from: 0,
        slot: 3,
        reason: GoneReason::ConnectionLost,
    }));
    table.step(FRAME_MS);
    // Out at once, and the match goes on: seven teams are left.
    assert_eq!(out_on(&table, 0), vec![3]);
    assert!(table.clients[0].wrote(&EventKind::Forfeit {
        player: Slot(3),
        reason: OutReason::ConnectionLost,
    }));
    assert_eq!(table.end(0), None);
    assert_eq!(
        table.result(0),
        Some((Confirmation::Verified, ResultClock::WaitingForHost))
    );
    assert_eq!(
        table.banner(0),
        Some(Banner::Disconnected { slot: Slot(3) })
    );

    // The host's `Phase` starts the next build phase, as after any
    // verified round that did not decide the match (R7.7).
    host.say(Message::Phase(wire::Phase {
        from: 0,
        round: 2,
        attempt: 0,
        phase: PhaseKind::Build,
    }));
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    assert_eq!(table.in_match(0, |view| view.state.round), 2);
    assert_eq!(out_on(&table, 0), vec![3]);
    let names = table.clients[0].event_names();
    assert_eq!(names.iter().filter(|name| **name == "forfeit").count(), 1);
    assert!(!names.contains(&"protocol_error"));
    assert_eq!(host.closed_with(), None);
}

/// A match on `test-8` in Build 1 between seven sessions in slots 0 to 6
/// (the host is client 0) and a bare client in slot 7. Answers the match
/// ID too.
fn seven_sessions_and_a_bare_client(seed: u64) -> (Table, Wire, MatchId) {
    let (mut table, invite) = test_8_lobby(seed, SEATS - 2);
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.hello("Player 8");
    table.step(FRAME_MS);
    wire.say(Message::SetReady(wire::SetReady {
        from: 7,
        ready: true,
    }));
    table.start();
    let match_id = table.match_id(0);
    (table, wire, match_id)
}

/// R7.11 by hand: the bare client in slot 7 commits to one plan for round 1
/// and reveals another, which makes its plan invalid on every client.
fn say_an_invalid_plan(wire: &mut Wire, match_id: &MatchId) {
    let nonce = Nonce([0xA7; 32]);
    let committed = encode_round_plan(&RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    let revealed = encode_round_plan(&RoundPlan {
        packs: vec![PlannedPack {
            kind: UnitKind::Sniper as u8,
            centre: in_zone(LayoutId::Test8, Slot(7), 160, 160),
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(7), 1),
        }],
        techs: Vec::new(),
        levels: Vec::new(),
        ..RoundPlan::default()
    });
    wire.say(Message::Commit(wire::Commit {
        from: 7,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        commitment: plan_commitment(match_id, 1, 0, PhaseKind::Build, 7, &nonce, &committed),
    }));
    wire.say(Message::Reveal(wire::Reveal {
        from: 7,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        nonce,
        plan: revealed,
    }));
}

/// How many events of this name a client wrote.
fn count_named(table: &Table, client: usize, name: &str) -> usize {
    table.clients[client]
        .event_names()
        .iter()
        .filter(|written| **written == name)
        .count()
}

/// The seven sessions lock in, play the battle of `round` and press
/// Continue: the round is verified on each of them, and they are in the
/// next build phase. Only the host has units (one Sniper), so the battle is
/// over after one tick (R8.15).
fn seven_play_a_round(table: &mut Table, round: u32) {
    let people = usize::from(SEATS - 1);
    assert_eq!(table.in_match(0, |view| view.state.round), round);
    table.lock_in_all();
    table.until_results_final(10_000);
    for client in 0..people {
        assert_eq!(table.battle_of(client), Some((round, 0)), "client {client}");
        assert_eq!(
            table.result(client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::Verified),
            "client {client}, round {round}"
        );
    }
    table.continue_all();
    for client in 0..people {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(table.in_match(client, |view| view.state.round), round + 1);
    }
}

/// R7.14 for a player who is out (treemom, 2026-12-11): a player who is out
/// has no bearing on the match, so nobody waits for them. The host does not
/// count them late, spends none of their allowance, shows no "Waiting for"
/// and never says `Gone` with reason 3 about them. The sibling of the R7.11
/// test above, in which the client that is out keeps saying `Ping`: here it
/// says nothing more.
///
/// Section 7.6: a connection that stays silent for 30 s is closed as a dead
/// one, as outside a match, where there is no allowance either: `Gone` with
/// reason 2, and nothing in the match changes, because the player was out
/// already.
#[test]
fn r7_14_with_eight_players_a_player_who_is_out_and_silent_is_not_waited_for() {
    let people = usize::from(SEATS - 1);
    let (mut table, mut wire, match_id) = seven_sessions_and_a_bare_client(0x14);
    table.buy(0, UnitKind::Sniper, 160, 160);
    say_an_invalid_plan(&mut wire, &match_id);
    // Round 1 is fought without the player whose plan is invalid (R7.11).
    seven_play_a_round(&mut table, 1);
    for client in 0..people {
        assert_eq!(out_on(&table, client), vec![7], "client {client}");
    }
    wire.take();

    // From here on the client that is out says nothing. Past the 5 s after
    // which a player in the match would be late, and the 2 s after which
    // the banner would show:
    table.run(100, 8_000);
    for client in 0..people {
        assert_eq!(count_named(&table, client, "player_late"), 0);
        assert_eq!(table.banner(client), None, "client {client}");
    }

    // Round 2 is played by the seven who are left, and verified.
    seven_play_a_round(&mut table, 2);

    // 30 s of silence: the host closes the dead connection, with the code
    // of a normal close, and tells the others that it is lost (reason 2).
    table.run(100, 25_000);
    assert_eq!(wire.closed_with(), Some(0));
    let lost = Message::Gone(wire::Gone {
        from: 0,
        slot: 7,
        reason: GoneReason::ConnectionLost,
    });
    assert!(table.clients[0].sent.contains(&lost));
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(7)),
        reason: ConnectionLostReason::Silent,
    }));
    for client in 0..people {
        table.in_match(client, |view| assert!(view.players[7].gone));
        assert_eq!(table.end(client), None, "client {client}");
    }

    // The match goes on as if nothing had happened: round 3, and then well
    // past the 65 s after which a silent player in the match is overdue.
    seven_play_a_round(&mut table, 3);
    table.run(100, 30_000);
    for client in 0..people {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(table.in_match(client, |view| view.state.round), 4);
        assert_eq!(out_on(&table, client), vec![7], "client {client}");
        assert_eq!(table.end(client), None);
        assert_eq!(table.statuses(client), vec![AttemptStatus::Verified; 3]);
        // The one forfeit is the invalid plan's.
        assert_eq!(count_named(&table, client, "forfeit"), 1);
        assert_eq!(count_named(&table, client, "connection_lost"), 1);
        assert_eq!(count_named(&table, client, "player_late"), 0);
        assert_eq!(count_named(&table, client, "protocol_error"), 0);
    }
    // Never overdue: no `Gone` with reason 3 from the host, and none at all
    // to the player it would have named.
    assert!(table.clients[0].sent.iter().all(|message| !matches!(
        message,
        Message::Gone(gone) if gone.reason == GoneReason::Overdue
    )));
    let heard = wire.take();
    assert!(
        heard
            .iter()
            .all(|message| !matches!(message, Message::Gone(_))),
        "{heard:?}"
    );
}

/// R7.14 for a player who goes out while they are late (treemom,
/// 2026-12-11): the bare client says its plan and then nothing, while the
/// others still plan, so it is late after 5 s like any player in the match
/// (case 1). When the plans are revealed its plan is invalid and it is out
/// (R7.11): from then on nobody waits for it. It stops being late, which
/// `player_late` records (section 13.2), the banner goes, and its allowance
/// is spent no further.
#[test]
fn r7_14_with_eight_players_a_late_player_who_goes_out_stops_being_late() {
    let people = usize::from(SEATS - 1);
    let (mut table, mut wire, match_id) = seven_sessions_and_a_bare_client(0x15);
    say_an_invalid_plan(&mut wire, &match_id);
    table.run(100, 8_000);
    let late = late_events(&table, 0, 7);
    assert!(
        matches!(late[..], [(true, left_ms)] if left_ms >= 59_800),
        "{late:?}"
    );
    assert!(matches!(
        table.banner(0),
        Some(Banner::WaitingFor { slot: Slot(7), .. })
    ));

    for client in 0..people {
        table.ok(client, Command::LockIn);
    }
    table.until(FRAME_MS, 10_000, "the plans revealed", |table| {
        (0..people).all(|client| out_on(table, client) == vec![7])
    });
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(out_on(&table, 0), vec![7]);
    // Late from 5 s after it was last heard, which was one step of 0.1 s
    // in, to a few frames after the 8 s: between 2.9 s and 3 s of the 60 s
    // are spent, and what is left is what `player_late` records.
    let late = late_events(&table, 0, 7);
    assert!(
        matches!(late[..], [(true, _), (false, left_ms)] if (57_000..=57_100).contains(&left_ms)),
        "{late:?}"
    );
    assert_eq!(table.banner(0), None);

    // Still silent, and no longer late.
    table.run(100, 10_000);
    assert_eq!(late_events(&table, 0, 7).len(), 2);
    assert_eq!(table.banner(0), None);
    assert_eq!(wire.closed_with(), None);
}

/// R7.14 for a host who is out (treemom, 2026-12-11), seen from a client:
/// "every client observes the host in the same way", so a host who is out
/// is not counted late for what a player in the match is late for, and no
/// "Waiting for" shows: here it says nothing at all in a build phase, where
/// it owes no `Phase`. (A `Phase` it owes is the one thing every client
/// still waits on it for: the test below.) Section 7.6: its connection is
/// closed when nothing has arrived on it for 30 s, as a lost connection;
/// for a client that is the end of its session with everybody ("a client
/// whose connection to the host closes treats every other player as gone").
#[test]
fn r7_14_a_client_does_not_count_a_host_who_is_out_as_late() {
    let (mut table, mut host, _) = test_8_match_of_wire_host();
    host.say(Message::Surrender(wire::Surrender { from: 0 }));
    table.step(FRAME_MS);
    assert_eq!(out_on(&table, 0), vec![0]);
    assert_eq!(table.end(0), None);
    host.take();

    // The host says nothing more.
    table.run(100, 10_000);
    assert_eq!(count_named(&table, 0, "player_late"), 0);
    assert_eq!(table.banner(0), None);
    assert_eq!(host.closed_with(), None);
    assert_eq!(table.end(0), None);

    table.run(100, 20_500);
    assert_eq!(host.closed_with(), Some(0));
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(0)),
        reason: ConnectionLostReason::Silent,
    }));
    assert_eq!(count_named(&table, 0, "player_late"), 0);
    assert_eq!(table.banner(0), Some(Banner::ConnectionLost));
}

/// R7.14, case 5, for a host who is out: "they are the host, and a `Phase`
/// it owes is missing more than 5 s after it was due ... the one after a
/// Result screen (due when the observer's screen was done, R7.22)." A host
/// who is out still starts every phase (R7.7), so the match waits on it for
/// that as it does on a host who is in the match: a host that keeps its
/// connection alive and never sends the `Phase` would otherwise hold every
/// client on "Waiting for the host..." for ever. That the sentence of R7.14
/// about a player who is out ("never late, and nobody waits for them") does
/// not cover the `Phase` a host owes is our reading: it was written for a
/// joiner who is out.
///
/// The host here surrenders, and from then on says `Ping` at every step, so
/// it is never silent. After the first round it sends the `Phase` late: it
/// is late from 5 s after the client's Result screen was done, "Waiting for
/// NAME" shows after 2 s more, and it stops being late when the `Phase`
/// arrives. After the second round it sends none: its allowance, the one
/// allowance of 60 s for the whole match, runs out, and it is gone.
#[test]
fn r7_14_a_client_counts_a_host_who_is_out_as_late_for_a_phase_it_owes_and_at_0_as_gone() {
    let others = [2u8, 3, 4, 5, 6, 7];
    let waiting_for_host = Some((Confirmation::Verified, ResultClock::WaitingForHost));
    let (mut table, mut host, match_id) = test_8_match_of_wire_host();
    host.say(Message::Surrender(wire::Surrender { from: 0 }));
    table.step(FRAME_MS);
    assert_eq!(out_on(&table, 0), vec![0]);
    assert_eq!(table.end(0), None);

    // Round 1, and the screen's 10 s: the host owes `Phase` (2, 0, build).
    play_a_round_of_nothing(&mut table, &mut host, &match_id, 1, &others);
    run_alive(&mut table, &mut host, 0, 100, RESULT_MS + 100);
    assert_eq!(table.result(0), waiting_for_host);
    assert_eq!(late_events(&table, 0, 0), Vec::new());
    // More than 5 s after it was due: late, with close to all of its 60 s.
    run_alive(&mut table, &mut host, 0, 100, 4_800);
    assert_eq!(late_events(&table, 0, 0), Vec::new());
    assert_eq!(table.banner(0), None);
    run_alive(&mut table, &mut host, 0, 100, 400);
    let late = late_events(&table, 0, 0);
    assert!(
        matches!(late[..], [(true, left_ms)] if left_ms >= 59_600),
        "{late:?}"
    );
    // Late for 2 s: "Waiting for NAME".
    run_alive(&mut table, &mut host, 0, 100, 2_000);
    assert!(matches!(
        table.banner(0),
        Some(Banner::WaitingFor { slot: Slot(0), .. })
    ));
    assert_eq!(table.result(0), waiting_for_host);

    // The `Phase` arrives: no longer late, and what is left of the 60 s is
    // kept. Late from 5 s after the screen was done to here: between 2 s
    // and 2.5 s.
    host.say(Message::Phase(wire::Phase {
        from: 0,
        round: 2,
        attempt: 0,
        phase: PhaseKind::Build,
    }));
    table.step(FRAME_MS);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    assert_eq!(table.in_match(0, |view| view.state.round), 2);
    let late = late_events(&table, 0, 0);
    let [(true, _), (false, left_ms)] = late[..] else {
        panic!("{late:?}");
    };
    assert!((57_400..=58_000).contains(&left_ms), "{late:?}");
    assert_eq!(table.banner(0), None);

    // Round 2: this time the `Phase` it owes never comes. Late again 5 s
    // after the screen was done.
    play_a_round_of_nothing(&mut table, &mut host, &match_id, 2, &others);
    run_alive(&mut table, &mut host, 0, 100, RESULT_MS + 100);
    assert_eq!(table.result(0), waiting_for_host);
    run_alive(&mut table, &mut host, 0, 100, 5_200);
    assert_eq!(late_events(&table, 0, 0).len(), 3);
    assert_eq!(table.end(0), None);
    assert_eq!(host.closed_with(), None);
    // Short of what is left of the allowance, it is still waited for.
    run_alive(&mut table, &mut host, 0, 100, u64::from(left_ms) - 1_000);
    assert!(matches!(
        table.banner(0),
        Some(Banner::WaitingFor { slot: Slot(0), allowance_left_ms }) if allowance_left_ms <= 1_500
    ));
    assert_eq!(table.end(0), None);
    assert_eq!(host.closed_with(), None);

    // At 0 it is gone: this client "decides by itself, and closes its
    // connection", and with the host every other player is gone for it.
    run_alive(&mut table, &mut host, 0, 100, 1_500);
    assert_eq!(host.closed_with(), Some(0));
    assert!(table.clients[0].wrote(&EventKind::ConnectionLost {
        player: Some(Slot(0)),
        reason: ConnectionLostReason::Overdue,
    }));
    assert_eq!(count_named(&table, 0, "connection_lost"), 1);
    assert_eq!(count_named(&table, 0, "protocol_error"), 0);
    assert_eq!(table.banner(0), Some(Banner::ConnectionLost));
    table.in_match(0, |view| {
        assert!(
            view.players
                .iter()
                .all(|player| player.gone || player.slot == Slot(1))
        );
    });
    let end = table.end(0).expect("game over");
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.reason, FileEndReason::Forfeit);
}

/// The `battle_ended` events a client wrote, in order: the survivors and
/// the final digest of each battle it ran to its end.
fn battles_ended_on(table: &Table, client: usize) -> Vec<EventKind> {
    table.clients[client]
        .events
        .iter()
        .map(|event| event.kind.clone())
        .filter(|kind| kind.name() == "battle_ended")
        .collect()
}

/// The presentation events of battle ticks that a client's updates passed
/// on so far (R6.6), in order.
fn battle_events_shown_on(table: &Table, client: usize) -> Vec<sim::BattleEvent> {
    table.clients[client]
        .presentation
        .iter()
        .filter_map(|event| match event {
            crate::PresentationEvent::Battle(event) => Some(*event),
            crate::PresentationEvent::MatchStarted => None,
        })
        .collect()
}

/// What a client's log holds of the battles it ran, in order (section
/// 13.2): `battle_started`, every `digest_sent`, the detail events of the
/// ticks, `battle_ended` and `round_result`, each with its round, attempt
/// and tick.
fn logged_of_battles_on(table: &Table, client: usize) -> Vec<GameEvent> {
    table.clients[client]
        .events
        .iter()
        .filter(|event| {
            matches!(
                event.kind.name(),
                "battle_started"
                    | "digest_sent"
                    | "unit_died"
                    | "unit_spawned"
                    | "barrier_broken"
                    | "rocket_intercepted"
                    | "interception_missed"
                    | "battle_ended"
                    | "round_result"
            )
        })
        .cloned()
        .collect()
}

/// The `mismatch` events a client wrote, in order, each with its match,
/// round, attempt and tick (the report's `first_bad_tick`) and the name of
/// its report.
fn mismatches_on(table: &Table, client: usize) -> Vec<GameEvent> {
    table.clients[client]
        .events
        .iter()
        .filter(|event| event.kind.name() == "mismatch")
        .cloned()
        .collect()
}

/// The round and attempt of every mismatch report a client asked for
/// (section 13.4), in order.
fn reports_asked_on(table: &Table, client: usize) -> Vec<(u32, u8)> {
    table.clients[client]
        .reports
        .iter()
        .map(|report| (report.round, report.attempt))
        .collect()
}

/// The player in `slot`, a session, surrenders in the build phase the match
/// is in: out on every client, and the match goes on (section 7.12).
fn surrender_and_stay(table: &mut Table, slot: u8) {
    table.ok(usize::from(slot), Command::Surrender);
    table.until(FRAME_MS, 1_000, "the surrender on every client", |table| {
        (0..table.clients.len()).all(|client| out_on(table, client).contains(&slot))
    });
    for client in 0..table.clients.len() {
        assert_eq!(table.end(client), None, "client {client}");
    }
}

/// R7.7 for a player who is out (treemom, 2026-12-11): a client whose local
/// player is out follows the host's later phases, and keeps watching to the
/// end of the match (section 15.2: "a player who is out may keep
/// watching"). Nobody waits for it (R8.30), so the host's next `Phase` can
/// arrive while its own battle is still running, where that `Phase` does
/// not follow from its match state: no protocol error (R7.19), it goes
/// where the host says.
///
/// Here the game of the player who is out stalls through the whole first
/// round. When it runs again it holds every message of that round and the
/// host's `Phase` (2, 0, build) at once: it computes the battle it missed
/// to its end by itself (HR3), finds it verified like everybody else, and
/// is in Build 2 with the others. It then watches round 2 as it happens,
/// and reaches Game over with the others.
///
/// Section 5.4, step 3: "a slow frame never causes a burst". The battle it
/// missed is computed within one update and was never shown, so none of its
/// ticks' presentation events are passed on: there is no frame they belong
/// to. What it writes to the log is what a client that watched the battle
/// writes (section 13.2): the detail events, every digest, the battle's end
/// and the round's result.
#[test]
fn r7_7_with_eight_players_a_player_who_is_out_follows_the_hosts_phases_to_game_over() {
    let seats = usize::from(SEATS);
    let (mut table, _) = test_8_lobby(0x77, SEATS - 1);
    table.start();
    let watcher = 5;
    surrender_and_stay(&mut table, 5);
    let playing: Vec<usize> = (0..seats).filter(|client| *client != watcher).collect();

    // Round 1: the players in slots 0 and 1 each buy one Sniper, out of
    // each other's range, so the battle takes some seconds. The game of
    // the player who is out stalls before anybody has locked in.
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.buy_far(1, UnitKind::Sniper, 100, 100);
    table.clients[watcher].frozen = true;
    table.lock_in_all();
    table.until_results_final(60_000);
    table.continue_all();
    for client in &playing {
        assert_eq!(table.phase(*client), Some(PhaseName::Build));
        assert_eq!(table.in_match(*client, |view| view.state.round), 2);
        assert_eq!(table.statuses(*client), vec![AttemptStatus::Verified]);
    }
    assert_eq!(build_phases_said(&table), vec![1, 2]);
    assert_eq!(battles_ended_on(&table, 0).len(), 1);
    let ticks = table.clients[0]
        .events
        .iter()
        .find(|event| event.kind.name() == "battle_ended")
        .and_then(|event| event.context.tick)
        .expect("the tick the battle ended on");
    assert!(ticks > 30, "a battle of {ticks} ticks");

    // It runs again, a whole round behind: Build 1, with everything of
    // round 1 and the host's next `Phase` waiting.
    assert_eq!(table.in_match(watcher, |view| view.state.round), 1);
    table.clients[watcher].frozen = false;
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(count_named(&table, watcher, "protocol_error"), 0);
    assert_eq!(count_named(&table, watcher, "connection_lost"), 0);
    assert_eq!(table.phase(watcher), Some(PhaseName::Build));
    assert_eq!(table.in_match(watcher, |view| view.state.round), 2);
    // It computed the battle it missed, to the same end, and compared it.
    assert_eq!(
        battles_ended_on(&table, watcher),
        battles_ended_on(&table, 0)
    );
    assert_eq!(table.statuses(watcher), vec![AttemptStatus::Verified]);
    assert_eq!(life_points(&table, watcher), life_points(&table, 0));
    assert_eq!(count_named(&table, watcher, "mismatch"), 0);
    // The battle that was not shown passed on none of its ticks' events,
    // where the host, which showed it, passed on every one of them.
    assert_eq!(battle_events_shown_on(&table, watcher), Vec::new());
    let shown_in_round_1 = battle_events_shown_on(&table, 0);
    assert!(shown_in_round_1.len() > 2, "{shown_in_round_1:?}");
    // Its log holds the battle as the host's does: the same digests at the
    // same ticks, the same detail events, the same end and result.
    let logged = logged_of_battles_on(&table, watcher);
    assert_eq!(logged, logged_of_battles_on(&table, 0));
    let named = |name: &str| {
        logged
            .iter()
            .filter(|event| event.kind.name() == name)
            .count()
    };
    assert!(named("digest_sent") > 2);
    assert!(named("unit_died") > 0);
    assert_eq!(named("round_result"), 1);

    // Round 2: it watches the battle as it happens.
    table.lock_in_all();
    for client in 0..seats {
        assert_eq!(table.phase(client), Some(PhaseName::Battle));
        assert_eq!(table.battle_of(client), Some((2, 0)), "client {client}");
    }
    table.until_results_final(60_000);
    for client in 0..seats {
        assert_eq!(
            table.result(client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::Verified),
            "client {client}"
        );
    }
    // A battle it shows passes on its ticks' events as on any client.
    let shown_by_host = battle_events_shown_on(&table, 0);
    assert!(shown_by_host.len() > shown_in_round_1.len());
    assert_eq!(
        battle_events_shown_on(&table, watcher),
        shown_by_host[shown_in_round_1.len()..]
    );
    table.continue_all();
    for client in 0..seats {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(table.in_match(client, |view| view.state.round), 3);
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::Verified, AttemptStatus::Verified],
            "client {client}"
        );
        assert_eq!(life_points(&table, client), life_points(&table, 0));
    }
    assert_eq!(build_phases_said(&table), vec![1, 2, 3]);

    // The others surrender one after the other, until one team is left:
    // Game over on every client, the one who is out included.
    for slot in [1u8, 2, 3, 4, 6, 7] {
        table.ok(usize::from(slot), Command::Surrender);
        table.run(FRAME_MS, 3 * FRAME_MS);
    }
    let end = table.end(0).expect("game over");
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.winner_team, Some(TeamId(0)));
    assert_eq!(end.reason, FileEndReason::Surrender);
    assert_eq!(end.out_slot, Some(Slot(7)));
    for client in 0..seats {
        assert_eq!(table.end(client), Some(end), "client {client}");
        assert_eq!(count_named(&table, client, "protocol_error"), 0);
        assert_eq!(count_named(&table, client, "connection_lost"), 0);
        // Nobody is gone: the one who is out stayed to the end.
        assert!(table.rematch_available(client), "client {client}");
    }
    table.online(0, |online| {
        let slots: Vec<u8> = online.connections.iter().map(|c| c.slot.0).collect();
        assert_eq!(slots, vec![1, 2, 3, 4, 5, 6, 7]);
    });
}

/// R7.7 for a player who is out, with R7.12: the host's `Phase` (n, 1,
/// replay) arrives while the battle of attempt 0 still runs on the client
/// of the player who is out. It follows, and it runs the replay, "the plans
/// and nonces ... those of attempt 0". One player's game is corrupted at
/// tick 0 of every battle (section 13.7), so both attempts are not
/// verified, and the match ends with no winner on every client, the one who
/// is out included.
///
/// R7.12: "the battle still plays to its end ... every client ... writes a
/// mismatch report (section 13.4) and a `mismatch` event." The client of
/// the player who is out is a client like any other there: before it
/// follows into the replay it runs the battle of attempt 0 to its end, at
/// once, and records the attempt as not verified, with its report and its
/// `mismatch` event, as the host did.
#[test]
fn r7_7_with_eight_players_a_player_who_is_out_follows_the_host_into_a_replay() {
    let seats = usize::from(SEATS);
    let (mut table, invite) = test_8_host(0x78);
    for n in 1..SEATS {
        let config = SessionConfig {
            corrupt_tick: (n == 2).then_some(0),
            ..crate::support::config()
        };
        let client = table.add_with(config);
        table.join(client, &invite, &format!("Player {}", n + 1));
    }
    table.start();
    let watcher = 5;
    surrender_and_stay(&mut table, 5);
    let playing: Vec<usize> = (0..seats).filter(|client| *client != watcher).collect();

    // A unit for the fault to change, and a battle of some seconds.
    table.buy(0, UnitKind::Sniper, 100, 100);
    table.buy_far(1, UnitKind::Sniper, 100, 100);
    table.clients[watcher].frozen = true;
    table.lock_in_all();
    table.until_results_final(60_000);
    for client in &playing {
        assert_eq!(
            table.result(*client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::NotVerified),
            "client {client}"
        );
    }
    // The Result screen ends, and the host starts the replay.
    table.until(FRAME_MS, 10_000, "the replay", |table| {
        playing
            .iter()
            .all(|client| table.battle_of(*client) == Some((1, 1)))
    });

    // The game of the player who is out runs again: it holds the plans, the
    // digests of attempt 0 and the host's `Phase` (1, 1, replay) at once.
    table.clients[watcher].frozen = false;
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(count_named(&table, watcher, "protocol_error"), 0);
    assert_eq!(count_named(&table, watcher, "connection_lost"), 0);
    assert_eq!(table.battle_of(watcher), Some((1, 1)));
    // Attempt 0 was played to its end and compared first: not verified,
    // with the `mismatch` event and the request for the report (R7.12).
    assert_eq!(table.statuses(watcher), vec![AttemptStatus::NotVerified]);
    assert_eq!(mismatches_on(&table, watcher).len(), 1);
    assert_eq!(reports_asked_on(&table, watcher), vec![(1, 0)]);

    // Attempt 1 is not verified either: "This match cannot be completed."
    table.until(FRAME_MS, 60_000, "game over everywhere", |table| {
        (0..seats).all(|client| table.end(client).is_some())
    });
    let end = table.end(0).expect("game over");
    assert_eq!(end.outcome, MatchOutcome::NotVerified);
    assert_eq!(end.winner_team, None);
    for client in 0..seats {
        assert_eq!(table.end(client), Some(end), "client {client}");
        assert_eq!(count_named(&table, client, "protocol_error"), 0);
        assert_eq!(count_named(&table, client, "connection_lost"), 0);
    }
    // The replay it ran is the replay the host ran: both games are honest,
    // so the two battles end on the same tick, with the same survivors and
    // the same final digest (HR3). The seed of a replay differs from that
    // of attempt 0 (section 7.4), and so does its end: a replay from the
    // wrong seed, or the battle of attempt 0 run again, would not pass.
    let replay_ended = |client: usize| {
        table.clients[client]
            .events
            .iter()
            .find(|event| event.kind.name() == "battle_ended" && event.context.attempt == Some(1))
            .map(|event| (event.context.tick, event.kind.clone()))
            .expect("the end of the replay")
    };
    assert_eq!(replay_ended(watcher), replay_ended(0));
    let host_ended = battles_ended_on(&table, 0);
    assert_eq!(host_ended.len(), 2);
    assert_ne!(host_ended[0], host_ended[1], "attempt 0 and its replay");
    // Both attempts ended on the client of the player who is out as on the
    // host, and both differed from the corrupted game like everybody's:
    // each is recorded as not verified, with its `mismatch` event and its
    // report, as on the host (R7.12: "a second report is written").
    assert_eq!(battles_ended_on(&table, watcher), host_ended);
    assert_eq!(
        table.statuses(watcher),
        vec![AttemptStatus::NotVerified, AttemptStatus::NotVerified]
    );
    assert_eq!(table.statuses(watcher), table.statuses(0));
    assert_eq!(mismatches_on(&table, watcher).len(), 2);
    assert_eq!(mismatches_on(&table, watcher), mismatches_on(&table, 0));
    assert_eq!(reports_asked_on(&table, watcher), vec![(1, 0), (1, 1)]);
    assert_eq!(
        reports_asked_on(&table, watcher),
        reports_asked_on(&table, 0)
    );
    let attempts_in_file = |client: usize| -> Vec<(u8, AttemptStatus)> {
        let file = table.clients[client].files.last().expect("a match file");
        file.rounds[0]
            .attempts
            .iter()
            .map(|attempt| (attempt.attempt, attempt.status))
            .collect()
    };
    assert_eq!(
        attempts_in_file(watcher),
        vec![
            (0, AttemptStatus::NotVerified),
            (1, AttemptStatus::NotVerified)
        ]
    );
    assert_eq!(attempts_in_file(watcher), attempts_in_file(0));
}

/// R7.12, with R7.7 for a player who is out: "a round in which one player's
/// digest differed and another player is gone before their `last` digest
/// arrived is not verified on every client and is replayed (Q175); the
/// player who is gone has forfeited by then (R7.13)": at once, when they
/// were gone. So it is on the client of a player who is out, which the
/// host's `Phase` (n, 1, replay) finds with its battle of attempt 0 still
/// running: the player who is gone forfeits on it before its replay
/// begins, so that it replays the battle the others replay.
///
/// One player's game is corrupted at tick 0 of every battle (section 13.7).
/// Another player's game quits during the battle of attempt 0, which the
/// host tells everybody with `Gone`. The game of the player who is out
/// stalls from the build phase on, and holds all of it at once when it runs
/// again.
#[test]
fn r7_12_with_eight_players_a_gone_player_forfeits_before_the_replay_also_where_a_player_is_out() {
    let seats = usize::from(SEATS);
    let (mut table, invite) = test_8_host(0x79);
    for n in 1..SEATS {
        let config = SessionConfig {
            corrupt_tick: (n == 2).then_some(0),
            ..crate::support::config()
        };
        let client = table.add_with(config);
        table.join(client, &invite, &format!("Player {}", n + 1));
    }
    table.start();
    let (watcher, quitter) = (5, 6);
    surrender_and_stay(&mut table, 5);
    let playing: Vec<usize> = (0..seats)
        .filter(|client| *client != watcher && *client != quitter)
        .collect();

    table.buy(0, UnitKind::Sniper, 100, 100);
    table.buy_far(1, UnitKind::Sniper, 100, 100);
    table.clients[watcher].frozen = true;
    table.lock_in_all();
    // A second into the battle of attempt 0, one game quits: gone before
    // its `last` digest.
    table.run(FRAME_MS, 1_000);
    for client in &playing {
        assert_eq!(table.phase(*client), Some(PhaseName::Battle));
    }
    table.unplug(quitter);
    table.until_results_final(60_000);
    for client in &playing {
        assert_eq!(
            table.result(*client).map(|(confirmation, _)| confirmation),
            Some(Confirmation::NotVerified),
            "client {client}"
        );
        // Gone before its `last` digest: out at once (R7.13).
        assert_eq!(out_on(&table, *client), vec![5, 6], "client {client}");
    }
    // The Result screen ends, and the host starts the replay.
    table.until(FRAME_MS, 10_000, "the replay", |table| {
        playing
            .iter()
            .all(|client| table.battle_of(*client) == Some((1, 1)))
    });
    for client in &playing {
        assert_eq!(out_on(&table, *client), vec![5, 6], "client {client}");
    }

    // The game of the player who is out runs again: the plans, the digests
    // of attempt 0, the host's `Gone` and its `Phase` (1, 1, replay), all
    // at once.
    table.clients[watcher].frozen = false;
    table.run(FRAME_MS, 2 * FRAME_MS);
    assert_eq!(count_named(&table, watcher, "protocol_error"), 0);
    assert_eq!(table.battle_of(watcher), Some((1, 1)));
    assert_eq!(out_on(&table, watcher), vec![5, 6]);
    table.in_match(watcher, |view| assert!(view.players[6].gone));
    // The forfeit is written once, with the reason the host gave, and
    // before the replay begins.
    let events = &table.clients[watcher].events;
    let forfeits: Vec<usize> = (0..events.len())
        .filter(|index| events[*index].kind.name() == "forfeit")
        .collect();
    let replay_started = events
        .iter()
        .position(|event| event.kind.name() == "battle_started" && event.context.attempt == Some(1))
        .expect("the replay on the client of the player who is out");
    assert_eq!(forfeits.len(), 1);
    assert_eq!(
        events[forfeits[0]].kind,
        EventKind::Forfeit {
            player: Slot(6),
            reason: OutReason::ConnectionLost,
        }
    );
    assert!(forfeits[0] < replay_started);
    assert_eq!(table.end(watcher), None);

    // Attempt 1 is not verified either, and the match ends with no winner
    // on every client that is left, the one who is out included; its
    // replay ended as the host's did.
    let left: Vec<usize> = (0..seats).filter(|client| *client != quitter).collect();
    table.until(FRAME_MS, 60_000, "game over everywhere", |table| {
        left.iter().all(|client| table.end(*client).is_some())
    });
    let end = table.end(0).expect("game over");
    assert_eq!(end.outcome, MatchOutcome::NotVerified);
    for client in &left {
        assert_eq!(table.end(*client), Some(end), "client {client}");
        assert_eq!(out_on(&table, *client), vec![5, 6], "client {client}");
        assert_eq!(count_named(&table, *client, "protocol_error"), 0);
        assert_eq!(count_named(&table, *client, "forfeit"), 1);
    }
    let replay_ended = |client: usize| {
        table.clients[client]
            .events
            .iter()
            .find(|event| event.kind.name() == "battle_ended" && event.context.attempt == Some(1))
            .map(|event| (event.context.tick, event.kind.clone()))
            .expect("the end of the replay")
    };
    assert_eq!(replay_ended(watcher), replay_ended(0));
}

/// R7.7 for a player who is out: the order of rounds and phases still only
/// moves forward. A `Phase` that is not later than the phase its client is
/// in does not follow from its match state and is not followed either: it
/// is the protocol error it is for everybody (R7.19), "by the host" (R7.20).
#[test]
fn r7_7_a_player_who_is_out_does_not_follow_a_phase_that_is_not_later() {
    for (round, attempt, kind) in [
        // The phase it is in, again.
        (1, 0, PhaseKind::Build),
        // An earlier one.
        (0, 0, PhaseKind::Ban),
        // No phase at all: a replay is attempt 1 (section 7.2).
        (2, 0, PhaseKind::Replay),
    ] {
        let (mut table, mut host, _) = test_8_match_of_wire_host();
        // "A surrender takes effect on a client when the message arrives
        // from the host" (R7.21): the local player is out.
        host.say(Message::Surrender(wire::Surrender { from: 1 }));
        table.step(FRAME_MS);
        assert_eq!(out_on(&table, 0), vec![1]);
        assert_eq!(table.end(0), None);

        host.say(Message::Phase(wire::Phase {
            from: 0,
            round,
            attempt,
            phase: kind,
        }));
        table.run(FRAME_MS, 2 * FRAME_MS);
        assert_eq!(host.closed_with(), Some(1), "{kind:?} {round}");
        assert!(table.clients[0].wrote(&EventKind::ProtocolError {
            player: Some(Slot(0)),
            detail: "a Phase that does not follow from the match state",
        }));
    }
}

/// R7.7 for a player who is out: "every `Phase` for a later round, attempt
/// or phase than the one it is in follows". A `Phase` that is later, but
/// that the match cannot go to from where this client stands, is one no
/// honest host sends: it skips a round, replays a round that was not
/// played, replays an attempt this client verified with everybody, or
/// starts a round while the plans of the one before are still awaited. The
/// client cannot follow it, and it must not wait for ever for a `Phase` it
/// has already been sent: it is the protocol error "a `Phase` that does not
/// follow from the receiver's match state" (R7.19), "by the host" (R7.20).
#[test]
fn r7_7_a_later_phase_that_a_player_who_is_out_cannot_follow_is_a_protocol_error() {
    let others = [0u8, 2, 3, 4, 5, 6, 7];
    for (played, round, attempt, kind) in [
        // On the Result screen of round 1, verified: round 2 is skipped.
        (true, 3, 0, PhaseKind::Build),
        // The replay of a round that was not played.
        (true, 2, 1, PhaseKind::Replay),
        // The replay of an attempt that was verified here.
        (true, 1, 1, PhaseKind::Replay),
        // In Build 1, with no plan revealed: the battle of round 1 has not
        // been fought.
        (false, 2, 0, PhaseKind::Build),
    ] {
        let case = format!("{kind:?} {round} {attempt}, round 1 played: {played}");
        let (mut table, mut host, match_id) = test_8_match_of_wire_host();
        host.say(Message::Surrender(wire::Surrender { from: 1 }));
        table.step(FRAME_MS);
        assert_eq!(out_on(&table, 0), vec![1]);
        if played {
            watch_a_round_of_nothing(&mut table, &mut host, &match_id, 1, &others);
        }
        assert_eq!(table.end(0), None);
        assert_eq!(count_named(&table, 0, "protocol_error"), 0, "{case}");
        assert_eq!(host.closed_with(), None, "{case}");

        host.say(Message::Phase(wire::Phase {
            from: 0,
            round,
            attempt,
            phase: kind,
        }));
        table.run(FRAME_MS, 2 * FRAME_MS);
        assert_eq!(host.closed_with(), Some(1), "{case}");
        assert!(
            table.clients[0].wrote(&EventKind::ProtocolError {
                player: Some(Slot(0)),
                detail: "a Phase that does not follow from the match state",
            }),
            "{case}"
        );
        assert!(
            table.clients[0].wrote(&EventKind::ConnectionLost {
                player: Some(Slot(0)),
                reason: ConnectionLostReason::ProtocolError,
            }),
            "{case}"
        );
        assert_eq!(count_named(&table, 0, "protocol_error"), 1, "{case}");
    }
}

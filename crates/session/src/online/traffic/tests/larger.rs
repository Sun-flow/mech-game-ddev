//! What the second milestone adds to an online match with more than two
//! seats (SPECS.md sections 16.4, 16.6 and 16.7): AI seats (R16.9) with
//! their made-up names, the ban vote (R16.10) and the placings (R16.11).
//!
//! On `test-8`, as the tests of the parent module: every rule here holds
//! "in an online lobby of any layout". The free-for-all's own tests are in
//! `tests/free_for_all.rs`; the match flow of the round robin is not built
//! yet (package 41).

use protocol::event::Placing;
use protocol::hash::ai_nonce;
use protocol::match_file::MatchFile;
use protocol::message::RefuseReason;
use sim::rules::is_banned;

use super::*;
use crate::match_flow::ban_vote;
use crate::support::VERSION;

/// An AI's seat as the host's `Lobby` shows it: its made-up name, a team
/// entry, and READY whatever happens (section 10.3).
fn ai(slot: u8, name: &str, colour: u8) -> Seat {
    Seat {
        slot,
        kind: SeatKind::Ai,
        name: name.to_string(),
        colour,
        ready: true,
    }
}

/// The seat in `slot` of the lobby as `client` shows it.
fn seat(table: &Table, client: usize, slot: u8) -> Seat {
    let (_, lobby) = table.lobby(client).expect("a lobby");
    lobby.seats[usize::from(slot)].clone()
}

/// The host puts an AI in `slot`, and every client is stepped until its
/// lobby shows it.
fn add_ai(table: &mut Table, slot: u8) {
    table.ok(0, Command::AddAi { slot: Slot(slot) });
    table.until(FRAME_MS, 1_000, "the AI's seat on every client", |table| {
        (0..table.clients.len()).all(|client| seat(table, client, slot).kind == SeatKind::Ai)
    });
}

/// A lobby on `test-8` with client 0 as the host and `joiners` more
/// sessions in slots 1 onwards, and an AI in every other seat.
fn lobby_with_ai_seats(seed: u64, joiners: u8) -> Table {
    let (mut table, _) = test_8_lobby(seed, joiners);
    for slot in joiners + 1..SEATS {
        add_ai(&mut table, slot);
    }
    table
}

/// The last match file a client was handed.
fn file_of(table: &Table, client: usize) -> MatchFile {
    table.clients[client].files.last().expect("a file").clone()
}

/// The slots whose `plan_committed` a client wrote in `round`.
fn committed_on(table: &Table, client: usize, round: u32) -> Vec<u8> {
    let mut slots: Vec<u8> = table.clients[client]
        .events
        .iter()
        .filter(|event| event.context.round == Some(round))
        .filter_map(|event| match &event.kind {
            EventKind::PlanCommitted { player, .. } => Some(player.0),
            _ => None,
        })
        .collect();
    slots.sort_unstable();
    slots
}

/// R16.9: "In an online lobby of any layout the host can put an AI in any
/// empty seat and take it out again." Section 16.4: "When the host adds it,
/// it takes the first name of this list that no seat of the lobby holds:
/// Anvil, Bastion, Cinder, Dynamo, Ember, Flint, Gauntlet, Harrier,
/// Ironclad, Javelin. The name travels in `Lobby` as any seat's name does."
#[test]
fn r16_9_the_host_puts_an_ai_in_any_empty_seat_and_takes_it_out_again() {
    let (mut table, _) = test_8_lobby(0x39, 1);

    // Any empty seat, not the lowest; the lowest free colour, as a joiner
    // gets (R7.6).
    add_ai(&mut table, 5);
    add_ai(&mut table, 2);
    for client in 0..2 {
        assert_eq!(
            seat(&table, client, 5),
            ai(5, "Anvil", 3),
            "client {client}"
        );
        assert_eq!(
            seat(&table, client, 2),
            ai(2, "Bastion", 4),
            "client {client}"
        );
    }
    // It said so with `Lobby`.
    let (_, lobby) = table.lobby(0).expect("the host's lobby");
    assert_eq!(
        table.clients[0].sent.last(),
        Some(&Message::Lobby(wire::Lobby { from: 0, lobby }))
    );

    // Out again: the seat is empty, as section 7.2 has an empty seat.
    table.ok(0, Command::RemoveAi { slot: Slot(5) });
    table.run(FRAME_MS, 5 * FRAME_MS);
    for client in 0..2 {
        let empty = seat(&table, client, 5);
        assert_eq!(empty.kind, SeatKind::Empty, "client {client}");
        assert_eq!(
            (empty.name.as_str(), empty.colour, empty.ready),
            ("", 0, false)
        );
    }
    // "The first name ... that no seat of the lobby holds": Anvil is free
    // again, and so is colour 3.
    add_ai(&mut table, 7);
    assert_eq!(seat(&table, 1, 7), ai(7, "Anvil", 3));
    add_ai(&mut table, 3);
    assert_eq!(seat(&table, 1, 3), ai(3, "Cinder", 5));

    // The people's seats and ready flags are as they were.
    assert_eq!(seat(&table, 0, 0).kind, SeatKind::Person);
    assert_eq!(seat(&table, 0, 1).name, "Player 2");
}

/// R16.9: only "the host", only "any empty seat", and only an AI is taken
/// out.
#[test]
fn r16_9_only_the_host_adds_an_ai_and_only_to_an_empty_seat() {
    let (mut table, _) = test_8_lobby(0x3A, 1);
    add_ai(&mut table, 2);
    let before = table.lobby(0);
    for slot in [0, 1, 2, 8, 255] {
        assert_eq!(
            table.refused(0, Command::AddAi { slot: Slot(slot) }),
            Refusal::NotNow,
            "an AI in seat {slot}"
        );
    }
    for slot in [0, 1, 3, 8] {
        assert_eq!(
            table.refused(0, Command::RemoveAi { slot: Slot(slot) }),
            Refusal::NotNow,
            "the AI out of seat {slot}"
        );
    }
    // A joiner neither adds nor removes.
    assert_eq!(
        table.refused(1, Command::AddAi { slot: Slot(4) }),
        Refusal::NotNow
    );
    assert_eq!(
        table.refused(1, Command::RemoveAi { slot: Slot(2) }),
        Refusal::NotNow
    );
    table.run(FRAME_MS, 5 * FRAME_MS);
    assert_eq!(table.lobby(0), before);
    assert_eq!(
        table.lobby(1).map(|(_, lobby)| lobby),
        before.map(|(_, l)| l)
    );
}

/// Section 16.4: an AI takes "the first name of this list that no seat of
/// the lobby holds", whoever holds it.
#[test]
fn section_16_4_an_ai_skips_a_name_a_person_holds() {
    let (mut table, invite) = test_8_host(0x3B);
    let joiner = table.add();
    table.join(joiner, &invite, "Anvil");
    add_ai(&mut table, 2);
    assert_eq!(seat(&table, 1, 2).name, "Bastion");
    add_ai(&mut table, 3);
    assert_eq!(seat(&table, 1, 3).name, "Cinder");
}

/// Section 16.4: the list has ten names, and the largest lobby seven AI
/// seats: they take the first seven in the order they are added.
#[test]
fn section_16_4_seven_ai_seats_take_the_first_seven_names() {
    let table = lobby_with_ai_seats(0x3C, 0);
    let names: Vec<String> = (1..SEATS).map(|slot| seat(&table, 0, slot).name).collect();
    assert_eq!(
        names,
        [
            "Anvil", "Bastion", "Cinder", "Dynamo", "Ember", "Flint", "Gauntlet"
        ]
    );
    // Seat 0 is the host's: colours 2 to 8 are the AIs'.
    let colours: Vec<u8> = (1..SEATS)
        .map(|slot| seat(&table, 0, slot).colour)
        .collect();
    assert_eq!(colours, [2, 3, 4, 5, 6, 7, 8]);
}

/// R16.9: "A joiner takes the lowest empty seat, never an AI's." With an AI
/// in every other seat nobody can join (R7.6, `Refuse` 2).
#[test]
fn r16_9_a_joiner_takes_the_lowest_empty_seat_never_an_ais() {
    let (mut table, invite) = test_8_host(0x3D);
    add_ai(&mut table, 1);
    add_ai(&mut table, 2);
    add_ai(&mut table, 4);
    let joiner = table.add();
    table.join(joiner, &invite, "Player 4");
    assert_eq!(table.lobby(joiner).map(|(slot, _)| slot), Some(Slot(3)));
    assert_eq!(seat(&table, 0, 3).kind, SeatKind::Person);
    assert_eq!(seat(&table, 0, 1), ai(1, "Anvil", 2));

    for slot in 5..SEATS {
        add_ai(&mut table, slot);
    }
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.hello("Player 9");
    table.step(FRAME_MS);
    assert_eq!(
        wire.take(),
        vec![Message::Refuse(wire::Refuse {
            from: 0,
            reason: RefuseReason::MatchFull,
            host_version: VERSION.to_string(),
        })]
    );
    // Taking an AI out makes room.
    table.ok(0, Command::RemoveAi { slot: Slot(6) });
    let late = table.add();
    table.join(late, &invite, "Player 7");
    assert_eq!(table.lobby(late).map(|(slot, _)| slot), Some(Slot(6)));
}

/// Section 7.3: the match starts when "every seat is filled and ready"; an
/// AI's seat is filled, and ready whatever happens (section 10.3). A change
/// of a setting clears every person's ready and no AI's.
#[test]
fn r16_9_ai_seats_fill_the_lobby_and_stay_ready() {
    let mut table = lobby_with_ai_seats(0x3E, 1);
    table.ok(0, Command::SetReady(true));
    table.ok(1, Command::SetReady(true));
    table.run(FRAME_MS, 5 * FRAME_MS);
    table.ok(
        0,
        Command::SetMatchSettings(MatchSettings {
            walls: 0,
            draft_ban: true,
            ai_builder: AiBuilder::CounterPicking,
            ..MatchSettings::online_start()
        }),
    );
    table.run(FRAME_MS, 5 * FRAME_MS);
    let (_, lobby) = table.lobby(1).expect("the joiner's lobby");
    let ready: Vec<bool> = lobby.seats.iter().map(|seat| seat.ready).collect();
    assert_eq!(ready, [false, false, true, true, true, true, true, true]);
    table.start();
    assert_eq!(table.phase(0), Some(PhaseName::Ban));
    assert_eq!(table.phase(1), Some(PhaseName::Ban));
}

/// R16.9: "Every client works out each AI's plans itself, by section 8.12
/// and R8.31, so nothing about an AI travels on the wire after `Start`. An
/// AI's nonce for a round is BLAKE3(`mgd/ainonce/1`, `match_id`, `round` as
/// `u32` little-endian, `attempt` as one byte, the AI's slot as one byte)
/// ... An AI is never late and sends no digests: a round is checked between
/// the people in the match. An AI locks in when every person who is not out
/// has locked in, continues at once".
#[test]
fn r16_9_every_client_works_out_the_ai_seats_plans_and_the_rounds_are_verified() {
    let mut table = lobby_with_ai_seats(0x3F, 1);
    table.network.set_delay(fixed_delay(40));
    table.start();
    let match_id = table.match_id(0);
    let people = 0..2usize;
    let ai_slots = 2..SEATS;

    for round in 1..=1u32 {
        for client in people.clone() {
            let offset = 100 + 60 * round as i32;
            table.buy(client, UnitKind::Sniper, offset, offset);
        }
        // "An AI locks in when every person who is not out has locked in":
        // not before the last of them.
        table.ok(0, Command::LockIn);
        table.run(FRAME_MS, 500);
        for client in people.clone() {
            assert_eq!(table.phase(client), Some(PhaseName::Build));
            let committed = committed_on(&table, client, round);
            assert!(
                committed.iter().all(|slot| *slot < 2),
                "client {client}, round {round}: {committed:?}"
            );
        }
        table.lock_in_all();
        // The battle at the highest speed, to keep the test short (R7.18).
        for client in people.clone() {
            table.ok(client, Command::SetSpeed(BattleSpeed::X4));
        }
        table.until_results_final(400_000);
        for client in people.clone() {
            assert_eq!(
                committed_on(&table, client, round),
                (0..SEATS).collect::<Vec<u8>>(),
                "client {client}, round {round}"
            );
            assert_eq!(
                table.result(client).map(|(confirmation, _)| confirmation),
                Some(Confirmation::Verified),
                "client {client}, round {round}"
            );
        }
        // "Continues at once": with the two people's Continue the screen
        // is done, well before its 10 s.
        let before = table.now_ms;
        table.continue_all();
        assert!(table.now_ms - before < 1_000);
        for client in people.clone() {
            assert_eq!(table.phase(client), Some(PhaseName::Build));
        }
    }

    for client in people.clone() {
        assert_eq!(
            table.statuses(client),
            vec![AttemptStatus::Verified],
            "client {client}"
        );
        // Every client holds the same match, the AI seats' plans and
        // nonces included.
        let file = file_of(&table, client);
        assert_eq!(file, file_of(&table, 0), "client {client}");
        assert_eq!(file.rounds.len(), 1);
        for round in &file.rounds {
            assert_eq!(round.plans.len(), usize::from(SEATS));
            for plan in &round.plans {
                let expected = ai_nonce(&match_id, round.round, 0, plan.slot);
                assert_eq!(
                    plan.nonce == expected,
                    plan.slot >= 2,
                    "round {}, slot {}",
                    round.round,
                    plan.slot
                );
            }
        }
        // The AI seats did plan: each bought something in round 1 (R8.33).
        let first = &file.rounds[0];
        for plan in first.plans.iter().filter(|plan| plan.slot >= 2) {
            let bought = protocol::plan::decode_round_plan(&plan.plan).expect("a valid plan");
            assert!(!bought.packs.is_empty(), "slot {}", plan.slot);
        }

        let me = &table.clients[client];
        // "Nothing about an AI travels on the wire after Start".
        assert!(
            me.sent
                .iter()
                .all(|message| !ai_slots.contains(&message.sender())),
            "client {client}"
        );
        // "A round is checked between the people in the match."
        let mut senders = [0u32; Slot::COUNT];
        for event in &me.events {
            if let EventKind::DigestReceived { player, same, .. } = event.kind {
                assert!(same, "client {client}: {event:?}");
                senders[usize::from(player.0)] += 1;
            }
        }
        for other in 0..usize::from(SEATS) {
            let expected = other < 2 && other != client;
            assert_eq!(senders[other] >= 2, expected, "{senders:?}");
            assert_eq!(senders[other] > 0, expected, "{senders:?}");
        }
        // "An AI is never late."
        let names = me.event_names();
        assert!(!names.contains(&"player_late"));
        assert!(!names.contains(&"mismatch"));
        assert!(me.reports.is_empty());
    }
}

/// R8.29 and R16.9: in the ban phase an AI's "pick list is always empty";
/// its nonce is that of round 0. R16.10: the kinds the people named are
/// voted on, and here, with six kinds named once each, four are banned:
/// those the shuffle of the match puts first.
#[test]
fn r16_10_the_ban_vote_bans_4_kinds_on_every_client() {
    let mut table = lobby_with_ai_seats(0x41, 2);
    table.ok(
        0,
        Command::SetMatchSettings(MatchSettings {
            walls: 0,
            draft_ban: true,
            ai_builder: AiBuilder::Random,
            ..MatchSettings::online_start()
        }),
    );
    table.run(FRAME_MS, 5 * FRAME_MS);
    table.start();
    let match_id = table.match_id(0);
    let picks = [
        vec![UnitKind::Sniper, UnitKind::Chaff],
        vec![UnitKind::Striker, UnitKind::Dragoon],
        vec![UnitKind::Scout, UnitKind::Shield],
    ];
    for (client, picks) in picks.iter().enumerate() {
        for kind in picks {
            table.ok(client, Command::ToggleBan(*kind));
        }
        table.ok(client, Command::ConfirmBans);
    }
    table.run(FRAME_MS, 500);

    let voted = ban_vote(&match_id, &picks);
    assert_eq!(voted.len(), 4);
    let mut expected = voted.clone();
    expected.sort();
    for client in 0..3 {
        let banned = table.in_match(client, |view| view.state.banned.clone());
        assert_eq!(banned, expected, "client {client}");
        // A named kind that lost the vote can be bought.
        let spared: Vec<UnitKind> = picks
            .iter()
            .flatten()
            .copied()
            .filter(|kind| !voted.contains(kind))
            .collect();
        assert_eq!(spared.len(), 2);
        table.in_match(client, |view| {
            assert!(spared.iter().all(|kind| !is_banned(view.state, *kind)));
        });
        assert!(table.clients[client].wrote(&EventKind::BansRevealed {
            banned: expected.clone()
        }));
    }
    // The file holds every list as it was revealed: the AI seats' are
    // empty, under the nonce of round 0.
    let file = crate::match_flow::match_file(&table.clients[1].session);
    assert_eq!(file.bans.len(), usize::from(SEATS));
    for ban in file.bans.iter().filter(|ban| ban.slot >= 3) {
        assert_eq!(ban.plan, protocol::plan::encode_ban_list(&[]));
        assert_eq!(ban.nonce, ai_nonce(&match_id, 0, 0, ban.slot));
    }
}

/// Section 7.6: "A client whose connection to the host closes treats every
/// other player as gone." An AI seat is another player (section 8.12), and
/// with the host gone nobody is left to start its phases: every other
/// player forfeits, and the match ends on that client with its player as
/// the winner.
#[test]
fn section_7_6_a_client_that_lost_the_host_counts_the_ai_seats_as_gone_too() {
    let mut table = lobby_with_ai_seats(0x42, 1);
    table.start();
    table.unplug(0);
    table.until(FRAME_MS, 120_000, "the joiner's Game over", |table| {
        table.end(1).is_some()
    });
    let end = table.end(1).expect("game over");
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.winner_team, Some(TeamId(1)));
    assert_eq!(end.reason, FileEndReason::Forfeit);
    assert_eq!(out_on(&table, 1), vec![0, 2, 3, 4, 5, 6, 7]);
    // R16.11: the winner first; everyone else went out in round 1.
    let file = file_of(&table, 1);
    let places: Vec<(u8, u8)> = file
        .placings
        .iter()
        .map(|placing| (placing.player, placing.place))
        .collect();
    assert_eq!(
        places,
        [
            (1, 1),
            (0, 2),
            (2, 2),
            (3, 2),
            (4, 2),
            (5, 2),
            (6, 2),
            (7, 2)
        ]
    );
}

/// R16.11 with life points: "The winning team's players are first. The
/// others are placed by when they went out, later better ... Players who
/// went out in the same round share a place", and the places after them
/// are skipped. Section 16.7: `match_ended` and the match file hold "the
/// same list".
#[test]
fn r16_11_the_placings_follow_the_round_each_player_went_out_in() {
    let (mut table, _) = test_8_lobby(0x43, SEATS - 1);
    table.start();
    let play_a_round = |table: &mut Table| {
        table.lock_in_all();
        table.until_results_final(10_000);
        table.continue_all();
    };

    // Round 1: slot 3 surrenders. Round 2: slots 1 and 2. Round 3: slots 0,
    // 4 and 5, then slot 6, which leaves slot 7 as the winner.
    surrender_and_stay(&mut table, 3);
    play_a_round(&mut table);
    surrender_and_stay(&mut table, 1);
    surrender_and_stay(&mut table, 2);
    play_a_round(&mut table);
    assert_eq!(table.in_match(0, |view| view.state.round), 3);
    for slot in [0, 4, 5] {
        surrender_and_stay(&mut table, slot);
    }
    table.ok(6, Command::Surrender);
    table.until(FRAME_MS, 1_000, "Game over on every client", |table| {
        (0..table.clients.len()).all(|client| table.end(client).is_some())
    });

    let place = |player: u8, place: u8| Placing {
        player: Slot(player),
        place,
    };
    let expected = vec![
        place(7, 1),
        place(0, 2),
        place(4, 2),
        place(5, 2),
        place(6, 2),
        place(1, 6),
        place(2, 6),
        place(3, 8),
    ];
    for client in 0..usize::from(SEATS) {
        assert_eq!(
            table.end(client).map(|end| end.winner_team),
            Some(Some(TeamId(7)))
        );
        let ended: Vec<&Vec<Placing>> = table.clients[client]
            .events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::MatchEnded { placings, .. } => Some(placings),
                _ => None,
            })
            .collect();
        assert_eq!(ended, vec![&expected], "client {client}");
        let in_file: Vec<Placing> = file_of(&table, client)
            .placings
            .iter()
            .map(|placing| place(placing.player, placing.place))
            .collect();
        assert_eq!(in_file, expected, "client {client}");
    }
}

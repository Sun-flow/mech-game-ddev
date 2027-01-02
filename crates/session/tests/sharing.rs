//! The lobby's sharing agreement (SPECS.md R22.12, A274): each game says to
//! the other players' games whether its player shares their matches, in
//! `Hello`, in each seat of `Lobby` and with `SetShare`, through the public
//! interface, on the in-memory transport.

mod api {
    pub use session::*;
}
mod support;

use protocol::message::{self as wire, LobbyState, MatchSettings, PhaseKind, SeatKind};
use protocol::{MatchId, Message, MessageType};
use session::Command;
use session::view::Place;
use sim::{LayoutId, Slot};

use support::{FRAME_MS, PLAIN, Solo, Table, VERSION, Wire, config, fixed_delay, types};

/// No delay at all.
const NONE: net::DelayModel = fixed_delay(0);

/// Which seats of the lobby a client is in share, in slot order.
fn lobby_shares(table: &Table, client: usize) -> Vec<bool> {
    let (_, lobby) = table.lobby(client).expect("a lobby");
    lobby.seats.iter().map(|seat| seat.shares).collect()
}

/// Which seats of the lobby a client is in are ready, in slot order.
fn lobby_ready(table: &Table, client: usize) -> Vec<bool> {
    let (_, lobby) = table.lobby(client).expect("a lobby");
    lobby.seats.iter().map(|seat| seat.ready).collect()
}

/// Which players of the match a client is in share, in slot order.
fn match_shares(table: &Table, client: usize) -> Vec<bool> {
    table.in_match(client, |view| {
        view.players.iter().map(|player| player.shares).collect()
    })
}

/// A lobby of two sessions: the host, whose player shares if `host`, and a
/// joiner, whose player shares if `joiner`; each said so before the lobby
/// opened, as the game does when it starts.
fn lobby_of(host: bool, joiner: bool, delay: net::DelayModel) -> Table {
    let mut table = Table::new(7);
    table.network.set_delay(delay);
    let first = table.add();
    let second = table.add();
    table.ok(first, Command::SetShares(host));
    table.ok(second, Command::SetShares(joiner));
    let invite = table.host(first, "Player 1");
    table.join(second, &invite, "Player 2");
    table
}

/// R22.4: the seats whose names a shared copy of the file a client last
/// wrote keeps. Every file came with its seats.
fn last_names(table: &Table, client: usize) -> Vec<u8> {
    let client = &table.clients[client];
    assert_eq!(client.files.len(), client.shared_names.len());
    client.shared_names.last().expect("a match file").clone()
}

fn set_share(from: u8, shares: bool) -> Message {
    Message::SetShare(wire::SetShare { from, shares })
}

/// A host session (client 0) whose player shares if `host`, and a bare
/// client that said `Hello` with `shares`; answers the lobby of its
/// `Welcome`.
fn welcomed(host: bool, shares: bool) -> (Table, Wire, LobbyState) {
    let mut table = Table::new(1);
    let client = table.add();
    table.ok(client, Command::SetShares(host));
    let invite = table.host(client, "Player 1");
    let mut wire = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    wire.say(Message::Hello(wire::Hello {
        from: 255,
        game_version: VERSION.to_string(),
        name: "Player 2".to_string(),
        shares,
    }));
    table.step(FRAME_MS);
    let heard = wire.take();
    let [Message::Welcome(welcome)] = heard.as_slice() else {
        panic!("a Welcome alone: {heard:?}");
    };
    assert_eq!(welcome.your_slot, 1);
    let lobby = welcome.lobby.clone();
    (table, wire, lobby)
}

/// R22.12: "a joiner's `Hello` carries it as `shares`, and the host seats
/// the joiner with it; the host's own seat holds the host's".
#[test]
fn r22_12_the_host_seats_a_joiner_with_the_choice_of_its_hello() {
    for (host, joiner) in [(false, false), (true, false), (false, true), (true, true)] {
        let (table, _wire, lobby) = welcomed(host, joiner);
        let shares: Vec<bool> = lobby.seats.iter().map(|seat| seat.shares).collect();
        assert_eq!(shares, [host, joiner]);
        assert_eq!(lobby_shares(&table, 0), [host, joiner]);
    }
}

/// R22.12: a session says its player's choice in its `Hello`: the one the
/// interface last gave it, and no until it has.
#[test]
fn r22_12_a_joiners_hello_carries_its_players_choice() {
    for said in [None, Some(false), Some(true)] {
        let mut table = Table::new(2);
        let (mut host, invite) = Wire::host(&table.network);
        let joiner = table.add();
        if let Some(shares) = said {
            table.ok(joiner, Command::SetShares(shares));
        }
        table.ok(
            joiner,
            Command::Join {
                invite,
                name: "Player 2".to_string(),
            },
        );
        table.run(FRAME_MS, 3 * FRAME_MS);
        let heard = host.take();
        let [Message::Hello(hello)] = heard.as_slice() else {
            panic!("a Hello alone: {heard:?}");
        };
        assert_eq!(hello.shares, said == Some(true), "{said:?}");
    }
}

/// Section 7.3 (R22.12): "a `SetShare` gives the sender's seat that
/// `shares` and leaves every `ready` as it is; the host changes its own
/// seat's the same way, with no message". A value the seat holds already
/// says nothing.
#[test]
fn section_7_3_the_host_applies_set_share_in_the_lobby_and_keeps_every_ready() {
    let (mut table, mut wire, mut lobby) = welcomed(false, false);
    let said = |lobby: &LobbyState| {
        vec![Message::Lobby(wire::Lobby {
            from: 0,
            lobby: lobby.clone(),
        })]
    };
    wire.say(Message::SetReady(wire::SetReady {
        from: 1,
        ready: true,
    }));
    table.step(FRAME_MS);
    lobby.seats[1].ready = true;
    assert_eq!(wire.take(), said(&lobby));

    wire.say(set_share(1, true));
    table.step(FRAME_MS);
    lobby.seats[1].shares = true;
    assert_eq!(wire.take(), said(&lobby));
    assert_eq!(table.lobby(0), Some((Slot(0), lobby.clone())));

    wire.say(set_share(1, true));
    table.step(FRAME_MS);
    assert_eq!(wire.take(), Vec::new());

    wire.say(set_share(1, false));
    table.step(FRAME_MS);
    lobby.seats[1].shares = false;
    assert_eq!(wire.take(), said(&lobby));

    // The host's own choice: its seat changes, and only `Lobby` is said.
    table.ok(0, Command::SetShares(true));
    table.step(FRAME_MS);
    lobby.seats[0].shares = true;
    assert_eq!(wire.take(), said(&lobby));
    table.ok(0, Command::SetShares(true));
    table.step(FRAME_MS);
    assert_eq!(wire.take(), Vec::new());
    assert_eq!(table.lobby(0), Some((Slot(0), lobby)));
    assert_eq!(wire.closed, None);
}

/// The same between two sessions: each choice shows in the seat on both
/// clients, a joiner's when the host's `Lobby` comes back, and no `ready`
/// changes for it.
#[test]
fn r22_12_a_choice_changed_in_the_lobby_reaches_both_clients() {
    let mut table = lobby_of(false, true, fixed_delay(50));
    assert_eq!(lobby_shares(&table, 0), [false, true]);
    assert_eq!(lobby_shares(&table, 1), [false, true]);
    table.ok(1, Command::SetReady(true));
    table.run(FRAME_MS, 200);

    table.ok(0, Command::SetShares(true));
    table.ok(1, Command::SetShares(false));
    // A joiner's seat waits for the host.
    assert_eq!(lobby_shares(&table, 1), [false, true]);
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(lobby_shares(&table, client), [true, false], "{client}");
        assert_eq!(lobby_ready(&table, client), [false, true], "{client}");
    }

    // Twice before the host answered: the last choice stands, also where
    // it is the one the seat still holds.
    table.ok(1, Command::SetShares(true));
    table.ok(1, Command::SetShares(false));
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(lobby_shares(&table, client), [true, false], "{client}");
    }
    table.ok(1, Command::SetShares(true));
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(lobby_shares(&table, client), [true, true], "{client}");
    }
}

/// R22.12: the match begins with the choices of `Start`; a change during
/// the match is said with `SetShare`, and "every client gives that player
/// the value, at Game over too, so that the `Lobby` of a rematch has each
/// seat's choice as it stands".
#[test]
fn r22_12_a_choice_changed_during_a_match_reaches_both_clients_and_the_rematch() {
    let mut table = lobby_of(true, false, fixed_delay(50));
    table.start();
    for client in 0..2 {
        assert_eq!(match_shares(&table, client), [true, false], "{client}");
    }

    // The joiner agrees during the match, and the host takes its own back.
    table.ok(1, Command::SetShares(true));
    assert_eq!(match_shares(&table, 1), [true, true], "its own at once");
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(match_shares(&table, client), [true, true], "{client}");
    }
    table.ok(0, Command::SetShares(false));
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(match_shares(&table, client), [false, true], "{client}");
    }

    // At Game over too.
    table.ok(0, Command::Surrender);
    table.run(FRAME_MS, 300);
    assert!(table.end(0).is_some() && table.end(1).is_some());
    // R22.4: the match said with its file whose names stay: the people who
    // shared as it was written.
    for client in 0..2 {
        assert_eq!(last_names(&table, client), [1], "{client}");
    }
    table.ok(1, Command::SetShares(false));
    table.ok(0, Command::SetShares(true));
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(match_shares(&table, client), [true, false], "{client}");
    }

    // The rematch's lobby has each seat's choice as it stands.
    table.ok(0, Command::SetRematch(true));
    table.ok(1, Command::SetRematch(true));
    table.until(FRAME_MS, 5_000, "both back in the lobby", |table| {
        table.lobby(0).is_some() && table.lobby(1).is_some()
    });
    for client in 0..2 {
        assert_eq!(lobby_shares(&table, client), [true, false], "{client}");
    }

    // The second match's file goes by the second match's choices.
    table.start();
    table.ok(1, Command::Surrender);
    table.run(FRAME_MS, 300);
    assert!(table.end(0).is_some() && table.end(1).is_some());
    for client in 0..2 {
        assert_eq!(last_names(&table, client), [0], "{client}");
    }
}

/// R22.12: "from `Start` the host relays it, as it relays `Speed`": a
/// joiner's choice reaches another joiner. An AI's seat never shares.
#[test]
fn r22_12_the_host_relays_a_joiners_choice_to_the_other_joiners() {
    let mut table = Table::new(11);
    table.network.set_delay(NONE);
    let host = table.add();
    let second = table.add();
    let third = table.add();
    let invite = table.host(host, "Player 1");
    table.ok(host, Command::SetLayout(LayoutId::Ffa4));
    table.join(second, &invite, "Player 2");
    table.join(third, &invite, "Player 3");
    table.ok(host, Command::AddAi { slot: Slot(3) });
    table.start();
    for client in 0..3 {
        assert_eq!(match_shares(&table, client), [false; 4], "{client}");
        table.in_match(client, |view| {
            assert_eq!(view.players[3].kind, SeatKind::Ai);
        });
    }
    table.ok(second, Command::SetShares(true));
    table.run(FRAME_MS, 5 * FRAME_MS);
    for client in 0..3 {
        assert_eq!(
            match_shares(&table, client),
            [false, true, false, false],
            "{client}"
        );
    }
    table.ok(host, Command::SetShares(true));
    table.ok(third, Command::SetShares(true));
    table.ok(second, Command::SetShares(false));
    table.run(FRAME_MS, 5 * FRAME_MS);
    for client in 0..3 {
        assert_eq!(
            match_shares(&table, client),
            [true, false, true, false],
            "{client}"
        );
    }
}

/// R22.12: "a joiner whose seat in `Start` holds another value than its
/// setting, as after a change made while `Start` was on its way, says
/// `SetShare` once when its match begins". Both clients then hold the
/// joiner's choice.
#[test]
fn r22_12_a_choice_changed_while_start_was_on_its_way_is_said_when_the_match_begins() {
    let mut table = lobby_of(false, false, fixed_delay(50));
    for client in 0..2 {
        table.ok(client, Command::SetReady(true));
    }
    table.run(FRAME_MS, 300);
    table.ok(0, Command::StartMatch);
    // `Start` has not arrived: the joiner is still in the lobby.
    assert!(table.lobby(1).is_some());
    table.ok(1, Command::SetShares(true));
    table.until(FRAME_MS, 5_000, "everyone in the match", |table| {
        (0..2).all(|client| table.phase(client).is_some())
    });
    table.run(FRAME_MS, 300);
    for client in 0..2 {
        assert_eq!(match_shares(&table, client), [false, true], "{client}");
    }
}

/// The same at a joiner of a bare host, on the wire: its seat in `Welcome`
/// or in `Start` holds another value than its setting, and it says
/// `SetShare` once; a seat that agrees says nothing.
#[test]
fn r22_12_a_joiner_says_set_share_once_where_its_seat_differs() {
    let lobby_with = |ready: bool, shares: bool| {
        let mut lobby = LobbyState {
            layout: 0,
            settings: PLAIN,
            seats: vec![
                support::person_seat(0, "Player 1", 1, ready),
                support::person_seat(1, "Player 2", 2, ready),
            ],
        };
        lobby.seats[1].shares = shares;
        lobby
    };
    let mut table = Table::new(2);
    let (mut host, invite) = Wire::host(&table.network);
    let joiner = table.add();
    table.ok(joiner, Command::SetShares(true));
    table.ok(
        joiner,
        Command::Join {
            invite,
            name: "Player 2".to_string(),
        },
    );
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(types(&host.take()), vec![MessageType::Hello]);

    // A `Welcome` whose seat does not hold the choice of the `Hello`.
    host.say(Message::Welcome(wire::Welcome {
        from: 0,
        your_slot: 1,
        lobby: lobby_with(false, false),
    }));
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(host.take(), vec![set_share(1, true)]);
    host.say(Message::Lobby(wire::Lobby {
        from: 0,
        lobby: lobby_with(false, true),
    }));
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(host.take(), Vec::new());
    assert_eq!(lobby_shares(&table, 0), [false, true]);

    // A `SetShare` at a client in the lobby is ignored (R7.19): the host's
    // `Lobby` says a seat's choice.
    host.say(set_share(0, true));
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(lobby_shares(&table, 0), [false, true]);
    assert_eq!(host.closed, None);

    // A `Start` that holds the old value: said once as the match begins.
    host.say(Message::Start(wire::Start {
        from: 0,
        match_id: MatchId([0x4D; 16]),
        lobby: lobby_with(true, false),
    }));
    host.say(Message::Phase(wire::Phase {
        from: 0,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
    }));
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(host.take(), vec![set_share(1, true)]);
    assert_eq!(match_shares(&table, 0), [false, true]);

    // The host's own `SetShare`, from `Start`, is taken.
    host.say(set_share(0, true));
    table.run(FRAME_MS, 3 * FRAME_MS);
    assert_eq!(match_shares(&table, 0), [true, true]);
    assert_eq!(host.take(), Vec::new());
    assert_eq!(host.closed, None);
}

/// R22.12: "against the AI with no network there is nobody to tell: the
/// player's own seat holds the choice". A change during the match is held
/// too, and the AI's seat never shares.
#[test]
fn r22_12_against_the_ai_the_players_own_seat_holds_the_choice() {
    let mut solo = Solo::new(config(), 0);
    solo.ok(Command::SetShares(true));
    solo.ok(Command::PlayAgainstAi {
        name: "Kestrel".to_string(),
    });
    let shares = |solo: &Solo| -> Vec<bool> {
        match solo.session.view().place {
            Place::Lobby(lobby) => lobby.lobby.seats.iter().map(|seat| seat.shares).collect(),
            other => panic!("not in a lobby: {other:?}"),
        }
    };
    assert_eq!(shares(&solo), [true, false]);
    solo.ok(Command::SetShares(false));
    assert_eq!(shares(&solo), [false, false]);
    solo.ok(Command::SetMatchSettings(MatchSettings {
        draft_ban: false,
        ..MatchSettings::against_ai_start()
    }));
    solo.ok(Command::SetReady(true));
    solo.ok(Command::StartMatch);
    solo.step(FRAME_MS);
    let in_match = |solo: &Solo| -> Vec<bool> {
        solo.in_match(|view| view.players.iter().map(|player| player.shares).collect())
    };
    assert_eq!(in_match(&solo), [false, false]);
    solo.ok(Command::SetShares(true));
    assert_eq!(in_match(&solo), [true, false]);
}

/// R7.4 for `SetShare`: a client that names another seat in `from` commits
/// a protocol error, and changes nobody's choice.
#[test]
fn r7_4_a_set_share_that_names_another_seat_is_a_protocol_error() {
    let (mut table, mut wire, lobby) = welcomed(false, false);
    wire.say(set_share(0, true));
    table.step(FRAME_MS);
    assert_eq!(wire.closed_with(), Some(1));
    let (_, now) = table.lobby(0).expect("the host's lobby");
    assert_eq!(now.seats[0], lobby.seats[0]);
    assert!(!now.seats[0].shares);
}

/// R22.12: "a player who is gone keeps the choice their game last said":
/// the host's file, written when the joiner's connection is lost, still
/// comes with the joiner's seat.
#[test]
fn r22_12_a_player_who_is_gone_keeps_the_choice_their_game_last_said() {
    let mut table = lobby_of(true, true, NONE);
    table.start();
    table.unplug(1);
    table.until(FRAME_MS, 60_000, "the host's match ends", |table| {
        table.end(0).is_some()
    });
    assert_eq!(match_shares(&table, 0), [true, true]);
    assert_eq!(last_names(&table, 0), [0, 1]);
}

/// R22.4: "a `SetShare` taken in the same update as the match's end
/// counts". A joiner leaves its match, which waits for the host to say its
/// `Surrender`; the host's player turns sharing off in that moment, and
/// both messages arrive together. The file the joiner writes, as it goes
/// back to the main menu, comes without the host's seat.
#[test]
fn r22_4_a_choice_taken_back_as_the_match_ends_is_not_named() {
    for taken_back in [false, true] {
        let lobby_with = |ready: bool| {
            let mut lobby = LobbyState {
                layout: 0,
                settings: PLAIN,
                seats: vec![
                    support::person_seat(0, "Player 1", 1, ready),
                    support::person_seat(1, "Player 2", 2, ready),
                ],
            };
            lobby.seats[0].shares = true;
            lobby.seats[1].shares = true;
            lobby
        };
        let mut table = Table::new(2);
        let (mut host, invite) = Wire::host(&table.network);
        let joiner = table.add();
        table.ok(joiner, Command::SetShares(true));
        table.ok(
            joiner,
            Command::Join {
                invite,
                name: "Player 2".to_string(),
            },
        );
        table.run(FRAME_MS, 3 * FRAME_MS);
        assert_eq!(types(&host.take()), vec![MessageType::Hello]);
        host.say(Message::Welcome(wire::Welcome {
            from: 0,
            your_slot: 1,
            lobby: lobby_with(false),
        }));
        host.say(Message::Start(wire::Start {
            from: 0,
            match_id: MatchId([0x4E; 16]),
            lobby: lobby_with(true),
        }));
        host.say(Message::Phase(wire::Phase {
            from: 0,
            round: 1,
            attempt: 0,
            phase: PhaseKind::Build,
        }));
        table.run(FRAME_MS, 3 * FRAME_MS);
        assert_eq!(match_shares(&table, 0), [true, true]);
        let _ = host.take();

        table.ok(joiner, Command::Leave);
        table.run(FRAME_MS, 3 * FRAME_MS);
        assert_eq!(types(&host.take()), vec![MessageType::Surrender]);
        assert!(!table.at_menu(0), "it waits for the host's word");
        assert!(table.clients[0].files.is_empty());

        if taken_back {
            host.say(set_share(0, false));
        }
        host.say(Message::Surrender(wire::Surrender { from: 1 }));
        // One update takes both, ends the match and leaves it.
        table.step(FRAME_MS);
        assert!(table.at_menu(0));
        let expected: &[u8] = if taken_back { &[1] } else { &[0, 1] };
        assert_eq!(last_names(&table, 0), expected, "{taken_back}");
    }
}

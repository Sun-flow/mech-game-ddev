//! The lobby's layout (SPECS.md sections 16.1, 16.4 and 16.5): the host
//! "changes `layout` like any setting, which clears every `ready`", through
//! the public interface, on the in-memory transport.

mod api {
    pub use session::*;
}
mod support;

use protocol::message::{AiBuilder, LobbyState, MatchSettings, Seat, SeatKind};
use session::view::Place;
use session::{Command, Refusal, StartBlocked};
use sim::{LayoutId, Slot};

use support::{FRAME_MS, Table};

/// The settings a lobby opens with, with this `walls` setting.
fn walls(walls: u8) -> MatchSettings {
    MatchSettings {
        walls,
        draft_ban: false,
        ai_builder: AiBuilder::Random,
        ..MatchSettings::online_start()
    }
}

/// The host's lobby.
fn lobby(table: &Table) -> LobbyState {
    table.lobby(0).expect("the host's lobby").1
}

/// The kinds of the lobby's seats, in slot order, as `client` shows them.
fn kinds(table: &Table, client: usize) -> Vec<SeatKind> {
    let (_, lobby) = table.lobby(client).expect("a lobby");
    assert!(
        lobby
            .seats
            .iter()
            .zip(0..)
            .all(|(seat, slot)| seat.slot == slot),
        "one item per seat, in slot order"
    );
    lobby.seats.iter().map(|seat| seat.kind).collect()
}

/// Whether the lobby view of `client` says `layout` can be chosen.
fn can_choose(table: &Table, client: usize, layout: LayoutId) -> bool {
    match table.clients[client].session.view().place {
        Place::Lobby(view) => view.can_choose_layout(layout),
        other => panic!("client {client} is not in a lobby: {other:?}"),
    }
}

/// The host chooses `layout`, and every client is stepped until its lobby
/// shows it.
fn choose(table: &mut Table, layout: LayoutId) {
    table.ok(0, Command::SetLayout(layout));
    table.until(FRAME_MS, 1_000, "the layout on every client", |table| {
        (0..table.clients.len()).all(|client| {
            table
                .lobby(client)
                .is_some_and(|(_, lobby)| lobby.layout == layout as u8)
        })
    });
}

/// A table whose client 0 hosts a lobby, with `joiners` more clients in it.
fn hosted(seed: u64, joiners: usize) -> (Table, String) {
    let mut table = Table::new(seed);
    let host = table.add();
    let invite = table.host(host, "Player 1");
    for n in 0..joiners {
        let client = table.add();
        table.join(client, &invite, &format!("Player {}", n + 2));
    }
    (table, invite)
}

use SeatKind::{Ai, Empty, Person};

/// Section 16.5: "the host changes `layout` like any setting, which clears
/// every `ready`", and sends `Lobby` (section 7.3). "Seats the new layout
/// adds are empty, and every other seat stays as it is but for its
/// `ready`." Section 16.1: `ffa-4` has 4 seats and `rr-8` has 8.
#[test]
fn section_16_5_the_host_changes_the_layout_which_clears_every_ready() {
    let (mut table, invite) = hosted(0x400, 1);
    table.ok(0, Command::SetReady(true));
    table.ok(1, Command::SetReady(true));
    table.until(FRAME_MS, 1_000, "both ready", |table| {
        table
            .lobby(1)
            .is_some_and(|(_, lobby)| lobby.seats.iter().all(|seat| seat.ready))
    });
    let before = lobby(&table);
    assert_eq!(before.layout, LayoutId::Duel as u8);

    choose(&mut table, LayoutId::Ffa4);
    for client in 0..2 {
        let (slot, now) = table.lobby(client).expect("a lobby");
        assert_eq!(usize::from(slot.0), client, "a person keeps their slot");
        assert_eq!(kinds(&table, client), [Person, Person, Empty, Empty]);
        // The two people are as they were, but for their ready.
        for (seat, was) in now.seats.iter().zip(&before.seats) {
            assert_eq!(
                seat,
                &Seat {
                    ready: false,
                    ..was.clone()
                }
            );
        }
        assert_eq!(now.settings, before.settings);
    }
    // Start waits for the new seats.
    table.ok(0, Command::SetReady(true));
    assert_eq!(
        table.refused(0, Command::StartMatch),
        Refusal::Start(StartBlocked::SeatsNotFilled)
    );

    // A joiner takes the lowest empty seat of the new layout.
    let third = table.add();
    table.join(third, &invite, "Player 3");
    assert_eq!(table.lobby(third).map(|(slot, _)| slot), Some(Slot(2)));

    choose(&mut table, LayoutId::Rr8);
    assert_eq!(
        kinds(&table, 2),
        [Person, Person, Person, Empty, Empty, Empty, Empty, Empty]
    );
    assert!(lobby(&table).seats.iter().all(|seat| !seat.ready));
}

/// Section 16.5: "Its AI seats beyond its seat count are removed." An AI
/// seat the layout still has stays, and reads READY whatever happens
/// (section 10.3).
#[test]
fn section_16_5_ai_seats_beyond_the_new_layouts_seat_count_are_removed() {
    let (mut table, _) = hosted(0x401, 0);
    choose(&mut table, LayoutId::Ffa4);
    table.ok(0, Command::AddAi { slot: Slot(1) });
    table.ok(0, Command::AddAi { slot: Slot(3) });
    assert_eq!(kinds(&table, 0), [Person, Ai, Empty, Ai]);
    let anvil = lobby(&table).seats[1].clone();
    assert_eq!(anvil.name, "Anvil");

    choose(&mut table, LayoutId::Duel);
    assert_eq!(kinds(&table, 0), [Person, Ai]);
    assert_eq!(lobby(&table).seats[1], anvil);
    assert!(anvil.ready);

    // Back on four seats the removed AI is not there again, and its name
    // and colour are free.
    choose(&mut table, LayoutId::Ffa4);
    assert_eq!(kinds(&table, 0), [Person, Ai, Empty, Empty]);
    table.ok(0, Command::AddAi { slot: Slot(2) });
    let seat = lobby(&table).seats[2].clone();
    assert_eq!((seat.name.as_str(), seat.colour), ("Bastion", 3));
}

/// Section 16.5: "A layout with fewer seats than the lobby has people
/// cannot be chosen." The lobby stays as it is, and the view says so
/// beforehand (section 5.4, "Commands").
#[test]
fn section_16_5_a_layout_with_fewer_seats_than_people_cannot_be_chosen() {
    let (mut table, _) = hosted(0x402, 0);
    choose(&mut table, LayoutId::Ffa4);
    let invite = table.online(0, |online| online.invite.expect("an invite").to_string());
    for n in 0..2 {
        let client = table.add();
        table.join(client, &invite, &format!("Player {}", n + 2));
    }
    assert_eq!(kinds(&table, 0), [Person, Person, Person, Empty]);
    let before = lobby(&table);

    assert!(!can_choose(&table, 0, LayoutId::Duel));
    assert_eq!(
        table.refused(0, Command::SetLayout(LayoutId::Duel)),
        Refusal::NotNow
    );
    assert_eq!(lobby(&table), before);
    // Eight seats hold three people.
    assert!(can_choose(&table, 0, LayoutId::Rr8));
    assert!(can_choose(&table, 0, LayoutId::Ffa4));
}

/// Section 16.5: "Nor can a layout be chosen while a person sits in a seat
/// it does not have: a person keeps the slot of their `Welcome` for as long
/// as they are in the lobby." Two people fit a duel's two seats, but one of
/// them sits in slot 2, behind an AI (R16.9: "a joiner takes the lowest
/// empty seat, never an AI's"). Once that player has left, the duel can be
/// chosen.
#[test]
fn section_16_5_no_layout_while_a_person_sits_in_a_seat_it_does_not_have() {
    let (mut table, invite) = hosted(0x403, 0);
    choose(&mut table, LayoutId::Ffa4);
    table.ok(0, Command::AddAi { slot: Slot(1) });
    let joiner = table.add();
    table.join(joiner, &invite, "Player 2");
    assert_eq!(kinds(&table, 0), [Person, Ai, Person, Empty]);
    let before = lobby(&table);

    assert!(!can_choose(&table, 0, LayoutId::Duel));
    assert_eq!(
        table.refused(0, Command::SetLayout(LayoutId::Duel)),
        Refusal::NotNow
    );
    assert_eq!(lobby(&table), before);

    table.ok(joiner, Command::Leave);
    table.until(FRAME_MS, 2_000, "the seat emptied", |table| {
        kinds(table, 0) == [Person, Ai, Empty, Empty]
    });
    assert!(can_choose(&table, 0, LayoutId::Duel));
    table.ok(0, Command::SetLayout(LayoutId::Duel));
    assert_eq!(kinds(&table, 0), [Person, Ai]);
}

/// Section 16.5: it is the host's setting, and "`layout` takes 0, 2 or 3 in
/// a lobby (1 only in tests)". "Choosing the layout the lobby already has
/// changes nothing": no `ready` is cleared and no `Lobby` is sent. Outside
/// a lobby the command is refused.
#[test]
fn section_16_5_only_the_host_chooses_and_only_a_layout_the_lobby_offers() {
    let mut table = Table::new(0x404);
    let host = table.add();
    assert_eq!(
        table.refused(host, Command::SetLayout(LayoutId::Ffa4)),
        Refusal::NotNow
    );
    let (mut table, _) = hosted(0x404, 1);

    // A joiner cannot.
    assert!(!can_choose(&table, 1, LayoutId::Ffa4));
    assert_eq!(
        table.refused(1, Command::SetLayout(LayoutId::Ffa4)),
        Refusal::NotNow
    );
    // Nobody chooses the test layout.
    assert!(!can_choose(&table, 0, LayoutId::Test8));
    assert_eq!(
        table.refused(0, Command::SetLayout(LayoutId::Test8)),
        Refusal::NotNow
    );
    table.run(FRAME_MS, 10 * FRAME_MS);
    assert_eq!(lobby(&table).layout, LayoutId::Duel as u8);

    // The same layout: accepted, and nothing changes.
    table.ok(0, Command::SetReady(true));
    table.run(FRAME_MS, 10 * FRAME_MS);
    let before = lobby(&table);
    let sent = table.clients[0].sent.len();
    assert!(can_choose(&table, 0, LayoutId::Duel));
    table.ok(0, Command::SetLayout(LayoutId::Duel));
    table.step(FRAME_MS);
    assert_eq!(lobby(&table), before);
    assert!(before.seats[0].ready);
    let lobbies_since = table.clients[0].sent[sent..]
        .iter()
        .filter(|message| matches!(message, protocol::Message::Lobby(_)))
        .count();
    assert_eq!(lobbies_since, 0);

    // In a match the layout is fixed.
    table.start();
    assert_eq!(
        table.refused(0, Command::SetLayout(LayoutId::Ffa4)),
        Refusal::NotNow
    );
    table.in_match(0, |view| assert_eq!(view.state.layout, LayoutId::Duel));
}

/// R16.1: "The `walls` setting of the lobby takes 0 (off), a wall layout
/// the chosen layout allows, or 6 (random)": none, 7 and 8 on `ffa-4`, 1 to
/// 5 on the duel and on `rr-8` (section 16.1). Section 16.5: "A `walls`
/// value the new layout does not allow becomes 0 (off); off and random
/// stay."
#[test]
fn r16_1_the_walls_setting_follows_the_layout() {
    let (mut table, _) = hosted(0x405, 0);
    table.ok(0, Command::SetMatchSettings(walls(3)));
    for refused in [7, 8, 9] {
        assert_eq!(
            table.refused(0, Command::SetMatchSettings(walls(refused))),
            Refusal::NotNow,
            "walls {refused} on the duel"
        );
    }

    // The duel's wall layout 3 is `rr-8`'s too, and is not `ffa-4`'s.
    choose(&mut table, LayoutId::Rr8);
    assert_eq!(lobby(&table).settings, walls(3));
    choose(&mut table, LayoutId::Ffa4);
    assert_eq!(lobby(&table).settings, walls(0));

    for refused in [1, 5, 9] {
        assert_eq!(
            table.refused(0, Command::SetMatchSettings(walls(refused))),
            Refusal::NotNow,
            "walls {refused} on ffa-4"
        );
    }
    table.ok(0, Command::SetMatchSettings(walls(8)));
    table.ok(0, Command::SetMatchSettings(walls(7)));
    assert_eq!(lobby(&table).settings, walls(7));
    choose(&mut table, LayoutId::Duel);
    assert_eq!(lobby(&table).settings, walls(0));

    // Random stays through every change.
    table.ok(0, Command::SetMatchSettings(walls(6)));
    for layout in [LayoutId::Ffa4, LayoutId::Rr8, LayoutId::Duel] {
        choose(&mut table, layout);
        assert_eq!(lobby(&table).settings, walls(6), "{layout:?}");
    }
}

/// The seats of the lobby as (kind, name, colour, ready), in slot order.
fn seats(table: &Table) -> Vec<(SeatKind, String, u8, bool)> {
    lobby(table)
        .seats
        .into_iter()
        .map(|seat| (seat.kind, seat.name, seat.colour, seat.ready))
        .collect()
}

/// Section 16.4: "'Play against the AI' offers the three layouts. In a
/// free-for-all the player has three AI opponents, and in a round robin
/// seven"; "the player changes the layout there as a host does; every seat
/// but the player's is then an AI again, each taking the lowest free colour
/// in slot order". "The AIs of a match against the AI with no network, a
/// duel's included, are named the same way, in slot order" (A136).
#[test]
fn section_16_4_against_the_ai_every_other_seat_of_the_layout_is_an_ai() {
    let mut table = Table::new(0x406);
    let client = table.add();
    table.ok(
        client,
        Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        },
    );
    let duel = seats(&table);
    assert_eq!(
        duel,
        [
            (Person, "Player 1".to_string(), 1, false),
            (Ai, "Anvil".to_string(), 2, true),
        ]
    );
    for layout in [LayoutId::Duel, LayoutId::Ffa4, LayoutId::Rr8] {
        assert!(can_choose(&table, 0, layout), "{layout:?}");
    }
    assert!(!can_choose(&table, 0, LayoutId::Test8));

    // The player holds colour 3: the AIs take 1, 2 and 4.
    table.ok(0, Command::SetColour(3));
    table.ok(0, Command::SetReady(true));
    table.ok(0, Command::SetLayout(LayoutId::Ffa4));
    assert_eq!(lobby(&table).layout, LayoutId::Ffa4 as u8);
    assert_eq!(
        seats(&table),
        [
            (Person, "Player 1".to_string(), 3, false),
            (Ai, "Anvil".to_string(), 1, true),
            (Ai, "Bastion".to_string(), 2, true),
            (Ai, "Cinder".to_string(), 4, true),
        ]
    );

    table.ok(0, Command::SetLayout(LayoutId::Rr8));
    let names: Vec<String> = seats(&table).into_iter().map(|seat| seat.1).collect();
    assert_eq!(
        names,
        [
            "Player 1", "Anvil", "Bastion", "Cinder", "Dynamo", "Ember", "Flint", "Gauntlet"
        ]
    );
    let colours: Vec<u8> = seats(&table).into_iter().map(|seat| seat.2).collect();
    assert_eq!(colours, [3, 1, 2, 4, 5, 6, 7, 8]);

    // Back to the duel: one AI again, with the first name and the lowest
    // colour the player does not hold.
    table.ok(0, Command::SetLayout(LayoutId::Duel));
    assert_eq!(
        seats(&table),
        [
            (Person, "Player 1".to_string(), 3, false),
            (Ai, "Anvil".to_string(), 1, true),
        ]
    );

    // The free-for-all starts with every seat filled.
    table.ok(0, Command::SetLayout(LayoutId::Ffa4));
    table.ok(0, Command::SetReady(true));
    table.ok(0, Command::StartMatch);
    table.step(FRAME_MS);
    table.in_match(0, |view| {
        assert_eq!(view.state.layout, LayoutId::Ffa4);
        assert_eq!(view.players.len(), 4);
        assert_eq!(view.players[3].name, "Cinder");
    });
}

/// Section 16.4 and A136: the AIs against the AI are named "the same way" as
/// an AI a host adds, so a name the player holds is skipped, in a duel and in
/// a larger layout.
#[test]
fn section_16_4_against_the_ai_skips_the_players_name() {
    let mut table = Table::new(0x407);
    let client = table.add();
    table.ok(
        client,
        Command::PlayAgainstAi {
            name: "Anvil".to_string(),
        },
    );
    assert_eq!(
        seats(&table),
        [
            (Person, "Anvil".to_string(), 1, false),
            (Ai, "Bastion".to_string(), 2, true),
        ]
    );
    table.ok(0, Command::SetLayout(LayoutId::Ffa4));
    let names: Vec<String> = seats(&table).into_iter().map(|seat| seat.1).collect();
    assert_eq!(names, ["Anvil", "Bastion", "Cinder", "Dynamo"]);
}

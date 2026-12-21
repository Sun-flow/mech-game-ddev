//! The level of each AI seat in the lobby (SPECS.md sections 10.3, 12.11 and
//! 16.4, rule R19.2; acceptance criterion AC100), through the public
//! interface.

mod api {
    pub use session::*;
}
mod support;

use protocol::match_file::{decode_match_file, encode_match_file};
use protocol::message::{AiLevel, LobbyState, SeatKind, decode_message, encode_message};
use protocol::{Message, message as wire};
use session::{Command, Refusal, RememberedSettings};
use sim::{LayoutId, Slot};

use support::{FRAME_MS, PLAIN, Table, ai_seat, person_seat};

/// The level of every AI seat of `lobby`, in seat order.
fn levels(lobby: &LobbyState) -> Vec<AiLevel> {
    lobby
        .seats
        .iter()
        .filter(|seat| seat.kind == SeatKind::Ai)
        .map(|seat| seat.level)
        .collect()
}

/// The lobby client `client` shows.
fn lobby_of(table: &Table, client: usize) -> LobbyState {
    table.lobby(client).expect("a lobby").1
}

fn set_level(slot: u8, level: AiLevel) -> Command {
    Command::SetAiLevel {
        slot: Slot(slot),
        level,
    }
}

fn play_against_ai(table: &mut Table, client: usize) {
    table.ok(
        client,
        Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        },
    );
}

/// A free-for-all lobby client 0 hosts, with client 1 joined in seat 1.
fn hosted_ffa(seed: u64) -> Table {
    let mut table = Table::new(seed);
    let host = table.add();
    let joiner = table.add();
    let invite = table.host(host, "Player 1");
    table.ok(host, Command::SetLayout(LayoutId::Ffa4));
    table.join(joiner, &invite, "Player 2");
    table
}

/// Steps until the joiner's lobby is the host's.
fn settle(table: &mut Table) {
    table.until(
        FRAME_MS,
        5_000,
        "the joiner sees the host's lobby",
        |table| table.lobby(0).map(|(_, lobby)| lobby) == table.lobby(1).map(|(_, lobby)| lobby),
    );
}

/// R19.2: "Each AI seat has a level of its own", the host changes each on
/// its own, the host's `Lobby` carries it and "every client holds the same
/// levels" (AC100). "A seat the host adds an AI to starts at the level the
/// host last gave an AI seat"; with nothing remembered that is Medium.
#[test]
fn r19_2_the_host_gives_each_ai_seat_a_level_and_the_joiner_sees_it() {
    let mut table = hosted_ffa(1);
    table.ok(0, Command::AddAi { slot: Slot(2) });
    assert_eq!(levels(&lobby_of(&table, 0)), [AiLevel::Medium]);

    table.ok(0, set_level(2, AiLevel::Hard));
    // The seat added next starts at the level last given.
    table.ok(0, Command::AddAi { slot: Slot(3) });
    assert_eq!(levels(&lobby_of(&table, 0)), [AiLevel::Hard, AiLevel::Hard]);
    table.ok(0, set_level(3, AiLevel::Easy));
    assert_eq!(levels(&lobby_of(&table, 0)), [AiLevel::Hard, AiLevel::Easy]);
    settle(&mut table);
    assert_eq!(levels(&lobby_of(&table, 1)), [AiLevel::Hard, AiLevel::Easy]);

    // An AI taken out and put back starts at the level last given, Easy.
    table.ok(0, Command::RemoveAi { slot: Slot(2) });
    table.ok(0, Command::AddAi { slot: Slot(2) });
    assert_eq!(levels(&lobby_of(&table, 0)), [AiLevel::Easy, AiLevel::Easy]);
    // Giving a seat the level it has says nothing new, and is no refusal.
    table.step(FRAME_MS);
    let lobbies = |table: &Table| {
        let said = table.clients[0].sent.iter();
        said.filter(|message| matches!(message, Message::Lobby(_)))
            .count()
    };
    let before = lobbies(&table);
    table.ok(0, set_level(2, AiLevel::Easy));
    table.step(FRAME_MS);
    assert_eq!(lobbies(&table), before);
}

/// Section 10.3: a change of level "clears no READY, as adding or removing
/// an AI clears none" (the first reading of package 63).
#[test]
fn r19_2_changing_a_level_clears_no_ready() {
    let mut table = hosted_ffa(2);
    table.ok(0, Command::AddAi { slot: Slot(2) });
    table.ok(0, Command::SetReady(true));
    table.ok(1, Command::SetReady(true));
    table.until(FRAME_MS, 5_000, "both ready", |table| {
        table
            .lobby(1)
            .is_some_and(|(_, lobby)| lobby.seats[0].ready && lobby.seats[1].ready)
    });
    table.ok(0, set_level(2, AiLevel::Easy));
    settle(&mut table);
    let lobby = lobby_of(&table, 1);
    assert_eq!(levels(&lobby), [AiLevel::Easy]);
    assert!(lobby.seats[0].ready && lobby.seats[1].ready && lobby.seats[2].ready);
}

/// R19.2: only whoever owns the lobby changes a level, only on a seat that
/// holds an AI, and only to a level a lobby offers: "The random builder
/// stays, for tests and the harness only: no lobby offers it" (R19.1).
#[test]
fn r19_2_what_is_refused() {
    let mut table = hosted_ffa(3);
    table.ok(0, Command::AddAi { slot: Slot(2) });
    settle(&mut table);
    let before = lobby_of(&table, 0);
    // A joiner.
    assert_eq!(
        table.refused(1, set_level(2, AiLevel::Hard)),
        Refusal::NotNow
    );
    // The random builder.
    assert_eq!(
        table.refused(0, set_level(2, AiLevel::Random)),
        Refusal::NotNow
    );
    // A person's seat, an empty seat, a seat the lobby does not have.
    for slot in [0, 1, 3, 7] {
        assert_eq!(
            table.refused(0, set_level(slot, AiLevel::Hard)),
            Refusal::NotNow,
            "seat {slot}"
        );
    }
    table.run(FRAME_MS, 200);
    assert_eq!(lobby_of(&table, 0), before);
    assert_eq!(lobby_of(&table, 1), before);
    // A refused level is not the one a new seat starts at.
    table.ok(0, Command::AddAi { slot: Slot(3) });
    assert_eq!(
        levels(&lobby_of(&table, 0)),
        [AiLevel::Medium, AiLevel::Medium]
    );

    // At the main menu and in a match the command is refused.
    let mut menu = Table::new(3);
    let client = menu.add();
    assert_eq!(
        menu.refused(client, set_level(1, AiLevel::Hard)),
        Refusal::NotNow
    );
    play_against_ai(&mut menu, client);
    menu.ok(client, Command::SetReady(true));
    menu.ok(client, Command::StartMatch);
    menu.step(FRAME_MS);
    assert_eq!(
        menu.refused(client, set_level(1, AiLevel::Hard)),
        Refusal::NotNow
    );
}

/// R19.2: "Play against the AI" starts every AI seat at the level the
/// settings file remembers, "in all three layouts"; a level no lobby offers
/// is read as Medium. Section 16.4: when the Mode changes, a seat the new
/// layout still has keeps its level, and a seat it adds starts at the level
/// last given (the second reading of package 63).
#[test]
fn r19_2_against_the_ai_every_seat_starts_at_the_remembered_level() {
    let remembered = |ai_level| {
        Command::Remember(Box::new(RememberedSettings {
            ai_level,
            ..RememberedSettings::default()
        }))
    };
    assert_eq!(RememberedSettings::default().ai_level, AiLevel::Medium);

    let mut table = Table::new(4);
    let client = table.add();
    table.ok(client, remembered(AiLevel::Random));
    play_against_ai(&mut table, client);
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Medium]);
    table.ok(client, Command::Leave);

    table.ok(client, remembered(AiLevel::Easy));
    play_against_ai(&mut table, client);
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Easy]);
    table.ok(client, Command::SetLayout(LayoutId::Ffa4));
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Easy; 3]);
    table.ok(client, Command::SetLayout(LayoutId::Rr8));
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Easy; 7]);

    // The player owns this lobby and changes a level on its seat.
    table.ok(client, Command::SetLayout(LayoutId::Ffa4));
    table.ok(client, set_level(2, AiLevel::Hard));
    assert_eq!(
        levels(&lobby_of(&table, client)),
        [AiLevel::Easy, AiLevel::Hard, AiLevel::Easy]
    );
    table.ok(client, Command::SetLayout(LayoutId::Rr8));
    assert_eq!(
        levels(&lobby_of(&table, client)),
        [
            AiLevel::Easy,
            AiLevel::Hard,
            AiLevel::Easy,
            AiLevel::Hard,
            AiLevel::Hard,
            AiLevel::Hard,
            AiLevel::Hard
        ]
    );
    table.ok(client, Command::SetLayout(LayoutId::Duel));
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Easy]);

    // The level last given is where the next lobby's AI seats start, online
    // too, until the interface hands in the settings file's again.
    table.ok(client, Command::Leave);
    play_against_ai(&mut table, client);
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Hard]);
    table.ok(client, Command::Leave);
    table.host(client, "Player 1");
    table.ok(client, Command::AddAi { slot: Slot(1) });
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Hard]);
}

/// AC100: "every client and the match file hold the same levels". A
/// free-for-all against the AI at Easy, Medium and Hard: the match file
/// writes each as its seat's `builder` and reads back the same.
#[test]
fn r19_2_a_match_at_mixed_levels_writes_them_in_the_match_file() {
    let mixed = [AiLevel::Easy, AiLevel::Medium, AiLevel::Hard];
    let mut table = Table::new(5);
    let client = table.add();
    play_against_ai(&mut table, client);
    table.ok(client, Command::SetLayout(LayoutId::Ffa4));
    table.ok(client, set_level(1, AiLevel::Easy));
    table.ok(client, set_level(3, AiLevel::Hard));
    table.ok(client, set_level(2, AiLevel::Medium));
    assert_eq!(levels(&lobby_of(&table, client)), mixed);

    table.ok(client, Command::SetReady(true));
    table.ok(client, Command::StartMatch);
    table.step(FRAME_MS);
    table.ok(client, Command::LockIn);
    table.until_results_final(400_000);
    table.ok(client, Command::Continue);
    table.step(FRAME_MS);
    let file = table.clients[client].files.last().expect("a file").clone();
    let builders: Vec<AiLevel> = file.seats.iter().map(|seat| seat.builder).collect();
    assert_eq!(
        builders,
        [
            AiLevel::Random,
            AiLevel::Easy,
            AiLevel::Medium,
            AiLevel::Hard
        ]
    );
    assert_eq!(decode_match_file(&encode_match_file(&file)), Ok(file));
}

/// R19.2: "A rematch keeps each seat's level", and the level last given is
/// still where a new seat starts.
#[test]
fn r19_2_a_rematch_keeps_the_level() {
    let mut table = Table::new(7);
    let client = table.add();
    play_against_ai(&mut table, client);
    table.ok(client, set_level(1, AiLevel::Hard));
    table.ok(client, Command::SetReady(true));
    table.ok(client, Command::StartMatch);
    table.step(FRAME_MS);
    table.ok(client, Command::Surrender);
    table.step(FRAME_MS);
    assert!(table.end(client).is_some());
    let file = table.clients[client].files.last().expect("a file").clone();
    assert_eq!(file.seats[1].builder, AiLevel::Hard);
    table.ok(client, Command::SetRematch(true));
    table.step(FRAME_MS);
    let lobby = lobby_of(&table, client);
    assert_eq!(levels(&lobby), [AiLevel::Hard]);
    assert!(lobby.seats[1].ready && !lobby.seats[0].ready);
    table.ok(client, Command::SetLayout(LayoutId::Ffa4));
    assert_eq!(levels(&lobby_of(&table, client)), [AiLevel::Hard; 3]);
}

/// R19.3: `Lobby` and `Start` refuse an AI seat at level 0, and the one
/// lobby that holds such seats, the harness's match of AI seats with the
/// random builder (section 13.5), is made only where nothing is encoded: in
/// a session with no network, which asks nothing of a transport. A session
/// that hosts refuses to start such a match.
#[test]
fn r19_3_a_match_of_random_builders_never_reaches_the_wire() {
    let mut table = Table::new(6);
    let client = table.add();
    table.clients[client]
        .session
        .start_ai_only_match([AiLevel::Random, AiLevel::Easy])
        .expect("a match of AI seats");
    table.until(FRAME_MS, 400_000, "the first round's file", |table| {
        !table.clients[0].files.is_empty()
    });
    // The match file is where level 0 is written (section 13.3).
    let file = table.clients[client].files[0].clone();
    let builders: Vec<AiLevel> = file.seats.iter().map(|seat| seat.builder).collect();
    assert_eq!(builders, [AiLevel::Random, AiLevel::Easy]);
    assert_eq!(decode_match_file(&encode_match_file(&file)), Ok(file));
    assert!(table.clients[client].requests.is_empty());
    assert!(table.clients[client].sent.is_empty());
    // Were such a seat said, the other side would refuse it.
    let mut seat = ai_seat(1, "Anvil", 2);
    let lobby = |seats| {
        Message::Lobby(wire::Lobby {
            from: 0,
            lobby: LobbyState {
                layout: LayoutId::Duel as u8,
                settings: PLAIN,
                seats,
            },
        })
    };
    let host = person_seat(0, "Player 1", 1, false);
    let said = lobby(vec![host.clone(), seat.clone()]);
    assert_eq!(decode_message(&encode_message(&said)), Ok(said));
    seat.level = AiLevel::Random;
    assert!(decode_message(&encode_message(&lobby(vec![host, seat]))).is_err());

    let mut table = Table::new(6);
    let host = table.add();
    table.host(host, "Player 1");
    assert_eq!(
        table.clients[host]
            .session
            .start_ai_only_match([AiLevel::Random, AiLevel::Random]),
        Err(Refusal::NotNow)
    );
    assert!(table.lobby(host).is_some());
}

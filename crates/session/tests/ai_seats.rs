//! AI seats in an online duel, and what stays as it was against the AI with
//! no network (SPECS.md sections 4.3, 8.12 and 16.4, rule R16.9), through
//! the public interface.
//!
//! The tests with more than two seats are inside the crate, in
//! `src/online/traffic/tests/larger.rs`, because no command opens a lobby
//! on a layout other than the duel yet.

mod api {
    pub use session::*;
}
mod support;

use protocol::event::{EventKind, PhaseName};
use protocol::hash::ai_nonce;
use protocol::match_file::{AttemptStatus, MatchOutcome};
use protocol::message::{Seat, SeatKind};
use session::view::{Confirmation, PlayMode};
use session::{Command, Refusal};
use sim::{Slot, TeamId, UnitKind};

use support::{FRAME_MS, Table};

/// A table whose client 0 hosts a duel with an AI in the second seat.
fn duel_with_an_ai(seed: u64) -> Table {
    let mut table = Table::new(seed);
    let host = table.add();
    table.host(host, "Player 1");
    table.ok(host, Command::AddAi { slot: Slot(1) });
    table
}

/// R16.9: "In an online lobby of any layout the host can put an AI in any
/// empty seat": in a duel too. Section 16.4: the first AI is "Anvil".
#[test]
fn r16_9_the_host_of_a_duel_puts_an_ai_in_the_second_seat() {
    let table = duel_with_an_ai(1);
    let (slot, lobby) = table.lobby(0).expect("the host's lobby");
    assert_eq!(slot, Slot(0));
    assert_eq!(
        lobby.seats[1],
        Seat {
            slot: 1,
            kind: SeatKind::Ai,
            name: "Anvil".to_string(),
            colour: 2,
            ready: true,
        }
    );
    // The lobby is still an online one: the invite stays.
    assert!(table.online(0, |online| online.invite.is_some()));
}

/// R16.9 in a match of one person and one AI seat, online: the AI "locks in
/// when every person who is not out has locked in", its nonce is that of
/// `mgd/ainonce/1`, and with nobody to compare with the round is verified
/// as against the AI (section 4.3). It "continues at once", and "always
/// agrees to a rematch".
#[test]
fn r16_9_an_online_duel_against_an_ai_seat_plays_verifies_and_rematches() {
    let mut table = duel_with_an_ai(2);
    table.start();
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    table.in_match(0, |view| {
        assert_eq!(view.mode, PlayMode::Online);
        assert_eq!(view.players[1].kind, SeatKind::Ai);
        assert_eq!(view.players[1].name, "Anvil");
        // R7.16: "The AI always agrees."
        assert!(view.players[1].wants_rematch);
    });
    let match_id = table.match_id(0);

    // The AI waits for the person.
    table.run(FRAME_MS, 1_000);
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    assert!(!table.clients[0].event_names().contains(&"plan_committed"));

    table.buy(0, UnitKind::Sniper, 100, 100);
    table.lock_in_all();
    table.until_results_final(400_000);
    assert_eq!(
        table.result(0).map(|(confirmation, _)| confirmation),
        Some(Confirmation::Verified)
    );
    assert_eq!(table.statuses(0), vec![AttemptStatus::Verified]);
    // "Continues at once".
    table.continue_all();
    assert_eq!(table.phase(0), Some(PhaseName::Build));
    assert_eq!(table.in_match(0, |view| view.state.round), 2);
    // What the command caused is returned by the next update.
    table.step(FRAME_MS);

    let file = table.clients[0].files.last().expect("a file").clone();
    let plans = &file.rounds[0].plans;
    assert_eq!(plans.len(), 2);
    assert_eq!(plans[1].nonce, ai_nonce(&match_id, 1, 0, 1));
    assert_ne!(plans[0].nonce, ai_nonce(&match_id, 1, 0, 0));

    // Nothing of the AI seat went to the transport, and nobody was late.
    assert!(table.clients[0].sent.iter().all(|m| m.sender() == 0));
    let names = table.clients[0].event_names();
    assert!(!names.contains(&"player_late"));
    assert!(!names.contains(&"digest_received"));

    // Game over: the person surrenders, the AI seat wins, and is placed
    // first (R16.11).
    table.ok(0, Command::Surrender);
    table.step(FRAME_MS);
    let end = table.end(0).expect("game over");
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.winner_team, Some(TeamId(1)));
    let file = table.clients[0].files.last().expect("a file").clone();
    let places: Vec<(u8, u8)> = file.placings.iter().map(|p| (p.player, p.place)).collect();
    assert_eq!(places, [(1, 1), (0, 2)]);

    // The rematch needs only the person's word: the lobby again, with the
    // AI in its seat under its name, ready.
    assert!(table.rematch_available(0));
    table.ok(0, Command::SetRematch(true));
    table.step(FRAME_MS);
    let (_, lobby) = table.lobby(0).expect("back in the lobby");
    assert_eq!(lobby.seats[1].kind, SeatKind::Ai);
    assert_eq!(lobby.seats[1].name, "Anvil");
    assert!(lobby.seats[1].ready);
    assert!(!lobby.seats[0].ready);
}

/// R16.9: "A match against the AI with no network keeps section 4.3 as
/// written": its lobby has the AI in the second seat and offers no AI seats
/// to add or remove; section 16.4: "A duel against the AI keeps 'AI
/// opponent'", so its seat has no made-up name; and the session draws the
/// AI's nonce from its random source, as before.
#[test]
fn r16_9_against_the_ai_with_no_network_section_4_3_holds_as_written() {
    let mut table = Table::new(3);
    let client = table.add();
    table.ok(
        client,
        Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        },
    );
    let (_, lobby) = table.lobby(client).expect("the lobby");
    assert_eq!(lobby.seats[1].kind, SeatKind::Ai);
    assert_eq!(lobby.seats[1].name, "");
    assert_eq!(
        table.refused(client, Command::RemoveAi { slot: Slot(1) }),
        Refusal::NotNow
    );
    assert_eq!(
        table.refused(client, Command::AddAi { slot: Slot(1) }),
        Refusal::NotNow
    );
    assert_eq!(table.lobby(client).map(|(_, lobby)| lobby), Some(lobby));

    table.ok(client, Command::SetReady(true));
    table.ok(client, Command::StartMatch);
    table.step(FRAME_MS);
    let match_id = table.match_id(client);
    table.ok(client, Command::LockIn);
    table.until_results_final(400_000);
    table.ok(client, Command::Continue);
    table.step(FRAME_MS);
    let file = table.clients[client].files.last().expect("a file").clone();
    assert_ne!(file.rounds[0].plans[1].nonce, ai_nonce(&match_id, 1, 0, 1));
    // The AI's commitment is still its own event, as in every match.
    assert!(table.clients[client].events.iter().any(|event| matches!(
        event.kind,
        EventKind::PlanCommitted {
            player: Slot(1),
            ..
        }
    )));
}

/// The two commands belong to the lobby: in a match and at the main menu
/// they are refused.
#[test]
fn r16_9_ai_seats_change_only_in_the_lobby() {
    let mut table = Table::new(4);
    let host = table.add();
    for command in [
        Command::AddAi { slot: Slot(1) },
        Command::RemoveAi { slot: Slot(1) },
    ] {
        assert_eq!(table.refused(host, command), Refusal::NotNow);
    }
    let mut table = duel_with_an_ai(4);
    table.start();
    for command in [
        Command::AddAi { slot: Slot(1) },
        Command::RemoveAi { slot: Slot(1) },
    ] {
        assert_eq!(table.refused(0, command), Refusal::NotNow);
    }
    table.in_match(0, |view| assert_eq!(view.players[1].kind, SeatKind::Ai));
}

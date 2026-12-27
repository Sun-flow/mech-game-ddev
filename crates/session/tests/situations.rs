//! Matches that start from a situation (SPECS.md section 13.11), as
//! `session` plays them: online and against the AI, with the normal match
//! flow from there on. That a situation gives the same battles as playing to
//! it is checked by `harness/tests/situations.rs`.

mod api {
    pub use session::*;
}
mod support;

use protocol::event::PhaseName;
use protocol::message::AiLevel;
use protocol::situation::FileSituation;
use session::{Command, DraftEdit, Refusal};
use sim::rules::situation::{Situation, StartingOffer};
use sim::{Card, LayoutId, Offer, OfferedCard, Slot, Tech, UnitKind, Vec2};

use support::{FRAME_MS, PLAIN, Table, buy, config, fixed_delay, in_zone};

/// Round 4 of a duel in which slot 0 is about to win: an army of its own, a
/// tech, 100,000 gold and Swarm Drop on offer, against a player with no pack
/// and 200 life points.
fn about_to_win() -> Situation {
    let mut situation = Situation::new(LayoutId::Duel, &PLAIN.rules(), 4);
    situation.offer = StartingOffer::Given(Offer {
        cards: vec![OfferedCard {
            card: Card::SwarmDrop,
            kind: None,
        }],
        wild_kinds: Vec::new(),
    });
    let first = situation.player_mut(Slot(0)).expect("a seat");
    first.gold = 100_000;
    first.own(UnitKind::Chaff, Tech::Scavenge);
    for column in 0..5 {
        let centre = in_zone(LayoutId::Duel, Slot(0), 100 + 100 * column, 100);
        first.place(UnitKind::Sniper, 3, centre);
    }
    situation.player_mut(Slot(1)).expect("a seat").lp = 200;
    situation
}

/// Section 13.11: "The match then begins in that round's build phase, with
/// no ban phase, and is otherwise a normal match". Two sessions told the same
/// situation hold the state it describes, a round is bought and fought by the
/// normal rules, and the life points of the situation decide the match. Both
/// write the situation in their match file.
#[test]
fn section_13_11_an_online_match_starts_from_a_situation_and_goes_on_as_any_other() {
    let situation = about_to_win();
    let settings = protocol::message::MatchSettings {
        draft_ban: true,
        ..PLAIN
    };
    let mut table = Table::duel_from(1, fixed_delay(20), settings, &situation);
    for client in 0..2 {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        table.in_match(client, |view| {
            let state = view.state;
            assert_eq!((state.round, state.players[0].gold), (4, 100_000));
            assert_eq!(state.players[0].packs, situation.players[0].packs);
            assert_eq!(state.players[0].techs, situation.players[0].techs);
            assert_eq!(state.players[1].lp, 200);
            let offer = state.offer.as_ref().expect("the situation's offer");
            assert_eq!(StartingOffer::Given(offer.clone()), situation.offer);
        });
    }

    // Three packs a round, whatever the gold (R8.23).
    for _ in 0..3 {
        table.ok(0, buy(UnitKind::Sniper));
    }
    let fourth = table.refused(0, buy(UnitKind::Sniper));
    assert!(matches!(fourth, Refusal::Draft(_)), "{fourth:?}");

    table.lock_in_all();
    assert_eq!(table.battle_of(1), Some((4, 0)));
    table.until_results_final(400_000);
    table.continue_all();
    table.until(FRAME_MS, 5_000, "game over", |table| {
        (0..2).all(|client| table.end(client).is_some())
    });
    table.step(FRAME_MS);
    for client in &table.clients {
        let file = client.files.last().expect("a file at Game over");
        let rounds: Vec<u32> = file.rounds.iter().map(|round| round.round).collect();
        assert_eq!((rounds, file.winner_team), (vec![4], 0));
        let held = file.situation.as_ref().and_then(FileSituation::read);
        assert_eq!(held.as_ref(), Some(&situation));
    }

    // The situation was for one match: a rematch begins in round 1.
    for client in 0..2 {
        table.ok(client, Command::SetRematch(true));
    }
    table.until(FRAME_MS, 5_000, "the lobby again", |table| {
        (0..2).all(|client| table.lobby(client).is_some())
    });
    table.start();
    assert_eq!(table.phase(0), Some(PhaseName::Ban));
    for client in 0..2 {
        table.ok(client, Command::ConfirmBans);
    }
    table.until(FRAME_MS, 5_000, "Build 1", |table| {
        (0..2).all(|client| table.phase(client) == Some(PhaseName::Build))
    });
    table.in_match(0, |view| {
        assert_eq!(view.state.round, 1);
        assert!(
            view.state
                .players
                .iter()
                .all(|player| player.packs.is_empty())
        );
    });
}

/// Section 13.11: "a session at the main menu can be told the situation its
/// next match starts from"; nowhere else.
#[test]
fn section_13_11_a_session_takes_a_situation_only_at_the_main_menu() {
    let mut table = Table::duel_lobby(1, fixed_delay(0));
    let session = &mut table.clients[0].session;
    let told = session.start_next_match_from(about_to_win());
    assert_eq!(told, Err(Refusal::NotNow));
}

/// Section 13.11: "A situation that does not fit the match's layout and
/// walls starts no match."
#[test]
fn section_13_11_a_situation_that_does_not_fit_starts_no_match() {
    let mut outside = about_to_win();
    let second = outside.player_mut(Slot(1)).expect("a seat");
    second.place(UnitKind::Sniper, 1, Vec2::default());
    let free_for_all = Situation::new(LayoutId::Ffa4, &PLAIN.rules(), 2);
    for situation in [outside, free_for_all] {
        let mut table = Table::new(1);
        let client = table.add_with(config());
        table.start_next_match_from(&situation);
        let levels = [AiLevel::Medium, AiLevel::Hard];
        let session = &mut table.clients[client].session;
        let started = session.start_ai_only_match_with(LayoutId::Duel, levels, PLAIN);
        table.step(FRAME_MS);
        assert!(started.is_err() || table.at_menu(client));
        assert!(table.clients[client].files.is_empty());
    }
}

/// Section 13.11: a match against the AI starts from a situation too, and
/// the AI plans for what the situation gives it.
#[test]
fn section_13_11_a_match_against_the_ai_starts_from_a_situation() {
    let mut table = Table::new(1);
    let client = table.add_with(config());
    let mut situation = about_to_win();
    situation.player_mut(Slot(1)).expect("a seat").lp = 3_000;
    table.start_next_match_from(&situation);
    table.ok(
        client,
        Command::PlayAgainstAi {
            name: "Player 1".to_string(),
        },
    );
    table.set_settings(PLAIN);
    table.ok(client, Command::SetReady(true));
    table.ok(client, Command::StartMatch);
    table.step(FRAME_MS);
    assert_eq!(table.in_match(client, |view| view.state.round), 4);
    table.ok(
        client,
        Command::Draft(DraftEdit::Buy {
            kind: UnitKind::Sniper,
        }),
    );
    table.lock_in_all();
    table.until_results_final(400_000);
    let held = table.in_match(client, |view| view.state.players[1].packs.len());
    assert!(held > 0, "the AI bought from the gold of round 4");
}

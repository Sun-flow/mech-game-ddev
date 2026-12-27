//! A duel in which both players take a card that gives gold after a battle
//! (SPECS.md R20.11), for the tests that compare a match with its replay.

use protocol::message::MatchSettings;
use sim::{Card, UnitKind};

use super::super::api::Command;
use super::super::api::draft::DraftEdit;
use super::leavers::spend_down;
use super::{Seeded, Table, config, first_that_gives, fixed_delay};

/// The round whose offer holds both cards.
pub const CARD_ROUND: u32 = 3;

/// The last round of [`duel_with_gold_cards`].
pub const LAST_ROUND: u32 = 5;

/// A random source of the host with which the offer of [`CARD_ROUND`] holds
/// both cards, for [`first_that_gives`]; about 1 in 60 does.
const LIKELY_SOURCE: u64 = 33;

/// Plays a duel of two people through [`LAST_ROUND`], each round of which
/// slot 0 wins, to the build phase after it, and calls `at_build` whenever a
/// build phase has started, from the second on.
///
/// Every round slot 0 buys two Snipers and slot 1 one. In round
/// [`CARD_ROUND`] slot 0 takes Salvage Rights and slot 1 Consolation Fund.
/// In [`LAST_ROUND`] slot 1 spends its gold down to less than the
/// consolation it was given since, so that its plan is valid only for who
/// counts that gold.
pub fn duel_with_gold_cards(mut at_build: impl FnMut(&Table)) -> Table {
    // The offer of a round follows from the rounds before it, so the source
    // is found by playing those; the caller sees only the match kept.
    let source = first_that_gives(LIKELY_SOURCE, "both cards in one offer", |source| {
        let mut table = started(source);
        for round in 1..CARD_ROUND {
            play_round(&mut table, round);
        }
        [Card::SalvageRights, Card::ConsolationFund]
            .into_iter()
            .all(|card| position_of(&table, 0, card).is_some())
            .then_some(source)
    });
    let mut table = started(source);
    for round in 1..=LAST_ROUND {
        if round == CARD_ROUND {
            take(&mut table, 0, Card::SalvageRights);
            take(&mut table, 1, Card::ConsolationFund);
        }
        play_round(&mut table, round);
        at_build(&table);
    }
    table
}

/// The match with the host's random `source`, in Build 1.
fn started(source: u64) -> Table {
    let mut table = Table::new(1);
    table.network.set_delay(fixed_delay(0));
    let host = table.add_drawing_from(config(), Seeded(source));
    let joiner = table.add();
    let invite = table.host(host, "Player 1");
    table.join(joiner, &invite, "Player 2");
    table.set_settings(MatchSettings {
        walls: 0,
        draft_ban: false,
        ..MatchSettings::online_start()
    });
    table.start();
    table
}

/// From the build phase of `round` to the next one: what each player buys,
/// and the battle.
fn play_round(table: &mut Table, round: u32) {
    let row = 60 + 40 * i32::try_from(round).expect("a low round");
    table.buy(0, UnitKind::Sniper, 100, row);
    table.buy(0, UnitKind::Sniper, 160, row);
    if round == LAST_ROUND {
        spend_down(table, 1);
    } else {
        table.buy(1, UnitKind::Sniper, 100, row);
    }
    table.lock_in_all();
    table.until_results_final(400_000);
    table.continue_all();
}

/// Where the offer the client holds has `card`, counted from 1 (R20.8), or
/// `None` when it does not hold it.
fn position_of(table: &Table, client: usize, card: Card) -> Option<u8> {
    let offer = table
        .in_match(client, |view| view.state.offer.clone())
        .expect("a round with an offer");
    let index = offer.cards.iter().position(|dealt| dealt.card == card)?;
    Some(u8::try_from(index + 1).expect("one of four"))
}

/// The client takes `card`, which the round's offer must hold and which asks
/// for nothing.
fn take(table: &mut Table, client: usize, card: Card) {
    let edit = DraftEdit::TakeCard {
        position: position_of(table, client, card).expect("the source was chosen for it"),
        kind: None,
        tech: None,
        pack: None,
    };
    table.ok(client, Command::Draft(edit));
}

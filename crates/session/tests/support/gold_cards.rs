//! A duel in which both players take a card that gives gold after a battle
//! (SPECS.md R20.11), for the tests that compare a match with its replay.

use protocol::message::MatchSettings;
use sim::{Card, UnitKind};

use super::super::api::Command;
use super::super::api::draft::DraftEdit;
use super::leavers::spend_down;
use super::{Seeded, Table, config, fixed_delay};

/// The round whose offer holds both cards.
pub const CARD_ROUND: u32 = 3;

/// The last round of [`duel_with_gold_cards`].
pub const LAST_ROUND: u32 = 5;

/// The host's random source: with it the offer of round 3 holds both cards.
/// Where a change to the card table or to the drawing of offers changes
/// that, try others from 0 on; about 1 in 60 does.
const SOURCE: u64 = 33;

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
    let mut table = Table::new(1);
    table.network.set_delay(fixed_delay(0));
    let host = table.add_drawing_from(config(), Seeded(SOURCE));
    let joiner = table.add();
    let invite = table.host(host, "Player 1");
    table.join(joiner, &invite, "Player 2");
    table.set_settings(MatchSettings {
        walls: 0,
        draft_ban: false,
        ..MatchSettings::online_start()
    });
    table.start();
    for round in 1..=LAST_ROUND {
        if round == CARD_ROUND {
            take(&mut table, 0, Card::SalvageRights);
            take(&mut table, 1, Card::ConsolationFund);
        }
        let row = 60 + 40 * i32::try_from(round).expect("a low round");
        table.buy(0, UnitKind::Sniper, 100, row);
        table.buy(0, UnitKind::Sniper, 160, row);
        if round == LAST_ROUND {
            spend_down(&mut table, 1);
        } else {
            table.buy(1, UnitKind::Sniper, 100, row);
        }
        table.lock_in_all();
        table.until_results_final(400_000);
        table.continue_all();
        at_build(&table);
    }
    table
}

/// The client takes `card`, which the round's offer must hold and which asks
/// for nothing.
fn take(table: &mut Table, client: usize, card: Card) {
    let offer = table
        .in_match(client, |view| view.state.offer.clone())
        .expect("a round with an offer");
    let index = offer.cards.iter().position(|dealt| dealt.card == card);
    let index = index.unwrap_or_else(|| panic!("{card:?} is not in {offer:?}: see `SOURCE`"));
    let edit = DraftEdit::TakeCard {
        position: u8::try_from(index + 1).expect("one of four"),
        kind: None,
        tech: None,
        pack: None,
    };
    table.ok(client, Command::Draft(edit));
}

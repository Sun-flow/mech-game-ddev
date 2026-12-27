//! A duel in which both players take a card that gives gold after a battle
//! (SPECS.md R20.11), for the tests that compare a match with its replay.

use sim::rules::situation::{Situation, StartingOffer};
use sim::{Card, LayoutId, Offer, OfferedCard, Slot, UnitKind};

use super::super::api::Command;
use super::super::api::draft::DraftEdit;
use super::leavers::spend_down;
use super::{PLAIN, Table, fixed_delay, in_zone};

/// The round the match starts in, whose offer holds both cards.
pub const CARD_ROUND: u32 = 3;

/// The last round of [`duel_with_gold_cards`].
pub const LAST_ROUND: u32 = 5;

/// What [`CARD_ROUND`] offers: one card for each player, and two more.
const OFFER: [Card; 4] = [
    Card::SalvageRights,
    Card::ConsolationFund,
    Card::SwarmDrop,
    Card::SkirmishDrop,
];

/// Plays a duel of two people from the build phase of [`CARD_ROUND`]
/// ([`before_the_cards`]) through [`LAST_ROUND`], each round of which slot 0
/// wins, to the build phase after it, and calls `at_build` whenever a build
/// phase has started, from the second on.
///
/// Every round slot 0 buys two Snipers and slot 1 one. In round
/// [`CARD_ROUND`] slot 0 takes Salvage Rights and slot 1 Consolation Fund.
/// In [`LAST_ROUND`] slot 1 spends its gold down to less than the
/// consolation it was given since, so that its plan is valid only for who
/// counts that gold.
pub fn duel_with_gold_cards(mut at_build: impl FnMut(&Table)) -> Table {
    let mut table = Table::duel_from(1, fixed_delay(0), PLAIN, &before_the_cards());
    for round in CARD_ROUND..=LAST_ROUND {
        if round == CARD_ROUND {
            take(&mut table, 0, Card::SalvageRights);
            take(&mut table, 1, Card::ConsolationFund);
        }
        play_round(&mut table, round);
        at_build(&table);
    }
    table
}

/// The situation the match starts from (section 13.11): two rounds of the
/// purchases of [`play_round`] stand on the field, and the players have the
/// gold those leave them, 950 and 1,150.
fn before_the_cards() -> Situation {
    let mut situation = Situation::new(LayoutId::Duel, &PLAIN.rules(), CARD_ROUND);
    situation.offer = StartingOffer::Given(Offer {
        cards: OFFER.map(|card| OfferedCard { card, kind: None }).to_vec(),
        wild_kinds: Vec::new(),
    });
    for (slot, gold, columns) in [(0, 950, &[100, 160][..]), (1, 1_150, &[100])] {
        let player = situation.player_mut(Slot(slot)).expect("a seat");
        player.gold = gold;
        for round in 1..CARD_ROUND {
            for &column in columns {
                let centre = in_zone(LayoutId::Duel, Slot(slot), column, row_of(round));
                player.place(UnitKind::Sniper, 1, centre);
            }
        }
    }
    situation
}

/// How far into the deploy zone the packs of `round` stand.
fn row_of(round: u32) -> i32 {
    60 + 40 * i32::try_from(round).expect("a low round")
}

/// From the build phase of `round` to the next one: what each player buys,
/// and the battle.
fn play_round(table: &mut Table, round: u32) {
    let row = row_of(round);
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
        position: position_of(table, client, card).expect("the offer holds it"),
        kind: None,
        tech: None,
        pack: None,
    };
    table.ok(client, Command::Draft(edit));
}

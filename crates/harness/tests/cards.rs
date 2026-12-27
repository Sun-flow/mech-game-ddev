//! `run` and `verify` on the match file of a match in which a player takes
//! reinforcement cards (SPECS.md R20.4, sections 13.3 and 13.5): "The
//! offers of a match are not stored: a replay works each round's offer out
//! again from the match ID, the nonces and the attempts the file holds".
//!
//! This replay works the offers out itself, from the hashes and `sim`'s
//! draw, and prints nothing of them: a wrong offer shows only when a plan
//! names a card. The match here is played by sessions on the in-memory
//! transport, with the table of `session`'s own tests (A144), and its plans
//! are valid only under the offers of the match.

mod api {
    pub use session::*;
}
mod common;
#[path = "../../session/tests/support/mod.rs"]
mod support;

use common::{lines_of, stdout_of, verify, write_match_file};
use protocol::MatchFile;
use protocol::message::MatchSettings;
use protocol::plan::decode_round_plan;
use sim::UnitKind;

use support::gold_cards::duel_with_gold_cards;
use support::leavers::{
    nonce_bit_that_matters, strictest_take, take_card_and_spend_all, takes_for_whole_hundreds,
    turn_nonce_bit,
};
use support::{FRAME_MS, Table, first_that_gives, fixed_delay};

/// The last round whose plans the match below reveals.
const LAST_ROUND: u32 = 7;

/// A duel of two people over seven rounds, in which both take cards.
///
/// Round 1: slot 0 fields a Sniper and slot 1 Skirmishers. In Build 2 slot
/// 0 takes a card of the round's offer where the offer round 1 would give
/// with one bit of slot 1's nonce turned holds one that costs more or asks
/// for something else, and spends all its gold on techs and Snipers; slot 1
/// takes none, which leaves it gold that is not whole hundreds (R20.7), so
/// it takes none later either. In Builds 3 to 7 slot 0 takes the card
/// [`strictest_take`] names and again spends everything. In Build 8 slot 1
/// surrenders. The file client 0 wrote at Game over, and the bit.
///
/// The match is the same on every run: the table's random sources are
/// seeded with `seed`. `None` when an offer of that match holds no card slot
/// 0 can take and still spend whole hundreds.
fn duel_with_cards(seed: u64) -> Option<(MatchFile, u64)> {
    let settings = MatchSettings {
        walls: 0,
        draft_ban: false,
        ..MatchSettings::online_start()
    };
    let mut table = Table::duel(seed, fixed_delay(0), settings);
    table.buy(0, UnitKind::Sniper, 100, 40);
    table.buy(1, UnitKind::Skirmisher, 100, 40);
    let mut turned = 0;
    for round in 1..=LAST_ROUND {
        if round == 2 {
            if takes_for_whole_hundreds(&table, 0).is_empty() {
                return None;
            }
            let (bit, take) = nonce_bit_that_matters(&table, 0, &[], 1, 9);
            turned = bit;
            take_card_and_spend_all(&mut table, 0, take);
        } else if round > 2 {
            let take = strictest_take(&table, 0, None)?;
            take_card_and_spend_all(&mut table, 0, take);
        }
        table.lock_in_all();
        table.until_results_final(400_000);
        table.continue_all();
        for client in 0..2 {
            assert_eq!(table.end(client), None, "round {round}, client {client}");
        }
    }
    table.ok(1, session::Command::Surrender);
    table.until(FRAME_MS, 5_000, "game over", |table| {
        (0..2).all(|client| table.end(client).is_some())
    });
    table.step(FRAME_MS);
    let file = table.clients[0].files.last().expect("a file").clone();
    Some((file, turned))
}

/// R20.4, section 13.3: the replay works every round's offer out again.
/// Slot 0's plans of rounds 2 to 7 each take a card and spend every piece
/// of gold, so each is valid only if the card the replay finds at that
/// position asks for the same and costs no more than in the match:
/// `verify` finds nothing different and
/// `run` prints no `forfeit`. With another nonce in round 1 the replay's
/// offer of round 2 is another, which does not allow the plan, and slot 0
/// forfeits there.
#[test]
fn r20_4_a_match_with_cards_taken_verifies_only_with_the_offers_of_the_match() {
    let wanted = "a card to take in every offer";
    let (file, turned) = first_that_gives(0x65_0E, wanted, duel_with_cards);
    assert_eq!(file.rounds.len(), LAST_ROUND as usize);
    // Slot 0 named a card in every round with an offer, and slot 1 none.
    for round in &file.rounds {
        let card_of = |slot: u8| {
            let revealed = round
                .plans
                .iter()
                .find(|plan| plan.slot == slot)
                .expect("both players reveal a plan");
            decode_round_plan(&revealed.plan).expect("a plan").card
        };
        assert_eq!(card_of(0) != 0, round.round >= 2, "round {}", round.round);
        assert_eq!(card_of(1), 0);
    }

    let path = write_match_file("cards-duel.mgm", &file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(stdout_of(&["run", &path]), printed);
    assert!(lines_of(&printed, "forfeit").is_empty(), "{printed}");

    // Rounds 1 and 2 of the file, with the other nonce in round 1.
    let mut tampered = file;
    tampered.rounds.truncate(2);
    let round_2 = tampered.rounds.pop().expect("round 2");
    turn_nonce_bit(&mut tampered, 1, turned);
    tampered.rounds.push(round_2);
    let path = write_match_file("cards-duel-another-nonce.mgm", &tampered);
    let printed = stdout_of(&["run", &path]);
    let forfeits = lines_of(&printed, "forfeit");
    assert_eq!(
        forfeits,
        [["forfeit", "2", "0", "invalid_plan"]],
        "{printed}"
    );
}

/// R20.11: the replay gives the gold cards bring after a battle, as the
/// match did. Slot 1's plan of the last round spends what Consolation Fund
/// gave it in the two rounds before, and is not valid without.
#[test]
fn r20_11_a_match_whose_plans_spend_the_gold_of_battles_verifies() {
    let table = duel_with_gold_cards(|_| {});
    let file = table.clients[0].files.last().expect("a file");
    let path = write_match_file("cards-gold.mgm", file);
    let (status, printed, errors) = verify(&path);
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert!(lines_of(&printed, "forfeit").is_empty(), "{printed}");
}

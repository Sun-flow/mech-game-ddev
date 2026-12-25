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
use support::leavers::{card_only_the_right_offer_allows, strictest_take, take_card_and_spend_all};
use support::{FRAME_MS, Table, fixed_delay};

/// The last round whose plans the match below reveals.
const LAST_ROUND: u32 = 7;

/// The nonce of slot 1 in the file's last round with one bit turned: the
/// round seed of that round, and so the offer of the next (R20.4), is
/// another.
fn another_nonce(file: &mut MatchFile) {
    let last = file.rounds.last_mut().expect("a round");
    let plan = last
        .plans
        .iter_mut()
        .find(|plan| plan.slot == 1)
        .expect("slot 1's plan");
    plan.nonce.0[1] ^= 1;
}

/// A duel of two people over seven rounds, in which both take cards.
///
/// Round 1: slot 0 fields a Sniper and slot 1 Skirmishers, with which
/// Build 2's offer holds a card slot 0 can take and still spend whole
/// hundreds (with two Snipers all four cost 50). In Build 2 slot 0 takes a
/// card of the round's offer where the offer round 1 would give with
/// another nonce holds one that costs more or asks for something else, and
/// spends all its gold on techs and Snipers; slot 1 takes none, which
/// leaves it gold
/// that is not whole hundreds (R20.7), so it takes none later either. In
/// Builds 3 to 7 slot 0 takes the card [`strictest_take`] names and again
/// spends everything. In Build 8 slot 1 surrenders. The file client 0
/// wrote at Game over.
///
/// The match is the same on every run: the table's random sources are
/// seeded. If the card table changes so that an offer here holds no such
/// card, change which bit [`another_nonce`] turns, or what is bought.
fn duel_with_cards() -> MatchFile {
    let settings = MatchSettings {
        walls: 0,
        draft_ban: false,
        ..MatchSettings::online_start()
    };
    let mut table = Table::duel(0x65_0E, fixed_delay(0), settings);
    table.buy(0, UnitKind::Sniper, 100, 40);
    table.buy(1, UnitKind::Skirmisher, 100, 40);
    for round in 1..=LAST_ROUND {
        if round == 2 {
            let take = card_only_the_right_offer_allows(&table, 0, &[], &[], another_nonce)
                .expect("a card the other offer does not allow at its position");
            take_card_and_spend_all(&mut table, 0, take);
        } else if round > 2 {
            let take = strictest_take(&table, 0, None)
                .expect("a card that leaves whole hundreds to spend");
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
    table.clients[0].files.last().expect("a file").clone()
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
    let file = duel_with_cards();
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
    another_nonce(&mut tampered);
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

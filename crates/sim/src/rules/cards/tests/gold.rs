//! Tests of the gold the economy cards give (SPECS.md rule R20.11; AC123).

use super::*;
use crate::num::TeamId;
use crate::rules::match_state::test_support::battle;
use crate::rules::{RoundOutcome, RoundResult, grant_card_gold, round_result};
use crate::state::BattleState;

/// The gold player 0 has after the start of `round`, who kept `kept` and
/// holds `cards`.
fn after_the_start_of(round: u32, kept: u32, cards: &[HeldCard]) -> u32 {
    let mut state = duel(round - 1, kept);
    state.players[0].cards = cards.to_vec();
    begin_round(&mut state);
    assert_eq!(state.round, round);
    // Player 1 holds none: R8.20's grant alone.
    assert_eq!(state.players[1].gold, kept + 200 * round);
    state.players[0].gold
}

#[test]
fn ac123_supply_line_and_war_chest_pay_at_the_start_of_every_later_round() {
    // Round 4 grants 800.
    let supply = held(Card::SupplyLine, None, 3);
    let chest = held(Card::WarChest, None, 3);
    assert_eq!(after_the_start_of(4, 10, &[supply]), 850);
    assert_eq!(after_the_start_of(4, 10, &[chest]), 910);
    assert_eq!(after_the_start_of(4, 10, &[supply, chest]), 950);
    // And again in round 5, which grants 1,000.
    assert_eq!(after_the_start_of(5, 0, &[supply, chest]), 1_140);
}

#[test]
fn ac123_investment_pays_once_three_rounds_after_it_was_taken() {
    // Taken in round 3, it pays at the start of round 6, which grants
    // 1,200; rounds 4, 5 and 7 grant 800, 1,000 and 1,400.
    let investment = held(Card::Investment, None, 3);
    assert_eq!(after_the_start_of(4, 0, &[investment]), 800);
    assert_eq!(after_the_start_of(5, 0, &[investment]), 1_000);
    assert_eq!(after_the_start_of(6, 0, &[investment]), 1_500);
    assert_eq!(after_the_start_of(7, 0, &[investment]), 1_400);
}

#[test]
fn ac123_interest_is_a_tenth_of_the_gold_kept_at_most_50() {
    let interest = held(Card::Interest, None, 3);
    for (kept, given) in [
        (0, 0),
        (9, 0),
        (10, 1),
        (239, 23),
        (500, 50),
        (509, 50),
        (2_000, 50),
    ] {
        // Of what was kept, not of the 800 of round 4 or Supply Line's 40.
        let supply = held(Card::SupplyLine, None, 3);
        assert_eq!(
            after_the_start_of(4, kept, &[supply, interest]),
            kept + 800 + 40 + given,
            "{kept} kept"
        );
    }
}

#[test]
fn r20_11_a_player_who_is_out_gets_the_rounds_gold_and_none_from_cards() {
    let mut state = duel(3, 100);
    state.players[0].cards = vec![
        held(Card::SupplyLine, None, 3),
        held(Card::Interest, None, 3),
    ];
    state.players[0].out = true;
    begin_round(&mut state);
    assert_eq!(state.players[0].gold, 900);
}

/// A battle between players 0 and 1 in which player 0's units killed enemy
/// units worth `salvage`.
fn fought(salvage: u32) -> BattleState {
    let mut battle = battle(900, &[0, 1], Vec::new());
    battle.players[0].salvage = salvage;
    battle
}

fn won_by(team: u8) -> RoundResult {
    RoundResult {
        outcome: RoundOutcome::Win,
        winner_team: Some(TeamId(team)),
        lp_losses: Vec::new(),
    }
}

/// The gold player 0, who holds `card` and no gold, is given after `battle`.
fn given(card: Card, battle: &BattleState, result: &RoundResult) -> u32 {
    let mut state = duel(4, 0);
    state.players[0].cards = vec![held(card, None, 4)];
    grant_card_gold(&mut state, battle, result, None);
    assert_eq!(state.players[1].gold, 0, "player 1 holds no card");
    state.players[0].gold
}

#[test]
fn ac123_salvage_rights_give_a_tenth_of_the_enemy_value_destroyed_at_most_75() {
    for (salvage, gold) in [
        (0, 0),
        (9, 0),
        (66, 6),
        (749, 74),
        (750, 75),
        (759, 75),
        (9_000, 75),
    ] {
        // Whoever won, and also in a draw.
        assert_eq!(
            given(Card::SalvageRights, &fought(salvage), &won_by(0)),
            gold
        );
        assert_eq!(
            given(Card::SalvageRights, &fought(salvage), &won_by(1)),
            gold
        );
    }
    let nobody_left = fought(300);
    let draw = round_result(&nobody_left);
    assert_eq!(draw.outcome, RoundOutcome::Draw);
    assert_eq!(given(Card::SalvageRights, &nobody_left, &draw), 30);
}

#[test]
fn ac123_consolation_fund_gives_50_after_a_round_lost_and_only_then() {
    let battle = fought(400);
    assert_eq!(given(Card::ConsolationFund, &battle, &won_by(1)), 50);
    assert_eq!(given(Card::ConsolationFund, &battle, &won_by(0)), 0);
    for outcome in [RoundOutcome::Draw, RoundOutcome::Timeout] {
        let result = RoundResult {
            outcome,
            winner_team: None,
            lp_losses: Vec::new(),
        };
        assert_eq!(given(Card::ConsolationFund, &battle, &result), 0);
    }
}

#[test]
fn r20_11_a_free_for_all_pays_salvage_and_no_consolation() {
    let mut state = new_match(LayoutId::Ffa4, WallLayoutId::NONE);
    state.round = 4;
    for player in &mut state.players {
        player.gold = 0;
        player.cards = vec![
            held(Card::ConsolationFund, None, 3),
            held(Card::SalvageRights, None, 3),
        ];
    }
    let mut battle = battle(900, &[0, 1, 2, 3], Vec::new());
    battle.players[2].salvage = 120;
    grant_card_gold(&mut state, &battle, &won_by(3), None);
    let gold: Vec<u32> = state.players.iter().map(|player| player.gold).collect();
    assert_eq!(gold, [0, 0, 12, 0]);
}

#[test]
fn r20_11_a_copy_and_a_player_who_is_out_are_given_nothing() {
    let both = [
        held(Card::ConsolationFund, None, 3),
        held(Card::SalvageRights, None, 3),
    ];
    let mut state = duel(4, 0);
    state.players[0].cards = both.to_vec();
    let battle = fought(500);
    // R16.5: player 0 fights on this board as a copy.
    grant_card_gold(&mut state, &battle, &won_by(1), Some(Slot(0)));
    assert_eq!(state.players[0].gold, 0);
    // Out on the life points this round took.
    state.players[0].out = true;
    grant_card_gold(&mut state, &battle, &won_by(1), None);
    assert_eq!(state.players[0].gold, 0);
    state.players[0].out = false;
    grant_card_gold(&mut state, &battle, &won_by(1), None);
    assert_eq!(state.players[0].gold, 100);
}

//! Tests of the draft's card (SPECS.md R20.6, R20.8) and of what a refund
//! returns (R20.9). The cards' costs are those of section 12.17: Supply
//! Line 100, Drill free and asking for a pack, Prototype 100 and asking for
//! a kind and a tech.

use sim::data::{Card, SKIP_GOLD};
use sim::rules::validate_plan;
use sim::{MatchState, Offer, OfferedCard, RoundPlan, Tech, UnitKind, WallLayoutId};

use super::test_support::{
    PLAYER_0, accept, buy, buy_level, pack_id, point, refuse, round_two_with_packs,
};
use crate::draft::{DraftEdit, DraftPlan, EditRefusal, gold_back, gold_left};

/// The gold player 0 has left after the draft's plan.
fn gold(state: &MatchState, draft: &DraftPlan) -> u32 {
    gold_left(state, PLAYER_0, draft.shown())
}

/// The edit that takes the card at `position`, which asks for nothing.
fn take(position: u8) -> DraftEdit {
    DraftEdit::TakeCard {
        position,
        kind: None,
        tech: None,
        pack: None,
    }
}

/// Round 2 with `gold`, in which player 0 has Strikers of round 1 (units 1
/// to 3) and the offer is Supply Line, Drill and Prototype.
fn round_two_with_an_offer(gold: u32) -> MatchState {
    let mut state = round_two_with_packs(
        WallLayoutId::NONE,
        gold,
        &[(UnitKind::Striker, point(400, 480), false)],
    );
    let offered = |card| OfferedCard { card, kind: None };
    state.offer = Some(Offer {
        cards: vec![
            offered(Card::SupplyLine),
            offered(Card::Drill),
            offered(Card::Prototype),
        ],
        wild_kinds: Vec::new(),
    });
    state
}

#[test]
fn r20_8_a_drafts_gold_counts_the_skips_50_once_skip_is_clicked() {
    let state = round_two_with_an_offer(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    assert_eq!(draft.plan().card, RoundPlan::NO_CARD);
    assert_eq!(gold(&state, &draft), 1_000);
    // R20.6: the plan is a skip all the same, whose gold its check counts.
    assert_eq!(
        validate_plan(&state, PLAYER_0, draft.plan()),
        Ok(1_000 + SKIP_GOLD)
    );
    accept(&mut draft, &state, DraftEdit::SkipCard);
    assert_eq!(gold(&state, &draft), 1_000 + SKIP_GOLD);
    refuse(
        &mut draft,
        &state,
        DraftEdit::SkipCard,
        EditRefusal::NoCardTaken,
    );
    // Clicking it again leaves nothing chosen, and there is then nothing
    // to clear.
    accept(&mut draft, &state, DraftEdit::ClearCard);
    assert_eq!(gold(&state, &draft), 1_000);
    refuse(
        &mut draft,
        &state,
        DraftEdit::ClearCard,
        EditRefusal::NoCardTaken,
    );
    // Marking and unmarking are steps of Undo.
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(draft.shown().skip_clicked);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert!(!draft.shown().skip_clicked && !draft.can_undo());
    // Without an offer there is no skip, and no gold is held back.
    let mut plain = state.clone();
    plain.offer = None;
    assert_eq!(gold(&plain, &draft), 1_000);
    refuse(&mut draft, &plain, DraftEdit::SkipCard, EditRefusal::Card);
}

#[test]
fn r20_8_the_gold_of_a_skip_not_clicked_cannot_be_spent_nor_given_up_once_spent() {
    // 150 gold: Strikers cost 200, which only the skip's 50 pays for.
    let state = round_two_with_an_offer(150);
    let mut draft = DraftPlan::new(PLAYER_0);
    let strikers = || buy(UnitKind::Striker);
    refuse(&mut draft, &state, strikers(), EditRefusal::NotEnoughGold);
    accept(&mut draft, &state, DraftEdit::SkipCard);
    accept(&mut draft, &state, strikers());
    assert_eq!(gold(&state, &draft), 0);
    // Spent, the 50 cannot be spared: not by unmarking Skip, and not for a
    // card in its place, a free one included.
    refuse(
        &mut draft,
        &state,
        DraftEdit::ClearCard,
        EditRefusal::NotEnoughGold,
    );
    refuse(&mut draft, &state, take(1), EditRefusal::NotEnoughGold);
    let drill = DraftEdit::TakeCard {
        position: 2,
        kind: None,
        tech: None,
        pack: Some(pack_id(PLAYER_0, 1)),
    };
    refuse(&mut draft, &state, drill, EditRefusal::NotEnoughGold);
    assert!(draft.shown().skip_clicked);
}

#[test]
fn r20_8_a_level_and_a_tech_cannot_spend_the_gold_held_back_either() {
    let mut state = round_two_with_an_offer(150);
    state.players[0].packs[0].xp = 1_440;
    let mut draft = DraftPlan::new(PLAYER_0);
    let tech = DraftEdit::BuyTech {
        kind: UnitKind::Striker,
        tech: Tech::HighCaliber,
    };
    for edit in [buy_level(1), tech] {
        refuse(&mut draft, &state, edit, EditRefusal::NotEnoughGold);
    }
    accept(&mut draft, &state, DraftEdit::SkipCard);
    accept(&mut draft, &state, buy_level(1));
}

#[test]
fn r20_8_taking_a_card_costs_it_and_gives_up_the_skips_gold() {
    let state = round_two_with_an_offer(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take(1));
    assert_eq!(draft.plan().card, 1);
    assert_eq!(gold(&state, &draft), 1_000 - 100);

    // Another card takes its place: Drill, free, with a pack of round 1.
    let drill = DraftEdit::TakeCard {
        position: 2,
        kind: None,
        tech: None,
        pack: Some(pack_id(PLAYER_0, 1)),
    };
    accept(&mut draft, &state, drill);
    assert_eq!(draft.plan().card, 2);
    assert_eq!(draft.plan().card_pack, sim::UnitId(pack_id(PLAYER_0, 1).0));
    assert_eq!(gold(&state, &draft), 1_000);

    // Skip in its place gives the 50, and clears the choice.
    assert_eq!(
        gold_back(&state, PLAYER_0, draft.shown(), &DraftEdit::SkipCard),
        Some(SKIP_GOLD)
    );
    accept(&mut draft, &state, DraftEdit::SkipCard);
    assert_eq!(draft.plan(), &RoundPlan::default());
    assert_eq!(gold(&state, &draft), 1_000 + SKIP_GOLD);
    refuse(
        &mut draft,
        &state,
        DraftEdit::SkipCard,
        EditRefusal::NoCardTaken,
    );
}

#[test]
fn r20_8_undo_takes_a_card_back_like_any_other_edit() {
    let state = round_two_with_an_offer(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, take(1));
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(draft.plan().card, RoundPlan::NO_CARD);
    assert_eq!(gold(&state, &draft), 1_000);
    // A card taken after Skip unmarks it, and Undo marks it again.
    accept(&mut draft, &state, DraftEdit::SkipCard);
    accept(&mut draft, &state, take(1));
    assert_eq!(gold(&state, &draft), 900);
    accept(&mut draft, &state, DraftEdit::Undo);
    assert_eq!(gold(&state, &draft), 1_000 + SKIP_GOLD);
}

#[test]
fn r20_8_a_card_enters_the_draft_only_with_the_whole_choice_it_asks_for() {
    let state = round_two_with_an_offer(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // Drill without its pack, and with a pack the player does not have.
    refuse(&mut draft, &state, take(2), EditRefusal::Card);
    let no_such_pack = DraftEdit::TakeCard {
        position: 2,
        kind: None,
        tech: None,
        pack: Some(pack_id(PLAYER_0, 77)),
    };
    refuse(&mut draft, &state, no_such_pack, EditRefusal::Card);
    // Supply Line with a kind it does not ask for.
    let with_a_kind = DraftEdit::TakeCard {
        position: 1,
        kind: Some(UnitKind::Striker),
        tech: None,
        pack: None,
    };
    refuse(&mut draft, &state, with_a_kind, EditRefusal::Card);
    // Prototype with its kind and its tech.
    let prototype = DraftEdit::TakeCard {
        position: 3,
        kind: Some(UnitKind::Striker),
        tech: Some(Tech::HighCaliber),
        pack: None,
    };
    accept(&mut draft, &state, prototype);
    assert_eq!(draft.plan().card_kind, UnitKind::Striker as u8);
    assert_eq!(draft.plan().card_tech, Tech::HighCaliber as u8);
    // A position the offer does not have, and position 0, which is the
    // skip's own edit.
    refuse(&mut draft, &state, take(4), EditRefusal::Card);
    refuse(&mut draft, &state, take(0), EditRefusal::Card);
}

#[test]
fn r20_8_a_card_is_refused_without_an_offer_and_without_the_gold() {
    let mut state = round_two_with_an_offer(1_000);
    let mut draft = DraftPlan::new(PLAYER_0);
    // 99 gold: Supply Line costs 100, and the skip's 50 does not count
    // towards a card.
    state.players[0].gold = 99;
    refuse(&mut draft, &state, take(1), EditRefusal::NotEnoughGold);
    state.offer = None;
    state.players[0].gold = 1_000;
    refuse(&mut draft, &state, take(1), EditRefusal::Card);
}

#[test]
fn r20_9_a_refund_returns_what_the_plan_paid_for_a_pack_and_for_a_level() {
    let mut state = round_two_with_an_offer(1_000);
    state.offer = None;
    state.players[0].packs[0].xp = 1_440;
    let mut draft = DraftPlan::new(PLAYER_0);
    accept(&mut draft, &state, buy(UnitKind::Striker));
    assert_eq!(gold(&state, &draft), 800);
    let bought = pack_id(PLAYER_0, 4);
    let refund = DraftEdit::Refund {
        packs: vec![bought],
    };
    assert_eq!(
        gold_back(&state, PLAYER_0, draft.plan(), &refund),
        Some(200)
    );
    accept(&mut draft, &state, refund);
    assert_eq!(gold(&state, &draft), 1_000);

    // A level's 200 comes back whole as well.
    let levelled = pack_id(PLAYER_0, 1);
    accept(&mut draft, &state, buy_level(1));
    assert_eq!(gold(&state, &draft), 800);
    let back = DraftEdit::TakeBackLevel { pack: levelled };
    assert_eq!(gold_back(&state, PLAYER_0, draft.plan(), &back), Some(200));
    accept(&mut draft, &state, back);
    assert_eq!(gold(&state, &draft), 1_000);
}

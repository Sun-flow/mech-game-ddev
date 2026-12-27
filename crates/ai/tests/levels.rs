//! Section 8.12, "Levels before techs" (R17.10): before R8.32 the AI goes
//! through its placed packs in purchase order, and for each that can level
//! and costs no more than its gold it picks one of two at random; on the
//! first it buys the level.

mod common;

use common::{AI, draws, duel, give_packs, placed, random_plan};
use sim::rules::{MatchState, PlacedPack};
use sim::{UnitId, UnitKind};

/// Strikers of round 1 (cost 200, threshold 1,440) holding `xp`, out of the
/// way of every random position of R8.34.
fn strikers(counter: u32, y: i32, xp: u32) -> PlacedPack {
    PlacedPack {
        xp,
        ..placed(UnitKind::Striker, counter, 1_320, y)
    }
}

fn round_two(gold: u32, packs: &[PlacedPack]) -> MatchState {
    let mut state = duel(2, gold);
    give_packs(&mut state, packs);
    state
}

fn id(counter: u32) -> UnitId {
    UnitId::from_parts(AI, counter)
}

/// The first match ID from 1 whose first draw for round 2 has this
/// remainder by 2, so that a test says which of the two the AI picks.
fn match_with_first_pick(remainder: u64) -> u8 {
    (1..=40)
        .find(|&n| draws(n, 2, AI, 1)[0] % 2 == remainder)
        .expect("one of forty matches draws each of the two")
}

#[test]
fn r17_10_on_the_first_of_two_the_ai_buys_the_level() {
    let n = match_with_first_pick(0);
    // Gold 200: the level takes all of it, so G is 0 and neither a tech
    // nor a pack follows.
    let plan = random_plan(&round_two(200, &[strikers(1, 900, 1_440)]), n);
    assert_eq!(plan.levels, vec![id(1)]);
    assert!(plan.techs.is_empty());
    assert!(plan.packs.is_empty());
}

/// AC145, "levelled": a Summoner (tier 3, cost 300) levels like any pack.
/// Its threshold is 720 x 3 = 2,160 (R17.10).
#[test]
fn r17_10_the_ai_levels_a_summoner() {
    let n = match_with_first_pick(0);
    let summoner = |xp| PlacedPack {
        xp,
        ..placed(UnitKind::Summoner, 1, 1_320, 900)
    };
    let plan = random_plan(&round_two(300, &[summoner(2_160)]), n);
    assert_eq!(plan.levels, vec![id(1)]);
    assert!(plan.techs.is_empty() && plan.packs.is_empty());
    // One experience short it cannot, and the 300 gold go elsewhere.
    let plan = random_plan(&round_two(300, &[summoner(2_159)]), n);
    assert!(plan.levels.is_empty());
}

#[test]
fn r17_10_on_the_second_of_two_the_ai_does_not_buy_it() {
    let n = match_with_first_pick(1);
    let plan = random_plan(&round_two(200, &[strikers(1, 900, 1_440)]), n);
    assert!(plan.levels.is_empty());
    // The 200 gold then go to R8.32 and R8.33: something is bought.
    assert!(!plan.techs.is_empty() || !plan.packs.is_empty());
}

#[test]
fn r17_10_a_pack_that_cannot_level_draws_no_value() {
    // One experience short: the plan is the one of a pack with none, value
    // for value, in every match.
    for n in 1..=10 {
        let short = random_plan(&round_two(600, &[strikers(1, 900, 1_439)]), n);
        let none = random_plan(&round_two(600, &[strikers(1, 900, 0)]), n);
        assert!(short.levels.is_empty());
        assert_eq!(short, none, "match {n}");
    }
}

#[test]
fn r17_10_a_pack_whose_cost_is_more_than_the_gold_draws_no_value() {
    // The Strikers can level, but their cost is 200 and the AI holds 199.
    for n in 1..=10 {
        let dear = random_plan(&round_two(199, &[strikers(1, 900, 5_000)]), n);
        let none = random_plan(&round_two(199, &[strikers(1, 900, 0)]), n);
        assert!(dear.levels.is_empty());
        assert_eq!(dear, none, "match {n}");
    }
}

#[test]
fn r17_10_the_gold_left_after_the_levels_is_the_g_of_r8_32() {
    // Gold 700. With the level bought G is 500 and the budget 166, so no
    // tech (200) is bought; without it G is 700, the budget 233, and the
    // first attempt buys a tech for the only kind, as nothing is owned.
    let levelled = random_plan(
        &round_two(700, &[strikers(1, 900, 1_440)]),
        match_with_first_pick(0),
    );
    assert_eq!(levelled.levels, vec![id(1)]);
    assert!(levelled.techs.is_empty());
    // The 500 left go to packs: at least one is bought.
    assert!(!levelled.packs.is_empty());

    let passed = random_plan(
        &round_two(700, &[strikers(1, 900, 1_440)]),
        match_with_first_pick(1),
    );
    assert!(passed.levels.is_empty());
    assert_eq!(passed.techs.len(), 1);
}

#[test]
fn r17_10_the_packs_are_taken_in_purchase_order_each_against_the_gold_left() {
    // Two Strikers packs that can both level, and gold for one level.
    let packs = [strikers(1, 900, 1_440), strikers(4, 1_000, 1_440)];
    for n in 1..=20 {
        let d = draws(n, 2, AI, 2);
        let plan = random_plan(&round_two(200, &packs), n);
        let expected = if d[0].is_multiple_of(2) {
            // The first is bought; the second then costs more than the
            // gold left and draws nothing.
            vec![id(1)]
        } else if d[1].is_multiple_of(2) {
            vec![id(4)]
        } else {
            Vec::new()
        };
        assert_eq!(plan.levels, expected, "match {n}");
    }
    // With gold for both, each has its own pick.
    for n in 1..=20 {
        let d = draws(n, 2, AI, 2);
        let plan = random_plan(&round_two(400, &packs), n);
        let expected: Vec<UnitId> = [(0, 1), (1, 4)]
            .into_iter()
            .filter(|&(draw, _)| d[draw].is_multiple_of(2))
            .map(|(_, counter)| id(counter))
            .collect();
        assert_eq!(plan.levels, expected, "match {n}");
    }
}

#[test]
fn r17_10_a_pack_is_levelled_at_most_once_in_a_round() {
    // Experience for two levels (1,440 + 5,760) and gold for both: "for
    // each of its placed packs" asks each pack once.
    let n = match_with_first_pick(0);
    let plan = random_plan(&round_two(400, &[strikers(1, 900, 7_200)]), n);
    assert_eq!(plan.levels, vec![id(1)]);
}

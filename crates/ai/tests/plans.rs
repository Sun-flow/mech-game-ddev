//! Whole plans over a match (SPECS.md section 8.12): at every level, in
//! every layout, every plan of a 15-round match passes R8.22 (AC101); packs
//! stand on whole numbers; no pack of Easy, Medium or Hard stands with its
//! longer side along the depth, but a pack sent to a flank (AC102); Easy's
//! plans do not depend on the opponent (AC104); the same inputs give the
//! same plan (R8.31); all of it holds in a match with cards (AC127); and
//! the Summoner is among what every level buys (AC145).

mod common;

use ai::{Opponent, plan_round};
use common::match_id;
use protocol::hash::{card_offer_seed, wild_drop_seed};
use protocol::message::AiLevel;
use sim::data::{is_fast, is_long_range, layout, pack};
use sim::rules::{
    MatchState, RoundPlan, apply_plan, begin_round, deal_offer, drops_given, new_match,
    player_for_plan, validate_plan,
};
use sim::{Card, Fx, LayoutId, Slot, UnitId, UnitKind, WallLayoutId};

const LEVELS: [AiLevel; 4] = [
    AiLevel::Random,
    AiLevel::Easy,
    AiLevel::Medium,
    AiLevel::Hard,
];

fn is_whole(value: Fx) -> bool {
    value.raw() % Fx::ONE.raw() == 0
}

/// R19.7: whether the pack of `planned` lies deep in the zone of `slot`:
/// the longer side of its box along the zone's shorter side. Every pack of
/// section 12.2 is wider than it is high but the Sniper, whose box is
/// square and lies neither way.
fn lies_deep(state: &MatchState, slot: Slot, planned: &sim::PlannedPack) -> bool {
    let kind = planned.kind().expect("a kind");
    let row = pack(kind);
    if row.width == row.height {
        return false;
    }
    let zone = layout(state.layout).seat(slot).expect("a seat").deploy_zone;
    let zone_is_longer_along_x = zone.max.x - zone.min.x > zone.max.y - zone.min.y;
    // Not rotated, the longer side lies along x.
    planned.rotated == zone_is_longer_along_x
}

/// The opponent the AI in `slot` reads in these matches: R19.5's for the
/// layout, with the slot beside it as its pair in a round robin.
fn opponent_of(state: &MatchState, slot: Slot) -> Opponent {
    Opponent::of_round(state, slot, Some(Slot(slot.0 ^ 1)))
}

/// What every plan must show, at its level.
fn assert_placed_as_the_level_says(
    state: &MatchState,
    slot: Slot,
    level: AiLevel,
    opponent: &Opponent,
    plan: &RoundPlan,
) {
    let dropped = plan.drops.iter().map(|drop| &drop.pack);
    let placed: Vec<&sim::PlannedPack> = plan.packs.iter().chain(dropped).collect();
    for planned in &placed {
        assert!(is_whole(planned.centre.x), "{planned:?}");
        assert!(is_whole(planned.centre.y), "{planned:?}");
        assert_eq!(planned.first_unit_id.owner(), slot, "{planned:?}");
    }
    let deep: Vec<UnitKind> = placed
        .iter()
        .filter(|planned| lies_deep(state, slot, planned))
        .filter_map(|planned| planned.kind())
        .collect();
    match level {
        // R8.34: the random builder's pack is not rotated.
        AiLevel::Random => assert!(placed.iter().all(|planned| !planned.rotated)),
        // R19.12: Easy's pack is wide; "Easy never flanks".
        AiLevel::Easy => assert!(deep.is_empty(), "{plan:?}"),
        // R19.15: at most one pack a round is sent to a flank, of a fast
        // kind, and only against an opponent with a long-range pack whose
        // position is read.
        AiLevel::Medium | AiLevel::Hard => {
            assert!(deep.len() <= 1, "{plan:?}");
            assert!(deep.iter().all(|&kind| is_fast(kind)), "{plan:?}");
            let may_be_exposed = opponent
                .packs
                .iter()
                .any(|seen| seen.across.is_some() && is_long_range(seen.kind));
            assert!(deep.is_empty() || may_be_exposed, "{plan:?}");
        }
    }
}

/// Plays `rounds` build phases of a match in which every seat is an AI at
/// the level `level_of` gives its slot, applying every plan. Returns every
/// plan, by round and then by slot, with the state it was made for.
fn play(
    id: u8,
    layout: LayoutId,
    walls: WallLayoutId,
    rounds: u32,
    level_of: impl Fn(Slot) -> AiLevel,
) -> Vec<(MatchState, Vec<RoundPlan>)> {
    play_dealing(id, layout, walls, rounds, level_of, |_| ())
}

/// [`play`] with cards: every round from round 2 on has its offer (R20.4),
/// seeded as if each round before had the seed 0.
fn play_with_cards(
    id: u8,
    layout: LayoutId,
    walls: WallLayoutId,
    level_of: impl Fn(Slot) -> AiLevel,
) -> Vec<(MatchState, Vec<RoundPlan>)> {
    play_dealing(id, layout, walls, 15, level_of, |state| {
        let round = state.round;
        deal_offer(state, card_offer_seed(&match_id(id), round, 0), |slot| {
            wild_drop_seed(&match_id(id), round, 0, slot.0)
        });
        assert_eq!(state.offer.is_some(), round > 1);
    })
}

/// [`play`], with `deal` called at the start of every build phase.
fn play_dealing(
    id: u8,
    layout: LayoutId,
    walls: WallLayoutId,
    rounds: u32,
    level_of: impl Fn(Slot) -> AiLevel,
    deal: impl Fn(&mut MatchState),
) -> Vec<(MatchState, Vec<RoundPlan>)> {
    let mut state = new_match(layout, walls);
    let mut all_plans = Vec::new();
    for round in 1..=rounds {
        begin_round(&mut state);
        deal(&mut state);
        assert_eq!(state.round, round);
        let plans: Vec<RoundPlan> = state
            .players
            .iter()
            .map(|player| plan_checked(&state, id, player.slot, level_of(player.slot)))
            .collect();
        let before = state.clone();
        for (player, plan) in before.players.iter().zip(&plans) {
            apply_plan(&mut state, player.slot, plan).expect("the plan applies");
        }
        all_plans.push((before, plans));
    }
    all_plans
}

/// The plan of the AI in `slot` at `level` for the round `state` is in,
/// checked against R8.22, its level's placement and a second call with the
/// same inputs.
fn plan_checked(state: &MatchState, id: u8, slot: Slot, level: AiLevel) -> RoundPlan {
    let opponent = opponent_of(state, slot);
    let plan = plan_round(state, &match_id(id), slot, level, &opponent);
    let again = plan_round(state, &match_id(id), slot, level, &opponent);
    assert_eq!(plan, again, "round {} slot {}", state.round, slot.0);
    if let Err(error) = validate_plan(state, slot, &plan) {
        panic!(
            "{level:?}, round {} slot {}: {error:?}\n{plan:?}",
            state.round, slot.0
        );
    }
    assert_placed_as_the_level_says(state, slot, level, &opponent, &plan);
    assert_every_drop_is_kept(state, slot, &plan);
    if matches!(level, AiLevel::Random | AiLevel::Easy) {
        // R19.6, AC104: "Easy reads nothing of its opponent".
        let blind = plan_round(state, &match_id(id), slot, level, &Opponent::nothing());
        assert_eq!(plan, blind, "round {} slot {}", state.round, slot.0);
    }
    plan
}

/// R20.33: "Every drop stays in the plan, because one left out would count
/// as sold."
fn assert_every_drop_is_kept(state: &MatchState, slot: Slot, plan: &RoundPlan) {
    let player = player_for_plan(state, slot, plan).expect("a valid card");
    let given = drops_given(state, &player, &plan.packs);
    assert_eq!(plan.drops.len(), given.len(), "{plan:?}");
}

/// The cards the AI at `level` took in `played`, `level_of` giving each
/// slot's level.
fn cards_taken(
    played: &[(MatchState, Vec<RoundPlan>)],
    level: AiLevel,
    level_of: impl Fn(Slot) -> AiLevel,
) -> Vec<Card> {
    let mut taken = Vec::new();
    for (state, plans) in played {
        let Some(offer) = &state.offer else {
            continue;
        };
        for (player, plan) in state.players.iter().zip(plans) {
            if level_of(player.slot) == level {
                taken.extend(offer.at(plan.card).map(|offered| offered.card));
            }
        }
    }
    taken
}

/// AC127: "At every level, in each layout, every plan of an AI in a
/// 15-round match with cards passes validation": [`plan_checked`] sees to
/// it. The levels but the random builder take cards in every match (R20.31).
#[test]
fn ac127_every_plan_of_15_rounds_with_cards_is_valid_in_every_layout() {
    let boards = [
        (LayoutId::Duel, 0),
        (LayoutId::Duel, 3),
        (LayoutId::Ffa4, 0),
        (LayoutId::Ffa4, 7),
        (LayoutId::Rr8, 0),
        (LayoutId::Rr8, 3),
        (LayoutId::Test8, 0),
    ];
    for (layout, walls) in boards {
        for level in LEVELS {
            let played = play_with_cards(8, layout, WallLayoutId(walls), |_| level);
            let taken = cards_taken(&played, level, |_| level);
            assert_eq!(
                taken.is_empty(),
                level == AiLevel::Random,
                "{layout:?} {walls} {level:?}: {taken:?}"
            );
        }
        for first in 0..LEVELS.len() {
            play_with_cards(9, layout, WallLayoutId(walls), levels_in_turn(first));
        }
    }
}

/// AC127 over many offers: with 60 duels, every card the AI may take
/// (R20.31) is taken by Easy, and none it may not.
#[test]
fn ac127_easy_takes_every_card_but_the_five_it_has_no_use_for() {
    let mut taken: Vec<Card> = (1..=60)
        .flat_map(|id| {
            let played = play_with_cards(id, LayoutId::Duel, WallLayoutId::NONE, |_| AiLevel::Easy);
            cards_taken(&played, AiLevel::Easy, |_| AiLevel::Easy)
        })
        .collect();
    taken.sort();
    taken.dedup();
    let no_use = [
        Card::Redeploy,
        Card::Recycler,
        Card::MobileCommand,
        Card::MobileBeacon,
        Card::CommandBeacon,
    ];
    let expected: Vec<Card> = (1..=72)
        .filter_map(Card::from_number)
        .filter(|card| !no_use.contains(card))
        .collect();
    assert_eq!(taken, expected);
}

fn packs_and_techs(played: &[(MatchState, Vec<RoundPlan>)]) -> (usize, usize) {
    let plans = played.iter().flat_map(|(_, plans)| plans);
    plans.fold((0, 0), |(packs, techs), plan| {
        (packs + plan.packs.len(), techs + plan.techs.len())
    })
}

/// The seats take the four levels in turn, from `first`.
fn levels_in_turn(first: usize) -> impl Fn(Slot) -> AiLevel {
    move |slot| LEVELS[(first + usize::from(slot.0)) % LEVELS.len()]
}

#[test]
fn ac101_every_plan_of_15_rounds_of_a_duel_is_valid_at_every_level() {
    for level in LEVELS {
        let first = play(1, LayoutId::Duel, WallLayoutId::NONE, 15, |_| level);
        let again = play(1, LayoutId::Duel, WallLayoutId::NONE, 15, |_| level);
        assert_eq!(first, again, "{level:?}");
        let (packs, techs) = packs_and_techs(&first);
        assert!(
            packs > 0 && techs > 0,
            "{level:?}: {packs} packs, {techs} techs"
        );
    }
    // The levels against each other, either one in slot 0.
    for first in 0..LEVELS.len() {
        play(
            2,
            LayoutId::Duel,
            WallLayoutId::NONE,
            15,
            levels_in_turn(first),
        );
    }
}

#[test]
fn ac101_every_plan_of_a_duel_with_each_wall_layout_is_valid() {
    // The duel's wall layouts are 1 to 5 (section 12.5).
    for walls in 1..=5 {
        for level in LEVELS {
            play(walls, LayoutId::Duel, WallLayoutId(walls), 15, |_| level);
        }
    }
}

#[test]
fn ac101_every_plan_of_15_rounds_of_a_free_for_all_is_valid_at_every_level() {
    // Without walls and with the two wall layouts of `ffa-4` (section
    // 16.1); zones longer along x and along y.
    for walls in [0, 7, 8] {
        for level in LEVELS {
            play(3, LayoutId::Ffa4, WallLayoutId(walls), 15, |_| level);
        }
        for first in 0..LEVELS.len() {
            play(
                4,
                LayoutId::Ffa4,
                WallLayoutId(walls),
                15,
                levels_in_turn(first),
            );
        }
    }
}

#[test]
fn ac101_every_plan_of_15_rounds_of_a_round_robin_is_valid_at_every_level() {
    for level in LEVELS {
        play(5, LayoutId::Rr8, WallLayoutId::NONE, 15, |_| level);
    }
    for first in 0..LEVELS.len() {
        play(6, LayoutId::Rr8, WallLayoutId(3), 15, levels_in_turn(first));
    }
}

#[test]
fn ac101_every_plan_of_eight_ais_in_test_8_is_valid_and_repeatable() {
    for level in LEVELS {
        let first = play(4, LayoutId::Test8, WallLayoutId::NONE, 15, |_| level);
        let again = play(4, LayoutId::Test8, WallLayoutId::NONE, 15, |_| level);
        assert_eq!(first, again, "{level:?}");
    }
}

/// What the plans of `played` do with the Summoner: the packs of it
/// bought and the techs bought for it.
fn summoner_purchases(played: &[(MatchState, Vec<RoundPlan>)], slot: Slot) -> (usize, usize) {
    let summoner = UnitKind::Summoner as u8;
    let plans = played.iter().map(|(_, plans)| &plans[usize::from(slot.0)]);
    plans.fold((0, 0), |(packs, techs), plan| {
        (
            packs + plan.packs.iter().filter(|p| p.kind == summoner).count(),
            techs + plan.techs.iter().filter(|t| t.kind == summoner).count(),
        )
    })
}

/// AC145: "every plan of an AI at each level in a 15-round match with the
/// Summoner allowed passes validation", and the Summoner is among what the
/// AI buys (UN40): no kind is banned in these matches, so all 16 are on
/// offer (R21.13), and `play` checks every plan against R8.22. The level
/// plays a random builder, whose armies are of every kind: Medium and Hard
/// buy a Summoner only against what the counter table gives it (section
/// 12.16: the Sentinel, the Ranger, the Dragoon, the Shield, the
/// Interceptor, the Echo and the Seeder), which a match against their own
/// level seldom fields.
#[test]
fn ac145_every_level_buys_the_summoner_in_15_rounds_and_its_plans_are_valid() {
    let mut techs = 0;
    for level in LEVELS {
        // Several matches: the random builder and Easy draw their kinds
        // (R8.33, R19.18), and Medium and Hard answer what they meet, so one
        // match can go without a Summoner. Easy buys one in matches 17, 21
        // and 47, and each other level in at least four of the five.
        let mut packs = 0;
        for id in [7, 9, 17, 21, 47] {
            let played = play(id, LayoutId::Duel, WallLayoutId::NONE, 15, |slot| {
                if slot == Slot(0) {
                    level
                } else {
                    AiLevel::Random
                }
            });
            let (of_it, for_it) = summoner_purchases(&played, Slot(0));
            packs += of_it;
            techs += for_it;
        }
        assert!(packs > 0, "{level:?} buys no Summoner");
    }
    // Its techs (section 12.3, 42 to 47) are bought too.
    assert!(techs > 0);
}

/// AC102: "No pack of Easy, Medium or Hard stands with its longer side
/// along the depth, but a pack sent to a flank." The check is made on
/// every plan above; here, that a flank does happen, so the exception is
/// used: Hard's round 1 buys Artillery alone (300 gold), which stands
/// exposed, and the other Hard sends Scouts to its flank in round 2.
#[test]
fn ac102_hard_against_hard_sends_a_pack_to_a_flank() {
    let played = play(1, LayoutId::Duel, WallLayoutId::NONE, 15, |_| AiLevel::Hard);
    let deep: usize = played
        .iter()
        .flat_map(|(state, plans)| {
            state.players.iter().zip(plans).map(|(player, plan)| {
                plan.packs
                    .iter()
                    .filter(|planned| lies_deep(state, player.slot, planned))
                    .count()
            })
        })
        .sum();
    assert!(deep > 0);
    // Round 2, each side: the other's Artillery is exposed.
    let (state, plans) = &played[1];
    for (player, plan) in state.players.iter().zip(plans) {
        let flanking: Vec<_> = plan
            .packs
            .iter()
            .filter(|planned| lies_deep(state, player.slot, planned))
            .filter_map(|planned| planned.kind())
            .collect();
        assert_eq!(flanking, [UnitKind::Scout], "slot {}", player.slot.0);
    }
}

/// AC104: "Easy never reads the opponent: its plans for a round are the
/// same whatever the opponent has placed."
#[test]
fn ac104_easys_plans_are_the_same_whatever_the_opponent_has_placed() {
    // Two matches with the same ID: Easy in slot 1 against Hard, and
    // against the random builder. Slot 0's boards differ from round 1 on;
    // Easy's plans are the same in every round.
    let against = |other: AiLevel| {
        let level_of = move |slot: Slot| {
            if slot == Slot(1) {
                AiLevel::Easy
            } else {
                other
            }
        };
        play(7, LayoutId::Duel, WallLayoutId::NONE, 15, level_of)
    };
    let hard = against(AiLevel::Hard);
    let random = against(AiLevel::Random);
    assert_ne!(hard[0].1[0], random[0].1[0], "slot 0 plays differently");
    for (round, (a, b)) in hard.iter().zip(&random).enumerate() {
        assert_eq!(a.1[1], b.1[1], "round {}", round + 1);
    }
}

#[test]
fn r8_31_the_seed_covers_the_match_id_the_round_and_the_slot() {
    // Round 1, 5,000 gold each: all 16 packs are affordable, so the first
    // pack of the random builder is kind d0 % 16 of each generator: 14
    // (Seeder) for match 1 slot 0, 3 (Scout) for match 1 slot 1, 12
    // (Interceptor) for match 3 slot 1.
    let first_kind = |id: u8, slot: u8| {
        let d = common::draws(id, 1, Slot(slot), 1);
        d[0] % 16
    };
    assert_eq!(
        (first_kind(1, 0), first_kind(1, 1), first_kind(3, 1)),
        (14, 3, 12)
    );
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    for player in &mut state.players {
        player.gold = 5_000;
    }
    let first_pack = |id: u8, slot: u8| {
        let plan = plan_round(
            &state,
            &match_id(id),
            Slot(slot),
            AiLevel::Random,
            &Opponent::nothing(),
        );
        plan.packs.first().map(|planned| planned.kind)
    };
    assert_eq!(first_pack(1, 0), Some(UnitKind::Seeder as u8));
    assert_eq!(first_pack(1, 1), Some(UnitKind::Scout as u8));
    assert_eq!(first_pack(3, 1), Some(UnitKind::Interceptor as u8));
}

#[test]
fn a_slot_without_a_player_gets_the_empty_plan() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    for level in LEVELS {
        let plan = plan_round(&state, &match_id(1), Slot(5), level, &Opponent::nothing());
        assert_eq!(plan, RoundPlan::default());
    }
}

#[test]
fn r8_22_the_first_unit_id_of_the_first_pack_is_the_next_free_counter() {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    begin_round(&mut state);
    for level in LEVELS {
        let plan = plan_round(&state, &match_id(1), Slot(0), level, &Opponent::nothing());
        assert_eq!(
            plan.packs.first().map(|p| p.first_unit_id),
            Some(UnitId::from_parts(Slot(0), 1)),
            "{level:?}"
        );
    }
}

//! Tests of the situations of section 13.11.

use super::{Situation, SituationFault, StartingOffer};
use crate::data::{Card, LayoutId, Tech, UnitKind, WallLayoutId, layout, techs_for, wall_layout};
use crate::num::{Slot, UnitId, Vec2};
use crate::rules::{
    HeldCard, MatchRules, MatchState, Offer, OfferedCard, RoundPlan, apply_plan, begin_round,
    new_match,
};
use crate::testing::point;

/// Every layout of section 12.5.
const LAYOUTS: [LayoutId; 4] = [
    LayoutId::Duel,
    LayoutId::Test8,
    LayoutId::Ffa4,
    LayoutId::Rr8,
];

fn duel(round: u32) -> Situation {
    Situation::new(LayoutId::Duel, &MatchRules::standard(), round)
}

fn start(situation: &Situation) -> Result<MatchState, SituationFault> {
    start_on(situation, LayoutId::Duel)
}

fn start_on(situation: &Situation, layout: LayoutId) -> Result<MatchState, SituationFault> {
    situation.start(layout, WallLayoutId::NONE, MatchRules::standard())
}

fn player(situation: &mut Situation, slot: u8) -> &mut super::SituationPlayer {
    situation
        .player_mut(Slot(slot))
        .expect("the layout has the seat")
}

/// The middle of the arena of a duel.
fn middle() -> Vec2 {
    let row = layout(LayoutId::Duel);
    Vec2 {
        x: row.arena_width.div_int(2),
        y: row.arena_height.div_int(2),
    }
}

/// "Everything has a default": the state is the one a match has in which
/// nobody bought anything.
#[test]
fn a_13_11_the_defaults_are_a_match_in_which_nothing_was_bought() {
    for layout in LAYOUTS {
        let mut played = new_match(layout, WallLayoutId::NONE);
        for round in 1..=7 {
            begin_round(&mut played);
            let situation = Situation::new(layout, &MatchRules::standard(), round);
            assert_eq!(start_on(&situation, layout), Ok(played.clone()));
        }
    }
}

#[test]
fn a_13_11_the_gold_of_any_round_is_counted_without_a_loop_and_saturates() {
    assert_eq!(duel(u32::MAX).players[0].gold, u32::MAX);
}

/// Everything `start` takes is what `of` reads back.
#[test]
fn a_13_11_a_state_written_down_starts_as_it_was() {
    let mut situation = duel(4);
    situation.banned = vec![UnitKind::Chaff];
    situation.offer = StartingOffer::Given(Offer {
        cards: vec![
            OfferedCard {
                card: Card::Elite,
                kind: Some(UnitKind::Sniper),
            },
            OfferedCard {
                card: Card::WildDrop,
                kind: None,
            },
        ],
        wild_kinds: vec![(Slot(0), UnitKind::Shield), (Slot(1), UnitKind::Dragoon)],
    });
    let first = player(&mut situation, 0);
    first.gold = 1_000_000;
    first.lp = 5;
    first.bulk_count = 2;
    first.spent.units = 700;
    first.gold_from_cards = 50;
    first.place(UnitKind::Sniper, 3, middle());
    first.own(UnitKind::Sniper, techs_for(UnitKind::Sniper)[0]);
    first.hold(Card::FieldResearch, None, None);
    first.packs[0].rotated = true;
    first.packs[0].xp = 40;
    let state = start(&situation).expect("a battle can hold it");
    assert_eq!(state.players[0].gold, 1_000_000);
    assert_eq!(state.players[0].packs, situation.players[0].packs);
    assert_eq!(Situation::of(&state), situation);
}

#[test]
fn a_13_11_a_player_who_is_out_is_out() {
    let mut situation = Situation::new(LayoutId::Ffa4, &MatchRules::standard(), 3);
    situation.offer = StartingOffer::None;
    player(&mut situation, 2).out = Some(2);
    let state = start_on(&situation, LayoutId::Ffa4).expect("three are left");
    let out: Vec<bool> = state.players.iter().map(|player| player.out).collect();
    assert_eq!(out, [false, false, true, false]);
    assert_eq!(Situation::of(&state), situation);
}

#[test]
fn a_13_11_the_bans_are_kept_in_order_and_once() {
    let mut situation = duel(1);
    situation.banned = vec![UnitKind::Sniper, UnitKind::Chaff, UnitKind::Sniper];
    let mut expected = vec![UnitKind::Sniper, UnitKind::Chaff];
    expected.sort_by_key(|&kind| kind as u8);
    assert_eq!(start(&situation).map(|state| state.banned), Ok(expected));
}

/// "What a player does from there on is checked by the normal rules": the
/// next round follows as from a match that was played, and a plan's packs
/// take the counters after the last.
#[test]
fn a_13_11_the_match_goes_on_by_the_normal_rules() {
    let mut situation = duel(3);
    situation.offer = StartingOffer::None;
    let size = crate::data::pack(UnitKind::Shield).size;
    let placed = player(&mut situation, 0).place(UnitKind::Shield, 1, middle());
    assert_eq!(placed, UnitId::from_parts(Slot(0), 1));
    let mut state = start(&situation).expect("a battle can hold it");
    assert_eq!(state.players[0].next_unit_counter, 1 + size);
    let kept = state.players[0].gold;
    for slot in [Slot(0), Slot(1)] {
        apply_plan(&mut state, slot, &RoundPlan::default()).expect("an empty plan is valid");
    }
    begin_round(&mut state);
    assert_eq!(state.round, 4);
    assert_eq!(state.players[0].gold, kept + 800);
}

/// One thing wrong at a time, and the field each refusal names.
#[test]
fn a_13_11_only_what_no_battle_could_hold_is_refused() {
    type Change = fn(&mut Situation);
    let one_card = |card, kind| {
        StartingOffer::Given(Offer {
            cards: vec![OfferedCard { card, kind }],
            wild_kinds: Vec::new(),
        })
    };
    let changes: [(SituationFault, Change); 14] = [
        (SituationFault::Round, |s| s.round = 0),
        (SituationFault::Players, |s| {
            s.players.pop();
        }),
        (SituationFault::Players, |s| s.players.reverse()),
        (SituationFault::Players, |s| s.players[1].out = Some(1)),
        (SituationFault::Points(Slot(1)), |s| s.players[1].points = 1),
        (SituationFault::Pairs, |s| s.unpaired = Some(Slot(0))),
        (SituationFault::Pack(Slot(0)), |s| {
            s.players[0].place(UnitKind::Shield, 0, middle());
        }),
        (SituationFault::Pack(Slot(0)), |s| {
            s.players[0].place(UnitKind::Shield, 1, point(0, 0));
        }),
        (SituationFault::UnitCounter(Slot(0)), |s| {
            s.players[0].place(UnitKind::Shield, 1, middle());
            s.players[0].next_unit_counter = 1;
        }),
        (SituationFault::UnitCounter(Slot(0)), |s| {
            s.players[0].next_unit_counter = u32::MAX;
        }),
        (SituationFault::UnitCounter(Slot(0)), |s| {
            s.players[0].place(UnitKind::Shield, 1, middle());
            s.players[0].packs[0].first_unit_id = UnitId::from_parts(Slot(1), 1);
        }),
        (SituationFault::Tech(Slot(0)), |s| {
            s.players[0].own(UnitKind::Chaff, Tech::ArmourBoost);
        }),
        (SituationFault::Card(Slot(1)), |s| {
            s.players[1].hold(Card::Elite, None, None);
        }),
        (SituationFault::Card(Slot(1)), |s| {
            s.players[1].hold(Card::FieldResearch, Some(UnitKind::Chaff), None);
        }),
    ];
    for (index, (fault, change)) in changes.into_iter().enumerate() {
        let mut situation = duel(2);
        change(&mut situation);
        assert_eq!(start(&situation), Err(fault), "change {index}");
    }
    for offer in [
        one_card(Card::Elite, None),
        one_card(Card::WildDrop, None),
        one_card(Card::FieldResearch, Some(UnitKind::Chaff)),
        one_card(Card::MassProduced, Some(UnitKind::Chaff)),
    ] {
        let mut situation = duel(2);
        situation.offer = offer;
        assert_eq!(start(&situation), Err(SituationFault::Offer));
    }
    let named = SituationFault::Pack(Slot(1)).to_string();
    assert_eq!(named, "the situation's packs of player 1");
}

/// "Unit counters ... given twice."
#[test]
fn a_13_11_two_packs_cannot_share_a_unit() {
    let mut situation = duel(2);
    let player = player(&mut situation, 0);
    player.place(UnitKind::Shield, 1, middle());
    player.place(UnitKind::Shield, 1, middle());
    assert!(start(&situation).is_ok(), "two packs may stand on one spot");
    situation.players[0].packs[1].first_unit_id = UnitId::from_parts(Slot(0), 2);
    let fault = SituationFault::UnitCounter(Slot(0));
    assert_eq!(start(&situation), Err(fault));
}

#[test]
fn a_13_11_a_pack_in_a_wall_is_refused_only_with_the_wall() {
    let walls = layout(LayoutId::Duel).walls_allowed[0];
    let centre = wall_layout(walls).expect("it is a wall layout").walls[0].centre;
    let mut situation = duel(2);
    player(&mut situation, 0).place(UnitKind::Artillery, 1, centre);
    let rules = MatchRules::standard();
    let start = |walls| situation.start(LayoutId::Duel, walls, rules).map(|_| ());
    assert_eq!(start(WallLayoutId::NONE), Ok(()));
    assert_eq!(start(walls), Err(SituationFault::Pack(Slot(0))));
}

/// R16.4: recent opponents, in a round robin only.
#[test]
fn a_13_11_the_pairs_of_a_round_robin_are_three_rounds_of_its_players() {
    let check = |fought: Vec<Vec<(Slot, Slot)>>, unpaired| {
        let mut situation = Situation::new(LayoutId::Rr8, &MatchRules::standard(), 5);
        situation.fought = fought;
        situation.unpaired = unpaired;
        start_on(&situation, LayoutId::Rr8).map(|_| ())
    };
    let round = vec![(Slot(0), Slot(7)), (Slot(2), Slot(5))];
    assert_eq!(check(vec![round.clone(); 3], Some(Slot(3))), Ok(()));
    let refused = Err(SituationFault::Pairs);
    assert_eq!(check(vec![round; 4], None), refused);
    assert_eq!(check(vec![vec![(Slot(0), Slot(8))]], None), refused);
    assert_eq!(check(vec![vec![(Slot(1), Slot(1))]], None), refused);
    assert_eq!(check(Vec::new(), Some(Slot(8))), refused);
}

/// A tech Cross-Training opened to a kind is one its holder can own.
#[test]
fn a_13_11_cross_training_opens_its_tech() {
    let mut situation = duel(4);
    let holder = player(&mut situation, 0);
    holder.own(UnitKind::Chaff, Tech::ArmourBoost);
    holder.cards.push(HeldCard {
        card: Card::CrossTraining,
        kind: Some(UnitKind::Chaff),
        tech: Some(Tech::ArmourBoost),
        round: 3,
        used: false,
    });
    assert!(start(&situation).is_ok());
}

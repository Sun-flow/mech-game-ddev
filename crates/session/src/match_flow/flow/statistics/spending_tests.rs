//! Tests of the spending of sections 10.7 and 10.8 (R18.12, R18.13): the
//! gold spent on pack levels, and "Spent this round" as the difference of
//! two rounds' entries, in the first round, for a round that is replayed
//! and for a player who is out.

use sim::data::pack;
use sim::rules::{MatchState, OwnedTech, PlacedPack, new_match};
use sim::{LayoutId, Slot, UnitId, UnitKind, Vec2, WallLayoutId};

use super::{at_battle_start, level_gold, round_spending};
use crate::match_flow::flow::fight::put_round;
use crate::view::{RoundSpending, RoundStatistics};

/// A duel's match state before any plan.
fn duel() -> MatchState {
    new_match(LayoutId::Duel, WallLayoutId::NONE)
}

/// The player in `slot` places a pack of `kind` at `level`, as applying a
/// plan leaves it.
fn place(state: &mut MatchState, slot: usize, kind: UnitKind, level: u32) {
    let player = &mut state.players[slot];
    let counter = player.next_unit_counter;
    player.next_unit_counter += pack(kind).size;
    player.packs.push(PlacedPack {
        kind,
        centre: Vec2::default(),
        rotated: false,
        first_unit_id: UnitId::from_parts(player.slot, counter),
        round: 1,
        level,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    });
}

/// The player in `slot` owns one more tech for `kind`.
fn own(state: &mut MatchState, slot: usize, kind: UnitKind) {
    let owned = &mut state.players[slot].techs;
    let tech = sim::data::techs_for(kind)[owned.len() % 2];
    owned.push(OwnedTech { kind, tech });
}

fn spent(slot: u8, units: u32, techs: u32, levels: u32) -> RoundSpending {
    RoundSpending {
        slot: Slot(slot),
        units,
        techs,
        levels,
    }
}

/// The statistics as a match keeps them: one entry per round, a replayed
/// round's entry put in the place of its first.
fn begin_battle(statistics: &mut Vec<RoundStatistics>, state: &MatchState, round: u32) {
    put_round(
        statistics,
        |entry| entry.round,
        at_battle_start(state, round),
    );
}

/// R17.10 with section 10.8: "the cost of every pack level": a pack is
/// placed at level 1, and each level above that cost the pack's cost.
#[test]
fn r18_12_the_gold_spent_on_levels_is_each_packs_cost_for_each_level_above_the_first() {
    let mut state = duel();
    assert_eq!(level_gold(&state.players[0]), 0);
    // A Chaff pack costs 100, Strikers 200, Artillery 300 (section 12.2).
    place(&mut state, 0, UnitKind::Chaff, 1);
    assert_eq!(level_gold(&state.players[0]), 0);
    place(&mut state, 0, UnitKind::Striker, 2);
    assert_eq!(level_gold(&state.players[0]), 200);
    place(&mut state, 0, UnitKind::Artillery, 4);
    assert_eq!(level_gold(&state.players[0]), 200 + 3 * 300);
    state.players[0].packs[0].level = 3;
    assert_eq!(level_gold(&state.players[0]), 2 * 100 + 200 + 3 * 300);
    assert_eq!(level_gold(&state.players[1]), 0);
}

/// R18.13: "the costs of that player's plan of the round": all of the
/// round's entry in round 1, and after that what it holds more than the
/// entry of the round before.
#[test]
fn r18_13_the_round_s_spending_is_what_the_round_added() {
    let mut state = duel();
    let mut statistics = Vec::new();
    assert_eq!(round_spending(&state, &statistics), []);

    // Round 1: Kestrel places Strikers (200); Halcyon Chaff (100) and a
    // tech for them (200).
    place(&mut state, 0, UnitKind::Striker, 1);
    place(&mut state, 1, UnitKind::Chaff, 1);
    own(&mut state, 1, UnitKind::Chaff);
    begin_battle(&mut statistics, &state, 1);
    assert_eq!(
        round_spending(&state, &statistics),
        [spent(0, 200, 0, 0), spent(1, 100, 200, 0)]
    );

    // Round 2: Kestrel buys nothing; Halcyon a second tech for the Chaff
    // (400) and a level for them (100).
    own(&mut state, 1, UnitKind::Chaff);
    state.players[1].packs[0].level = 2;
    begin_battle(&mut statistics, &state, 2);
    assert_eq!(
        round_spending(&state, &statistics),
        [spent(0, 0, 0, 0), spent(1, 0, 400, 100)]
    );
}

/// R18.13 with R7.12: a round's plans are applied once, and a round that
/// is replayed after "not verified" keeps one entry in the statistics, so
/// its second attempt shows the same spending as its first, in round 1 and
/// in a later round.
#[test]
fn r18_13_a_replayed_round_shows_the_same_spending() {
    let mut state = duel();
    let mut statistics = Vec::new();
    place(&mut state, 0, UnitKind::Striker, 1);
    for _attempt in 0..2 {
        begin_battle(&mut statistics, &state, 1);
        assert_eq!(statistics.len(), 1);
        assert_eq!(
            round_spending(&state, &statistics),
            [spent(0, 200, 0, 0), spent(1, 0, 0, 0)]
        );
    }
    place(&mut state, 1, UnitKind::Artillery, 1);
    own(&mut state, 0, UnitKind::Striker);
    for _attempt in 0..2 {
        begin_battle(&mut statistics, &state, 2);
        assert_eq!(statistics.len(), 2);
        assert_eq!(
            round_spending(&state, &statistics),
            [spent(0, 0, 200, 0), spent(1, 300, 0, 0)]
        );
    }
}

/// Section 10.7 (P59.2): "A player who was out when the battle started made
/// no plan and has no such line"; the others keep theirs.
#[test]
fn p59_2_a_player_who_is_out_has_no_spending() {
    let mut state = duel();
    let mut statistics = Vec::new();
    place(&mut state, 0, UnitKind::Striker, 1);
    place(&mut state, 1, UnitKind::Chaff, 1);
    begin_battle(&mut statistics, &state, 1);
    state.players[1].out = true;
    place(&mut state, 0, UnitKind::Sniper, 1);
    begin_battle(&mut statistics, &state, 2);
    assert_eq!(round_spending(&state, &statistics), [spent(0, 100, 0, 0)]);
}

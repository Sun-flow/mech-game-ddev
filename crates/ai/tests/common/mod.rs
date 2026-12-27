//! Shared values for the tests of the AI's levels (SPECS.md section 8.12).
//!
//! Every test plays a duel without walls (section 12.5) in which the AI is
//! player 1: its deploy zone runs from x 1,000 to 2,000 and from y 0 to
//! 3,500, so R8.34's random x is 1,500 + (`next value % 101`) - 50.
//!
//! Expected plans are worked out by hand from the generator's values: a test
//! takes those values from `sim`'s generator seeded with `protocol`'s AI
//! seed (R8.31), checks the remainders its comments use, then compares the
//! plan with the one the comments work out.

#![allow(
    dead_code,
    reason = "each test file uses a different part of these helpers"
)]

use ai::{Opponent, plan_round};
use protocol::hash::{MatchId, ai_seed};
use protocol::message::AiLevel;
use sim::rules::{MatchState, PlacedPack, PlannedPack, RoundPlan, new_match, validate_plan};
use sim::{Fx, LayoutId, OwnedTech, Rng, Slot, Tech, UnitId, UnitKind, Vec2, WallLayoutId};

/// The AI's slot in every duel of these tests.
pub const AI: Slot = Slot(1);

/// The match ID whose 16 bytes are all `n`.
pub fn match_id(n: u8) -> MatchId {
    MatchId([n; 16])
}

/// The first `count` values of the AI's generator (R8.31) for the match
/// `match_id(id)`, `round` and `slot`.
pub fn draws(id: u8, round: u32, slot: Slot, count: usize) -> Vec<u64> {
    let mut rng = Rng::from_seed(ai_seed(&match_id(id), round, slot.0));
    (0..count).map(|_| rng.next_u64()).collect()
}

/// A duel without walls in the build phase of `round`, in which the AI
/// holds `gold` and nothing else.
pub fn duel(round: u32, gold: u32) -> MatchState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = round;
    for player in &mut state.players {
        if player.slot == AI {
            player.gold = gold;
        }
    }
    state
}

/// Gives the AI the packs `placed` from earlier rounds and moves its unit
/// counter past them.
pub fn give_packs(state: &mut MatchState, placed: &[PlacedPack]) {
    let player = state.player_mut(AI).expect("the AI has a seat");
    for pack in placed {
        let size = sim::data::pack(pack.kind).size;
        player.next_unit_counter = player
            .next_unit_counter
            .max(pack.first_unit_id.counter() + size);
        player.packs.push(*pack);
    }
}

/// Gives the AI the techs `owned`.
pub fn give_techs(state: &mut MatchState, owned: &[(UnitKind, Tech)]) {
    let player = state.player_mut(AI).expect("the AI has a seat");
    player
        .techs
        .extend(owned.iter().map(|&(kind, tech)| OwnedTech { kind, tech }));
}

pub fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// A pack of the player in `slot` from round 1, not rotated, at (`x`,
/// `y`), whose first unit has `counter`.
pub fn placed_by(slot: Slot, kind: UnitKind, counter: u32, x: i32, y: i32) -> PlacedPack {
    PlacedPack {
        kind,
        centre: point(x, y),
        rotated: false,
        first_unit_id: UnitId::from_parts(slot, counter),
        round: 1,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    }
}

/// A pack of the AI from round 1, not rotated, at (`x`, `y`), whose first
/// unit has `counter`.
pub fn placed(kind: UnitKind, counter: u32, x: i32, y: i32) -> PlacedPack {
    placed_by(AI, kind, counter, x, y)
}

/// A pack of the AI's plan, not rotated, at (`x`, `y`), whose first unit
/// has `counter`.
pub fn planned(kind: UnitKind, counter: u32, x: i32, y: i32) -> PlannedPack {
    PlannedPack {
        kind: kind as u8,
        centre: point(x, y),
        rotated: false,
        first_unit_id: UnitId::from_parts(AI, counter),
    }
}

/// A tech of the AI's plan.
pub fn tech(kind: UnitKind, tech: Tech) -> sim::PlannedTech {
    sim::PlannedTech {
        kind: kind as u8,
        tech: tech as u8,
    }
}

/// The AI's plan for `state` in the match `match_id(id)` at `level`, reading
/// `opponent`, checked against R8.22 before it is returned.
pub fn ai_plan(state: &MatchState, id: u8, level: AiLevel, opponent: &Opponent) -> RoundPlan {
    let plan = plan_round(state, &match_id(id), AI, level, opponent);
    if let Err(error) = validate_plan(state, AI, &plan) {
        panic!("the AI's plan is not valid: {error:?}\n{plan:?}");
    }
    plan
}

/// The AI's plan at `level`, reading the opponent R19.5 gives it in a duel:
/// the player in slot 0, as the match state holds them.
pub fn plan_at(state: &MatchState, id: u8, level: AiLevel) -> RoundPlan {
    ai_plan(state, id, level, &Opponent::of_round(state, AI, None))
}

/// The AI's plan by the random builder.
pub fn random_plan(state: &MatchState, id: u8) -> RoundPlan {
    ai_plan(state, id, AiLevel::Random, &Opponent::nothing())
}

/// The AI's plan at Easy.
pub fn easy_plan(state: &MatchState, id: u8) -> RoundPlan {
    ai_plan(state, id, AiLevel::Easy, &Opponent::nothing())
}

/// The other player of the duel, whom the AI reads (R19.5).
pub const OTHER: Slot = Slot(0);

/// Gives the other player the packs `placed` from earlier rounds.
pub fn give_other_packs(state: &mut MatchState, placed: &[PlacedPack]) {
    let player = state
        .player_mut(OTHER)
        .expect("the other player has a seat");
    player.packs.extend_from_slice(placed);
}

/// A pack of the AI's plan lying wide in the duel's zone, which is longer
/// along y: rotated, unless its box is square (R19.7).
pub fn planned_wide(kind: UnitKind, counter: u32, x: i32, y: i32) -> PlannedPack {
    let row = sim::data::pack(kind);
    PlannedPack {
        rotated: row.width != row.height,
        ..planned(kind, counter, x, y)
    }
}

/// Bans every kind but `allowed`.
pub fn ban_all_but(state: &mut MatchState, allowed: &[UnitKind]) {
    state.banned = UnitKind::ALL
        .into_iter()
        .filter(|kind| !allowed.contains(kind))
        .collect();
}

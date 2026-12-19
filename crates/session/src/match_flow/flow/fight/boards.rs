//! The boards a round is fought on, one battle each (SPECS.md rules R8.14
//! and R16.6 to R16.8, sections 16.3, 16.5 and 16.9).
//!
//! Every round is fought on boards, whatever the mode. A duel and a
//! free-for-all have the one battle of every player, which is board 0
//! (section 16.5). A round robin has one board per pair of the round, each
//! a battle of its own with its own seed; "session steps every board once
//! per tick, in board order", the round is over when every board is, and it
//! is settled for all of them at once.
//!
//! What differs between the modes is which boards a round has and who
//! fights on each; `fight.rs` runs and settles them the same way. The rules
//! of a round robin's board (how its battle is created, what its result is)
//! are in `round_robin.rs`.

use protocol::StateDigest;
use protocol::event::{LpChange, PairingBoard};
use protocol::hash::round_digest;
use sim::rules::round_result;
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleEvent, BattleState, RoundResult, Slot, UnitId, Vec2};

use super::super::round_robin::{board_result, counted_units};
use crate::match_flow::fault::corrupt_if_due;
use crate::view::DamageRow;

/// One board: one battle of a round (R8.14, R16.6).
#[derive(Debug)]
pub(in crate::match_flow::flow) struct Board {
    /// The board's number: in a round robin 1, 2, ... in the order of the
    /// round's pairs (R16.4); in every other mode 0 (section 16.5).
    pub(in crate::match_flow::flow) number: u8,
    /// In a round robin, who fights on the board (R16.4, R16.5). `None` for
    /// the one battle of every other mode, which every player of the match
    /// fights in.
    pub(in crate::match_flow::flow) pair: Option<PairingBoard>,
    /// The seed of its battle (R7.9, R16.6).
    pub(in crate::match_flow::flow) seed: u64,
    /// The battle state after the latest tick; once the board is over, its
    /// final state: "a board that ends first stays on screen in its final
    /// state" (R16.7).
    pub(in crate::match_flow::flow) battle: BattleState,
    /// The working memory of its ticks.
    frame: TickFrame,
    /// Section 6.8: where each unit stood one tick before `battle`; empty
    /// once the board is over and another board's tick has passed.
    pub(in crate::match_flow::flow) previous: Vec<(UnitId, Vec2)>,
    /// What the board's battle ended with, once it is over on this client.
    pub(in crate::match_flow::flow) end: Option<BoardEnd>,
}

/// A board whose battle is over (R8.15).
#[derive(Debug)]
pub(in crate::match_flow::flow) struct BoardEnd {
    /// The board's result (R8.16): in a round robin "that of R8.16 between
    /// its two players", with nothing for a copy to lose (R16.5, R16.8); in
    /// a free-for-all without LP losses (R16.3).
    pub(in crate::match_flow::flow) result: RoundResult,
    /// "Damage this round" for this board (UI10, section 16.8), from this
    /// client's own final state.
    pub(in crate::match_flow::flow) damage: Vec<DamageRow>,
    /// This client's final digest of the board.
    pub(in crate::match_flow::flow) digest: StateDigest,
}

impl Board {
    /// A board whose battle was just created, before its first tick.
    pub(super) fn new(
        number: u8,
        pair: Option<PairingBoard>,
        seed: u64,
        battle: BattleState,
    ) -> Board {
        Board {
            number,
            pair,
            seed,
            battle,
            frame: TickFrame::default(),
            previous: Vec::new(),
            end: None,
        }
    }

    /// Whether the player in `slot` fights on this board as themselves:
    /// one of a pair's two real players, not the player a copy is made of
    /// (R16.5); on the one battle of every other mode, every player.
    pub(in crate::match_flow::flow) fn is_fought_by(&self, slot: Slot) -> bool {
        self.pair
            .is_none_or(|pair| pair.seat0 == slot || (pair.seat1 == slot && !pair.copy))
    }

    /// Runs one tick of the board's battle; `true` when the battle is over
    /// (R8.15). Where each unit stood before the tick is kept (section
    /// 6.8), and the tick's events are in [`Board::events`].
    ///
    /// `corrupt_tick` is the fault injection of section 13.7: "when the
    /// state's tick count becomes TICK, before that tick's digest is
    /// taken".
    pub(super) fn step(&mut self, corrupt_tick: Option<u32>) -> bool {
        self.previous
            .extend(self.battle.units.iter().map(|unit| (unit.id, unit.pos)));
        let over = step(&mut self.battle, &mut self.frame) == BattleStatus::Over;
        if let Some(corrupt_tick) = corrupt_tick {
            corrupt_if_due(&mut self.battle, corrupt_tick);
        }
        over
    }

    /// The presentation events of the latest tick (R6.6).
    pub(super) fn events(&self) -> &[BattleEvent] {
        &self.frame.events
    }

    /// R8.16: the result of the board's battle, which is over. On a round
    /// robin's board it is "that of R8.16 between its two players", a copy
    /// losing nothing (R16.5, R16.8). `scores_points` says the match is
    /// played for points: then "R8.16's LP losses ... do not apply"
    /// (R16.3).
    pub(super) fn result(&self, scores_points: bool) -> RoundResult {
        let mut result = match &self.pair {
            Some(pair) => board_result(pair, &self.battle),
            None => round_result(&self.battle),
        };
        if scores_points {
            result.lp_losses.clear();
        }
        result
    }

    /// The life points a board's `round_result` lists, from those of every
    /// player: "a board's `round_result` lists the life points of its own
    /// players, a copy left out" (section 16.9); the one battle of every
    /// other mode lists every player's.
    pub(super) fn lp_of(&self, lp: &[LpChange]) -> Vec<LpChange> {
        lp.iter()
            .filter(|change| self.is_fought_by(change.player))
            .copied()
            .collect()
    }
}

/// Whether every board of a round is over: "the Battle state ends on a
/// client when every board's battle is over" (R16.7).
pub(super) fn all_over(boards: &[Board]) -> bool {
    boards.iter().all(|board| board.end.is_some())
}

/// How many ticks the board that ran longest has run (R16.7); for the one
/// battle of a duel or a free-for-all, its tick.
pub(super) fn ticks(boards: &[Board]) -> u32 {
    boards
        .iter()
        .map(|board| board.battle.tick)
        .max()
        .unwrap_or(0)
}

/// The digest the match file holds for an attempt whose boards are over
/// (sections 13.3 and 16.9): the final digest of the one battle of a duel
/// or a free-for-all; in a round robin that of every board's final digest,
/// in board order.
pub(super) fn attempt_digest(boards: &[Board]) -> StateDigest {
    let finals: Vec<StateDigest> = boards
        .iter()
        .filter_map(|board| board.end.as_ref().map(|end| end.digest))
        .collect();
    match (boards, finals.as_slice()) {
        ([Board { pair: None, .. }], [digest]) => *digest,
        _ => round_digest(&finals),
    }
}

/// The units whose statistics a round counts (section 8.8): those of the
/// one battle of a duel or a free-for-all; in a round robin those of every
/// board's real players, as "each pack's statistics come from the board it
/// fought on" and a copy's count for nobody (section 16.3, R16.5).
pub(super) fn counted(boards: &[Board]) -> std::borrow::Cow<'_, BattleState> {
    match boards {
        [
            Board {
                pair: None, battle, ..
            },
        ] => std::borrow::Cow::Borrowed(battle),
        _ => std::borrow::Cow::Owned(counted_units(
            boards
                .iter()
                .filter_map(|board| Some((board.pair.as_ref()?, &board.battle))),
        )),
    }
}

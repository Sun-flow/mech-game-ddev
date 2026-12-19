//! What a round robin adds to the view of a match (SPECS.md sections 16.3
//! and 16.8): the round's pairs, and every board of the battle.
//!
//! The view of the match ([`crate::view::MatchView`]) is the one every mode
//! has: in a round robin its Battle and Result states show the board in
//! view of the local player, their own. This is what the screens of a round
//! robin read besides: [`crate::match_flow::round_robin`] gives it, and
//! `None` in every other mode.

use protocol::event::PairingBoard;
use protocol::match_file::AttemptStatus;
use sim::{BattleState, RoundOutcome, RoundResult, Slot, TeamId, UnitId, Vec2};

use super::DamageRow;
use super::MatchView;

/// R16.4 and R16.5: whether the player in `slot` fights on the board of
/// `pair` as themselves: in board seat 0, or in board seat 1 when that
/// seat is no copy of them.
pub fn fights_as_self(pair: &PairingBoard, slot: Slot) -> bool {
    pair.seat0 == slot || (pair.seat1 == slot && !pair.copy)
}

/// R16.4 and R16.5: the pair of `pairs` in which the player in `slot`
/// fights as themselves this round. `None` for a player with no board.
pub fn own_pair(pairs: &[PairingBoard], slot: Slot) -> Option<&PairingBoard> {
    pairs.iter().find(|pair| fights_as_self(pair, slot))
}

/// The other side of `pair` as the player in `slot`, who fights on it,
/// sees it: the opponent's slot, and whether it is a copy of that player
/// (R16.5).
pub fn opponent(pair: &PairingBoard, slot: Slot) -> (Slot, bool) {
    if pair.seat0 == slot {
        (pair.seat1, pair.copy)
    } else {
        (pair.seat0, false)
    }
}

impl<'a> MatchView<'a> {
    /// R16.4 and R16.5: the pairs of the round being planned or fought, in
    /// board order. Empty in every mode but a round robin, and before its
    /// first build phase.
    pub fn pairs(&self) -> &'a [PairingBoard] {
        self.round_robin.as_deref().map_or(&[], |robin| robin.pairs)
    }

    /// The local player's own board this round: the one they fight on as
    /// themselves (R16.4, R16.5). `None` for a player who is out or
    /// unpaired, and in every mode but a round robin.
    pub fn own_board(&self) -> Option<u8> {
        let local = self.local_slot;
        if self.state.player(local).is_none_or(|player| player.out) {
            return None;
        }
        own_pair(self.pairs(), local).map(|pair| pair.board)
    }
}

/// A round robin as its screens show it (section 16.8).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RoundRobinView<'a> {
    /// R16.4 and R16.5: the pairs of the round being planned or fought, in
    /// board order: "known to every player from the start of the build
    /// phase". Empty before the first build phase and on Game over's way
    /// there only if no round was paired.
    pub pairs: &'a [PairingBoard],
    /// The board the view of the match shows in Battle and Result: the
    /// local player's own, or board 1 for a player who is out (section
    /// 16.8). `None` while the round has no boards.
    pub board_in_view: Option<u8>,
    /// R16.7: every board of the battle being fought, or of the Result
    /// screen, in board order: "each client creates and runs every board".
    /// Empty in every other state.
    pub boards: Vec<BoardView<'a>>,
    /// Every round that reached a battle so far, in order, with each
    /// board's winner: the Rounds panel of Game over (section 16.8). A round
    /// that was replayed has one entry, for its last attempt.
    pub rounds: &'a [RoundBoards],
}

/// One board of a round-robin battle (R16.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoardView<'a> {
    /// The board's number and who fights on it.
    pub pair: PairingBoard,
    /// The seed of the board's battle (R16.6).
    pub seed: u64,
    /// The battle state after the latest tick. "A board that ends first
    /// stays on screen in its final state" (R16.7).
    pub battle: &'a BattleState,
    /// Section 6.8: where each unit stood one tick before `battle`.
    pub previous_positions: &'a [(UnitId, Vec2)],
    /// R16.8: the board's result, once its battle is over on this client:
    /// "that of R8.16 between its two players"; a copy loses no LP (R16.5).
    pub result: Option<&'a RoundResult>,
    /// "Damage this round" for this board (section 16.8), once its battle
    /// is over: the rows of its players, a copy's under the copied player's
    /// slot.
    pub damage: Option<&'a [DamageRow]>,
}

/// The boards of one round, for the Rounds panel of Game over (section
/// 16.8): "for each round, the winner of each board, or 'Draw'".
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct RoundBoards {
    /// The round.
    pub round: u32,
    /// The status of the round's last attempt: one for all its boards
    /// (R16.8).
    pub status: AttemptStatus,
    /// The boards, in board order.
    pub boards: Vec<BoardOutcome>,
}

/// How one board of a round ended.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BoardOutcome {
    /// The board's number and who fought on it.
    pub pair: PairingBoard,
    /// How its battle ended on this client; `None` when it did not finish.
    pub outcome: Option<RoundOutcome>,
    /// The team that won the board, when one did: a copy's is the copied
    /// player's.
    pub winner_team: Option<TeamId>,
}

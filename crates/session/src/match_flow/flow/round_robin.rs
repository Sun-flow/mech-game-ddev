//! The rules of a round robin that follow from data every client holds
//! (SPECS.md section 16.3): how a round is paired (R16.4), who fights a copy
//! (R16.5), how a board's battle is created (R16.6) and what its result is
//! (R16.5, R16.8).
//!
//! Everything here is a function of the match ID, the match state and the
//! rounds before, so that every client, a replay and the re-run of a
//! mismatch report (section 13.4) reach the same pairs and the same battles.
//! The match flow keeps a [`PairingHistory`] and calls these; nothing here
//! knows about messages, timers or the local player.
//!
//! | File | Holds |
//! | --- | --- |
//! | `round_robin.rs` | Pairing a round and drawing the copy (R16.4, R16.5) |
//! | `round_robin/board.rs` | A board's battle, its result, and the units whose statistics count (R16.5, R16.6) |

use protocol::MatchId;
use protocol::event::PairingBoard;
use protocol::hash::pairs_seed;
use sim::rules::MatchState;
use sim::rules::situation::Situation;
use sim::{LayoutId, Rng, Slot};

use super::vote::shuffle;

mod board;
#[cfg(test)]
mod tests;

pub use board::board_result;
pub use board::counted_units;
pub use board::create_board;
pub use board::half_turned;

/// Section 16.1: whether a match on `layout` is a round robin: each round
/// its players are paired off, and every pair fights on a board of its own
/// (R16.4 to R16.6). `rr-8` is the one such layout.
///
/// The one place that says so. The match flow and the stepper of
/// [`crate::replay`] ask it for which boards a round has, and the view
/// hands it on as [`crate::view::is_round_robin`] for the screens and for
/// the replay in the game.
pub fn is_round_robin(layout: LayoutId) -> bool {
    match layout {
        LayoutId::Rr8 => true,
        LayoutId::Duel | LayoutId::Test8 | LayoutId::Ffa4 => false,
    }
}

/// R16.4: "Up to 100 times: shuffle a copy of L".
const SHUFFLES_TRIED: usize = 100;

/// R16.4: a player's recent opponents are those of "their last r battles
/// that were fought, r = min(3, k - 2)": no more than this many are kept.
const MOST_RECENT_BATTLES: usize = 3;

/// What a round robin keeps from round to round to pair the next one
/// (R16.4): who fought whom in the latest battles, and who was unpaired in
/// the latest pairs. Its default is a match in which nothing was paired or
/// fought yet.
///
/// Every player still in the match had a board in every round whose battle
/// was fought, so "their last r battles that were fought" are those of the
/// last r such rounds for every one of them.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct PairingHistory {
    /// For each of the latest rounds whose battles were fought, oldest
    /// first, its pairs of real players. A battle against a copy, or on a
    /// board whose other player had gone out, "is one of the last r and adds
    /// no recent opponent": its round is in the list and it is in no pair.
    fought: Vec<Vec<(Slot, Slot)>>,
    /// The round whose pairs were worked out last, with the player who was
    /// unpaired in them: "'Unpaired in round n - 1' goes by that round's
    /// pairs, fought or not".
    unpaired: Option<(u32, Slot)>,
}

impl PairingHistory {
    /// Section 13.11: the history of a match that starts from `situation`.
    pub(crate) fn before(situation: &Situation) -> PairingHistory {
        PairingHistory {
            fought: situation.fought.clone(),
            unpaired: situation
                .unpaired
                .map(|slot| (situation.round.saturating_sub(1), slot)),
        }
    }

    /// Section 13.11: writes the history into `situation`, which starts in
    /// the round after those it holds.
    pub fn write_to(&self, situation: &mut Situation) {
        situation.fought.clone_from(&self.fought);
        situation.unpaired = self
            .unpaired
            .filter(|(round, _)| round.checked_add(1) == Some(situation.round))
            .map(|(_, slot)| slot);
    }

    /// R16.4 and R16.5: the pairs of the round the match state is in
    /// (`state.round`, after `sim`'s `begin_round`), in board order: "at the
    /// start of each build phase n, every client works out the round's pairs
    /// the same way". Who is unpaired in them is remembered for the next
    /// round.
    ///
    /// With fewer than two players in the match there is nobody to pair,
    /// and the round has no boards.
    pub fn pair(&mut self, match_id: &MatchId, state: &MatchState) -> Vec<PairingBoard> {
        let mut players: Vec<Slot> = state
            .players
            .iter()
            .filter(|player| !player.out)
            .map(|player| player.slot)
            .collect();
        players.sort_unstable();
        let round = state.round;
        let unpaired_before = self
            .unpaired
            .filter(|(before, _)| before.checked_add(1) == Some(round))
            .map(|(_, slot)| slot);
        let recent = self.recent_rounds(players.len());
        let mut rng = Rng::from_seed(pairs_seed(match_id, round));
        let boards = pair_with(&mut rng, &players, recent, unpaired_before);
        if let Some(copy) = boards.iter().find(|board| board.copy) {
            self.unpaired = Some((round, copy.seat0));
        } else {
            self.unpaired = None;
        }
        boards
    }

    /// R16.4: the boards of a round were created (R16.6): "a battle is
    /// fought when its round's boards were created, whether or not the round
    /// then counted, and a round that is replayed is one battle". Called
    /// once per round, for attempt 0, with the match state the boards were
    /// created from.
    ///
    /// The pair of a board are each other's recent opponents from now on
    /// when both are real players and both were in the battle.
    pub fn fought(&mut self, state: &MatchState, boards: &[PairingBoard]) {
        let is_in = |slot: Slot| state.player(slot).is_some_and(|player| !player.out);
        let pairs = boards
            .iter()
            .filter(|board| !board.copy && is_in(board.seat0) && is_in(board.seat1))
            .map(|board| (board.seat0, board.seat1))
            .collect();
        self.fought.push(pairs);
        if self.fought.len() > MOST_RECENT_BATTLES {
            self.fought.remove(0);
        }
    }

    /// The rounds the recent opponents of `players_in` players come from:
    /// the last r rounds whose battles were fought, "r = min(3, k - 2)".
    fn recent_rounds(&self, players_in: usize) -> &[Vec<(Slot, Slot)>] {
        let r = MOST_RECENT_BATTLES.min(players_in.saturating_sub(2));
        let from = self.fought.len().saturating_sub(r);
        self.fought.get(from..).unwrap_or(&[])
    }
}

/// Whether `a` and `b` fought each other in one of the rounds of `recent`.
fn are_recent_opponents(recent: &[Vec<(Slot, Slot)>], a: Slot, b: Slot) -> bool {
    recent
        .iter()
        .flatten()
        .any(|pair| *pair == (a, b) || *pair == (b, a))
}

/// How many pairs of the shuffle `order` are each other's recent opponents:
/// "pair places 0 and 1, 2 and 3, and so on".
fn repeats_in(order: &[Slot], recent: &[Vec<(Slot, Slot)>]) -> usize {
    let (pairs, _) = order.as_chunks::<2>();
    pairs
        .iter()
        .filter(|[a, b]| are_recent_opponents(recent, *a, *b))
        .count()
}

/// The player in the last place of the shuffle `order`, when the number of
/// players is odd: "if k is odd, the player in the last place is unpaired".
fn unpaired_in(order: &[Slot]) -> Option<Slot> {
    if order.len() % 2 == 1 {
        order.last().copied()
    } else {
        None
    }
}

/// R16.4 and R16.5 with the round's generator in hand: the boards of
/// `players` (the players who are not out, in ascending slot order), given
/// the pairs of the rounds their recent opponents come from and who was
/// unpaired in the round before.
///
/// "Up to 100 times: shuffle a copy of L ... The first shuffle is used in
/// which no pair are each other's recent opponents and the unpaired player,
/// if any, was not unpaired in round n - 1. If none of the 100 is, the
/// shuffle with the fewest pairs of recent opponents is used, the earliest
/// on a tie. The pairs are fought on boards 1, 2, ... in shuffle order, and
/// in each pair the lower slot takes board seat 0."
///
/// The copy's value is "drawn once the shuffle to use is known, straight
/// after that shuffle when it is the first that passes, and after the
/// hundredth when none does".
fn pair_with(
    rng: &mut Rng,
    players: &[Slot],
    recent: &[Vec<(Slot, Slot)>],
    unpaired_before: Option<Slot>,
) -> Vec<PairingBoard> {
    if players.len() < 2 {
        return Vec::new();
    }
    let mut fewest: Option<(usize, Vec<Slot>)> = None;
    let mut passed = None;
    for _ in 0..SHUFFLES_TRIED {
        let mut order = players.to_vec();
        shuffle(rng, &mut order);
        let repeats = repeats_in(&order, recent);
        let unpaired = unpaired_in(&order);
        if repeats == 0 && (unpaired.is_none() || unpaired != unpaired_before) {
            passed = Some(order);
            break;
        }
        if fewest.as_ref().is_none_or(|(least, _)| repeats < *least) {
            fewest = Some((repeats, order));
        }
    }
    let order = passed
        .or(fewest.map(|(_, order)| order))
        .unwrap_or_else(|| players.to_vec());

    let mut boards = Vec::new();
    let mut number = 0u8;
    let (pairs, _) = order.as_chunks::<2>();
    for [a, b] in pairs {
        number = number.saturating_add(1);
        boards.push(PairingBoard {
            board: number,
            seat0: (*a).min(*b),
            seat1: (*a).max(*b),
            copy: false,
        });
    }
    if let Some(unpaired) = unpaired_in(&order) {
        // R16.5: "one of the other players who are not out, in ascending
        // slot order, by `next value % (k - 1)`".
        let others: Vec<Slot> = players
            .iter()
            .copied()
            .filter(|slot| *slot != unpaired)
            .collect();
        let count = u64::try_from(others.len()).unwrap_or(u64::MAX).max(1);
        let drawn = usize::try_from(rng.next_u64() % count).unwrap_or(0);
        if let Some(copied) = others.get(drawn) {
            boards.push(PairingBoard {
                board: number.saturating_add(1),
                seat0: unpaired,
                seat1: *copied,
                copy: true,
            });
        }
    }
    boards
}

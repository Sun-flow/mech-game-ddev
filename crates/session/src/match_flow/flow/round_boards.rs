//! The boards a round is fought on, by rules that follow from data every
//! client holds (SPECS.md rules R8.14, R8.16 and R16.6 to R16.8, sections
//! 13.3, 16.5 and 16.9).
//!
//! Every round is fought on boards, whatever the mode. A duel and a
//! free-for-all have the one battle of every player, which is board 0 and
//! no pair's (section 16.5); a round robin has one board per pair of the
//! round. These functions say which boards a round has, which of them a
//! player's screens start on, how a board's battle is created, what its
//! result is, which units a round counts, which gold the players' cards
//! give after it and which digest an attempt has,
//! and which opponent an AI reads for a round ([`ai_opponent`], R19.5).
//!
//! The live match (`fight.rs` and `fight/boards.rs`) and the stepper that
//! rebuilds a match from its file ([`crate::replay`]) both call them, so a
//! match and its replay cannot differ in them. Nothing here knows about
//! messages, timers or the local player. The rules of a round robin's own
//! board are in `round_robin/board.rs`.

use std::borrow::Cow;

use ai::Opponent;
use protocol::event::PairingBoard;
use protocol::hash::{card_offer_seed, round_digest, round_seed, wild_drop_seed};
use protocol::{MatchId, Nonce, StateDigest};
use sim::rules::situation::{Situation, StartingOffer};
use sim::rules::{MatchState, RoundResult, deal_offer, grant_card_gold, round_result};
use sim::state::create_battle;
use sim::{BattleState, LayoutId, Slot};

use super::points::scores_points;
use super::round_robin::{board_result, counted_units, create_board, is_round_robin};

/// R19.5: the player the AI in `slot` reads in a round robin whose round has
/// `pairs`: "the player this round's pairs give the AI", the other seat of
/// its board, or, for an unpaired AI, "the player whose army it will fight
/// a copy of". The player who is copied reads the player of their own
/// board, not the unpaired one. `None` when `pairs` hold no board the AI
/// fights on, as in every other mode.
pub(super) fn paired_with(pairs: &[PairingBoard], slot: Slot) -> Option<Slot> {
    pairs.iter().find_map(|pair| {
        if pair.seat0 == slot {
            Some(pair.seat1)
        } else if pair.seat1 == slot && !pair.copy {
            Some(pair.seat0)
        } else {
            None
        }
    })
}

/// R19.5: the opponent the AI in `slot` reads for the round `state` is in,
/// whose pairs are `pairs` (empty outside a round robin): the boards as
/// they stood before any plan of the round is applied.
///
/// The one place that says whom an AI reads. The live match plans its AI
/// seats with it, and a replay makes their plans again with it from the
/// pairs the match file holds (section 13.3), so the two cannot differ.
pub fn ai_opponent(state: &MatchState, slot: Slot, pairs: &[PairingBoard]) -> Opponent {
    Opponent::of_round(state, slot, paired_with(pairs, slot))
}

/// R20.4: the round seed the offer of the next round reads: "the round seed
/// of round n - 1 ... that of its last attempt, R7.9", which in every mode
/// is "the value R7.9's formula gives over every player whose plan was
/// applied". `nonces` holds the nonce of every plan applied in `round`,
/// with its player, in slot order, and `attempt` is the last attempt of the
/// round that was begun: 0 for a round that had no battle.
///
/// The live match takes it when an attempt's battles are created, and the
/// stepper from the round's plans and attempts in the match file.
pub fn seed_for_next_offer(
    match_id: &MatchId,
    round: u32,
    attempt: u8,
    nonces: &[(Slot, Nonce)],
) -> u64 {
    let in_slot_order: Vec<Nonce> = nonces.iter().map(|(_, nonce)| *nonce).collect();
    round_seed(match_id, round, attempt, &in_slot_order)
}

/// R20.4: works the offer of the round `state` is in out, "once, when the
/// build phase starts", straight after `sim`'s `begin_round`, and keeps it
/// in the match state; none in round 1 or with the setting off (R20.1,
/// R20.2). `seed_of_round_before` is [`seed_for_next_offer`] of the round
/// before.
///
/// The seeds are those of R20.4 and, for Wild Drop's kind, R20.15. The one
/// place `session` deals an offer: the live match and the stepper both
/// call it, so a match and its replay cannot differ in an offer.
pub fn deal_round_offer(state: &mut MatchState, match_id: &MatchId, seed_of_round_before: u64) {
    let round = state.round;
    let seed = card_offer_seed(match_id, round, seed_of_round_before);
    deal_offer(state, seed, |slot| {
        wild_drop_seed(match_id, round, seed_of_round_before, slot.0)
    });
}

/// Section 13.11: the offer of the round a match starts in from `situation`,
/// whose state `state` is: worked out like any round's when the situation
/// says so, and otherwise the one it gave the state, or none. The live match
/// and the stepper both call it.
pub(crate) fn deal_situation_offer(
    state: &mut MatchState,
    match_id: &MatchId,
    situation: &Situation,
) {
    if situation.offer == StartingOffer::Drawn {
        deal_round_offer(state, match_id, situation.seed_before);
    }
}

/// A board that was fought: who fought on it, and its battle. The pair is
/// `None` for the one battle of a duel or a free-for-all, which every
/// player of the match fights in.
pub type Fought<'a> = (Option<PairingBoard>, &'a BattleState);

/// Which boards a round of a match on `layout` is fought on, in board
/// order: in a round robin one per pair of `pairs`, the round's pairs
/// (R16.4, R16.6); in every other mode the one battle of every player,
/// which is no pair's (section 16.5).
///
/// The one place that says which boards a mode has. The live match creates
/// its battles from it and tells the network side their numbers; the
/// stepper creates a replayed attempt's battles from it, with the pairs the
/// match file holds.
pub fn boards_of_round(layout: LayoutId, pairs: &[PairingBoard]) -> Vec<Option<PairingBoard>> {
    if is_round_robin(layout) {
        pairs.iter().copied().map(Some).collect()
    } else {
        vec![None]
    }
}

/// Section 16.8: the board a player's screens start a battle on, as its
/// index into `boards`, the round's boards in board order: the first one
/// the player in `viewer` fights on as themselves, not as a copy (R16.5);
/// "a player who is out starts on board 1", the first, whatever board the
/// round's pairs still give them (R16.6), and so does one with no board.
/// The one battle of a duel or a free-for-all is everybody's.
///
/// The live match asks it for its local player, and the replay in the game
/// for slot 0, whose view a replay shows (section 16.9).
pub fn starting_board(state: &MatchState, boards: &[Option<PairingBoard>], viewer: Slot) -> usize {
    if state.player(viewer).is_none_or(|player| player.out) {
        return 0;
    }
    boards
        .iter()
        .position(|pair| pair.is_none_or(|pair| pair.is_fought_by(viewer)))
        .unwrap_or(0)
}

/// The number of the board of `pair`: in a round robin that of the pair, 1,
/// 2, ... in the order of the round's pairs (R16.4); 0 for the one battle
/// of every other mode (section 16.5). Events, digests and the view name a
/// board by it.
pub fn board_number(pair: Option<&PairingBoard>) -> u8 {
    pair.map_or(0, |pair| pair.board)
}

/// R8.14 and R16.6: the battle of one board of `attempt` of `round`, with
/// its seed, as it is created from the plans applied to `state`. `nonces`
/// holds the nonce of every plan applied this round, with its player, in
/// slot order.
///
/// The board of a pair is created from that pair's two players and its own
/// seed (R16.6). The one battle of every other mode is that of every
/// player who is not out, from the round seed of R7.9. Called by the live
/// match for each board of a round and by the stepper for each board of a
/// replayed attempt.
pub fn create_round_battle(
    state: &MatchState,
    match_id: &MatchId,
    round: u32,
    attempt: u8,
    pair: Option<&PairingBoard>,
    nonces: &[(Slot, Nonce)],
) -> (u64, BattleState) {
    match pair {
        Some(pair) => create_board(state, match_id, attempt, pair, nonces),
        None => {
            let in_slot_order: Vec<Nonce> = nonces.iter().map(|(_, nonce)| *nonce).collect();
            let seed = round_seed(match_id, round, attempt, &in_slot_order);
            (seed, create_battle(state, seed))
        }
    }
}

/// R8.16: the result of a battle that is over, fought on the board of
/// `pair` in a match on `layout`: on a round robin's board "that of R8.16
/// between its two players", a copy losing nothing (R16.5, R16.8); for the
/// one battle of every other mode, that of all its players, with the LP
/// losses R8.16 lists, or with none in a match played for points, where
/// "R8.16's LP losses ... do not apply" (R16.3).
///
/// The one place `session` and the game take a board's result from (A175):
/// the live match takes each board's result from it, the stepper counts
/// with it, and the game's replay shows a board's result with it as soon as
/// that board is over (R16.7). The harness's replay works its own out, as
/// the second opinion it is (Q287).
pub fn result_on(
    layout: LayoutId,
    pair: Option<&PairingBoard>,
    battle: &BattleState,
) -> RoundResult {
    let mut result = match pair {
        Some(pair) => board_result(pair, battle),
        None => round_result(battle),
    };
    if scores_points(layout) {
        result.lp_losses.clear();
    }
    result
}

/// The units whose statistics a round counts (section 8.8): those of the
/// one battle of a duel or a free-for-all; in a round robin those of every
/// board's real players, as "each pack's statistics come from the board it
/// fought on" and a copy's count for nobody (section 16.3, R16.5).
///
/// The live match and the stepper record the statistics of a verified
/// round from it, and the game's replay the round's damage in the match
/// statistics (section 10.8).
pub fn counted<'a>(boards: &[Fought<'a>]) -> Cow<'a, BattleState> {
    match boards {
        [(None, battle)] => Cow::Borrowed(*battle),
        _ => Cow::Owned(counted_units(
            boards
                .iter()
                .filter_map(|(pair, battle)| Some((pair.as_ref()?, *battle))),
        )),
    }
}

/// R20.11: the gold the players' cards give after a round that counts, from
/// each board it was fought on and that board's result ([`result_on`]). A
/// copy earns nothing: a player's gold comes from the board they fight on
/// as themselves (R16.5).
///
/// Called by the live match and by the stepper, each once per round and
/// after the results of every board are applied: "Life points are changed
/// first, for every board of the round, and then this gold is given".
pub(crate) fn give_gold_of_cards<'a>(
    state: &mut MatchState,
    boards: impl IntoIterator<Item = (Fought<'a>, &'a RoundResult)>,
) {
    for ((pair, battle), result) in boards {
        let copy = pair.filter(|pair| pair.copy).map(|pair| pair.seat1);
        grant_card_gold(state, battle, result, copy);
    }
}

/// The digest the match file holds for an attempt whose boards are over
/// (sections 13.3 and 16.9), from each board's final digest in board order:
/// the final digest of the one battle of a duel or a free-for-all; in a
/// round robin that of every board's final digest.
///
/// The live match records it, and a replay compares it with the attempt's
/// `digest` in the file.
pub fn attempt_digest(boards: &[(Option<PairingBoard>, StateDigest)]) -> StateDigest {
    match boards {
        [(None, digest)] => *digest,
        _ => {
            let finals: Vec<StateDigest> = boards.iter().map(|(_, digest)| *digest).collect();
            round_digest(&finals)
        }
    }
}

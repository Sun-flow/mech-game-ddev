//! The stepper: a match rebuilt from its match file (SPECS.md section 13.3,
//! "One stepper").
//!
//! "A match file contains every input of the match", so the match state is
//! replayed from `Start`: the ban lists, then each round's gold and plans in
//! slot order, the players each attempt's `out` names, and the result of
//! each round that counted. The replay in the game and the re-run that
//! builds a mismatch report (section 13.4) both drive this one stepper, so
//! they cannot read a file differently (Q287). `mech-harness` rebuilds a
//! match with its own code, as a second opinion.
//!
//! The stepper holds the rules; its caller holds the purpose: which rounds
//! and attempts it wants, what it shows and what it keeps. A [`Stepper`]
//! walks the file's rounds in order with [`Stepper::begin_round`], hands out
//! the battles of an attempt with [`Stepper::attempt_boards`], and takes
//! back what an attempt that finished ended in with
//! [`Stepper::count_attempt`]. It uses what the file records, a round
//! robin's pairs and who was out at each attempt, "so that it matches the
//! live match also when a player went out mid-round" (section 16.9).
//! Nothing here panics on what a file holds (R5.5).
//!
//! Every attempt is fought on boards, whatever the mode, as in a live match
//! (`match_flow/flow/fight/boards.rs`): a duel and a free-for-all have the
//! one battle of every player, which is board 0 (section 16.5), and a round
//! robin has one board per pair. What differs between the modes is which
//! boards a round has ([`Stepper::boards_of`]) and whether the match is
//! played for points; the battles are created and counted one way.
//! [`Stepper::battle`] and [`Stepper::count`], and [`Stepper::boards`] and
//! [`Stepper::count_boards`], are the same calls for a caller that knows it
//! has one battle, or a round robin's boards.

mod battle;
#[cfg(test)]
mod tests;

use std::borrow::Cow;

use protocol::event::{LpChange, PairingBoard, PointsChange};
use protocol::hash::{round_digest, round_seed};
use protocol::match_file::{AttemptStatus, FileAttempt, FilePlan, FileRound};
use protocol::plan::{decode_ban_list, decode_round_plan};
use protocol::{MatchFile, MatchId, Nonce, StateDigest};
use sim::rules::{
    MatchState, RoundResult, apply_bans, apply_plan, apply_round_result, begin_round,
    new_match_with, put_out, record_statistics, round_result, validate_ban_list_up_to,
};
use sim::state::create_battle;
use sim::{BattleState, LayoutId, Slot, WallLayoutId};

pub use self::battle::BattleRun;
use crate::match_flow::{
    board_result, confirmation_of, counted_units, create_board, is_round_robin, match_bans,
    match_status, points_gained, scores_points,
};
use crate::view::Confirmation;

/// Why a file cannot be replayed to its end (section 13.3: "a file that
/// decodes but cannot be replayed to the end"), from one of its rounds on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CannotReplay {
    /// The file's rounds do not follow from `Start`: this round's number is
    /// not the next one.
    OutOfOrder,
    /// Section 16.9: the "round of a round robin has an attempt and no
    /// pairs".
    NoPairs,
}

/// A round whose build phase has been replayed.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RoundBegun {
    /// The round's number.
    pub round: u32,
    /// The nonce of every plan applied, each with its player, in slot
    /// order: what the round's seeds are made from (R7.9, R16.6). `None`
    /// when a plan of the round was not valid: such a round has no battle.
    pub nonces: Option<Vec<(Slot, Nonce)>>,
    /// The players whose plan was not valid, who are out from this round
    /// on (R7.11), in the order of the file's plans.
    pub forfeits: Vec<Slot>,
    /// In a round robin, the round's pairs in board order, as the file
    /// holds them: "a replay works none out" (section 16.9). Empty in every
    /// other mode.
    pub pairs: Vec<PairingBoard>,
}

/// One battle of an attempt, as it was created (R8.14, R16.6): the one
/// battle of a duel or a free-for-all, or one board of a round robin.
#[derive(Debug)]
pub struct AttemptBoard {
    /// In a round robin, who fights on the board (R16.4, R16.5). `None` for
    /// the one battle of every other mode, which every player of the match
    /// fights in and which is board 0 (section 16.5).
    pub pair: Option<PairingBoard>,
    /// The seed of its battle (R7.9, R16.6).
    pub seed: u64,
    /// Its battle.
    pub run: BattleRun,
}

/// A board that was fought: who fought on it, as [`AttemptBoard::pair`]
/// says it, and its battle.
pub type Fought<'a> = (Option<PairingBoard>, &'a BattleState);

/// An attempt that finished, as the match counted it, in any mode.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CountedAttempt {
    /// Each board's result (R8.16), in the order the boards were handed in;
    /// on a round robin's board that "between its two players", a copy
    /// losing nothing (R16.5, R16.8).
    pub results: Vec<RoundResult>,
    /// Every player's life points before and after, in slot order; empty
    /// in a free-for-all, where "no player has LP" (R16.3).
    pub lp: Vec<LpChange>,
    /// In a free-for-all, the points of every player of the match before
    /// and after, in slot order (R16.3); `None` in every other mode.
    pub points: Option<Vec<PointsChange>>,
    /// The Result screen's status line for the status the file recorded.
    pub confirmation: Confirmation,
}

/// R8.16: the result of a battle that is over, fought on the board of
/// `pair`: on a round robin's board "that of R8.16 between its two
/// players", a copy losing nothing (R16.5, R16.8); for the one battle of
/// every other mode, that of all its players.
///
/// The stepper counts with it, and the game's replay shows a board's result
/// with it as soon as that board is over (R16.7).
pub fn result_on(pair: Option<&PairingBoard>, battle: &BattleState) -> RoundResult {
    match pair {
        Some(pair) => board_result(pair, battle),
        None => round_result(battle),
    }
}

/// The units whose statistics a round counts (section 8.8): those of the
/// one battle of a duel or a free-for-all; in a round robin those of every
/// board's real players, as "each pack's statistics come from the board it
/// fought on" and a copy's count for nobody (section 16.3, R16.5).
///
/// The stepper records the statistics of a verified attempt from it, and
/// the game's replay the round's damage in the match statistics (section
/// 10.8).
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

/// The digest the match file holds for an attempt whose boards are over
/// (sections 13.3 and 16.9), from each board's final digest in board order:
/// the final digest of the one battle of a duel or a free-for-all; in a
/// round robin that of every board's final digest. A replay compares it
/// with the attempt's `digest` in the file.
pub fn attempt_digest(boards: &[(Option<PairingBoard>, StateDigest)]) -> StateDigest {
    match boards {
        [(None, digest)] => *digest,
        _ => {
            let finals: Vec<StateDigest> = boards.iter().map(|(_, digest)| *digest).collect();
            round_digest(&finals)
        }
    }
}

/// One board of a round robin's attempt, as it was created (R16.6).
#[derive(Debug)]
pub struct Board {
    /// Who fights on it.
    pub pair: PairingBoard,
    /// The board's seed.
    pub seed: u64,
    /// Its battle.
    pub run: BattleRun,
}

/// An attempt that finished, as the match counted it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Counted {
    /// The round's result (R8.16).
    pub result: RoundResult,
    /// Every player's life points before and after, in slot order; empty
    /// in a free-for-all, where "no player has LP" (R16.3).
    pub lp: Vec<LpChange>,
    /// In a free-for-all, the points of every player of the match before
    /// and after, in slot order (R16.3); `None` in every other mode.
    pub points: Option<Vec<PointsChange>>,
    /// The Result screen's status line for the status the file recorded.
    pub confirmation: Confirmation,
}

/// An attempt of a round robin that finished, as the match counted it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CountedBoards {
    /// Each board's result, in the order the boards were handed in (R16.8,
    /// and R16.5 for a copy's board).
    pub results: Vec<RoundResult>,
    /// Every player's life points before and after, in slot order.
    pub lp: Vec<LpChange>,
    /// The Result screen's status line for the status the file recorded.
    pub confirmation: Confirmation,
}

/// Section 13.5: "An attempt with `status` 4 is run to the tick the file
/// records", and in a round robin each of its boards "to the tick the file
/// records, or to its end if that comes first" (section 16.9): the tick at
/// which the battle of `attempt` is left although it is not over. `None`
/// for an attempt that finished, whose battle runs to its end.
pub fn stop_tick(attempt: &FileAttempt) -> Option<u32> {
    (attempt.status == AttemptStatus::NotFinished).then_some(attempt.final_tick)
}

/// A match being rebuilt from its match file.
#[derive(Debug)]
pub struct Stepper {
    match_id: MatchId,
    /// The match state as the clients held it.
    state: MatchState,
    corrupt_tick: Option<u32>,
    ban_forfeits: Vec<Slot>,
    /// R16.3: every player's points in a free-for-all, in slot order;
    /// empty in every other mode.
    points: Vec<(Slot, u32)>,
    /// Section 13.7, the overlay's match line over the attempts counted so
    /// far.
    match_status: AttemptStatus,
}

impl Stepper {
    /// The match of `file` after its ban phase. `None` when the file names
    /// a layout or a wall layout that is not one of section 12.5.
    ///
    /// R8.29, R16.10 and R7.11: each ban list, in slot order, is validated;
    /// a player whose list is not valid is out; the vote over the valid
    /// lists is applied. `corrupt_tick` is the fault injection of
    /// `--debug-corrupt`, which every battle the stepper hands out goes
    /// through (section 13.7).
    pub fn start(file: &MatchFile, corrupt_tick: Option<u32>) -> Option<Stepper> {
        let layout = LayoutId::from_number(file.layout)?;
        if file.walls_in_use > WallLayoutId::MAX {
            return None;
        }
        let state = new_match_with(
            layout,
            WallLayoutId(file.walls_in_use),
            file.settings.rules(),
        );
        // R16.3: "Every player starts with 0 points."
        let points = if scores_points(layout) {
            let mut slots: Vec<Slot> = state.players.iter().map(|player| player.slot).collect();
            slots.sort_unstable();
            slots.into_iter().map(|slot| (slot, 0)).collect()
        } else {
            Vec::new()
        };
        let mut stepper = Stepper {
            match_id: file.match_id,
            state,
            corrupt_tick,
            ban_forfeits: Vec::new(),
            points,
            match_status: AttemptStatus::Verified,
        };
        stepper.apply_ban_lists(&file.bans);
        Some(stepper)
    }

    /// The match state as the clients held it at this point.
    pub fn state(&self) -> &MatchState {
        &self.state
    }

    /// The players whose ban list was not valid, who are out from the
    /// start (R7.11), in the order of the file's lists.
    pub fn ban_forfeits(&self) -> &[Slot] {
        &self.ban_forfeits
    }

    /// R16.3: every player's points so far in a free-for-all, in slot
    /// order; empty in every other mode.
    pub fn points(&self) -> &[(Slot, u32)] {
        &self.points
    }

    /// The build phase of the file's next round, for a replay: its gold
    /// (R8.20), then each revealed plan, in slot order, decoded, validated
    /// and applied (R7.9); a player whose plan is not valid is out (R7.11),
    /// and the round then has no battle. A plan of a player who is out or
    /// not in the match is not looked at.
    ///
    /// Section 16.9: "In a free-for-all and a round robin, a player who is
    /// in the match and has no plan in a round's list is out from the start
    /// of that round", and "a round robin's pairs are those of the round's
    /// `pairs`".
    ///
    /// The rounds are handed in in the file's order, each once. After an
    /// error the stepper is of no further use: the file "cannot be replayed
    /// to the end".
    pub fn begin_round(&mut self, file_round: &FileRound) -> Result<RoundBegun, CannotReplay> {
        let begun = self
            .build_phase(file_round)
            .ok_or(CannotReplay::OutOfOrder)?;
        if self.is_round_robin() && begun.pairs.is_empty() && !file_round.attempts.is_empty() {
            return Err(CannotReplay::NoPairs);
        }
        Ok(begun)
    }

    /// The build phase of [`Stepper::begin_round`] without its test of a
    /// round robin's pairs, for the re-run of one board, which is handed
    /// its pair (section 16.9) and reads none from the file. `None` when
    /// the round's number is not the next one.
    pub(crate) fn build_phase(&mut self, file_round: &FileRound) -> Option<RoundBegun> {
        begin_round(&mut self.state);
        if self.state.round != file_round.round {
            return None;
        }
        if self.players_go_out_mid_match() {
            self.put_out_the_planless(&file_round.plans);
        }
        let mut nonces = Vec::new();
        let mut forfeits = Vec::new();
        for revealed in &file_round.plans {
            let slot = Slot(revealed.slot);
            if !self.is_in(slot) {
                continue;
            }
            let applied = decode_round_plan(&revealed.plan)
                .ok()
                .is_some_and(|plan| apply_plan(&mut self.state, slot, &plan).is_ok());
            if applied {
                nonces.push((slot, revealed.nonce));
            } else {
                forfeits.push(slot);
                put_out(&mut self.state, slot);
            }
        }
        let pairs = if self.is_round_robin() {
            file_round
                .pairs
                .iter()
                .map(|pair| PairingBoard::from(*pair))
                .collect()
        } else {
            Vec::new()
        };
        Some(RoundBegun {
            round: file_round.round,
            nonces: forfeits.is_empty().then_some(nonces),
            forfeits,
            pairs,
        })
    }

    /// The battles of `attempt` of the round just begun, in board order,
    /// each as it was created: the round's boards are those of
    /// [`Stepper::boards_of`]. `None` when the round has no battle: a plan
    /// of the round was not valid, or a round robin's round has no pairs.
    ///
    /// Section 16.9: "Before a replay creates an attempt's battle or
    /// boards, it puts out every player of that attempt's `out` who is not
    /// out yet: their plans stay applied, they have no units (R8.14), and
    /// in a round robin a copy of them is still their army as it stood".
    pub fn attempt_boards(
        &mut self,
        begun: &RoundBegun,
        attempt: &FileAttempt,
    ) -> Option<Vec<AttemptBoard>> {
        let nonces = begun.nonces.as_ref()?;
        self.put_out_all(attempt.out.iter().map(|slot| Slot(*slot)));
        let boards: Vec<AttemptBoard> = self
            .boards_of(begun)
            .into_iter()
            .map(|pair| self.create(begun.round, attempt.attempt, pair, nonces))
            .collect();
        (!boards.is_empty()).then_some(boards)
    }

    /// Which boards the round just begun is fought on, in board order: in
    /// a round robin one per pair of the round, "those of the round's
    /// `pairs`" in the file (section 16.9); in every other mode the one
    /// battle of every player, board 0 (section 16.5). This is the one
    /// place that says which boards a mode has, as `Match::boards_of_round`
    /// is for a live match.
    fn boards_of(&self, begun: &RoundBegun) -> Vec<Option<PairingBoard>> {
        if self.is_round_robin() {
            begun.pairs.iter().copied().map(Some).collect()
        } else {
            vec![None]
        }
    }

    /// One battle of `attempt` of `round`, as it is created from the
    /// applied plans, with the fault injection every battle the stepper
    /// hands out goes through. A board of a pair is created from that
    /// pair's two players and its own seed (R16.6); the one battle of every
    /// other mode is that of every player who is not out, from the round
    /// seed of R7.9 (R8.14).
    fn create(
        &self,
        round: u32,
        attempt: u8,
        pair: Option<PairingBoard>,
        nonces: &[(Slot, Nonce)],
    ) -> AttemptBoard {
        let (seed, battle) = match &pair {
            Some(pair) => create_board(&self.state, &self.match_id, attempt, pair, nonces),
            None => {
                let in_slot_order: Vec<Nonce> = nonces.iter().map(|(_, nonce)| *nonce).collect();
                let seed = round_seed(&self.match_id, round, attempt, &in_slot_order);
                (seed, create_battle(&self.state, seed))
            }
        };
        AttemptBoard {
            pair,
            seed,
            run: BattleRun::new(battle, self.corrupt_tick),
        }
    }

    /// [`Stepper::attempt_boards`] outside a round robin, where an attempt
    /// has one battle: that battle. `None` when the round has no battle,
    /// and in a round robin, whose attempts are fought on boards
    /// ([`Stepper::boards`]); nobody is put out then.
    pub fn battle(&mut self, begun: &RoundBegun, attempt: &FileAttempt) -> Option<BattleRun> {
        if self.is_round_robin() {
            return None;
        }
        let one = self.attempt_boards(begun, attempt)?.into_iter().next()?;
        Some(one.run)
    }

    /// [`Stepper::attempt_boards`] in a round robin: the boards of the
    /// round's pairs in the file, in board order (R16.6). `None` when the
    /// round has no battle or no pairs, and outside a round robin, where
    /// nobody is put out.
    pub fn boards(&mut self, begun: &RoundBegun, attempt: &FileAttempt) -> Option<Vec<Board>> {
        if !self.is_round_robin() {
            return None;
        }
        let boards = self.attempt_boards(begun, attempt)?;
        Some(
            boards
                .into_iter()
                .filter_map(|board| {
                    Some(Board {
                        pair: board.pair?,
                        seed: board.seed,
                        run: board.run,
                    })
                })
                .collect(),
        )
    }

    /// One board of a round robin for the re-run of a mismatch report, for
    /// `attempt` of the round just begun, as it was created (R16.6): the
    /// re-run "is handed ... the round's pairs ... and the players who were
    /// out when that attempt's boards were created ...; then puts out the
    /// players it was handed and creates the board of the pair it was
    /// handed" (section 16.9). `None` when the round has no battle.
    pub(crate) fn board(
        &mut self,
        begun: &RoundBegun,
        attempt: u8,
        pair: &PairingBoard,
        out: &[Slot],
    ) -> Option<BattleRun> {
        let nonces = begun.nonces.as_ref()?;
        self.put_out_all(out.iter().copied());
        Some(self.create(begun.round, attempt, Some(*pair), nonces).run)
    }

    /// Takes the boards of an attempt of the round just begun that finished
    /// with `status`: who fought on each, and its battle, which is over.
    ///
    /// Section 7.5: "LP changes are applied in exactly one case: the round
    /// is verified", and in a round robin "all at once, only when the round
    /// is verified" (R16.8). Then the round's statistics are kept (section
    /// 10.8), "each pack's statistics" coming "from the board it fought on"
    /// (section 16.3), and every board's result is applied (R8.16, R8.30)
    /// or, in a match played for points, the points are gained (R16.3).
    pub fn count_attempt(
        &mut self,
        status: AttemptStatus,
        boards: &[Fought<'_>],
    ) -> CountedAttempt {
        let results: Vec<RoundResult> = boards
            .iter()
            .map(|(pair, battle)| result_on(pair.as_ref(), battle))
            .collect();
        let scores_points = scores_points(self.state.layout);
        let lp_before = self.life_points();
        let points_before = self.points.clone();
        if status == AttemptStatus::Verified {
            let counted = counted(boards);
            record_statistics(&mut self.state, &counted);
            if scores_points {
                self.gain_points(&counted);
            } else {
                for result in &results {
                    apply_round_result(&mut self.state, result);
                }
            }
        }
        let points = scores_points.then(|| {
            points_before
                .iter()
                .zip(&self.points)
                .map(|(&(player, before), &(_, after))| PointsChange {
                    player,
                    before,
                    after,
                })
                .collect()
        });
        let lp = if scores_points {
            Vec::new()
        } else {
            self.lp_changes(&lp_before)
        };
        self.match_status = match_status([self.match_status, status]);
        CountedAttempt {
            results,
            lp,
            points,
            confirmation: confirmation_of(Some(status)),
        }
    }

    /// [`Stepper::count_attempt`] for the one battle of an attempt outside
    /// a round robin.
    pub fn count(&mut self, status: AttemptStatus, battle: &BattleState) -> Counted {
        let CountedAttempt {
            results,
            lp,
            points,
            confirmation,
        } = self.count_attempt(status, &[(None, battle)]);
        Counted {
            // One board was handed in, so it has one result.
            result: results
                .into_iter()
                .next()
                .unwrap_or_else(|| round_result(battle)),
            lp,
            points,
            confirmation,
        }
    }

    /// [`Stepper::count_attempt`] for the boards of a round robin's
    /// attempt: every board's pair and its battle, which is over.
    pub fn count_boards(
        &mut self,
        status: AttemptStatus,
        boards: &[(PairingBoard, &BattleState)],
    ) -> CountedBoards {
        let fought: Vec<Fought<'_>> = boards
            .iter()
            .map(|(pair, battle)| (Some(*pair), *battle))
            .collect();
        let CountedAttempt {
            results,
            lp,
            confirmation,
            ..
        } = self.count_attempt(status, &fought);
        CountedBoards {
            results,
            lp,
            confirmation,
        }
    }

    /// Counts the round just begun without showing it, for the re-run,
    /// which wants a later battle: the verified attempt of `file_round`, if
    /// it has one, is run again to its end, with the fault injection, and
    /// counted.
    ///
    /// Nothing is run where no result shapes a later battle: a free-for-all
    /// "has no life points and puts nobody out after a round" (R16.3), and
    /// a round robin's board needs "no earlier round's pairs ... and no
    /// earlier board" (section 16.9). Nor where the round has no battle.
    pub(crate) fn count_round(&mut self, begun: &RoundBegun, file_round: &FileRound) {
        if scores_points(self.state.layout) || self.is_round_robin() {
            return;
        }
        let verified = file_round
            .attempts
            .iter()
            .find(|held| held.status == AttemptStatus::Verified);
        let Some(mut boards) = verified.and_then(|held| self.attempt_boards(begun, held)) else {
            return;
        };
        for board in &mut boards {
            board.run.run_to_end();
        }
        let fought: Vec<Fought<'_>> = boards
            .iter()
            .map(|board| (board.pair, board.run.battle()))
            .collect();
        self.count_attempt(AttemptStatus::Verified, &fought);
    }

    /// The worst status among the attempts counted so far: verified while
    /// every one was, otherwise not verified if one was not verified, and not
    /// confirmed if none was but one was not confirmed. This is section
    /// 13.7's match line ("not verified if the last attempt of some round
    /// was not verified") only for a caller that counts one attempt a round,
    /// the last, as the game's replay does; a caller that also counts an
    /// earlier attempt that was fought again gets that attempt's status too.
    pub fn match_status(&self) -> AttemptStatus {
        self.match_status
    }

    /// The end of the file, after its last round. Section 16.9: "After the
    /// last round it puts out every player of `out_at_end`."
    pub fn finish(&mut self, file: &MatchFile) {
        self.put_out_all(file.out_at_end.iter().map(|slot| Slot(*slot)));
    }

    fn apply_ban_lists(&mut self, bans: &[FilePlan]) {
        let mut lists = Vec::new();
        for ban in bans {
            let slot = Slot(ban.slot);
            if !self.is_in(slot) {
                continue;
            }
            let picks = decode_ban_list(&ban.plan).ok().and_then(|numbers| {
                validate_ban_list_up_to(&numbers, self.state.rules.bans_per_player).ok()
            });
            match picks {
                Some(picks) => lists.push(picks),
                None => {
                    self.ban_forfeits.push(slot);
                    put_out(&mut self.state, slot);
                }
            }
        }
        // R16.10: the vote over the valid lists is what is banned.
        let banned = match_bans(&self.match_id, &lists, self.state.players.len());
        apply_bans(&mut self.state, &banned);
    }

    /// Section 16.9: "a player out before the round's commitments reveals
    /// no plan", so every player still in whose plan the round does not
    /// hold is put out before it. "A duel's file ends in the round a player
    /// goes out", so this is not needed there.
    fn put_out_the_planless(&mut self, plans: &[FilePlan]) {
        let planless: Vec<Slot> = self
            .state
            .players
            .iter()
            .filter(|player| !player.out)
            .map(|player| player.slot)
            .filter(|slot| !plans.iter().any(|plan| plan.slot == slot.0))
            .collect();
        for slot in planless {
            put_out(&mut self.state, slot);
        }
    }

    fn put_out_all(&mut self, slots: impl IntoIterator<Item = Slot>) {
        for slot in slots {
            put_out(&mut self.state, slot);
        }
    }

    /// R16.3: "every player who was in the battle gains the sum of the unit
    /// values of their own units alive in the final state".
    fn gain_points(&mut self, battle: &BattleState) {
        for gain in points_gained(battle) {
            let held = self
                .points
                .iter_mut()
                .find(|(slot, _)| *slot == gain.player);
            if let Some((_, points)) = held {
                *points = points.saturating_add(gain.points);
            }
        }
    }

    /// Whether the match is a round robin: its rounds are fought on the
    /// boards of the file's pairs (R16.4 to R16.6).
    pub(crate) fn is_round_robin(&self) -> bool {
        is_round_robin(self.state.layout)
    }

    /// Section 16.9: "In a free-for-all and a round robin, a player who is
    /// in the match and has no plan in a round's list is out from the start
    /// of that round": the modes in which a match goes on after a player
    /// went out.
    fn players_go_out_mid_match(&self) -> bool {
        self.is_round_robin() || scores_points(self.state.layout)
    }

    /// Every player's life points, in slot order.
    fn life_points(&self) -> Vec<(Slot, i32)> {
        let mut points: Vec<(Slot, i32)> = self
            .state
            .players
            .iter()
            .map(|player| (player.slot, player.lp))
            .collect();
        points.sort_by_key(|(slot, _)| *slot);
        points
    }

    /// Every player's life points as they were in `before` and as they are
    /// now, in the order of `before`.
    fn lp_changes(&self, before: &[(Slot, i32)]) -> Vec<LpChange> {
        before
            .iter()
            .map(|&(player, before)| LpChange {
                player,
                before,
                after: self.state.player(player).map_or(before, |held| held.lp),
            })
            .collect()
    }

    /// Whether the player in `slot` is in the match and not out.
    fn is_in(&self, slot: Slot) -> bool {
        self.state.player(slot).is_some_and(|player| !player.out)
    }
}

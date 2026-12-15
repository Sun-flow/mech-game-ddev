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
//! the battle of an attempt as a [`BattleRun`], or in a round robin its
//! boards, and takes back what an attempt that finished ended in with
//! [`Stepper::count`] or [`Stepper::count_boards`]. It uses what the file
//! records, a round robin's pairs and who was out at each attempt, "so that
//! it matches the live match also when a player went out mid-round"
//! (section 16.9). Nothing here panics on what a file holds (R5.5).

mod battle;
#[cfg(test)]
mod tests;

use protocol::event::{LpChange, PairingBoard, PointsChange};
use protocol::hash::round_seed;
use protocol::match_file::{AttemptStatus, FileAttempt, FilePlan, FileRound};
use protocol::plan::{decode_ban_list, decode_round_plan};
use protocol::{MatchFile, MatchId, Nonce};
use sim::rules::{
    MatchState, RoundResult, apply_bans, apply_plan, apply_round_result, begin_round,
    new_match_with, put_out, record_statistics, round_result, validate_ban_list_up_to,
};
use sim::state::create_battle;
use sim::{BattleState, LayoutId, Slot, WallLayoutId};

pub use self::battle::BattleRun;
use crate::match_flow::{
    board_result, confirmation_of, counted_units, create_board, match_bans, match_status,
    points_gained,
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
        let points = if layout == LayoutId::Ffa4 {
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
        let round_robin = self.state.layout == LayoutId::Rr8;
        if round_robin && begun.pairs.is_empty() && !file_round.attempts.is_empty() {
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
        let round_robin = self.state.layout == LayoutId::Rr8;
        if round_robin || self.is_free_for_all() {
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
        let pairs = if round_robin {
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

    /// The battle of `attempt` of the round just begun, as it was created
    /// (R8.14) from the seed of R7.9. `None` when the round has no battle,
    /// and in a round robin, whose attempts are fought on boards
    /// ([`Stepper::boards`]).
    ///
    /// Section 16.9: "Before a replay creates an attempt's battle or
    /// boards, it puts out every player of that attempt's `out` who is not
    /// out yet: their plans stay applied, they have no units (R8.14)".
    pub fn battle(&mut self, begun: &RoundBegun, attempt: &FileAttempt) -> Option<BattleRun> {
        if self.state.layout == LayoutId::Rr8 {
            return None;
        }
        let nonces: Vec<Nonce> = begun.nonces.as_ref()?.iter().map(|(_, n)| *n).collect();
        self.put_out_all(&attempt.out);
        let seed = round_seed(&self.match_id, begun.round, attempt.attempt, &nonces);
        Some(BattleRun::new(
            create_battle(&self.state, seed),
            self.corrupt_tick,
        ))
    }

    /// The boards of `attempt` of the round just begun, a round of a round
    /// robin, in board order, each as it was created (R16.6) from the
    /// round's pairs in the file. `None` when the round has no battle or no
    /// pairs, and outside a round robin.
    ///
    /// The players of the attempt's `out` are put out first, as for
    /// [`Stepper::battle`]; "in a round robin a copy of them is still their
    /// army as it stood" (section 16.9).
    pub fn boards(&mut self, begun: &RoundBegun, attempt: &FileAttempt) -> Option<Vec<Board>> {
        if self.state.layout != LayoutId::Rr8 {
            return None;
        }
        let nonces = begun.nonces.as_ref()?;
        self.put_out_all(&attempt.out);
        if begun.pairs.is_empty() {
            return None;
        }
        let boards = begun
            .pairs
            .iter()
            .map(|pair| {
                let (seed, battle) =
                    create_board(&self.state, &self.match_id, attempt.attempt, pair, nonces);
                Board {
                    pair: *pair,
                    seed,
                    run: BattleRun::new(battle, self.corrupt_tick),
                }
            })
            .collect();
        Some(boards)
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
        for slot in out {
            put_out(&mut self.state, *slot);
        }
        let (_, battle) = create_board(&self.state, &self.match_id, attempt, pair, nonces);
        Some(BattleRun::new(battle, self.corrupt_tick))
    }

    /// Takes the battle of an attempt of the round just begun that finished
    /// with `status`, outside a round robin. Section 7.5: "LP changes are
    /// applied in exactly one case: the round is verified"; then the
    /// round's statistics are kept (section 10.8), and its result is
    /// applied (R8.16, R8.30) or, in a free-for-all, its points are gained
    /// (R16.3).
    pub fn count(&mut self, status: AttemptStatus, battle: &BattleState) -> Counted {
        let result = round_result(battle);
        let free_for_all = self.is_free_for_all();
        let lp_before = self.life_points();
        let points_before = self.points.clone();
        if status == AttemptStatus::Verified {
            record_statistics(&mut self.state, battle);
            if free_for_all {
                self.gain_points(battle);
            } else {
                apply_round_result(&mut self.state, &result);
            }
        }
        let points = free_for_all.then(|| {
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
        let lp = if free_for_all {
            Vec::new()
        } else {
            self.lp_changes(&lp_before)
        };
        self.match_status = match_status([self.match_status, status]);
        Counted {
            result,
            lp,
            points,
            confirmation: confirmation_of(Some(status)),
        }
    }

    /// Takes the boards of an attempt of the round just begun, a round of a
    /// round robin, that finished with `status`: every board's pair and its
    /// battle, which is over. Each board's result is "that of R8.16 between
    /// its two players", a copy losing nothing (R16.5). R16.8: "LP changes
    /// are applied, all at once, only when the round is verified"; then
    /// also "each pack's statistics come from the board it fought on"
    /// (section 16.3).
    pub fn count_boards(
        &mut self,
        status: AttemptStatus,
        boards: &[(PairingBoard, &BattleState)],
    ) -> CountedBoards {
        let results: Vec<RoundResult> = boards
            .iter()
            .map(|(pair, battle)| board_result(pair, battle))
            .collect();
        let lp_before = self.life_points();
        if status == AttemptStatus::Verified {
            let counted = counted_units(boards.iter().map(|(pair, battle)| (pair, *battle)));
            record_statistics(&mut self.state, &counted);
            for result in &results {
                apply_round_result(&mut self.state, result);
            }
        }
        self.match_status = match_status([self.match_status, status]);
        CountedBoards {
            results,
            lp: self.lp_changes(&lp_before),
            confirmation: confirmation_of(Some(status)),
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
        if matches!(self.state.layout, LayoutId::Ffa4 | LayoutId::Rr8) {
            return;
        }
        let verified = file_round
            .attempts
            .iter()
            .find(|held| held.status == AttemptStatus::Verified);
        let Some(mut run) = verified.and_then(|held| self.battle(begun, held)) else {
            return;
        };
        run.run_to_end();
        self.count(AttemptStatus::Verified, run.battle());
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
        self.put_out_all(&file.out_at_end);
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

    fn put_out_all(&mut self, slots: &[u8]) {
        for slot in slots {
            put_out(&mut self.state, Slot(*slot));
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

    /// R16.3: whether the match is played for points, with no life points.
    fn is_free_for_all(&self) -> bool {
        self.state.layout == LayoutId::Ffa4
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

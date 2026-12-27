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
//! boards a round has and whether the match is played for points; the
//! battles are created and counted one way, by the rules the live match
//! uses (`match_flow/flow/round_boards.rs`).
//! [`Stepper::battle`] and [`Stepper::count`], and [`Stepper::boards`] and
//! [`Stepper::count_boards`], are the same calls for a caller that knows it
//! has one battle, or a round robin's boards.

mod battle;
#[cfg(test)]
mod tests;

use protocol::event::{LpChange, PairingBoard, PointsChange};
use protocol::match_file::{AttemptStatus, FileAttempt, FilePlan, FileRound};
use protocol::plan::{decode_ban_list, decode_round_plan};
use protocol::{MatchFile, MatchId, Nonce};
use sim::rules::situation::Situation;
use sim::rules::{
    MatchDecision, MatchState, RoundResult, apply_bans, apply_plan, apply_round_result,
    begin_round, match_decision, new_match_with, put_out, record_statistics,
    validate_ban_list_up_to,
};
use sim::{BattleState, LayoutId, Slot, WallLayoutId};

pub use self::battle::BattleRun;
/// A board that was fought: who fought on it, as [`AttemptBoard::pair`]
/// says it, and its battle.
pub use crate::match_flow::Fought;
/// The digest the match file holds for an attempt whose boards are over:
/// a replay compares it with the attempt's `digest` in the file.
pub use crate::match_flow::attempt_digest;
/// The units whose statistics a round counts, from the boards it was
/// fought on.
pub use crate::match_flow::counted;
/// R8.16: the result of a battle that is over, fought on the board of a
/// pair or, with none, by every player.
pub use crate::match_flow::result_on;
use crate::match_flow::{
    boards_of_round, confirmation_of, create_round_battle, deal_round_offer, deal_situation_offer,
    give_gold_of_cards, is_round_robin, match_bans, match_status, points_gained, scores_points,
    seed_for_next_offer,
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
    /// when the round has no battle: a plan of it was not valid, and that
    /// left fewer than two teams in the match (R7.11). With two or more
    /// left the round was fought without the players of `forfeits` (A176),
    /// and these are the nonces of the plans that passed.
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
    /// R20.4: the round seed the next round's offer reads
    /// ([`seed_for_next_offer`]): that of the last attempt the file holds
    /// for the round begun last; 0 before the first round.
    seed_for_offer: u64,
    /// Section 13.11: the situation the file starts from, until its round's
    /// build phase is replayed.
    starts_from: Option<Situation>,
}

impl Stepper {
    /// The match of `file` after its ban phase, or in the build phase of the
    /// situation it starts from (section 13.11). `None` when the file names
    /// a layout or a wall layout that is not one of section 12.5, or a
    /// situation that is refused.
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
        let (situation, state) = match file.start_from_situation().ok()? {
            Some((situation, state)) => (Some(situation), state),
            None => {
                let walls = WallLayoutId(file.walls_in_use);
                (None, new_match_with(layout, walls, file.settings.rules()))
            }
        };
        // R16.3: "Every player starts with 0 points", or with those of the
        // situation (section 13.11), whose players are in slot order too.
        let points = if scores_points(layout) {
            let mut slots: Vec<Slot> = state.players.iter().map(|player| player.slot).collect();
            slots.sort_unstable();
            let points = |slot: Slot| {
                let given = situation.iter().flat_map(|situation| &situation.players);
                given
                    .filter(|player| player.slot == slot)
                    .map(|player| player.points)
                    .sum()
            };
            slots.into_iter().map(|slot| (slot, points(slot))).collect()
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
            seed_for_offer: 0,
            starts_from: situation,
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
    /// and the round then has no battle when that leaves fewer than two
    /// teams in the match. A plan of a player who is out or not in the
    /// match is not looked at.
    ///
    /// Section 16.9: "In a free-for-all and a round robin, a player who is
    /// in the match and has no plan in a round's list is out before the
    /// round's plans are applied", "after the round's offer is worked out,
    /// unless the round's `out_at_build` names them", and "a round robin's
    /// pairs are those of the round's `pairs`".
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
        // Section 13.3: "the first round's build phase begins with the
        // state and the offer the situation gives".
        let situation = self.starts_from.take();
        if situation.is_none() {
            begin_round(&mut self.state);
        }
        if self.state.round != file_round.round {
            return None;
        }
        // Section 13.3: the offer was worked out without the players who
        // were out when the build phase started, whom the file names.
        self.put_out_all(file_round.out_at_build.iter().map(|slot| Slot(*slot)));
        // Section 13.3: "a replay works each round's [offer] out again".
        match situation {
            Some(situation) => {
                deal_situation_offer(&mut self.state, &self.match_id, &situation);
            }
            None => deal_round_offer(&mut self.state, &self.match_id, self.seed_for_offer),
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
        // R20.4: the next round's offer reads the round seed of this
        // round's last attempt, as the live match took it when that
        // attempt's battles were created.
        let last_attempt = file_round
            .attempts
            .last()
            .map_or(0, |attempt| attempt.attempt);
        self.seed_for_offer =
            seed_for_next_offer(&self.match_id, file_round.round, last_attempt, &nonces);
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
            nonces: (forfeits.is_empty() || self.goes_on()).then_some(nonces),
            forfeits,
            pairs,
        })
    }

    /// R7.11: whether two or more teams are left in the match, so that a
    /// round goes on without the players whose plans were not valid.
    fn goes_on(&self) -> bool {
        matches!(match_decision(&self.state), MatchDecision::Undecided)
    }

    /// The battles of `attempt` of the round just begun, in board order,
    /// each as it was created: the round's boards are those
    /// [`boards_of_round`] gives for the pairs the file holds, "those of
    /// the round's `pairs`" (section 16.9). `None` when the round has no
    /// battle: a plan that was not valid ended the match (R7.11), or a
    /// round robin's round has no pairs.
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
        let boards: Vec<AttemptBoard> = boards_of_round(self.state.layout, &begun.pairs)
            .into_iter()
            .map(|pair| self.create(begun.round, attempt.attempt, pair, nonces))
            .collect();
        (!boards.is_empty()).then_some(boards)
    }

    /// One battle of `attempt` of `round`, as [`create_round_battle`]
    /// creates it from the applied plans (R8.14, R16.6), with the fault
    /// injection every battle the stepper hands out goes through.
    fn create(
        &self,
        round: u32,
        attempt: u8,
        pair: Option<PairingBoard>,
        nonces: &[(Slot, Nonce)],
    ) -> AttemptBoard {
        let (seed, battle) = create_round_battle(
            &self.state,
            &self.match_id,
            round,
            attempt,
            pair.as_ref(),
            nonces,
        );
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
            .map(|(pair, battle)| result_on(self.state.layout, pair.as_ref(), battle))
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
            give_gold_of_cards(&mut self.state, boards.iter().copied().zip(&results));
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
                .unwrap_or_else(|| result_on(self.state.layout, None, battle)),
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
    /// Section 16.9: "What a later plan may buy depends on the battles
    /// before it, on their experience (R17.9) and on the gold of cards
    /// (R20.11), so in every mode the verified attempt of each earlier round
    /// is run again first and counted", in a round robin on the boards of
    /// the round's pairs in the file. Nothing is run where the round has no
    /// battle.
    pub(crate) fn count_round(&mut self, begun: &RoundBegun, file_round: &FileRound) {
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
    /// in the match and has no plan in a round's list is out before the
    /// round's plans are applied": the modes in which a match goes on
    /// after a player went out.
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

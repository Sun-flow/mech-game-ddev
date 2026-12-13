//! Replaying a match file (SPECS.md sections 13.3 and 13.5): what
//! `mech-harness run` prints and what `mech-harness verify` finds different.
//!
//! The match file holds every input of the match, so the match state is
//! replayed from `Start`: the ban lists, then each round's plans in slot
//! order, then each attempt's battle; only a verified attempt changes life
//! points (section 7.5). Nothing here panics on what the file holds (R5.5).

use ai::LastRound;
use protocol::MatchFile;
use protocol::hash::{round_seed, state_digest, to_hex};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, MatchOutcome, NOBODY,
};
use protocol::message::{AiBuilder, SeatKind};
use protocol::plan::{decode_ban_list, decode_round_plan, encode_ban_list, encode_round_plan};
use protocol::{Nonce, StateDigest};
use session::match_flow::ban_vote;
use sim::data::rule_constants;
use sim::rules::{
    MatchDecision, MatchState, RoundOutcome, RoundResult, apply_bans, apply_plan,
    apply_round_result, begin_round, match_decision, new_match, put_out, round_result,
    validate_ban_list,
};
use sim::state::{BattleStatus, TickFrame, create_battle, step, write_state_bytes};
use sim::{BattleState, LayoutId, Slot, TeamId, WallLayoutId};

/// R6.28: a digest is taken after every tick whose new tick count is a
/// multiple of this.
const DIGEST_EVERY: u32 = 30;

/// What a replay gave: the lines `run` prints, and every difference from
/// what the file recorded, which `verify` reports.
#[derive(Default)]
pub struct Replay {
    /// The output of `run`, each line with its line ending.
    pub lines: String,
    /// One sentence per difference, in the order found.
    pub differences: Vec<String>,
}

/// The match file cannot be replayed to its end: its rounds do not follow
/// from `Start`, or its layout is not one of section 12.5.
pub struct CannotReplay {
    /// The lines of `run` for the part that could be replayed: every line
    /// before the round that does not follow, and no `end` line.
    pub lines: String,
}

/// Replays `file` from `Start` to its last round.
pub fn replay(file: &MatchFile) -> Result<Replay, CannotReplay> {
    let nothing_replayed = || CannotReplay {
        lines: String::new(),
    };
    let layout = LayoutId::from_number(file.layout).ok_or_else(nothing_replayed)?;
    if file.walls_in_use > WallLayoutId::MAX {
        return Err(nothing_replayed());
    }
    let mut replaying = Replaying {
        file,
        state: new_match(layout, WallLayoutId(file.walls_in_use)),
        last_rounds: Vec::new(),
        out: Replay::default(),
    };
    replaying.ban_phase();
    for file_round in &file.rounds {
        if !replaying.round(file_round) {
            return Err(CannotReplay {
                lines: replaying.out.lines,
            });
        }
    }
    replaying.check_life_point_decision();
    replaying.end_line();
    Ok(replaying.out)
}

/// A replay in progress.
struct Replaying<'a> {
    file: &'a MatchFile,
    /// The match state as the clients held it.
    state: MatchState,
    /// R8.33: per AI seat's slot, what its builder knows of the last round
    /// that counted.
    last_rounds: Vec<(Slot, LastRound)>,
    out: Replay,
}

impl Replaying<'_> {
    /// R8.29, R16.10 and R7.11: each ban list, in slot order, is validated;
    /// a player whose list is not valid is out, and gets a `forfeit` line
    /// for round 0; the vote over the valid lists is applied. "The AI's pick
    /// list is always empty."
    fn ban_phase(&mut self) {
        let mut lists = Vec::new();
        for ban in &self.file.bans {
            let slot = Slot(ban.slot);
            if !self.is_in(slot) {
                continue;
            }
            if self.builder_of(slot).is_some() && ban.plan != encode_ban_list(&[]) {
                self.differ(format!(
                    "the ban list of the AI in slot {} is not its own",
                    ban.slot
                ));
            }
            let picks = decode_ban_list(&ban.plan)
                .ok()
                .and_then(|numbers| validate_ban_list(&numbers).ok());
            match picks {
                Some(picks) => lists.push(picks),
                None => self.forfeit(0, slot),
            }
        }
        // R16.10: the vote over the valid lists is what is banned.
        apply_bans(&mut self.state, &ban_vote(&self.file.match_id, &lists));
    }

    /// One round: its build phase, then each of its attempts. False, with
    /// nothing replayed, when the round's number is not the next one.
    fn round(&mut self, file_round: &FileRound) -> bool {
        begin_round(&mut self.state);
        if self.state.round != file_round.round {
            return false;
        }
        self.check_ai_plans(file_round);
        let Some(nonces) = self.apply_plans(file_round) else {
            if !file_round.attempts.is_empty() {
                self.differ(format!(
                    "round {} has a battle although a plan is not valid",
                    file_round.round
                ));
            }
            return true;
        };
        for attempt in &file_round.attempts {
            self.attempt(file_round.round, attempt, &nonces);
        }
        true
    }

    /// Section 13.3: "a replay also produces them again from R8.31, with the
    /// seat's `builder`, and compares". The AI plans from the state at the
    /// start of the build phase, before any plan of the round is applied.
    fn check_ai_plans(&mut self, file_round: &FileRound) {
        for revealed in &file_round.plans {
            let slot = Slot(revealed.slot);
            let Some(builder) = self.builder_of(slot) else {
                continue;
            };
            if !self.is_in(slot) {
                continue;
            }
            let expected = ai::plan_round(
                &self.state,
                &self.file.match_id,
                slot,
                builder,
                &self.last_round_of(slot),
            );
            if revealed.plan != encode_round_plan(&expected) {
                self.differ(format!(
                    "the plan of the AI in slot {} in round {} is not its builder's",
                    revealed.slot, file_round.round
                ));
            }
        }
    }

    /// R7.9 and R7.11: each revealed plan, in slot order, is decoded,
    /// validated and applied; a player whose plan is not valid is out and
    /// gets a `forfeit` line. The nonces of the plans applied, in slot
    /// order, or `None` when a plan was not valid and no battle is run.
    fn apply_plans(&mut self, file_round: &FileRound) -> Option<Vec<Nonce>> {
        let mut nonces = Vec::new();
        let mut all_valid = true;
        for revealed in &file_round.plans {
            let slot = Slot(revealed.slot);
            if !self.is_in(slot) {
                continue;
            }
            if self.apply_plan(slot, revealed) {
                nonces.push(revealed.nonce);
            } else {
                all_valid = false;
                self.forfeit(file_round.round, slot);
            }
        }
        all_valid.then_some(nonces)
    }

    /// Whether the plan of `revealed` decodes and is valid; if so it is
    /// applied.
    fn apply_plan(&mut self, slot: Slot, revealed: &FilePlan) -> bool {
        decode_round_plan(&revealed.plan)
            .ok()
            .is_some_and(|plan| apply_plan(&mut self.state, slot, &plan).is_ok())
    }

    /// One attempt of a round: its battle, its digest lines and, unless it
    /// never finished, its result line and the comparison with the file.
    fn attempt(&mut self, round: u32, attempt: &FileAttempt, nonces: &[Nonce]) {
        let seed = round_seed(&self.file.match_id, round, attempt.attempt, nonces);
        let battle = create_battle(&self.state, seed);
        // Section 13.5: "An attempt with `status` 4 is run to the tick the
        // file records and gets `digest` lines but no `result` line."
        let unfinished = attempt.status == AttemptStatus::NotFinished;
        let stop_at = unfinished.then_some(attempt.final_tick);
        let fought = self.fight(battle, round, attempt.attempt, stop_at);
        if unfinished {
            return;
        }
        let Fought {
            battle,
            final_digest,
        } = fought;
        if battle.tick != attempt.final_tick || final_digest != attempt.digest {
            self.differ(format!(
                "round {round} attempt {}: the replay ends at tick {} with digest {}, the file has tick {} with digest {}",
                attempt.attempt,
                battle.tick,
                to_hex(&final_digest.0),
                attempt.final_tick,
                to_hex(&attempt.digest.0),
            ));
        }
        let result = round_result(&battle);
        // "Life points change only after an attempt with `status` 1."
        if attempt.status == AttemptStatus::Verified {
            apply_round_result(&mut self.state, &result);
            self.remember_for_the_ai(&battle, &result);
        }
        self.result_line(round, attempt.attempt, &result);
    }

    /// Runs `battle` until it is over, or until its tick count reaches
    /// `stop_at`, writing a digest line for each tick of R6.28.
    fn fight(
        &mut self,
        mut battle: BattleState,
        round: u32,
        attempt: u8,
        stop_at: Option<u32>,
    ) -> Fought {
        let mut bytes = Vec::new();
        let mut frame = TickFrame::default();
        let mut digest = digest_of(&battle, &mut bytes);
        self.digest_line(round, attempt, 0, &digest);
        let mut over = false;
        for _ in 0..rule_constants().longest_battle_ticks {
            if over || stop_at.is_some_and(|tick| battle.tick >= tick) {
                break;
            }
            over = step(&mut battle, &mut frame) == BattleStatus::Over;
            if over || battle.tick.is_multiple_of(DIGEST_EVERY) {
                digest = digest_of(&battle, &mut bytes);
                self.digest_line(round, attempt, battle.tick, &digest);
            }
        }
        if !over {
            digest = digest_of(&battle, &mut bytes);
        }
        Fought {
            battle,
            final_digest: digest,
        }
    }

    /// R8.33: after a round that counted, every AI seat remembers it.
    fn remember_for_the_ai(&mut self, battle: &BattleState, result: &RoundResult) {
        for seat in &self.file.seats {
            if seat.kind != SeatKind::Ai {
                continue;
            }
            let slot = Slot(seat.slot);
            let Some(player) = self.state.player(slot) else {
                continue;
            };
            let known = LastRound::of_battle(battle, result, player.team);
            match self.last_rounds.iter_mut().find(|(held, _)| *held == slot) {
                Some((_, last)) => *last = known,
                None => self.last_rounds.push((slot, known)),
            }
        }
    }

    /// Section 13.5: "where the file says the match was decided on life
    /// points, that the replayed life points decide it the same way". Life
    /// points are the reason only of a win (R8.30; section 13.3, field 9): a
    /// draw because every player is out is "both out", so a draw recorded as
    /// decided on life points is a difference whatever the replay gives.
    fn check_life_point_decision(&mut self) {
        if self.file.reason != FileEndReason::LifePoints {
            return;
        }
        if self.file.outcome == MatchOutcome::Draw {
            self.differ(
                "the file records a draw decided on life points, but life points decide only a win; a draw is \"both out\""
                    .to_string(),
            );
            return;
        }
        let replayed = match_decision(&self.state);
        let recorded = match self.file.outcome {
            MatchOutcome::Won if self.file.winner_team != NOBODY => {
                Some(MatchDecision::Won(TeamId(self.file.winner_team)))
            }
            _ => None,
        };
        if recorded != Some(replayed) {
            self.differ(format!(
                "the file says the match was decided on life points, but the replayed life points give {}",
                decision_words(replayed)
            ));
        }
    }

    /// `digest ROUND ATTEMPT TICK HEX`.
    fn digest_line(&mut self, round: u32, attempt: u8, tick: u32, digest: &StateDigest) {
        self.out.lines.push_str(&format!(
            "digest {round} {attempt} {tick} {}\n",
            to_hex(&digest.0)
        ));
    }

    /// `result ROUND ATTEMPT OUTCOME WINNER_TEAM LP...`, with every player's
    /// life points after the round in slot order.
    fn result_line(&mut self, round: u32, attempt: u8, result: &RoundResult) {
        let outcome = match result.outcome {
            RoundOutcome::Win => "win",
            RoundOutcome::Draw => "draw",
            RoundOutcome::Timeout => "timeout",
        };
        let winner = result
            .winner_team
            .map_or_else(|| "-".to_string(), |team| team.0.to_string());
        let mut players: Vec<(Slot, i32)> = self
            .state
            .players
            .iter()
            .map(|player| (player.slot, player.lp))
            .collect();
        players.sort_by_key(|(slot, _)| *slot);
        let lp: String = players.iter().map(|(_, lp)| format!(" {lp}")).collect();
        self.out.lines.push_str(&format!(
            "result {round} {attempt} {outcome} {winner}{lp}\n"
        ));
    }

    /// `forfeit ROUND SLOT invalid_plan`, and the player is out (R7.11).
    fn forfeit(&mut self, round: u32, slot: Slot) {
        self.out
            .lines
            .push_str(&format!("forfeit {round} {} invalid_plan\n", slot.0));
        put_out(&mut self.state, slot);
    }

    /// The last line, `end OUTCOME WINNER_TEAM REASON`, read from field 9.
    fn end_line(&mut self) {
        let file = self.file;
        let line = match file.outcome {
            MatchOutcome::NotFinished => "end unfinished - -\n".to_string(),
            MatchOutcome::NotVerified => "end not_verified - not_verified\n".to_string(),
            MatchOutcome::Won | MatchOutcome::Draw => {
                let outcome = if file.outcome == MatchOutcome::Won {
                    "win"
                } else {
                    "draw"
                };
                let winner = if file.winner_team == NOBODY {
                    "-".to_string()
                } else {
                    file.winner_team.to_string()
                };
                let reason = match file.reason {
                    FileEndReason::None => "-",
                    FileEndReason::LifePoints => "lp",
                    FileEndReason::Surrender => "surrender",
                    FileEndReason::Forfeit => "forfeit",
                    FileEndReason::BothOut => "both_out",
                    FileEndReason::BothInvalid => "both_invalid",
                };
                format!("end {outcome} {winner} {reason}\n")
            }
        };
        self.out.lines.push_str(&line);
    }

    /// The builder of the AI seat in `slot`, or `None` for a person or a
    /// slot with no seat.
    fn builder_of(&self, slot: Slot) -> Option<AiBuilder> {
        self.file
            .seats
            .iter()
            .find(|seat| seat.slot == slot.0 && seat.kind == SeatKind::Ai)
            .map(|seat| seat.builder)
    }

    /// What the AI in `slot` knows of the last round that counted.
    fn last_round_of(&self, slot: Slot) -> LastRound {
        self.last_rounds
            .iter()
            .find(|(held, _)| *held == slot)
            .map(|(_, last)| *last)
            .unwrap_or_default()
    }

    /// Whether the player in `slot` is in the match and not out.
    fn is_in(&self, slot: Slot) -> bool {
        self.state.player(slot).is_some_and(|player| !player.out)
    }

    fn differ(&mut self, difference: String) {
        self.out.differences.push(difference);
    }
}

/// A battle as the replay left it, with the digest of its last state.
struct Fought {
    battle: BattleState,
    final_digest: StateDigest,
}

/// R6.27: the digest of `state`; `bytes` is reused for its canonical bytes.
fn digest_of(state: &BattleState, bytes: &mut Vec<u8>) -> StateDigest {
    bytes.clear();
    write_state_bytes(state, bytes);
    state_digest(bytes)
}

/// A match decision in the words of the event log.
fn decision_words(decision: MatchDecision) -> String {
    match decision {
        MatchDecision::Undecided => "no decision".to_string(),
        MatchDecision::Won(team) => format!("a win for team {}", team.0),
        MatchDecision::Draw => "a draw".to_string(),
    }
}

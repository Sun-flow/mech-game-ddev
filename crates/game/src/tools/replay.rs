//! Replaying a match file in the game (SPECS.md section 13.3, "Replaying in
//! the game").
//!
//! `mech-game --replay FILE` shows the file's battles on the Battle screen,
//! in order, one per round: the attempt that counted, or the last one. The
//! view is that of slot 0, with the players named as the file names its
//! seats, an empty name as "Player" and the slot number plus 1 (A133).
//! After each battle the Result screen shows that round's result and the
//! status the file recorded, for 4 s or until Continue; after the last round
//! Game over shows the file's outcome, with one button: "Back to replays"
//! for a replay started from the Replays screen (section 10.16), otherwise
//! Main menu. The escape menu pauses the replay, as against the AI, and its
//! Leave leaves the replay, back to where it was started. There is no sync
//! line.
//!
//! Both screens show the same charts as a live match (Q223): the Result
//! screen "Damage this round" (section 10.7) and Game over the match
//! statistics (section 10.8). The replay works them out from the battles it
//! plays, with the functions `session` uses in a match, so the two cannot
//! differ. A round that did not count shows no chart and is a gap.
//!
//! The match state is replayed from `Start` as the harness does it: the ban
//! lists, then each round's plans in slot order; only a verified attempt
//! changes life points (section 7.5). Every battle goes through the fault
//! injection of `--debug-corrupt` (section 13.7). Nothing here panics on what
//! the file holds (R5.5).
//!
//! The larger battles (section 16.9, "Replaying in the game"): a replay of
//! a free-for-all shows the points it works out (R16.3); a replay of a
//! round robin takes each round's pairs from the file and runs every board
//! of it together, which `replay/boards.rs` holds, and shows them with the
//! tabs from slot 0's view (section 16.8). Game over shows the placings the
//! file holds. The players of an attempt's `out` are put out before its
//! battle is created, and those of `out_at_end` after the last round, so
//! the replay matches the match also when a player went out mid-round.

use std::path::Path;

use protocol::event::{LpChange, PairingBoard, Placing, PointsChange};
use protocol::hash::round_seed;
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FilePlan, FileRound, NOBODY, decode_match_file,
};
use protocol::message::BattleSpeed;
use protocol::plan::{decode_ban_list, decode_round_plan};
use protocol::{MatchFile, Nonce};
use session::Command;
use session::match_flow::{BattlePacer, at_battle_start, ban_vote, damage_rows, points_gained};
use session::view::{
    BattleView, Confirmation, DamageRow, GameOverView, MatchCheck, MatchEnd, MatchView, OnlineView,
    OutHow, PhaseView, Place, PlayMode, PlayerView, ResultClock, ResultView, RoundBoards,
    RoundCheck, RoundStatistics, RoundSummary, TickDigest, View, WentOut,
};
use sim::rules::{
    MatchState, RoundResult, apply_bans, apply_plan, apply_round_result, begin_round, new_match,
    put_out, record_statistics, round_result, validate_ban_list,
};
use sim::state::create_battle;
use sim::{BattleState, LayoutId, Slot, TeamId, WallLayoutId};

use super::runner::{Advanced, Runner};
use super::views::{player_name, quiet_escape};

mod boards;
#[cfg(test)]
mod tests;

use boards::{BoardDone, BoardsShown};

/// Section 13.3: the Result screen shows "for 4 s or until Continue".
pub const RESULT_MS: u32 = session::FLOW_CONSTANTS.result_screen_ms;

/// Reads a match file for the replay: `None` when its bytes are not a match
/// file or its `game_version` is not `game_version` ("its rules may
/// differ"). The bytes come from a file and are not trusted (R5.5).
pub fn read_match_file(bytes: &[u8], game_version: &str) -> Option<MatchFile> {
    let file = decode_match_file(bytes).ok()?;
    (file.game_version == game_version).then_some(file)
}

/// Reads the match file at `path`; `None` when it cannot be read.
pub fn load(path: &Path, game_version: &str) -> Option<MatchFile> {
    let bytes = std::fs::read(path).ok()?;
    read_match_file(&bytes, game_version)
}

/// What a command of the interface did to the replay.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    /// The replay goes on.
    Stays,
    /// The escape menu's Leave, or Game over's Main menu or Back to
    /// replays: back to the Replays screen or the main menu, whichever
    /// started the replay.
    Leaves,
}

/// A replay in progress.
#[derive(Debug)]
pub struct Replay {
    file: MatchFile,
    corrupt_tick: Option<u32>,
    /// The match state as the clients held it.
    state: MatchState,
    /// The index in the file of the next round to start.
    next_round: usize,
    stage: Stage,
    speed: BattleSpeed,
    paused: bool,
    summaries: Vec<RoundSummary>,
    /// The match statistics (UI11, section 10.8): one entry per round that
    /// reached a battle, as a match keeps them.
    statistics: Vec<RoundStatistics>,
    last_round: Option<RoundCheck>,
    match_check: Option<MatchCheck>,
    last_digest: Option<TickDigest>,
    /// R16.3: every player's points in a free-for-all, in slot order, as
    /// the replay has worked them out so far; empty in every other match.
    points: Vec<(Slot, u32)>,
    /// R16.11: when and how each player went out, as far as a replay can
    /// know (section 16.9): on life points, with the round.
    went_out: Vec<(Slot, WentOut)>,
    /// R16.11: the placings the file holds, for Game over.
    placings: Vec<Placing>,
    /// R16.4 and R16.5: the pairs of the round being shown, in board order,
    /// as the file holds them (section 16.9).
    pairs: Vec<PairingBoard>,
    /// Every round of a round robin that reached a battle, with how each
    /// board ended: the Rounds panel of Game over (section 16.8).
    robin_rounds: Vec<RoundBoards>,
}

/// Where the replay stands.
#[derive(Debug)]
enum Stage {
    /// A battle on the Battle screen.
    Battle(Box<Shown>),
    /// The boards of a round-robin round on the Battle screen (R16.7).
    Boards(Box<BoardsShown>),
    /// Its Result screen.
    Result(Box<Resulted>),
    /// Game over.
    GameOver,
    /// The file decodes, but its rounds do not follow from `Start` (its
    /// rounds out of order, for example): the replay ends there.
    Broken,
}

/// A battle being shown.
#[derive(Debug)]
struct Shown {
    round: u32,
    attempt: FileAttempt,
    runner: Runner,
}

/// The Result screen of a battle.
#[derive(Debug)]
struct Resulted {
    round: u32,
    attempt: u8,
    battle: BattleState,
    result: RoundResult,
    lp: Vec<LpChange>,
    /// The rows of "Damage this round" (UI10); `None` for a round that did
    /// not count, which shows no chart (section 10.7).
    damage: Option<Vec<DamageRow>>,
    /// In a free-for-all, every player's points before and after the round
    /// (R16.3); `None` in every other match.
    points: Option<Vec<PointsChange>>,
    /// In a round robin, every board of the round in its final state, in
    /// board order, and the index of the one in view; empty otherwise.
    boards: Vec<BoardDone>,
    shown: usize,
    confirmation: Confirmation,
    left_ms: u32,
}

impl Replay {
    /// Starts the replay of `file` at its first battle. `corrupt_tick` is
    /// the fault injection of `--debug-corrupt`.
    pub fn start(file: MatchFile, corrupt_tick: Option<u32>) -> Replay {
        let layout = LayoutId::from_number(file.layout);
        let walls_known = file.walls_in_use <= WallLayoutId::MAX;
        let state = new_match(
            layout.unwrap_or(LayoutId::Duel),
            WallLayoutId(file.walls_in_use.min(WallLayoutId::MAX)),
        );
        // R16.3: "Every player starts with 0 points."
        let points = if layout == Some(LayoutId::Ffa4) {
            let mut slots: Vec<Slot> = state.players.iter().map(|player| player.slot).collect();
            slots.sort_unstable();
            slots.into_iter().map(|slot| (slot, 0)).collect()
        } else {
            Vec::new()
        };
        let placings = file
            .placings
            .iter()
            .map(|placing| Placing {
                player: Slot(placing.player),
                place: placing.place,
            })
            .collect();
        let mut replay = Replay {
            file,
            corrupt_tick,
            state,
            next_round: 0,
            stage: Stage::Broken,
            speed: BattleSpeed::X1,
            paused: false,
            summaries: Vec::new(),
            statistics: Vec::new(),
            last_round: None,
            match_check: None,
            last_digest: None,
            points,
            went_out: Vec::new(),
            placings,
            pairs: Vec::new(),
            robin_rounds: Vec::new(),
        };
        if layout.is_some() && walls_known {
            replay.apply_ban_lists();
            replay.next_battle();
        }
        replay
    }

    /// Whether the file could not be replayed to the end: the game goes to
    /// the Replays screen or the main menu, whichever started the replay,
    /// with "That match file could not be read.", as the
    /// harness prints that sentence after what it could replay.
    pub fn is_broken(&self) -> bool {
        matches!(self.stage, Stage::Broken)
    }

    /// One frame: the ticks of the battle that are due at the speed chosen
    /// (at most 8, as in a match), or the Result screen's countdown. While
    /// the escape menu has it paused, no time passes.
    pub fn advance(&mut self, elapsed_ms: u64) -> Advanced {
        let speed = if self.paused { 0 } else { self.speed as u32 };
        match &mut self.stage {
            Stage::Battle(shown) => {
                let stop_at = unfinished_stop(&shown.attempt);
                let advanced = shown.runner.advance(
                    elapsed_ms,
                    speed,
                    BattlePacer::MAX_TICKS_PER_FRAME,
                    stop_at,
                );
                self.last_digest = Some(shown.runner.last_digest());
                if shown.runner.is_done(stop_at) {
                    self.end_battle();
                }
                advanced
            }
            Stage::Boards(shown) => {
                let advanced = shown.advance(&self.state, elapsed_ms, speed);
                self.last_digest = shown.last_digest();
                if shown.is_done() {
                    self.end_boards();
                }
                advanced
            }
            Stage::Result(resulted) => {
                if !self.paused {
                    let elapsed = u32::try_from(elapsed_ms).unwrap_or(u32::MAX);
                    resulted.left_ms = resulted.left_ms.saturating_sub(elapsed);
                    if resulted.left_ms == 0 {
                        self.next_battle();
                    }
                }
                Advanced::default()
            }
            Stage::GameOver | Stage::Broken => Advanced::default(),
        }
    }

    /// A command of the interface: the speed buttons act at once, the
    /// escape menu pauses, Continue ends the Result screen, and Leave (the
    /// escape menu's, or Main menu on Game over) leaves the replay. The rest
    /// changes nothing.
    pub fn command(&mut self, command: &Command) -> Answer {
        match command {
            Command::Leave => return Answer::Leaves,
            Command::SetPaused(paused) => self.paused = *paused,
            Command::SetSpeed(speed) => self.speed = *speed,
            Command::Continue => {
                if matches!(self.stage, Stage::Result(_)) {
                    self.next_battle();
                }
            }
            _ => tracing::debug!("a command that does nothing in a replay"),
        }
        Answer::Stays
    }

    /// The view of the replay: the place is a match in Battle, Result or
    /// Game over, with `PlayMode::Replay`. `None` once it is broken.
    pub fn view(&self) -> Option<View<'_>> {
        let phase = match &self.stage {
            Stage::Battle(shown) => PhaseView::Battle(BattleView {
                round: shown.round,
                attempt: shown.attempt.attempt,
                battle: shown.runner.battle(),
                previous_positions: shown.runner.previous_positions(),
                tick_fraction: shown.runner.tick_fraction(self.speed as u32),
                speed_in_use: self.speed,
            }),
            Stage::Boards(shown) => PhaseView::Battle(shown.battle_view(self.speed)?),
            Stage::Result(resulted) => PhaseView::Result(ResultView {
                round: resulted.round,
                attempt: resulted.attempt,
                battle: &resulted.battle,
                result: &resulted.result,
                lp: &resulted.lp,
                points: resulted.points.as_deref(),
                confirmation: resulted.confirmation,
                damage: resulted.damage.as_deref(),
                clock: ResultClock::Running {
                    left_ms: resulted.left_ms,
                },
            }),
            Stage::GameOver => PhaseView::GameOver(GameOverView {
                end: self.match_end(),
                rounds: &self.summaries,
                statistics: &self.statistics,
                rematch_available: false,
                placings: &self.placings,
            }),
            Stage::Broken => return None,
        };
        Some(View {
            place: Place::Match(MatchView {
                mode: PlayMode::Replay,
                match_id: self.file.match_id,
                local_slot: Slot(0),
                players: self.players(),
                state: &self.state,
                phase,
                escape: quiet_escape(),
                paused: self.paused,
                last_digest: self.last_digest,
                last_round: self.last_round,
                match_check: self.match_check,
                round_robin: self.round_robin_view(),
            }),
            online: OnlineView::default(),
        })
    }

    /// The players, from the file's seats: named as the file names them,
    /// an empty name as "Player" and the slot number plus 1 (section 13.3,
    /// A133), each at the replay's speed.
    fn players(&self) -> Vec<PlayerView<'_>> {
        self.file
            .seats
            .iter()
            .map(|seat| PlayerView {
                slot: Slot(seat.slot),
                team: TeamId(seat.team),
                kind: seat.kind,
                name: if seat.name.is_empty() {
                    player_name(seat.slot)
                } else {
                    &seat.name
                },
                colour: seat.colour,
                speed: self.speed,
                wants_rematch: false,
                gone: false,
                points: self.points_of(Slot(seat.slot)),
                went_out: self.went_out_of(Slot(seat.slot)),
            })
            .collect()
    }

    /// R16.3: the points of the player in `slot` so far; 0 outside a
    /// free-for-all.
    fn points_of(&self, slot: Slot) -> u32 {
        self.points
            .iter()
            .find(|(held, _)| *held == slot)
            .map_or(0, |(_, points)| *points)
    }

    /// Section 16.9: "Of how each player went out it shows what a replay
    /// can know: a player out on life points, with the round; and the
    /// player of the file's `out_slot`, with the last round of the file",
    /// once the replay is on Game over. "A player who surrendered or
    /// forfeited earlier in a match that went on is shown as out with no
    /// such line."
    fn went_out_of(&self, slot: Slot) -> Option<WentOut> {
        let on_life_points = self
            .went_out
            .iter()
            .find(|(held, _)| *held == slot)
            .map(|(_, out)| *out);
        if on_life_points.is_some() {
            return on_life_points;
        }
        let file = &self.file;
        let named = matches!(self.stage, Stage::GameOver) && file.out_slot == slot.0;
        let how = match file.reason {
            FileEndReason::Surrender => OutHow::Surrender,
            FileEndReason::Forfeit => OutHow::Forfeit(file.out_reason),
            _ => return None,
        };
        named.then(|| WentOut {
            round: file.rounds.last().map_or(0, |round| round.round),
            how,
        })
    }

    /// R16.11: every player the life points have put out and who is not
    /// noted yet went out "after round n (on LP, R8.30)".
    fn note_out_on_life_points(&mut self, round: u32) {
        for player in &self.state.players {
            if player.out && player.lp <= 0 && !self.went_out.iter().any(|(s, _)| *s == player.slot)
            {
                self.went_out.push((
                    player.slot,
                    WentOut {
                        round,
                        how: OutHow::LifePoints,
                    },
                ));
            }
        }
    }

    /// Section 16.9: in the larger battles "a player who is in the match
    /// and has no plan in a round's list is out from the start of that
    /// round". A duel's file ends in the round a player goes out.
    fn put_out_the_planless(&mut self, file_round: &FileRound) {
        if !matches!(self.state.layout, LayoutId::Ffa4 | LayoutId::Rr8) {
            return;
        }
        let planless: Vec<Slot> = self
            .state
            .players
            .iter()
            .filter(|player| !player.out)
            .map(|player| player.slot)
            .filter(|slot| !file_round.plans.iter().any(|plan| plan.slot == slot.0))
            .collect();
        for slot in planless {
            put_out(&mut self.state, slot);
        }
    }

    /// Field 9 of the file: how the match ended.
    fn match_end(&self) -> MatchEnd {
        let file = &self.file;
        MatchEnd {
            outcome: file.outcome,
            winner_team: (file.winner_team != NOBODY).then_some(TeamId(file.winner_team)),
            reason: file.reason,
            out_slot: (file.out_slot != NOBODY).then_some(Slot(file.out_slot)),
            out_reason: file.out_reason,
            round: file.rounds.last().map_or(0, |round| round.round),
        }
    }

    /// R8.29, R16.10 and R7.11: each ban list, in slot order, is validated;
    /// a player whose list is not valid is out; the vote is applied.
    fn apply_ban_lists(&mut self) {
        let mut lists = Vec::new();
        for ban in &self.file.bans {
            let slot = Slot(ban.slot);
            if !is_in(&self.state, slot) {
                continue;
            }
            let picks = decode_ban_list(&ban.plan)
                .ok()
                .and_then(|numbers| validate_ban_list(&numbers).ok());
            match picks {
                Some(picks) => lists.push(picks),
                None => put_out(&mut self.state, slot),
            }
        }
        // R16.10: the vote over the valid lists is what is banned.
        apply_bans(&mut self.state, &ban_vote(&self.file.match_id, &lists));
    }

    /// Starts the battle of the next round that has one, or Game over after
    /// the last round. A round whose plans were not all valid has no battle.
    fn next_battle(&mut self) {
        while let Some(file_round) = self.file.rounds.get(self.next_round).cloned() {
            self.next_round += 1;
            begin_round(&mut self.state);
            if self.state.round != file_round.round {
                self.stage = Stage::Broken;
                return;
            }
            self.put_out_the_planless(&file_round);
            // Section 16.9: "A round robin's pairs are those of the round's
            // `pairs`; a replay works none out", and a round with an
            // attempt and no pairs cannot be replayed.
            let round_robin = self.state.layout == LayoutId::Rr8;
            if round_robin {
                if file_round.pairs.is_empty() && !file_round.attempts.is_empty() {
                    self.stage = Stage::Broken;
                    return;
                }
                self.pairs = file_round
                    .pairs
                    .iter()
                    .map(|pair| PairingBoard::from(*pair))
                    .collect();
            }
            let Some(nonces) = self.apply_plans(&file_round) else {
                continue;
            };
            let Some(attempt) = shown_attempt(&file_round) else {
                continue;
            };
            // Section 16.9: "Before a replay creates an attempt's battle or
            // boards, it puts out every player of that attempt's `out` who
            // is not out yet."
            for slot in &attempt.out {
                put_out(&mut self.state, Slot(*slot));
            }
            if round_robin {
                if self.begin_boards(file_round.round, attempt, &nonces) {
                    return;
                }
                continue;
            }
            let nonces: Vec<Nonce> = nonces.iter().map(|(_, nonce)| *nonce).collect();
            let seed = round_seed(
                &self.file.match_id,
                file_round.round,
                attempt.attempt,
                &nonces,
            );
            // Section 10.8: the round's entry in the match statistics, as it
            // stands when the battle starts; its damage is added when the
            // round counts.
            self.statistics
                .push(at_battle_start(&self.state, file_round.round));
            let battle = create_battle(&self.state, seed);
            let runner = Runner::new(battle, self.corrupt_tick);
            self.last_digest = Some(runner.last_digest());
            self.stage = Stage::Battle(Box::new(Shown {
                round: file_round.round,
                attempt,
                runner,
            }));
            return;
        }
        // Section 16.9: "After the last round it puts out every player of
        // `out_at_end`."
        for slot in self.file.out_at_end.clone() {
            put_out(&mut self.state, Slot(slot));
        }
        self.stage = Stage::GameOver;
    }

    /// R7.9 and R7.11: each revealed plan, in slot order, is decoded,
    /// validated and applied; a player whose plan is not valid is out. The
    /// nonces of the plans applied, each with its player, or `None` when a
    /// plan was not valid and no battle is run.
    fn apply_plans(&mut self, file_round: &FileRound) -> Option<Vec<(Slot, Nonce)>> {
        let mut nonces = Vec::new();
        let mut all_valid = true;
        for revealed in &file_round.plans {
            let slot = Slot(revealed.slot);
            if !is_in(&self.state, slot) {
                continue;
            }
            if apply_revealed(&mut self.state, slot, revealed) {
                nonces.push((slot, revealed.nonce));
            } else {
                all_valid = false;
                put_out(&mut self.state, slot);
            }
        }
        all_valid.then_some(nonces)
    }

    /// The battle shown is over, or has reached the tick at which the file
    /// says it stopped. Its result and status go to the Result screen; a
    /// battle that never finished has no Result screen, and the replay goes
    /// on to what follows it (Game over: such an attempt is the match's
    /// last).
    fn end_battle(&mut self) {
        let Stage::Battle(shown) = std::mem::replace(&mut self.stage, Stage::GameOver) else {
            return;
        };
        let Shown {
            round,
            attempt,
            runner,
        } = *shown;
        let status = attempt.status;
        if status == AttemptStatus::NotFinished {
            self.summaries.push(RoundSummary {
                round,
                outcome: None,
                winner_team: None,
                status,
            });
            self.next_battle();
            return;
        }
        let digest = runner.digest_now();
        let battle = runner.into_battle();
        if battle.tick != attempt.final_tick || digest != attempt.digest {
            tracing::warn!(
                round,
                attempt = attempt.attempt,
                "the replayed battle does not end as the match file recorded"
            );
        }
        let result = round_result(&battle);
        // Sections 10.7 and 10.8: only a round that counts has a chart and
        // its damage in the match statistics; any other shows no chart and
        // "shows as a gap", because those statistics are discarded (Q223).
        let damage = (status == AttemptStatus::Verified).then(|| damage_rows(&self.state, &battle));
        if let Some(entry) = self.statistics.last_mut() {
            entry.damage.clone_from(&damage);
        }
        let free_for_all = self.state.layout == LayoutId::Ffa4;
        let before = life_points(&self.state);
        let points_before = self.points.clone();
        // "Life points change only after an attempt with status 1", and so
        // do the points of a free-for-all (R16.3).
        if status == AttemptStatus::Verified {
            // Section 10.8: the best packs of the match come from the
            // rounds that counted, as in a live match (A117).
            record_statistics(&mut self.state, &battle);
            if free_for_all {
                for gain in points_gained(&battle) {
                    if let Some((_, points)) = self
                        .points
                        .iter_mut()
                        .find(|(slot, _)| *slot == gain.player)
                    {
                        *points = points.saturating_add(gain.points);
                    }
                }
            } else {
                apply_round_result(&mut self.state, &result);
                self.note_out_on_life_points(round);
            }
        }
        // R16.3: "no player has LP" in a free-for-all: its Result screen
        // shows the points, of every player of the match in slot order.
        let lp = if free_for_all {
            Vec::new()
        } else {
            lp_changes(&before, &life_points(&self.state))
        };
        let points = free_for_all.then(|| {
            points_before
                .iter()
                .map(|&(player, before)| PointsChange {
                    player,
                    before,
                    after: self.points_of(player),
                })
                .collect()
        });
        self.summaries.push(RoundSummary {
            round,
            outcome: Some(result.outcome),
            winner_team: result.winner_team,
            status,
        });
        self.last_round = Some(RoundCheck {
            round,
            attempt: attempt.attempt,
            status,
            digest,
        });
        self.match_check = Some(MatchCheck {
            status: match_status(&self.summaries),
            digest,
        });
        self.stage = Stage::Result(Box::new(Resulted {
            round,
            attempt: attempt.attempt,
            battle,
            result,
            lp,
            damage,
            points,
            boards: Vec::new(),
            shown: 0,
            confirmation: confirmation_of(status),
            left_ms: RESULT_MS,
        }));
    }
}

/// Every player's life points before and after, in slot order.
fn lp_changes(before: &[(Slot, i32)], after: &[(Slot, i32)]) -> Vec<LpChange> {
    before
        .iter()
        .map(|&(player, before)| LpChange {
            player,
            before,
            after: after
                .iter()
                .find(|(slot, _)| *slot == player)
                .map_or(before, |(_, after)| *after),
        })
        .collect()
}

/// Section 13.3: the attempt of a round that is shown: "the attempt that
/// counted, or the last one".
fn shown_attempt(file_round: &FileRound) -> Option<FileAttempt> {
    file_round
        .attempts
        .iter()
        .find(|attempt| attempt.status == AttemptStatus::Verified)
        .or_else(|| file_round.attempts.last())
        .cloned()
}

/// The tick at which a battle that never finished on the recording client
/// stops: the tick the file says it had reached (section 13.5).
fn unfinished_stop(attempt: &FileAttempt) -> Option<u32> {
    (attempt.status == AttemptStatus::NotFinished).then_some(attempt.final_tick)
}

/// The Result screen's status line for the status the file recorded.
fn confirmation_of(status: AttemptStatus) -> Confirmation {
    match status {
        AttemptStatus::Verified => Confirmation::Verified,
        AttemptStatus::NotVerified => Confirmation::NotVerified,
        AttemptStatus::NotConfirmed | AttemptStatus::NotFinished => Confirmation::NotConfirmed,
    }
}

/// Section 13.7, the overlay's match line: verified while every finished
/// round was; otherwise not verified if the last attempt of some round was
/// not verified, and not confirmed if none was but one was not confirmed.
fn match_status(summaries: &[RoundSummary]) -> AttemptStatus {
    let has = |status| summaries.iter().any(|summary| summary.status == status);
    if has(AttemptStatus::NotVerified) {
        AttemptStatus::NotVerified
    } else if has(AttemptStatus::NotConfirmed) {
        AttemptStatus::NotConfirmed
    } else {
        AttemptStatus::Verified
    }
}

/// Whether the plan of `revealed` decodes and is valid; if so it is applied.
fn apply_revealed(state: &mut MatchState, slot: Slot, revealed: &FilePlan) -> bool {
    decode_round_plan(&revealed.plan)
        .ok()
        .is_some_and(|plan| apply_plan(state, slot, &plan).is_ok())
}

/// Every player's life points, in slot order.
fn life_points(state: &MatchState) -> Vec<(Slot, i32)> {
    let mut points: Vec<(Slot, i32)> = state
        .players
        .iter()
        .map(|player| (player.slot, player.lp))
        .collect();
    points.sort_by_key(|(slot, _)| *slot);
    points
}

/// Whether the player in `slot` is in the match and not out.
fn is_in(state: &MatchState, slot: Slot) -> bool {
    state.player(slot).is_some_and(|player| !player.out)
}

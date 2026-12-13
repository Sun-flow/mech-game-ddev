//! Replaying a match file in the game (SPECS.md section 13.3, "Replaying in
//! the game").
//!
//! `mech-game --replay FILE` shows the file's battles on the Battle screen,
//! in order, one per round: the attempt that counted, or the last one. The
//! view is that of slot 0, with the players named as the file names its
//! seats, an empty name as "Player" and the slot number plus 1 (A133).
//! After each battle the Result screen shows that round's result and the
//! status the file recorded, for 10 s or until Continue; after the last round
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
//! The match state is replayed from `Start` by `session`'s stepper, which
//! the mismatch report's re-run drives too (section 13.3, "One stepper"):
//! the ban lists, each round's plans in slot order, who is out at each
//! attempt, a round robin's pairs, the battles with the fault injection of
//! `--debug-corrupt` (section 13.7), and what a verified attempt changes
//! (section 7.5). What is here is the replay's own part: which attempt of
//! a round is shown, the pace, the screens and the charts. Nothing here
//! panics on what the file holds (R5.5).
//!
//! The larger battles (section 16.9, "Replaying in the game"): a replay of
//! a free-for-all shows the points the stepper works out (R16.3); a replay
//! of a round robin runs every board of a round together, which
//! `replay/boards.rs` holds, and shows them with the tabs from slot 0's
//! view (section 16.8). Game over shows the placings the file holds, and of
//! how each player went out what a replay can know.

use std::path::Path;

use protocol::MatchFile;
use protocol::event::{LpChange, PairingBoard, Placing, PointsChange};
use protocol::match_file::{
    AttemptStatus, FileAttempt, FileEndReason, FileRound, NOBODY, decode_match_file,
};
use protocol::message::BattleSpeed;
use session::Command;
use session::match_flow::{BattlePacer, at_battle_start, damage_rows};
use session::replay::{Counted, Stepper, stop_tick};
use session::view::{
    BattleView, Confirmation, DamageRow, GameOverView, MatchCheck, MatchEnd, MatchView, OnlineView,
    OutHow, PhaseView, Place, PlayMode, PlayerView, ResultClock, ResultView, RoundBoards,
    RoundCheck, RoundStatistics, RoundSummary, TickDigest, View, WentOut,
};
use sim::rules::RoundResult;
use sim::{BattleState, LayoutId, Slot, TeamId};

use super::runner::{Advanced, Runner};
use super::views::{player_name, quiet_escape};

mod boards;
#[cfg(test)]
mod tests;

use boards::{BoardDone, BoardsShown};

/// Section 13.3: the Result screen shows "for 10 s or until Continue".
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
    /// The match rebuilt so far, with the match state as the clients held
    /// it and, in a free-for-all, every player's points (R16.3); `None` for
    /// a file whose layout or wall layout is not known.
    stepper: Option<Stepper>,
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
        let stepper = Stepper::start(&file, corrupt_tick);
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
            stepper,
            next_round: 0,
            stage: Stage::Broken,
            speed: BattleSpeed::X1,
            paused: false,
            summaries: Vec::new(),
            statistics: Vec::new(),
            last_round: None,
            match_check: None,
            last_digest: None,
            went_out: Vec::new(),
            placings,
            pairs: Vec::new(),
            robin_rounds: Vec::new(),
        };
        replay.next_battle();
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
                let stop_at = stop_tick(&shown.attempt);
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
                let Some(stepper) = &self.stepper else {
                    return Advanced::default();
                };
                let advanced = shown.advance(stepper.state(), elapsed_ms, speed);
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
        let stepper = self.stepper.as_ref()?;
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
                state: stepper.state(),
                phase,
                escape: quiet_escape(),
                paused: self.paused,
                last_digest: self.last_digest,
                last_round: self.last_round,
                match_check: self.match_check,
                round_robin: self.round_robin_view(stepper.state().layout),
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
        let points = self.stepper.as_ref().map_or(&[][..], Stepper::points);
        points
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
        let Some(stepper) = &self.stepper else {
            return;
        };
        for player in &stepper.state().players {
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

    /// Starts the battle of the next round that has one, or Game over after
    /// the last round. A round whose plans were not all valid has no battle.
    /// A file whose layout is not known, or whose next round cannot be
    /// replayed (its number is not the next one, or in a round robin it has
    /// an attempt and no pairs, section 16.9), ends the replay there.
    fn next_battle(&mut self) {
        let Some(stepper) = &mut self.stepper else {
            self.stage = Stage::Broken;
            return;
        };
        while let Some(file_round) = self.file.rounds.get(self.next_round) {
            self.next_round += 1;
            let Ok(begun) = stepper.begin_round(file_round) else {
                self.stage = Stage::Broken;
                return;
            };
            // Section 16.9: "A round robin's pairs are those of the round's
            // `pairs`"; no other mode has any.
            self.pairs.clone_from(&begun.pairs);
            let Some(attempt) = shown_attempt(file_round) else {
                continue;
            };
            // The stepper puts out the players of the attempt's `out`
            // before it creates the battle or the boards (section 16.9).
            if stepper.state().layout == LayoutId::Rr8 {
                let Some(boards) = stepper.boards(&begun, &attempt) else {
                    continue;
                };
                self.statistics
                    .push(at_battle_start(stepper.state(), begun.round));
                let shown = BoardsShown::begin(begun.round, attempt, boards, stepper.state());
                self.last_digest = shown.last_digest();
                self.stage = Stage::Boards(Box::new(shown));
                return;
            }
            let Some(run) = stepper.battle(&begun, &attempt) else {
                continue;
            };
            // Section 10.8: the round's entry in the match statistics, as it
            // stands when the battle starts; its damage is added when the
            // round counts.
            self.statistics
                .push(at_battle_start(stepper.state(), begun.round));
            let runner = Runner::of(run);
            self.last_digest = Some(runner.last_digest());
            self.stage = Stage::Battle(Box::new(Shown {
                round: begun.round,
                attempt,
                runner,
            }));
            return;
        }
        // Section 16.9: "After the last round it puts out every player of
        // `out_at_end`."
        stepper.finish(&self.file);
        self.stage = Stage::GameOver;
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
        let Some(stepper) = &mut self.stepper else {
            return;
        };
        let digest = runner.digest_now();
        let battle = runner.into_battle();
        if battle.tick != attempt.final_tick || digest != attempt.digest {
            tracing::warn!(
                round,
                attempt = attempt.attempt,
                "the replayed battle does not end as the match file recorded"
            );
        }
        // Sections 10.7 and 10.8: only a round that counts has a chart and
        // its damage in the match statistics; any other shows no chart and
        // "shows as a gap", because those statistics are discarded (Q223).
        // The chart is of the packs as they stood for the battle.
        let damage =
            (status == AttemptStatus::Verified).then(|| damage_rows(stepper.state(), &battle));
        if let Some(entry) = self.statistics.last_mut() {
            entry.damage.clone_from(&damage);
        }
        // "Life points change only after an attempt with status 1", and so
        // do the points of a free-for-all (R16.3), whose Result screen shows
        // the points of every player of the match and no life points; the
        // best packs of the match come from the rounds that counted, as in
        // a live match (section 10.8, A117). The stepper counts all three.
        let Counted {
            result,
            lp,
            points,
            confirmation,
        } = stepper.count(status, &battle);
        let match_status = stepper.match_status();
        if status == AttemptStatus::Verified {
            self.note_out_on_life_points(round);
        }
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
            status: match_status,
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
            confirmation,
            left_ms: RESULT_MS,
        }));
    }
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

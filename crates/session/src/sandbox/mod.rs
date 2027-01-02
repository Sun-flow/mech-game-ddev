//! The sandbox: a board of two armies that the player puts together
//! without prices or limits, lets fight, changes and lets fight again
//! (SPECS.md section 23).
//!
//! It is headless like a match: a [`Sandbox`] takes the time and the random
//! source and gives what the screens show. No match touches it and it
//! touches no match: it sends nothing, writes no event and no match file
//! (section 23.7).
//!
//! - [`Board`] is the two armies, the walls and the seed (section 23.1),
//!   and [`Board::check`] holds it to the limits of R23.4.
//! - [`Edit`] is one change of a board (section 23.2); every edit that is
//!   made is a step for [`Sandbox::undo`].
//! - [`SandboxBattle`] is one battle of a board with its pace (section
//!   23.3); one that reaches its end becomes a [`Try`].
//! - [`side_value`] and the battle's numbers are what the charts show
//!   (section 23.4).

mod arrange;
mod battle;
mod board;
mod edit;
#[cfg(test)]
mod tests;
mod tries;
mod value;

pub use battle::AlivePoint;
pub use battle::PackStatistics;
pub use battle::SandboxBattle;
pub use battle::Speed;
pub use board::Board;
pub use board::BoardCard;
pub use board::BoardFault;
pub use board::BoardPack;
pub use board::HIGHEST_LEVEL;
pub use board::HIGHEST_SEED;
pub use board::MOST_UNITS;
pub use board::PackKey;
pub use board::Side;
pub use board::SideId;
pub use board::acts_in_the_sandbox;
pub use edit::Applied;
pub use edit::Edit;
pub use edit::EditRefusal;
pub use edit::Placement;
pub use tries::BeaconChange;
pub use tries::Change;
pub use tries::TRIES_KEPT;
pub use tries::Try;
pub use tries::TryResult;
pub use tries::TrySide;
pub use tries::WhatChanged;
pub use tries::changes_between;
pub use tries::what_changed;
pub use value::AliveRow;
pub use value::DamageChart;
pub use value::DamageRow;
pub use value::Measure;
pub use value::RowKey;
pub use value::Split;
pub use value::ValueParts;
pub use value::ValueRow;
pub use value::card_cost;
pub use value::side_value;
pub use value::techs_cost;
pub use value::value_rows;

use crate::RandomSource;

/// What a sandbox is made with.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct SandboxConfig {
    /// The game's version text, which a try keeps (R23.13).
    pub game_version: String,
    /// Section 13.7: the tick at which the fault injection of
    /// `--debug-corrupt` changes a battle's state, as in a match.
    pub corrupt_tick: Option<u32>,
}

/// Where the sandbox is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Phase {
    /// The setup: the board is edited.
    Setup,
    /// A battle runs or is paused.
    Battle,
    /// The Result of the latest try.
    Result,
}

/// R23.12: why there is no fight.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FightRefusal {
    /// A battle runs already.
    InBattle,
    /// "Each army needs a pack".
    NeedsPacks,
}

/// One board, its tries, what Undo and Redo hold, and its battle.
#[derive(Debug)]
pub struct Sandbox {
    config: SandboxConfig,
    board: Board,
    /// The boards Undo goes back to, oldest first (R23.9).
    undo: Vec<Board>,
    /// The boards Redo goes on to, the next one last.
    redo: Vec<Board>,
    /// The tries kept, in the order of their numbers.
    tries: Vec<Try>,
    /// The number the next try gets.
    next_try: u32,
    /// The battle that runs or is paused.
    running: Option<SandboxBattle>,
    /// The latest battle that reached its end since the board was opened.
    latest: Option<SandboxBattle>,
    phase: Phase,
    /// The chosen speed, kept from one battle to the next.
    speed: Speed,
}

impl Sandbox {
    /// The sandbox of a new board (R23.1).
    pub fn new(config: SandboxConfig) -> Sandbox {
        Sandbox::with(config, Board::new(), Vec::new())
    }

    /// The sandbox of a saved board with its tries, in the order of their
    /// numbers; or what is at fault with the board (section 23.5). Undo
    /// reaches back to here.
    pub fn open(
        config: SandboxConfig,
        board: Board,
        tries: Vec<Try>,
    ) -> Result<Sandbox, BoardFault> {
        board.check()?;
        Ok(Sandbox::with(config, board, tries))
    }

    fn with(config: SandboxConfig, board: Board, mut tries: Vec<Try>) -> Sandbox {
        keep_newest(&mut tries);
        let next_try = tries.last().map_or(1, |last| last.number.saturating_add(1));
        Sandbox {
            config,
            board,
            undo: Vec::new(),
            redo: Vec::new(),
            tries,
            next_try,
            running: None,
            latest: None,
            phase: Phase::Setup,
            speed: Speed::default(),
        }
    }

    /// The board as it stands.
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// The tries kept, in the order of their numbers: the 20 newest.
    pub fn tries(&self) -> &[Try] {
        &self.tries
    }

    /// Section 23.6: what the row of the try at `index` of
    /// [`Sandbox::tries`] says under "What changed".
    pub fn what_changed(&self, index: usize) -> WhatChanged {
        what_changed(&self.tries, index)
    }

    /// Where the sandbox is.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// R23.7: makes `edit`, or says why not (R23.8); the board is then as
    /// before. An edit that is made and changes the board is one step for
    /// Undo and empties what Redo holds (R23.9, P82.7). On the Result an
    /// edit leads back to the setup; while a battle runs none is made.
    pub fn edit(
        &mut self,
        edit: &Edit,
        random: &mut dyn RandomSource,
    ) -> Result<Applied, EditRefusal> {
        if self.phase == Phase::Battle {
            return Err(EditRefusal::InBattle);
        }
        let mut next = self.board.clone();
        let tries = &self.tries;
        let try_board = |number: u32| {
            tries
                .iter()
                .find(|kept| kept.number == number)
                .map(|kept| kept.board.clone())
        };
        let applied = edit::apply(&mut next, edit, random, &try_board)?;
        self.replace_board(next);
        self.phase = Phase::Setup;
        Ok(applied)
    }

    /// Puts `next` in the board's place as one step, unless it is the
    /// board as it stands.
    fn replace_board(&mut self, next: Board) {
        if next != self.board {
            self.undo.push(std::mem::replace(&mut self.board, next));
            self.redo.clear();
        }
    }

    /// Whether Undo has an edit to take back.
    pub fn can_undo(&self) -> bool {
        self.phase != Phase::Battle && !self.undo.is_empty()
    }

    /// Whether Redo has an edit to make again.
    pub fn can_redo(&self) -> bool {
        self.phase != Phase::Battle && !self.redo.is_empty()
    }

    /// R23.9: takes back the latest edit; returns whether there was one.
    pub fn undo(&mut self) -> bool {
        if !self.can_undo() {
            return false;
        }
        let Some(before) = self.undo.pop() else {
            return false;
        };
        self.redo.push(std::mem::replace(&mut self.board, before));
        self.phase = Phase::Setup;
        true
    }

    /// R23.9: makes the latest edit taken back again; returns whether
    /// there was one.
    pub fn redo(&mut self) -> bool {
        if !self.can_redo() {
            return false;
        }
        let Some(after) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.board, after));
        self.phase = Phase::Setup;
        true
    }

    /// R23.12: whether Fight would be refused, and why.
    pub fn fight_refusal(&self) -> Option<FightRefusal> {
        if self.phase == Phase::Battle {
            Some(FightRefusal::InBattle)
        } else if self.board.sides.iter().any(|side| side.packs.is_empty()) {
            Some(FightRefusal::NeedsPacks)
        } else {
            None
        }
    }

    /// R23.12: creates the battle from the board and shows it.
    pub fn fight(&mut self) -> Result<(), FightRefusal> {
        if let Some(refusal) = self.fight_refusal() {
            return Err(refusal);
        }
        self.start_battle();
        Ok(())
    }

    /// R23.12: "Fight again": adds 1 to the board's seed, which is an
    /// edit, and fights the same board.
    pub fn fight_again(&mut self) -> Result<(), FightRefusal> {
        if let Some(refusal) = self.fight_refusal() {
            return Err(refusal);
        }
        let seed = edit::next_seed(self.board.seed);
        self.replace_board(Board {
            seed,
            ..self.board.clone()
        });
        self.start_battle();
        Ok(())
    }

    /// The battle of the board as it stands, from tick 0.
    fn start_battle(&mut self) {
        let fight = SandboxBattle::new(self.board.clone(), self.next_try, self.config.corrupt_tick);
        // Every board an edit leaves is one `sim` takes (R23.8), so this
        // holds; a board that is not starts no battle.
        if let Ok(fight) = fight {
            self.running = Some(fight);
            self.phase = Phase::Battle;
        }
    }

    /// The battle to show: the one that runs, or else the latest that
    /// reached its end since the board was opened, whose last state the
    /// Result keeps and whose numbers the charts read in the setup.
    pub fn battle(&self) -> Option<&SandboxBattle> {
        self.running.as_ref().or(self.latest.as_ref())
    }

    /// The chosen speed.
    pub fn speed(&self) -> Speed {
        self.speed
    }

    /// Chooses the speed: "after a speed change, time already accumulated
    /// counts at the new speed" (Q94).
    pub fn set_speed(&mut self, speed: Speed) {
        self.speed = speed;
    }

    /// Section 23.6, "Pace": lets time pass to `now_ms` and runs the ticks
    /// of the battle that are due. A battle that reaches its end becomes a
    /// try and the Result opens.
    pub fn update(&mut self, now_ms: u64) {
        let speed = self.speed;
        if let Some(fight) = &mut self.running {
            fight.update(now_ms, speed);
        }
        self.finish_if_over();
    }

    /// Pause, or "Play on".
    pub fn set_paused(&mut self, paused: bool) {
        if let Some(fight) = &mut self.running {
            fight.set_paused(paused);
        }
    }

    /// "One step": pauses and runs one tick; returns whether it ran.
    pub fn step(&mut self) -> bool {
        let ran = self.running.as_mut().is_some_and(|fight| {
            fight.set_paused(true);
            fight.tick_now()
        });
        self.finish_if_over();
        ran
    }

    /// "Skip to the end": runs one tick now, whatever the pace; returns
    /// whether the battle goes on. `game` asks for one after another, as
    /// many as its frame has time for.
    pub fn skip_tick(&mut self) -> bool {
        let ran = self.running.as_mut().is_some_and(SandboxBattle::tick_now);
        self.finish_if_over();
        ran && self.running.is_some()
    }

    /// "Start again": the same battle from tick 0.
    pub fn start_again(&mut self) {
        if self.phase == Phase::Battle {
            self.start_battle();
        }
    }

    /// "Back to setup", which ends the battle with no try, and "Change the
    /// board" on the Result.
    pub fn back_to_setup(&mut self) {
        self.running = None;
        self.phase = Phase::Setup;
    }

    /// R23.13: a battle that has reached its end is a try of its board.
    fn finish_if_over(&mut self) {
        if !self.running.as_ref().is_some_and(SandboxBattle::is_over) {
            return;
        }
        let Some(fight) = self.running.take() else {
            return;
        };
        self.tries.push(fight.as_try(&self.config.game_version));
        keep_newest(&mut self.tries);
        self.next_try = self.next_try.saturating_add(1);
        self.latest = Some(fight);
        self.phase = Phase::Result;
    }
}

/// R23.13: "a board keeps its 20 newest tries".
fn keep_newest(tries: &mut Vec<Try>) {
    let over = tries.len().saturating_sub(TRIES_KEPT);
    tries.drain(..over);
}

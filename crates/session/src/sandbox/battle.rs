//! One battle of a board, with its pace and the numbers its charts read
//! (SPECS.md sections 23.3, 23.4 and 23.6, "Battle").

use sim::rules::{RoundOutcome, round_result};
use sim::state::create_battle;
use sim::{BattleEvent, BattleState, PackId};

use super::board::{Board, BoardFault, PackKey, SideId};
use super::tries::{Try, TryResult, TrySide};
use super::value::{
    AliveRow, Carry, DamageChart, Measure, Split, alive_rows, alive_values, carries, damage_chart,
};
use crate::match_flow::BattlePacer;
use crate::replay::BattleRun;
use crate::view::TickFraction;

/// R23.15: "the line over time takes it at tick 0, at every 15th tick and
/// at the last".
const LINE_STEP: u32 = 15;

/// Section 23.6: the speeds of the sandbox's battle.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Speed {
    /// 1/4x.
    Quarter,
    /// 1/2x.
    Half,
    /// 1x.
    #[default]
    One,
    /// 2x.
    Two,
    /// 4x.
    Four,
    /// 8x.
    Eight,
}

impl Speed {
    /// The speeds, slowest first.
    pub const ALL: [Speed; 6] = [
        Speed::Quarter,
        Speed::Half,
        Speed::One,
        Speed::Two,
        Speed::Four,
        Speed::Eight,
    ];

    /// The speed in quarters: 1 for 1/4x, 4 for 1x, 32 for 8x.
    pub fn quarters(self) -> u32 {
        match self {
            Speed::Quarter => 1,
            Speed::Half => 2,
            Speed::One => 4,
            Speed::Two => 8,
            Speed::Four => 16,
            Speed::Eight => 32,
        }
    }

    /// The next speed up, for `battle.speed_up`; the fastest stays.
    pub fn faster(self) -> Speed {
        let at = Speed::ALL.iter().position(|&speed| speed == self);
        at.and_then(|at| Speed::ALL.get(at + 1))
            .copied()
            .unwrap_or(self)
    }

    /// The next speed down, for `battle.speed_down`; the slowest stays.
    pub fn slower(self) -> Speed {
        let at = Speed::ALL.iter().position(|&speed| speed == self);
        at.and_then(|at| at.checked_sub(1))
            .and_then(|at| Speed::ALL.get(at))
            .copied()
            .unwrap_or(self)
    }
}

/// R23.15: the alive value of both sides at one tick.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AlivePoint {
    /// The tick.
    pub tick: u32,
    /// The alive value then: yours, then the enemy's.
    pub alive: [u32; 2],
}

/// UN15: what one pack did in a battle, its spawned units counted.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct PackStatistics {
    /// Damage dealt, as a raw `Fx` sum.
    pub damage_dealt: i64,
    /// Damage soaked, as a raw `Fx` sum.
    pub damage_soaked: i64,
    /// Kills.
    pub kills: u32,
}

/// One battle of a board: running, paused or over.
#[derive(Debug)]
pub struct SandboxBattle {
    /// The board as it is fought.
    board: Board,
    /// The number the try has, or gets when the battle reaches its end.
    number: u32,
    run: BattleRun,
    /// What each unit that started carries (R23.15), in ID order.
    carries: Vec<Carry>,
    /// Each side's pack IDs of this battle, in the order of its packs.
    packs: [Vec<PackId>; 2],
    /// How many units each side began with.
    units_at_start: [u32; 2],
    /// The alive value at tick 0, at every 15th tick and at the last.
    line: Vec<AlivePoint>,
    pacer: BattlePacer,
    paused: bool,
    /// The time of the latest update, once there was one.
    clock: Option<u64>,
    /// The presentation events of the ticks the latest call ran.
    events: Vec<BattleEvent>,
}

impl SandboxBattle {
    /// R23.12: the battle of `board`, created by R23.2 and R8.14 with the
    /// board's seed as the round seed.
    pub(super) fn new(
        board: Board,
        number: u32,
        corrupt_tick: Option<u32>,
    ) -> Result<SandboxBattle, BoardFault> {
        let state = board.match_state()?;
        let battle = create_battle(&state, u64::from(board.seed));
        let carries = carries(&board, &state);
        let packs = SideId::BOTH.map(|side| {
            state
                .player(side.slot())
                .into_iter()
                .flat_map(|player| &player.packs)
                .map(|placed| PackId(placed.first_unit_id.0))
                .collect()
        });
        let units_at_start = SideId::BOTH.map(|side| board.side(side).units());
        let mut fight = SandboxBattle {
            board,
            number,
            run: BattleRun::new(battle, corrupt_tick),
            carries,
            packs,
            units_at_start,
            line: Vec::new(),
            pacer: BattlePacer::default(),
            paused: false,
            clock: None,
            events: Vec::new(),
        };
        fight.mark_line();
        Ok(fight)
    }

    /// The board as it is fought.
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// "Try N": the number the try has, or gets at the battle's end.
    pub fn number(&self) -> u32 {
        self.number
    }

    /// The battle after its latest tick.
    pub fn state(&self) -> &BattleState {
        self.run.battle()
    }

    /// Whether the battle has reached its end (R8.15).
    pub fn is_over(&self) -> bool {
        self.run.is_over()
    }

    /// Whether the battle is paused.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// The presentation events of the ticks the latest update, step or
    /// skipped tick ran, in order (R6.6).
    pub fn events(&self) -> &[BattleEvent] {
        &self.events
    }

    /// Section 6.8: the fraction of a tick since the latest one, at
    /// `speed`.
    pub fn tick_fraction(&self, speed: Speed) -> TickFraction {
        self.pacer.tick_fraction_at_quarters(speed.quarters())
    }

    /// How many units each side began with: the m of "n of m units".
    pub fn units_at_start(&self) -> [u32; 2] {
        self.units_at_start
    }

    /// How many living units each side has, those spawned in the battle
    /// included.
    pub fn units_alive(&self) -> [u32; 2] {
        SideId::BOTH.map(|side| {
            let living = self
                .state()
                .units
                .iter()
                .filter(|unit| unit.alive && unit.owner == side.slot())
                .count();
            u32::try_from(living).unwrap_or(u32::MAX)
        })
    }

    /// R23.15: the alive value of each side at the start: its total value.
    pub fn alive_at_start(&self) -> [u32; 2] {
        self.line.first().map_or([0; 2], |point| point.alive)
    }

    /// R23.15: the alive value of each side now.
    pub fn alive(&self) -> [u32; 2] {
        alive_values(&self.carries, self.state())
    }

    /// R23.15: the alive value over time: at tick 0, at every 15th tick
    /// and at the last.
    pub fn alive_line(&self) -> &[AlivePoint] {
        &self.line
    }

    /// R23.15: the alive value now and at the start, split by `split`.
    pub fn alive_rows(&self, split: Split) -> Vec<AliveRow> {
        alive_rows(&self.board, &self.carries, self.state(), split)
    }

    /// R23.16: the chart of `measure` up to the latest tick, split by
    /// `split`.
    pub fn damage(&self, measure: Measure, split: Split) -> DamageChart {
        damage_chart(&self.board, &self.packs, self.state(), measure, split)
    }

    /// What the pack named `key` did in this battle; `None` for a pack
    /// that was not in it.
    pub fn pack_statistics(&self, key: PackKey) -> Option<PackStatistics> {
        let (side, _) = self.board.pack(key)?;
        let index = self
            .board
            .side(side)
            .packs
            .iter()
            .position(|placed| placed.key == key)?;
        let id = *self.packs.get(side.index())?.get(index)?;
        let mut statistics = PackStatistics::default();
        let of_pack = |unit: &&sim::Unit| unit.owner == side.slot() && unit.pack_id == id;
        for unit in self.state().units.iter().filter(of_pack) {
            statistics.damage_dealt = statistics.damage_dealt.saturating_add(unit.damage_dealt);
            statistics.damage_soaked = statistics.damage_soaked.saturating_add(unit.damage_soaked);
            statistics.kills = statistics.kills.saturating_add(unit.kills);
        }
        Some(statistics)
    }

    /// Pauses the battle or lets it play on.
    pub(super) fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Section 5.4, step 3, at `speed`: time passes from one update to the
    /// next, so the first only sets the clock; then one tick runs for
    /// every 1/30 s accumulated, times the speed, at most 8. While the
    /// battle is paused no time is added.
    pub(super) fn update(&mut self, now_ms: u64, speed: Speed) {
        self.events.clear();
        let elapsed = self.clock.map_or(0, |before| now_ms.saturating_sub(before));
        self.clock = Some(now_ms);
        if self.paused || self.is_over() {
            return;
        }
        let most = BattlePacer::MAX_TICKS_PER_FRAME;
        let due = self
            .pacer
            .ticks_due_at_quarters(elapsed, speed.quarters(), most);
        for _ in 0..due {
            if !self.tick() {
                break;
            }
        }
    }

    /// Runs one tick now, whatever the pace, for "One step" and "Skip to
    /// the end"; returns whether it ran.
    pub(super) fn tick_now(&mut self) -> bool {
        self.events.clear();
        self.tick()
    }

    /// Runs one tick, unless the battle is over; returns whether it ran.
    fn tick(&mut self) -> bool {
        if !self.run.tick() {
            return false;
        }
        self.events.extend_from_slice(self.run.events());
        let tick = self.state().tick;
        if tick.is_multiple_of(LINE_STEP) || self.is_over() {
            self.mark_line();
        }
        true
    }

    /// Adds the alive value as it stands to the line.
    fn mark_line(&mut self) {
        let tick = self.state().tick;
        if self.line.last().is_none_or(|point| point.tick != tick) {
            let alive = self.alive();
            self.line.push(AlivePoint { tick, alive });
        }
    }

    /// R23.13: the try of this battle, which has reached its end, fought
    /// by the game of `version`.
    pub(super) fn as_try(&self, version: &str) -> Try {
        let battle = self.state();
        let outcome = round_result(battle);
        let result = match outcome.outcome {
            RoundOutcome::Draw => TryResult::Draw,
            RoundOutcome::Timeout => TryResult::TimeRanOut,
            RoundOutcome::Win => {
                let winner = outcome.winner_team.and_then(|team| {
                    let player = battle.players.iter().find(|player| player.team == team)?;
                    SideId::of_slot(player.slot)
                });
                winner.map_or(TryResult::Draw, TryResult::Won)
            }
        };
        let (at_start, at_end) = (self.alive_at_start(), self.alive());
        let units_at_end = self.units_alive();
        let side = |at: usize| TrySide {
            units_at_start: self.units_at_start.get(at).copied().unwrap_or(0),
            units_at_end: units_at_end.get(at).copied().unwrap_or(0),
            alive_at_start: at_start.get(at).copied().unwrap_or(0),
            alive_at_end: at_end.get(at).copied().unwrap_or(0),
        };
        Try {
            number: self.number,
            board: self.board.clone(),
            version: version.to_string(),
            result,
            end_tick: battle.tick,
            sides: [side(0), side(1)],
        }
    }
}

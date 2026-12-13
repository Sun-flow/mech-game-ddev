//! One battle of a replay, run tick by tick as every battle on a client
//! runs (SPECS.md sections 6.6, 13.3 and 13.7).

use protocol::StateDigest;
use protocol::hash::{DIGEST_EVERY_TICKS, battle_digest};
use sim::data::rule_constants;
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleEvent, BattleState};

use crate::match_flow::corrupt_if_due;

/// A battle from its creation to its end.
///
/// Section 13.7: "every battle on a client started with `--debug-corrupt`
/// goes through" the fault injection, a replay's and the re-run's as the
/// match's. With a `corrupt_tick` the fault is applied when the state's
/// tick count becomes that tick and before anything reads the state: when
/// the run is made, for tick 0, and after every tick.
#[derive(Debug)]
pub struct BattleRun {
    battle: BattleState,
    frame: TickFrame,
    corrupt_tick: Option<u32>,
    over: bool,
}

impl BattleRun {
    /// The battle as it was created (R8.14), before any tick.
    pub fn new(battle: BattleState, corrupt_tick: Option<u32>) -> BattleRun {
        let mut run = BattleRun {
            battle,
            frame: TickFrame::default(),
            corrupt_tick,
            over: false,
        };
        run.corrupt_if_due();
        run
    }

    /// The battle after the latest tick.
    pub fn battle(&self) -> &BattleState {
        &self.battle
    }

    /// Whether the battle has ended (R8.15): no further tick runs.
    pub fn is_over(&self) -> bool {
        self.over
    }

    /// Whether no further tick is wanted: the battle is over, or its tick
    /// count has reached `stop_at`, the tick at which a battle that never
    /// finished is left ([`super::stop_tick`]).
    pub fn is_done(&self, stop_at: Option<u32>) -> bool {
        self.over || stop_at.is_some_and(|tick| self.battle.tick >= tick)
    }

    /// Runs one tick, unless the battle is over; returns whether it ran.
    pub fn tick(&mut self) -> bool {
        if self.over {
            return false;
        }
        self.over = step(&mut self.battle, &mut self.frame) == BattleStatus::Over;
        self.corrupt_if_due();
        true
    }

    /// The presentation events of the latest tick, in order (R6.6).
    pub fn events(&self) -> &[BattleEvent] {
        &self.frame.events
    }

    /// R6.28: whether a digest is taken of the state as it stands: at tick
    /// 0, after every tick whose new count is a multiple of 30, and of the
    /// final state.
    pub fn digest_due(&self) -> bool {
        self.over || self.battle.tick.is_multiple_of(DIGEST_EVERY_TICKS)
    }

    /// R6.27: the digest of the state as it stands. `bytes` is working
    /// space, kept by the caller between digests.
    pub fn digest(&self, bytes: &mut Vec<u8>) -> StateDigest {
        battle_digest(&self.battle, bytes)
    }

    /// Runs the battle on from where it stands until it is done: over, or
    /// at `stop_at`. `visit` sees the run as it stands and again after
    /// every tick. The battle ends by tick 2,700 at the latest (R8.15), and
    /// one call never runs more ticks than that.
    pub fn run_to(&mut self, stop_at: Option<u32>, mut visit: impl FnMut(&BattleRun)) {
        visit(self);
        for _ in 0..rule_constants().longest_battle_ticks {
            if self.is_done(stop_at) || !self.tick() {
                return;
            }
            visit(self);
        }
    }

    /// Runs the battle to its end.
    pub fn run_to_end(&mut self) {
        self.run_to(None, |_| {});
    }

    /// The battle, given up.
    pub fn into_battle(self) -> BattleState {
        self.battle
    }

    fn corrupt_if_due(&mut self) {
        if let Some(tick) = self.corrupt_tick {
            corrupt_if_due(&mut self.battle, tick);
        }
    }
}

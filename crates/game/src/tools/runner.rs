//! One battle shown by `game` itself: a replay's, the sandbox's or the
//! bench scene's (SPECS.md sections 9.3, 13.3 and 13.7). It is paced like a
//! match's battle (section 5.4, step 3), goes through the fault injection
//! like every battle on this client (section 13.7), and keeps what the view
//! shows: the positions one tick back (section 6.8) and the last digest for
//! the debug overlay.

use protocol::StateDigest;
use protocol::hash::state_digest;
use session::match_flow::{BattlePacer, corrupt_if_due};
use session::view::{TickDigest, TickFraction};
use sim::state::{BattleStatus, TickFrame, step, write_state_bytes};
use sim::{BattleEvent, BattleState, UnitId, Vec2};

#[cfg(test)]
mod tests;

/// R6.28: a digest is taken after every tick whose new tick count is a
/// multiple of this.
const DIGEST_EVERY_TICKS: u32 = 30;

/// A battle being shown, from its creation to its end.
#[derive(Debug)]
pub struct Runner {
    battle: BattleState,
    frame: TickFrame,
    pacer: BattlePacer,
    previous: Vec<(UnitId, Vec2)>,
    last_digest: TickDigest,
    corrupt_tick: Option<u32>,
    over: bool,
}

/// What one frame of a battle gave.
#[derive(Debug, Default)]
pub struct Advanced {
    /// How many ticks ran.
    pub ticks: u32,
    /// The presentation events of those ticks, in order (R6.6).
    pub events: Vec<BattleEvent>,
}

impl Runner {
    /// The battle as it was created. With `--debug-corrupt 0` the fault is
    /// applied now, "when the battle is created", before the tick-0 digest
    /// (section 13.7).
    pub fn new(mut battle: BattleState, corrupt_tick: Option<u32>) -> Runner {
        if let Some(tick) = corrupt_tick {
            corrupt_if_due(&mut battle, tick);
        }
        let last_digest = TickDigest {
            tick: battle.tick,
            digest: digest_of(&battle),
        };
        Runner {
            battle,
            frame: TickFrame::default(),
            pacer: BattlePacer::default(),
            previous: Vec::new(),
            last_digest,
            corrupt_tick,
            over: false,
        }
    }

    /// Adds `elapsed_ms` of real time at `speed` and runs the ticks that
    /// are due, at most `most`, never past `stop_at` (the tick a battle that
    /// never finished had reached, section 13.3) and never after the battle
    /// is over. A speed of 0 is a pause: no time is counted.
    pub fn advance(
        &mut self,
        elapsed_ms: u64,
        speed: u32,
        most: u32,
        stop_at: Option<u32>,
    ) -> Advanced {
        let due = self.pacer.ticks_due(elapsed_ms, speed, most);
        let mut advanced = Advanced::default();
        for _ in 0..due {
            if !self.tick(stop_at, &mut advanced) {
                break;
            }
        }
        advanced
    }

    /// Runs one tick now, if the battle may go on: the sandbox's Step.
    pub fn step_once(&mut self, stop_at: Option<u32>) -> Advanced {
        let mut advanced = Advanced::default();
        self.tick(stop_at, &mut advanced);
        advanced
    }

    /// One tick, unless the battle is over or at `stop_at`; returns whether
    /// it ran. The fault injection comes when the state's tick count becomes
    /// the tick of `--debug-corrupt`, before that tick's digest is taken.
    fn tick(&mut self, stop_at: Option<u32>, advanced: &mut Advanced) -> bool {
        if self.is_done(stop_at) {
            return false;
        }
        self.previous.clear();
        self.previous
            .extend(self.battle.units.iter().map(|unit| (unit.id, unit.pos)));
        self.over = step(&mut self.battle, &mut self.frame) == BattleStatus::Over;
        if let Some(tick) = self.corrupt_tick {
            corrupt_if_due(&mut self.battle, tick);
        }
        if self.over || self.battle.tick.is_multiple_of(DIGEST_EVERY_TICKS) {
            self.last_digest = TickDigest {
                tick: self.battle.tick,
                digest: digest_of(&self.battle),
            };
        }
        advanced.ticks += 1;
        advanced.events.extend_from_slice(&self.frame.events);
        true
    }

    /// Whether no further tick runs: the battle is over, or has reached
    /// `stop_at`.
    pub fn is_done(&self, stop_at: Option<u32>) -> bool {
        self.over || stop_at.is_some_and(|tick| self.battle.tick >= tick)
    }

    /// The battle after the latest tick.
    pub fn battle(&self) -> &BattleState {
        &self.battle
    }

    /// Section 6.8: where each unit stood one tick before [`Runner::battle`].
    pub fn previous_positions(&self) -> &[(UnitId, Vec2)] {
        &self.previous
    }

    /// Section 6.8: the fraction of a tick passed since the latest one.
    pub fn tick_fraction(&self, speed: u32) -> TickFraction {
        self.pacer.tick_fraction(speed)
    }

    /// The latest digest of R6.28, for the debug overlay.
    pub fn last_digest(&self) -> TickDigest {
        self.last_digest
    }

    /// The digest of the battle as it stands now: the final digest once it
    /// is over.
    pub fn digest_now(&self) -> StateDigest {
        digest_of(&self.battle)
    }

    /// The battle, given up: what the Result screen keeps showing.
    pub fn into_battle(self) -> BattleState {
        self.battle
    }
}

/// R6.27: the digest of a battle state.
pub fn digest_of(battle: &BattleState) -> StateDigest {
    let mut bytes = Vec::new();
    write_state_bytes(battle, &mut bytes);
    state_digest(&bytes)
}

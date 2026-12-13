//! One battle shown by `game` itself: a replay's, the sandbox's or the
//! bench scene's (SPECS.md sections 9.3, 13.3 and 13.7). It is paced like a
//! match's battle (section 5.4, step 3), goes through the fault injection
//! like every battle on this client (section 13.7), and keeps what the view
//! shows: the positions one tick back (section 6.8) and the last digest for
//! the debug overlay. The ticks, the fault injection and the ticks at which
//! a digest is due are `session`'s [`BattleRun`], which the mismatch
//! report's re-run drives too (section 13.3, "One stepper").

use protocol::StateDigest;
use protocol::hash::battle_digest;
use session::match_flow::BattlePacer;
use session::replay::BattleRun;
use session::view::{TickDigest, TickFraction};
use sim::{BattleEvent, BattleState, UnitId, Vec2};

#[cfg(test)]
mod tests;

/// A battle being shown, from its creation to its end.
#[derive(Debug)]
pub struct Runner {
    run: BattleRun,
    pacer: BattlePacer,
    previous: Vec<(UnitId, Vec2)>,
    last_digest: TickDigest,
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
    pub fn new(battle: BattleState, corrupt_tick: Option<u32>) -> Runner {
        Runner::of(BattleRun::new(battle, corrupt_tick))
    }

    /// A battle the stepper handed out, as it was created: a replay's.
    pub fn of(run: BattleRun) -> Runner {
        let last_digest = TickDigest {
            tick: run.battle().tick,
            digest: digest_of(run.battle()),
        };
        Runner {
            run,
            pacer: BattlePacer::default(),
            previous: Vec::new(),
            last_digest,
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
        let units = &self.run.battle().units;
        self.previous
            .extend(units.iter().map(|unit| (unit.id, unit.pos)));
        self.run.tick();
        if self.run.digest_due() {
            self.last_digest = TickDigest {
                tick: self.run.battle().tick,
                digest: digest_of(self.run.battle()),
            };
        }
        advanced.ticks += 1;
        advanced.events.extend_from_slice(self.run.events());
        true
    }

    /// Whether no further tick runs: the battle is over, or has reached
    /// `stop_at`.
    pub fn is_done(&self, stop_at: Option<u32>) -> bool {
        self.run.is_done(stop_at)
    }

    /// The battle after the latest tick.
    pub fn battle(&self) -> &BattleState {
        self.run.battle()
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
        digest_of(self.run.battle())
    }

    /// The battle, given up: what the Result screen keeps showing.
    pub fn into_battle(self) -> BattleState {
        self.run.into_battle()
    }
}

/// R6.27: the digest of a battle state.
fn digest_of(battle: &BattleState) -> StateDigest {
    battle_digest(battle, &mut Vec::new())
}

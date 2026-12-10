//! The tick procedure (SPECS.md section 6.6).
//!
//! [`step`] is the whole procedure: it calls one function per step, and each
//! of those lives in the module of the package that fills it, so that no two
//! packages edit the same function or file (section 15.6).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 14 fills them"
)]

use super::{BattleEvent, BattleState, UniformGrid};
use crate::num::UnitId;
use crate::{attack, movement, projectile};

/// Whether the battle goes on after a tick.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BattleStatus {
    /// The battle is not over; the next tick may run.
    Running,
    /// The battle is over (R8.15). No further tick is run.
    Over,
}

/// One entry of a tick's death list (R8.12), which step 8 processes in the
/// order the deaths happened (R8.10).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Death {
    /// The unit that died.
    pub victim: UnitId,
    /// The unit credited with the kill.
    pub killer: UnitId,
    /// Whether Death Throes killed it: such a death starts no Death Throes
    /// of its own and no Scavenge (R8.10).
    pub by_death_throes: bool,
}

/// The working memory of one tick: what its steps hand to each other and to
/// the caller. None of it is part of the state or its digest, and nothing in
/// it carries over from one tick to the next: [`step`] resets it first. One
/// value is reused for every tick of a battle so its buffers are not
/// allocated again.
#[derive(Clone, Debug, Default)]
pub struct TickFrame {
    /// R6.6: the presentation events of this tick, in the order they
    /// happened. The caller reads them after [`step`] returns.
    pub events: Vec<BattleEvent>,
    /// R8.12: this tick's death list, in the order the deaths happened.
    /// Steps 5 to 8 append to it; step 8 processes it (R8.10).
    pub deaths: Vec<Death>,
    /// R8.7: the Interceptors that shot down a rocket in step 5 of this
    /// tick, in ascending ID order. Step 6 reads it (R8.11).
    pub intercepted: Vec<UnitId>,
    /// R8.4: the uniform grid. [`step`] rebuilds it before step 2, from the
    /// positions at the start of the tick, and again after step 3, from the
    /// positions after the move.
    pub grid: UniformGrid,
}

impl TickFrame {
    /// Empties the event list, the death list and the interception marks,
    /// keeping their memory for reuse.
    pub fn reset(&mut self) {
        todo!()
    }
}

/// Section 6.6: advances the battle by one tick and says whether it is over.
/// The tick's presentation events are in `frame.events` afterwards (R6.6).
///
/// Let T be `state.tick` when it is called. The steps run in this order, and
/// this function is the only place that fixes it. A unit that dies in steps 5
/// to 8 has `alive = false` from that moment.
pub fn step(state: &mut BattleState, frame: &mut TickFrame) -> BattleStatus {
    frame.reset();

    // 1. Fields.
    fields_step(state);

    // Steps 2 and 3 read the positions as they are at the start of the tick.
    frame.grid.rebuild(state);
    // 2. Targets.
    movement::choose_targets(state, frame);
    // 3. Movement.
    movement::move_units(state, frame);

    // Steps 5 to 8 read the positions after the move.
    frame.grid.rebuild(state);
    // 4. Timers.
    attack::count_down_timers(state);
    // 5. Interception.
    attack::intercept_rockets(state, frame);
    // 6. Attacks.
    attack::make_attacks(state, frame);
    // 7. Projectiles.
    projectile::fly_projectiles(state, frame);
    // 8. Kill effects.
    projectile::process_kill_effects(state, frame);

    // 9. End.
    end_step(state)
}

/// Step 1, fields: for each team, if `T % 6 == team % 6`, rebuild that team's
/// distance field ([`crate::field::rebuild_field`], R8.2).
pub fn fields_step(state: &mut BattleState) {
    todo!()
}

/// Step 9, end: `state.tick` becomes T + 1, and the battle is over if R8.15
/// says so: at most one team has a living unit and no projectile exists, or
/// `tick` is 2,700. This is the only place the end is tested, so every battle
/// runs at least one tick.
pub fn end_step(state: &mut BattleState) -> BattleStatus {
    todo!()
}

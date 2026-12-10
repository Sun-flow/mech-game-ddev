//! The uniform grid for neighbour lookups (SPECS.md rule R8.4).

#![expect(
    unused_variables,
    clippy::ptr_arg,
    reason = "the bodies are placeholders until package 14 fills them; `units_within` clears and fills its vector"
)]

use super::BattleState;
use crate::num::{Fx, Vec2};

/// R8.4, "uniform grid": the index every neighbour lookup uses (separation,
/// target search, splash, auras), so that no step of the tick compares every
/// unit with every other unit (HR4).
///
/// It is rebuilt by a counting sort of the units in ID order. Its cell size
/// is an implementation value and never changes a result: every rule is
/// defined by distances, not by cells. It is working memory of the tick, not
/// part of the state or its digest. Its private fields are package 14's.
#[derive(Clone, Debug, Default)]
pub struct UniformGrid {
    _cells: (),
}

impl UniformGrid {
    /// Rebuilds the grid from the positions of the living units of `state`.
    /// The grid then answers for those positions until the next rebuild:
    /// whoever moves or adds units and needs them found rebuilds it.
    pub fn rebuild(&mut self, state: &BattleState) {
        todo!()
    }

    /// Clears `out` and fills it with the position in `state.units` of every
    /// unit that was in the grid at the last rebuild, is alive in `state`
    /// now, and whose centre is within `radius` of `centre` (R6.12, so the
    /// distance `radius` itself counts). The list is in ascending ID order
    /// (R6.5). A rule that says "closer than" tests its candidates again with
    /// the strict comparison.
    pub fn units_within(
        &self,
        state: &BattleState,
        centre: Vec2,
        radius: Fx,
        out: &mut Vec<usize>,
    ) {
        todo!()
    }
}

//! Area effects: the one loop over the enemies inside a radius (SPECS.md
//! rules R6.6 and R8.12).

use crate::num::{Fx, TeamId, UnitId, Vec2};
use crate::state::{BattleEvent, BattleState, TickFrame};

/// Where an area effect lands and whose it is.
#[derive(Clone, Copy)]
pub(crate) struct Area {
    /// The team of the unit that caused it; its units are not touched.
    pub team: TeamId,
    /// The centre.
    pub centre: Vec2,
    /// The radius; a unit at exactly this distance is inside (R6.12).
    pub radius: Fx,
}

/// An area effect: a `Splash` event at the centre (R6.6, also when no unit is
/// inside), then `hit` is called with the ID of every unit of another team
/// that the grid holds within the radius and that is alive when the effect
/// starts, in ID order, except `spared` (the unit a hit has already
/// damaged) and any unit that is intangible when its turn comes (R21.1). `found` is working memory, kept by the caller so that it is
/// reused.
///
/// The splash of a melee blow and of a projectile, Flak Burst, a delayed
/// blast, Death Throes and Acidic Retort all come here; each says in `hit` what a unit
/// inside takes.
pub(crate) fn hit_enemies_around(
    state: &mut BattleState,
    frame: &mut TickFrame,
    area: Area,
    spared: Option<UnitId>,
    found: &mut Vec<usize>,
    mut hit: impl FnMut(&mut BattleState, &mut TickFrame, UnitId),
) {
    frame.events.push(BattleEvent::Splash {
        pos: area.centre,
        radius: area.radius,
    });
    frame
        .grid
        .units_within(state, area.centre, area.radius, found);
    for &index in found.iter() {
        let unit = &state.units[index];
        if unit.team == area.team || Some(unit.id) == spared || unit.is_intangible() {
            continue;
        }
        let victim = unit.id;
        hit(state, frame, victim);
    }
}

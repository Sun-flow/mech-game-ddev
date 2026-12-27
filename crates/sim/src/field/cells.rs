//! The cells of a distance field, worked out when they are first read
//! (SPECS.md rule R8.2; A260).

use std::borrow::Cow;

use super::distance::{CellIndex, FieldSize, cell_of, field_size, fill_cells};
use crate::data::Wall;
use crate::num::{TeamId, UnitId};
use crate::state::{BattleState, FieldCell};

/// The cells of one team's distance field in row order: row 0 first, each
/// row from column 0; rows x columns of them ([`field_size`]).
///
/// A rebuild notes only what the values of R8.2 depend on: the grid, the
/// walls, and the cell and ID of each living enemy at that moment. The
/// passes over the grid run when a rule first needs a cell
/// ([`FieldCells::work_out`]), and not at all when none does before the next
/// rebuild. The values are the same either way, so nothing that reads them,
/// the digest included, can tell when they were worked out.
#[derive(Clone, Debug)]
pub struct FieldCells {
    size: FieldSize,
    walls: Vec<Wall>,
    /// The cell and the ID of every living enemy, in ascending ID order.
    sources: Vec<(CellIndex, UnitId)>,
    /// The cells, when `worked_out`; what an older rebuild left otherwise,
    /// kept so that its memory is used again.
    cells: Vec<FieldCell>,
    worked_out: bool,
}

impl FieldCells {
    /// The field of `team` from the positions in `state`, worked out.
    pub(super) fn of(state: &BattleState, team: TeamId) -> FieldCells {
        let mut field = FieldCells::from(Vec::new());
        field.rebuild(state, team);
        field.work_out();
        field
    }

    /// R8.2: takes the walls and the enemies of `team` from `state` as they
    /// are now. The cells wait for [`FieldCells::work_out`].
    pub(super) fn rebuild(&mut self, state: &BattleState, team: TeamId) {
        self.size = field_size(state.arena_width, state.arena_height);
        self.walls.clone_from(&state.walls);
        self.sources.clear();
        self.sources.extend(
            state
                .units
                .iter()
                .filter(|unit| unit.alive && unit.team != team)
                .map(|unit| (cell_of(self.size, unit.pos), unit.id)),
        );
        self.worked_out = false;
    }

    /// Works the cells out, if that has not been done since the last
    /// rebuild. A rule that is about to read the field calls it first, so
    /// that the passes run once for all the units that read it.
    pub(super) fn work_out(&mut self) {
        if !self.worked_out {
            fill_cells(self.size, &self.walls, &self.sources, &mut self.cells);
            self.worked_out = true;
        }
    }

    /// The cells. Where they have not been worked out since the last
    /// rebuild, this works them out for the caller alone: the values are
    /// right, but the next reader pays again.
    pub fn read(&self) -> Cow<'_, [FieldCell]> {
        if self.worked_out {
            Cow::Borrowed(&self.cells)
        } else {
            let mut cells = Vec::new();
            fill_cells(self.size, &self.walls, &self.sources, &mut cells);
            Cow::Owned(cells)
        }
    }
}

/// A field with these cells, for a test or a tool that sets a field by hand.
impl From<Vec<FieldCell>> for FieldCells {
    fn from(cells: Vec<FieldCell>) -> FieldCells {
        FieldCells {
            size: FieldSize { cols: 0, rows: 0 },
            walls: Vec::new(),
            sources: Vec::new(),
            cells,
            worked_out: true,
        }
    }
}

/// Two fields are equal when their cells are, whenever each was worked out.
impl PartialEq for FieldCells {
    fn eq(&self, other: &FieldCells) -> bool {
        self.read() == other.read()
    }
}

impl Eq for FieldCells {}

#[cfg(test)]
mod tests {
    use super::FieldCells;
    use crate::data::UnitKind;
    use crate::field::{build_fields, field_of, rebuild_field, work_out_field};
    use crate::num::TeamId;
    use crate::state::{BattleState, write_state_bytes};
    use crate::testing::{bare_battle, point, test_arena_walls, unit_on_team};

    /// Two units a side among the walls of layout 3, with their fields.
    fn two_sides() -> BattleState {
        let units = [
            (1, 0, point(100, 200)),
            (2, 0, point(700, 300)),
            (3, 1, point(200, 1_300)),
            (4, 1, point(800, 1_500)),
        ]
        .into_iter()
        .map(|(id, team, pos)| unit_on_team(id, team, UnitKind::Striker, pos))
        .collect();
        let mut state = bare_battle(&[0, 1], test_arena_walls(3), units);
        build_fields(&mut state);
        state
    }

    fn cells_of(state: &BattleState, team: u8) -> &FieldCells {
        &field_of(state, TeamId(team))
            .expect("the team has a field")
            .cells
    }

    fn bytes_of(state: &BattleState) -> Vec<u8> {
        let mut bytes = Vec::new();
        write_state_bytes(state, &mut bytes);
        bytes
    }

    /// A260: a rebuild leaves the work for the first reader.
    #[test]
    fn r8_2_a_rebuilt_field_is_worked_out_once_a_rule_needs_it() {
        let mut state = two_sides();
        assert!(cells_of(&state, 0).worked_out);
        state.units[2].pos = point(500, 900);
        rebuild_field(&mut state, TeamId(0));
        assert!(!cells_of(&state, 0).worked_out);
        assert!(cells_of(&state, 1).worked_out);

        work_out_field(&mut state, TeamId(0));
        assert!(cells_of(&state, 0).worked_out);
    }

    /// R8.2: the field holds the positions of the rebuild, however far the
    /// units have moved, and whoever has died, when it is first read.
    #[test]
    fn r8_2_the_cells_are_those_of_the_rebuild_and_not_of_the_first_read() {
        let mut state = two_sides();
        state.units[2].pos = point(500, 900);
        let mut at_once = state.clone();
        build_fields(&mut at_once);

        rebuild_field(&mut state, TeamId(0));
        state.units[2].pos = point(900, 1_600);
        state.units[3].alive = false;
        state.walls.clear();
        assert_eq!(cells_of(&state, 0), cells_of(&at_once, 0));
        work_out_field(&mut state, TeamId(0));
        assert_eq!(cells_of(&state, 0), cells_of(&at_once, 0));

        build_fields(&mut state);
        assert_ne!(cells_of(&state, 0), cells_of(&at_once, 0));
    }

    /// R6.26: whether a field has been worked out is not part of the state.
    #[test]
    fn r6_26_the_canonical_bytes_do_not_tell_when_a_field_was_worked_out() {
        let mut waiting = two_sides();
        waiting.units[0].pos = point(400, 700);
        rebuild_field(&mut waiting, TeamId(1));
        let mut worked_out = waiting.clone();
        work_out_field(&mut worked_out, TeamId(1));

        assert!(!cells_of(&waiting, 1).worked_out);
        assert!(cells_of(&worked_out, 1).worked_out);
        assert_eq!(bytes_of(&waiting), bytes_of(&worked_out));
        assert_eq!(waiting, worked_out);
    }
}

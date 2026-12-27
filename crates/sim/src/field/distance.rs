//! One distance field per team (SPECS.md rule R8.2).

use super::cells::FieldCells;
use super::sight::{grown_wall, point_in_rect};
use crate::data::{Wall, rule_constants};
use crate::num::{Fx, Rect, TeamId, UnitId, Vec2};
use crate::state::{BattleState, DistanceField, FieldCell};

/// The `dist` of a cell no path reaches, and of every blocked cell; their
/// `label` is 0 (R8.2).
pub const UNREACHABLE: u16 = u16::MAX;

/// The size of the distance-field grid: `cols = arena width / 10` and
/// `rows = arena height / 10` (R8.2); 200 x 350 in the duel layout.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FieldSize {
    /// Columns: cells along x.
    pub cols: u32,
    /// Rows: cells along y. Row 0 is at y = 0, the top.
    pub rows: u32,
}

/// A cell of the distance-field grid. In a field's `cells` list, which is in
/// row order, the cell is item `row x cols + col` (section 6.5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CellIndex {
    /// The column, from 0.
    pub col: u32,
    /// The row, from 0 at the top.
    pub row: u32,
}

/// R8.2: the cost of a step to a straight neighbour.
const STRAIGHT_COST: u16 = 10;

/// R8.2: the cost of a step to a diagonal neighbour.
const DIAGONAL_COST: u16 = 14;

/// A step from a cell to one of its 8 neighbours: the change of column and
/// of row, each -1, 0 or 1.
#[derive(Clone, Copy)]
struct Step {
    col: i32,
    row: i32,
}

impl Step {
    fn is_diagonal(self) -> bool {
        self.col != 0 && self.row != 0
    }

    fn cost(self) -> u16 {
        if self.is_diagonal() {
            DIAGONAL_COST
        } else {
            STRAIGHT_COST
        }
    }
}

/// R8.2: the 8 neighbours in the order a unit that follows the field looks at
/// them: north (row - 1), east (column + 1), south, west, north-east,
/// south-east, south-west, north-west.
const NEIGHBOURS: [Step; 8] = [
    Step { col: 0, row: -1 },
    Step { col: 1, row: 0 },
    Step { col: 0, row: 1 },
    Step { col: -1, row: 0 },
    Step { col: 1, row: -1 },
    Step { col: 1, row: 1 },
    Step { col: -1, row: 1 },
    Step { col: -1, row: -1 },
];

/// The side of a cell, as a raw `Fx` in `i64`.
fn cell_side_raw() -> i64 {
    i64::from(rule_constants().field_cell.raw())
}

/// The grid size for an arena (R8.2).
pub fn field_size(arena_width: Fx, arena_height: Fx) -> FieldSize {
    let cells_along = |length: Fx| {
        let whole_cells = i64::from(length.raw()).div_euclid(cell_side_raw());
        u32::try_from(whole_cells).unwrap_or(0)
    };
    FieldSize {
        cols: cells_along(arena_width),
        rows: cells_along(arena_height),
    }
}

/// R8.2: the cell of the point `p`: column `min(cols - 1, floor(x / 10))`,
/// row `min(rows - 1, floor(y / 10))`.
pub fn cell_of(size: FieldSize, p: Vec2) -> CellIndex {
    // A coordinate below 0, which no unit has (R6.16), counts as 0, so that
    // the result is a cell of the grid whenever the grid has one. The cell
    // is below `count`, so it fits a `u32`.
    let side = cell_side_raw();
    let cell_along = |coordinate: Fx, count: u32| {
        crate::num::cell_along(i64::from(coordinate.raw()), side, count as usize) as u32
    };
    CellIndex {
        col: cell_along(p.x, size.cols),
        row: cell_along(p.y, size.rows),
    }
}

/// The centre of a cell.
pub(crate) fn cell_centre(cell: CellIndex) -> Vec2 {
    let side = cell_side_raw();
    let centre_along = |index: u32| Fx::saturating_from_raw(i64::from(index) * side + side / 2);
    Vec2 {
        x: centre_along(cell.col),
        y: centre_along(cell.row),
    }
}

/// R8.2: whether a cell is blocked: its centre lies inside (edges included) a
/// wall rectangle grown by 15 on every side.
pub fn is_blocked(walls: &[Wall], cell: CellIndex) -> bool {
    let growth = rule_constants().wall_growth_paths;
    let centre = cell_centre(cell);
    walls
        .iter()
        .any(|wall| point_in_rect(centre, &grown_wall(wall, growth)))
}

/// Along one axis, the first and the last cell a wall blocks: the cells whose
/// centres lie from `wall centre - half extent - 15` to `wall centre + half
/// extent + 15`, ends included. The numbers are not cut to the grid, and the
/// last is below the first when the wall blocks no cell.
fn blocked_cells_along(wall_centre: Fx, half_extent: Fx) -> (i64, i64) {
    let side = cell_side_raw();
    let half_side = side / 2;
    let reach = i64::from(half_extent.raw()) + i64::from(rule_constants().wall_growth_paths.raw());
    let low = i64::from(wall_centre.raw()) - reach;
    let high = i64::from(wall_centre.raw()) + reach;
    // Cell k has its centre at k x side + side / 2. The first blocked cell is
    // the lowest k whose centre is at or above `low` (a division rounded up);
    // the last is the highest k whose centre is at or below `high`.
    let first = (low - half_side + side - 1).div_euclid(side);
    let last = (high - half_side).div_euclid(side);
    (first, last)
}

/// R8.2: the wall's blocked rectangle: the rectangle of the cells the wall
/// blocks, with corners (xl, yt) and (xr, yb), the right and bottom edges
/// each less raw 1. A point lies in it, edges included, exactly when the
/// point's cell is blocked by that wall.
pub fn blocked_rect(wall: &Wall) -> Rect {
    let side = cell_side_raw();
    let (first_col, last_col) = blocked_cells_along(wall.centre.x, wall.half_width);
    let (first_row, last_row) = blocked_cells_along(wall.centre.y, wall.half_height);
    let near_edge = |first: i64| Fx::saturating_from_raw(first * side);
    let far_edge = |last: i64| Fx::saturating_from_raw((last + 1) * side - 1);
    Rect {
        min: Vec2 {
            x: near_edge(first_col),
            y: near_edge(first_row),
        },
        max: Vec2 {
            x: far_edge(last_col),
            y: far_edge(last_row),
        },
    }
}

/// The index in `walls` of the first wall whose blocked rectangle holds the
/// point `p`, or `None` when `p` is not in a blocked cell (R8.2, R8.4 step 4).
pub(crate) fn blocking_wall(walls: &[Wall], p: Vec2) -> Option<usize> {
    walls
        .iter()
        .position(|wall| point_in_rect(p, &blocked_rect(wall)))
}

/// How many cells a grid has.
fn cell_count(size: FieldSize) -> usize {
    size.cols as usize * size.rows as usize
}

/// The place of a cell in a field's `cells` list (section 6.5).
fn list_index(size: FieldSize, cell: CellIndex) -> usize {
    cell.row as usize * size.cols as usize + cell.col as usize
}

/// The cell one step away from `cell`, or `None` when it would lie outside
/// the grid (R8.2: such a neighbour does not exist).
fn neighbour(size: FieldSize, cell: CellIndex, step: Step) -> Option<CellIndex> {
    let col = cell.col.checked_add_signed(step.col)?;
    let row = cell.row.checked_add_signed(step.row)?;
    (col < size.cols && row < size.rows).then_some(CellIndex { col, row })
}

/// R8.2: the cell that `step` leads to from `cell`, when that cell exists and
/// the step is allowed: it may not enter a blocked cell, and a diagonal step
/// is allowed only if both cells it passes between (the two straight
/// neighbours shared by the two cells) are not blocked. The rule reads the
/// same in both directions, so the passes and a unit that follows the field
/// share it.
fn step_target(
    size: FieldSize,
    cell: CellIndex,
    step: Step,
    blocked: impl Fn(CellIndex) -> bool,
) -> Option<CellIndex> {
    let target = neighbour(size, cell, step)?;
    if blocked(target) {
        return None;
    }
    if step.is_diagonal() {
        // Both lie inside the grid, because `cell` and `target` do.
        let beside_in_row = CellIndex {
            col: target.col,
            row: cell.row,
        };
        let beside_in_column = CellIndex {
            col: cell.col,
            row: target.row,
        };
        if blocked(beside_in_row) || blocked(beside_in_column) {
            return None;
        }
    }
    Some(target)
}

/// For every cell of the grid, in list order, whether it is blocked (R8.2).
/// Each wall marks the cells of its blocked rectangle that lie in the grid.
fn blocked_cells(walls: &[Wall], size: FieldSize) -> Vec<bool> {
    let mut blocked = vec![false; cell_count(size)];
    let in_grid = |(first, last): (i64, i64), count: u32| {
        let first = u32::try_from(first.max(0)).unwrap_or(u32::MAX);
        let end = u32::try_from((last + 1).clamp(0, i64::from(count))).unwrap_or(0);
        first..end
    };
    for wall in walls {
        let cols = in_grid(
            blocked_cells_along(wall.centre.x, wall.half_width),
            size.cols,
        );
        let rows = in_grid(
            blocked_cells_along(wall.centre.y, wall.half_height),
            size.rows,
        );
        for row in rows {
            for col in cols.clone() {
                blocked[list_index(size, CellIndex { col, row })] = true;
            }
        }
    }
    blocked
}

/// A cell's `dist` and `label` as one number that orders them as R8.2 does:
/// a smaller `dist` first, and on equal `dist` the lower label. A cell no
/// path reaches is (65,535, 0), the lowest key of that `dist`, so no path
/// of that cost or more is ever below it.
fn key_of(cell: FieldCell) -> u64 {
    (u64::from(cell.dist) << 32) | u64::from(cell.label.0)
}

/// The key of a cell reached from a neighbour with key `from` by a step
/// that costs `cost`: the neighbour's label, and its `dist` plus the cost.
fn key_after(from: u64, cost: u16) -> u64 {
    from + (u64::from(cost) << 32)
}

/// The cell of a key that is below (65,535, 0): its `dist` fits a `u16`.
fn cell_of_key(key: u64) -> FieldCell {
    FieldCell {
        dist: (key >> 32) as u16,
        label: UnitId(key as u32),
    }
}

/// The four steps that lead into a cell from the cells a pass has already
/// settled: from the west and the three cells of the row above when the
/// pass runs down the grid, from the east and the three cells of the row
/// below when it runs up.
fn steps_into(down: bool) -> [Step; 4] {
    let row = if down { -1 } else { 1 };
    let col = if down { -1 } else { 1 };
    [
        Step { col, row: 0 },
        Step { col: -1, row },
        Step { col: 0, row },
        Step { col: 1, row },
    ]
}

/// What the passes of [`fill_cells`] read about the grid.
struct Grid<'a> {
    size: FieldSize,
    /// For every cell, whether it is blocked (R8.2).
    blocked: &'a [bool],
    /// For every cell, whether it or one of its 8 neighbours is blocked, so
    /// that a step to or from it must be checked against the rule.
    near_wall: &'a [bool],
}

/// For every cell of the grid, in list order, whether it or one of its 8
/// neighbours is blocked: each wall marks its blocked cells and the ring of
/// cells around them.
fn cells_near_walls(walls: &[Wall], size: FieldSize) -> Vec<bool> {
    let mut near = vec![false; cell_count(size)];
    let in_grid = |(first, last): (i64, i64), count: u32| {
        let first = u32::try_from((first - 1).max(0)).unwrap_or(u32::MAX);
        let end = u32::try_from((last + 2).clamp(0, i64::from(count))).unwrap_or(0);
        first..end
    };
    for wall in walls {
        let cols = in_grid(
            blocked_cells_along(wall.centre.x, wall.half_width),
            size.cols,
        );
        let rows = in_grid(
            blocked_cells_along(wall.centre.y, wall.half_height),
            size.rows,
        );
        for row in rows {
            for col in cols.clone() {
                near[list_index(size, CellIndex { col, row })] = true;
            }
        }
    }
    near
}

/// One row of a pass: every cell of `row` that is not blocked and not a
/// source takes the lowest key that one of the four steps of the pass
/// gives it, if that is below its own. Returns whether a cell changed.
///
/// The cells are taken in the order that settles a cell before the one it
/// leads into: west to east when the pass runs down, east to west when it
/// runs up.
fn pass_row(cells: &mut [FieldCell], grid: &Grid, row: u32, down: bool) -> bool {
    let cols = grid.size.cols as usize;
    let rows = grid.size.rows;
    let steps = steps_into(down);
    // A cell of the first or last column, or of the row the pass starts at,
    // lacks some of the four neighbours, as a cell near a wall may: those
    // take each step through the rule.
    let row_has_all = if down { row > 0 } else { row + 1 < rows };
    let row_start = row as usize * cols;
    let is_blocked_cell = |c: CellIndex| grid.blocked[list_index(grid.size, c)];
    let mut changed = false;
    for place in 0..cols {
        let col = if down { place } else { cols - 1 - place };
        let index = row_start + col;
        if grid.blocked[index] {
            continue;
        }
        let own = cells[index];
        if own.dist == 0 {
            // A source: every step costs more than nothing.
            continue;
        }
        let own_key = key_of(own);
        let mut best = own_key;
        if row_has_all && col > 0 && col + 1 < cols && !grid.near_wall[index] {
            // All four neighbours exist and no step is forbidden. The
            // neighbours of the other row lie `cols` cells before or after
            // this one in the list.
            let beside = if down { index - 1 } else { index + 1 };
            let across = if down { index - cols } else { index + cols };
            let candidates = [
                key_after(key_of(cells[beside]), STRAIGHT_COST),
                key_after(key_of(cells[across - 1]), DIAGONAL_COST),
                key_after(key_of(cells[across]), STRAIGHT_COST),
                key_after(key_of(cells[across + 1]), DIAGONAL_COST),
            ];
            for candidate in candidates {
                best = best.min(candidate);
            }
        } else {
            let cell = CellIndex {
                col: col as u32,
                row,
            };
            for step in steps {
                // The rule reads the same in both directions, so the step
                // from this cell to its neighbour is allowed exactly when
                // the step from the neighbour into this cell is.
                let Some(from) = step_target(grid.size, cell, step, is_blocked_cell) else {
                    continue;
                };
                let from_key = key_of(cells[list_index(grid.size, from)]);
                best = best.min(key_after(from_key, step.cost()));
            }
        }
        if best < own_key {
            cells[index] = cell_of_key(best);
            changed = true;
        }
    }
    changed
}

/// One pass over the rows that may still change: down the grid from
/// `first` when `down`, up the grid from `first` otherwise. It goes on to
/// `at_least` and then for as long as the row before changed. Returns the
/// lowest and the highest row in which a cell changed, or `None`.
fn pass(
    cells: &mut [FieldCell],
    grid: &Grid,
    down: bool,
    first: u32,
    at_least: u32,
) -> Option<(u32, u32)> {
    let last_row = grid.size.rows - 1;
    let mut changed_rows: Option<(u32, u32)> = None;
    let mut row = first;
    loop {
        let changed = pass_row(cells, grid, row, down);
        if changed {
            changed_rows = Some(match changed_rows {
                Some((low, high)) => (low.min(row), high.max(row)),
                None => (row, row),
            });
        }
        let reached = if down {
            row >= at_least
        } else {
            row <= at_least
        };
        let at_the_end = if down { row == last_row } else { row == 0 };
        if at_the_end || (reached && !changed) {
            return changed_rows;
        }
        row = if down { row + 1 } else { row - 1 };
    }
}

/// R8.2: writes a field into `cells`: that of the team whose living enemies
/// stand in the cells of `sources`, each with its ID, among `walls`.
///
/// The values of R8.2 are the one set in which no cell can be lowered by a
/// step from a neighbour: each cell's (`dist`, `label`) is the lowest that
/// any allowed step from a neighbour gives, and a source has `dist` 0 and
/// the lowest ID in its cell. Passes down and up the grid lower the cells
/// until none can be lowered. A pass down settles every cell against its
/// west neighbour and the row above, a pass up against its east neighbour
/// and the row below; a pass only visits the rows where the pass before it
/// changed a cell, the row after them, and on for as long as it changes
/// cells itself, because every other cell still has the neighbours it was
/// settled against. On open ground two passes reach the values and a third
/// finds nothing to change; walls add a pass for each turn a shortest path
/// makes round them. The cost is one pass over the sources to mark them
/// and then depends only on the grid.
pub(super) fn fill_cells(
    size: FieldSize,
    walls: &[Wall],
    sources: &[(CellIndex, UnitId)],
    cells: &mut Vec<FieldCell>,
) {
    let no_path = FieldCell {
        dist: UNREACHABLE,
        label: UnitId::NONE,
    };
    cells.clear();
    cells.resize(cell_count(size), no_path);
    if cells.is_empty() {
        return;
    }
    let blocked = blocked_cells(walls, size);

    // The sources: the cells that hold a living enemy, each labelled with the
    // lowest ID among those enemies. `source_rows` is the lowest and the
    // highest row that holds one.
    let mut source_rows: Option<(u32, u32)> = None;
    for &(at, id) in sources {
        let index = list_index(size, at);
        // No living unit is in a blocked cell (R8.2); if one ever were, the
        // cell stays blocked, as the rule says of every blocked cell.
        if blocked[index] {
            continue;
        }
        let cell = &mut cells[index];
        if cell.dist == 0 {
            cell.label = cell.label.min(id);
        } else {
            *cell = FieldCell { dist: 0, label: id };
        }
        source_rows = Some(match source_rows {
            Some((low, high)) => (low.min(at.row), high.max(at.row)),
            None => (at.row, at.row),
        });
    }

    // With no walls no cell is near one, and the list of blocked cells,
    // all of them free, says so.
    let near_wall = if walls.is_empty() {
        Vec::new()
    } else {
        cells_near_walls(walls, size)
    };
    let grid = Grid {
        size,
        blocked: &blocked,
        near_wall: if walls.is_empty() {
            &blocked
        } else {
            &near_wall
        },
    };
    let Some((first_source_row, last_source_row)) = source_rows else {
        // No living enemy: no cell is reached.
        return;
    };
    let last_row = size.rows - 1;
    // A pass down can lower the cells of the rows that changed (by their
    // west neighbours) and of the row below them; a pass up those of the
    // rows that changed and of the row above them. The first pass down
    // follows the sources, and the first pass up the sources and what the
    // pass down changed.
    let below = |row: u32| (row + 1).min(last_row);
    let first_pass = pass(cells, &grid, true, first_source_row, below(last_source_row));
    let (low, high) = match first_pass {
        Some((low, high)) => (low.min(first_source_row), high.max(last_source_row)),
        None => (first_source_row, last_source_row),
    };
    let mut changed_rows = pass(cells, &grid, false, high, low.saturating_sub(1));
    let mut down = true;
    while let Some((low, high)) = changed_rows {
        changed_rows = if down {
            pass(cells, &grid, true, low, below(high))
        } else {
            pass(cells, &grid, false, high, low.saturating_sub(1))
        };
        down = !down;
    }
}

/// R8.14: builds the field of every team that has a player in the battle,
/// from the positions in `state`, and stores them, worked out, in
/// `state.fields` in ascending team order.
pub fn build_fields(state: &mut BattleState) {
    let mut teams: Vec<TeamId> = state.players.iter().map(|player| player.team).collect();
    teams.sort_unstable();
    teams.dedup();
    let fields = teams
        .into_iter()
        .map(|team| DistanceField {
            team,
            cells: FieldCells::of(state, team),
        })
        .collect();
    state.fields = fields;
}

/// R8.2: rebuilds the field of `team` in place from the positions in `state`.
/// The cells are worked out when they are first needed ([`FieldCells`]).
/// Any algorithm that produces exactly the values of R8.2 is acceptable; the
/// cost must not depend on the number of units beyond marking the sources.
pub fn rebuild_field(state: &mut BattleState, team: TeamId) {
    // A team that has no field is left without one.
    let Some(position) = state.fields.iter().position(|field| field.team == team) else {
        return;
    };
    // The cells are taken out while the rebuild reads the state, and put
    // back, so their memory is reused.
    let nothing = FieldCells::from(Vec::new());
    let mut cells = std::mem::replace(&mut state.fields[position].cells, nothing);
    cells.rebuild(state, team);
    state.fields[position].cells = cells;
}

/// Works out the cells of the field of `team`, if that has not been done
/// since its last rebuild. A step of the tick calls it before a unit reads
/// the field with [`field_cell`] or [`follow_field`].
pub fn work_out_field(state: &mut BattleState, team: TeamId) {
    if let Some(field) = state.fields.iter_mut().find(|field| field.team == team) {
        field.cells.work_out();
    }
}

/// The field of `team`, or `None` when no player of the battle is on it.
pub fn field_of(state: &BattleState, team: TeamId) -> Option<&DistanceField> {
    state.fields.iter().find(|field| field.team == team)
}

/// The cell of the point `p` in the field of `team` (its `dist` and `label`),
/// or `None` when that team has no field. R8.3 step 4 reads the label.
pub(crate) fn field_cell(state: &BattleState, team: TeamId, p: Vec2) -> Option<FieldCell> {
    let field = field_of(state, team)?;
    let size = field_size(state.arena_width, state.arena_height);
    let index = list_index(size, cell_of(size, p));
    field.cells.read().get(index).copied()
}

/// R8.2, "following the field": where a unit of `team` standing at `p` walks.
/// Returns the centre of the neighbouring cell to step towards, or `None`
/// when the unit does not move (its cell's `dist` is 0 or 65,535, or no
/// neighbour qualifies). The caller makes the step (R6.14).
pub(crate) fn follow_field(state: &BattleState, team: TeamId, p: Vec2) -> Option<Vec2> {
    let field = field_of(state, team)?;
    let size = field_size(state.arena_width, state.arena_height);
    let cells = field.cells.read();
    let dist_of = |cell: CellIndex| cells.get(list_index(size, cell)).map(|c| c.dist);
    let here = cell_of(size, p);
    let dist_here = dist_of(here)?;
    if dist_here == 0 || dist_here == UNREACHABLE {
        return None;
    }
    // The first neighbour, in the order of the rule, with the smallest
    // `dist`, provided that it is smaller than this cell's.
    let mut smallest = dist_here;
    let mut chosen = None;
    let is_blocked_cell = |cell: CellIndex| is_blocked(&state.walls, cell);
    for step in NEIGHBOURS {
        let Some(target) = step_target(size, here, step, is_blocked_cell) else {
            continue;
        };
        let Some(dist) = dist_of(target) else {
            continue;
        };
        if dist < smallest {
            smallest = dist;
            chosen = Some(target);
        }
    }
    chosen.map(cell_centre)
}

#[cfg(test)]
mod tests {
    use super::{
        CellIndex, FieldSize, UNREACHABLE, blocked_rect, blocking_wall, build_fields, cell_centre,
        cell_of, field_cell, field_of, field_size, follow_field, is_blocked, rebuild_field,
    };
    use crate::data::{UnitKind, Wall, rule_constants};
    use crate::num::{Fx, PackId, Rect, Slot, TeamId, UnitId, Vec2};
    use crate::state::{BattleState, DistanceField, FieldCell, Unit};

    use crate::testing::{RAW_1, bare_battle, layout_walls, point, unit_on_team, wall};

    /// The grid of the test arena of `crate::testing`, 960 x 1,680.
    const DUEL: FieldSize = FieldSize {
        cols: 96,
        rows: 168,
    };

    fn cell(col: u32, row: u32) -> CellIndex {
        CellIndex { col, row }
    }

    /// These tests are on the duel arena, whose wall layouts are 1 to 5
    /// (section 12.5).
    const DUEL_WALL_LAYOUTS: u8 = 5;

    /// A living unit; the field reads only its ID, team, `alive` and position.
    fn unit(id: u32, team: u8, pos: Vec2) -> Unit {
        Unit {
            owner: Slot(team),
            pack_id: PackId(1),
            hp: Fx::ONE,
            ..unit_on_team(id, team, UnitKind::Striker, pos)
        }
    }

    /// A battle with one player per entry of `teams` (slot = position in the
    /// list) and no fields yet. `units` must be in ascending ID order.
    fn battle(
        width: i32,
        height: i32,
        walls: Vec<Wall>,
        teams: &[u8],
        units: Vec<Unit>,
    ) -> BattleState {
        BattleState {
            arena_width: Fx::from_int(width),
            arena_height: Fx::from_int(height),
            ..bare_battle(teams, walls, units)
        }
    }

    /// A battle of teams 0 and 1 on the test arena, 960 x 1,680, with its
    /// fields built.
    fn duel(walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
        let mut state = battle(960, 1_680, walls, &[0, 1], units);
        build_fields(&mut state);
        state
    }

    /// The duel arena of section 12.5, 2,000 x 3,500, with its fields built:
    /// for the wall layouts, which stand on it.
    fn duel_arena(walls: Vec<Wall>, units: Vec<Unit>) -> BattleState {
        let mut state = battle(2_000, 3_500, walls, &[0, 1], units);
        build_fields(&mut state);
        state
    }

    /// The grid of the duel arena of section 12.5.
    const DUEL_ARENA: FieldSize = FieldSize {
        cols: 200,
        rows: 350,
    };

    /// The cell (`col`, `row`) of the field of `team`.
    fn at(state: &BattleState, team: u8, col: u32, row: u32) -> FieldCell {
        let size = field_size(state.arena_width, state.arena_height);
        let field = field_of(state, TeamId(team)).expect("the team has a field");
        assert_eq!(field.cells.read().len(), (size.cols * size.rows) as usize);
        field.cells.read()[(row * size.cols + col) as usize]
    }

    fn dist(state: &BattleState, team: u8, col: u32, row: u32) -> u16 {
        at(state, team, col, row).dist
    }

    const NO_PATH: FieldCell = FieldCell {
        dist: UNREACHABLE,
        label: UnitId::NONE,
    };

    /// R8.2 written out the slow way, as the check for the passes: every
    /// cell's (`dist`, `label`) pair is lowered until nothing changes. A pair
    /// is lower when its `dist` is smaller, or the `dist` is equal and the
    /// label is lower.
    fn reference_field(state: &BattleState, team: u8) -> Vec<FieldCell> {
        let size = field_size(state.arena_width, state.arena_height);
        let cols = i64::from(size.cols);
        let rows = i64::from(size.rows);
        let index = |col: i64, row: i64| usize::try_from(row * cols + col).unwrap();
        let mut cells = vec![NO_PATH; index(0, rows)];
        let mut blocked_cells = vec![false; cells.len()];
        for row in 0..size.rows {
            for col in 0..size.cols {
                let i = index(i64::from(col), i64::from(row));
                blocked_cells[i] = is_blocked(&state.walls, cell(col, row));
            }
        }
        let blocked = |col: i64, row: i64| blocked_cells[index(col, row)];
        let mut is_source = vec![false; cells.len()];
        for unit in &state.units {
            if !unit.alive || unit.team == TeamId(team) {
                continue;
            }
            let c = cell_of(size, unit.pos);
            let i = index(i64::from(c.col), i64::from(c.row));
            if blocked_cells[i] {
                // Every blocked cell has `dist` 65,535 and `label` 0.
                continue;
            }
            if !is_source[i] || unit.id < cells[i].label {
                cells[i] = FieldCell {
                    dist: 0,
                    label: unit.id,
                };
            }
            is_source[i] = true;
        }
        let steps: [(i64, i64, u16); 8] = [
            (0, -1, 10),
            (1, 0, 10),
            (0, 1, 10),
            (-1, 0, 10),
            (1, -1, 14),
            (1, 1, 14),
            (-1, 1, 14),
            (-1, -1, 14),
        ];
        let mut changed = true;
        while changed {
            changed = false;
            for row in 0..rows {
                for col in 0..cols {
                    if blocked(col, row) || is_source[index(col, row)] {
                        continue;
                    }
                    for (dc, dr, cost) in steps {
                        let (c, r) = (col + dc, row + dr);
                        if c < 0 || c >= cols || r < 0 || r >= rows || blocked(c, r) {
                            continue;
                        }
                        if dc != 0 && dr != 0 && (blocked(c, row) || blocked(col, r)) {
                            continue;
                        }
                        let from = cells[index(c, r)];
                        if from.dist == UNREACHABLE {
                            continue;
                        }
                        let candidate = (from.dist + cost, from.label);
                        let here = &mut cells[index(col, row)];
                        if candidate < (here.dist, here.label) {
                            here.dist = candidate.0;
                            here.label = candidate.1;
                            changed = true;
                        }
                    }
                }
            }
        }
        cells
    }

    fn assert_matches_reference(state: &BattleState, team: u8) {
        let field = field_of(state, TeamId(team)).expect("the team has a field");
        let expected = reference_field(state, team);
        assert_eq!(field.cells.read().len(), expected.len());
        let size = field_size(state.arena_width, state.arena_height);
        for (i, (got, want)) in field.cells.read().iter().zip(&expected).enumerate() {
            let (col, row) = (i as u32 % size.cols, i as u32 / size.cols);
            assert_eq!(got, want, "team {team}, column {col}, row {row}");
        }
    }

    // ----- The grid ------------------------------------------------------

    #[test]
    fn r8_2_the_duel_grid_is_200_by_350() {
        assert_eq!(
            field_size(Fx::from_int(2_000), Fx::from_int(3_500)),
            DUEL_ARENA
        );
        assert_eq!(field_size(Fx::from_int(960), Fx::from_int(1_680)), DUEL);
        assert_eq!(
            field_size(Fx::from_int(60), Fx::from_int(100)),
            FieldSize { cols: 6, rows: 10 }
        );
    }

    #[test]
    fn r8_2_the_cell_of_a_point_is_its_coordinates_divided_by_10_rounded_down() {
        assert_eq!(cell_of(DUEL, point(0, 0)), cell(0, 0));
        assert_eq!(cell_of(DUEL, point(9, 9)), cell(0, 0));
        assert_eq!(cell_of(DUEL, point(10, 0)), cell(1, 0));
        assert_eq!(cell_of(DUEL, point(0, 10)), cell(0, 1));
        assert_eq!(cell_of(DUEL, point(485, 845)), cell(48, 84));
        assert_eq!(cell_of(DUEL, point(959, 1_679)), cell(95, 167));
        // Raw 1 below 10 is still cell 0; 10 itself is cell 1.
        let below_ten = Fx::from_int(10) - RAW_1;
        let p = Vec2 {
            x: below_ten,
            y: below_ten,
        };
        assert_eq!(cell_of(DUEL, p), cell(0, 0));
    }

    #[test]
    fn r8_2_a_point_on_the_far_edge_is_in_the_last_column_and_row() {
        // floor(960 / 10) is 96, and the last column is 95; floor(1,680 / 10)
        // is 168, and the last row is 167.
        assert_eq!(cell_of(DUEL, point(960, 1_680)), cell(95, 167));
        assert_eq!(cell_of(DUEL, point(960, 0)), cell(95, 0));
        assert_eq!(cell_of(DUEL, point(0, 1_680)), cell(0, 167));
    }

    #[test]
    fn the_centre_of_a_cell_is_5_in_from_its_left_and_top_edges() {
        assert_eq!(cell_centre(cell(0, 0)), point(5, 5));
        assert_eq!(cell_centre(cell(42, 74)), point(425, 745));
        assert_eq!(cell_centre(cell(95, 167)), point(955, 1_675));
        // Every centre is in its own cell.
        for c in [cell(0, 0), cell(3, 7), cell(95, 167)] {
            assert_eq!(cell_of(DUEL, cell_centre(c)), c);
        }
    }

    // ----- Blocked cells -------------------------------------------------

    #[test]
    fn r8_2_a_cell_is_blocked_when_its_centre_is_in_a_wall_grown_by_15() {
        // Centre block (480, 840, 40, 80) grown by 15: x 425 to 535, y 745 to
        // 935. Cell centres are at 5, 15, 25 and so on, so columns 42 (centre
        // 425, on the edge) to 53 (centre 535) and rows 74 (745) to 93 (935).
        let walls = [wall(point(480, 840), 40, 80)];
        assert!(is_blocked(&walls, cell(42, 74)));
        assert!(is_blocked(&walls, cell(53, 93)));
        assert!(is_blocked(&walls, cell(42, 93)));
        assert!(is_blocked(&walls, cell(53, 74)));
        assert!(is_blocked(&walls, cell(48, 84)));
        assert!(!is_blocked(&walls, cell(41, 74)));
        assert!(!is_blocked(&walls, cell(42, 73)));
        assert!(!is_blocked(&walls, cell(54, 93)));
        assert!(!is_blocked(&walls, cell(53, 94)));
        assert!(!is_blocked(&walls, cell(0, 0)));
        assert!(!is_blocked(&[], cell(48, 84)));
    }

    #[test]
    fn r8_2_a_centre_must_be_inside_the_grown_wall_not_just_its_cell() {
        // No wall of section 12.5 has a grown edge that falls inside a cell
        // and off its centre, so these two are the test's own.
        // (720, 756, 45, 90) grown by 15 is x 660 to 780, y 651 to 861. Row
        // 65 (centre 655) is the first blocked row and row 85 (centre 855)
        // the last; row 86 (centre 865) is not blocked although the cell
        // starts at 860, inside the grown wall.
        let walls = [
            wall(point(720, 756), 45, 90),
            wall(point(720, 1_764), 45, 90),
        ];
        assert!(is_blocked(&walls, cell(66, 65)));
        assert!(!is_blocked(&walls, cell(66, 64)));
        assert!(is_blocked(&walls, cell(77, 85)));
        assert!(!is_blocked(&walls, cell(77, 86)));
        // The second wall, (720, 1,764, 45, 90): y 1,659 to 1,869. Row 165
        // (centre 1,655) is not blocked although the cell reaches up to
        // 1,660, inside the grown wall; row 166 (centre 1,665) is its first
        // blocked row and row 186 (centre 1,865) its last.
        assert!(!is_blocked(&walls, cell(72, 165)));
        assert!(is_blocked(&walls, cell(72, 166)));
        assert!(is_blocked(&walls, cell(72, 186)));
        assert!(!is_blocked(&walls, cell(72, 187)));
    }

    fn rect_of_cells(first_col: i32, first_row: i32, last_col: i32, last_row: i32) -> Rect {
        Rect {
            min: point(first_col * 10, first_row * 10),
            max: Vec2 {
                x: Fx::from_int((last_col + 1) * 10) - RAW_1,
                y: Fx::from_int((last_row + 1) * 10) - RAW_1,
            },
        }
    }

    #[test]
    fn r8_2_the_blocked_rectangle_runs_from_the_first_blocked_cells_edge_to_raw_1_short_of_the_last()
     {
        // Centre block: columns 42 to 53, rows 74 to 93, so (420, 740) to
        // (540 less raw 1, 940 less raw 1).
        let rect = blocked_rect(&wall(point(480, 840), 40, 80));
        assert_eq!(rect, rect_of_cells(42, 74, 53, 93));
        assert_eq!(rect.min, point(420, 740));
        assert_eq!(rect.max.x.raw(), 540 * 65_536 - 1);
        assert_eq!(rect.max.y.raw(), 940 * 65_536 - 1);
    }

    #[test]
    fn r8_2_the_blocked_rectangles_of_the_wall_layouts() {
        // Worked by hand from section 12.5: grow by 15, then take the cells
        // whose centres (5, 15, 25, ...) are inside.
        // Centre block: (1,000, 1,750, 85, 165) is x 900 to 1,100, y 1,570 to
        // 1,930: columns 90 (905) to 109 (1,095), rows 157 (1,575) to 192
        // (1,925).
        let centre_block = layout_walls(1);
        assert_eq!(
            blocked_rect(&centre_block[0]),
            rect_of_cells(90, 157, 109, 192)
        );
        // Two pillars: (1,000, 1,050, 65, 125) and (1,000, 2,450, 65, 125). x
        // 920 to 1,080 gives columns 92 (925) to 107 (1,075); y 910 to 1,190
        // gives rows 91 (915) to 118 (1,185); y 2,310 to 2,590 gives rows 231
        // (2,315) to 258 (2,585).
        let two_pillars = layout_walls(2);
        assert_eq!(
            blocked_rect(&two_pillars[0]),
            rect_of_cells(92, 91, 107, 118)
        );
        assert_eq!(
            blocked_rect(&two_pillars[1]),
            rect_of_cells(92, 231, 107, 258)
        );
        // Three blocks: (1,000, 875, 105, 85), (1,000, 1,750, 105, 85) and
        // (1,000, 2,625, 105, 85). x 880 to 1,120 gives columns 88 (885) to
        // 111 (1,115); y 775 to 975 gives rows 77 (centre 775, on the edge)
        // to 97 (975); 1,650 to 1,850 rows 165 to 184; 2,525 to 2,725 rows
        // 252 (2,525) to 272 (2,725).
        let three_blocks = layout_walls(3);
        assert_eq!(
            blocked_rect(&three_blocks[0]),
            rect_of_cells(88, 77, 111, 97)
        );
        assert_eq!(
            blocked_rect(&three_blocks[1]),
            rect_of_cells(88, 165, 111, 184)
        );
        assert_eq!(
            blocked_rect(&three_blocks[2]),
            rect_of_cells(88, 252, 111, 272)
        );
        // Offset pair: (940, 1,400, 40, 125) is x 885 to 995, y 1,260 to
        // 1,540: columns 88 (885) to 99 (995), rows 126 (1,265) to 153
        // (1,535). (1,060, 2,100, 40, 125) is x 1,005 to 1,115, y 1,960 to
        // 2,240: columns 100 (1,005) to 111 (1,115), rows 196 (1,965) to 223
        // (2,235).
        let offset_pair = layout_walls(4);
        assert_eq!(
            blocked_rect(&offset_pair[0]),
            rect_of_cells(88, 126, 99, 153)
        );
        assert_eq!(
            blocked_rect(&offset_pair[1]),
            rect_of_cells(100, 196, 111, 223)
        );
        // Two bars: (1,000, 700, 125, 65) is x 860 to 1,140, y 620 to 780:
        // columns 86 (865) to 113 (1,135), rows 62 (625) to 77 (775). (1,000,
        // 2,800, 125, 65) is y 2,720 to 2,880: rows 272 (2,725) to 287
        // (2,875).
        let two_bars = layout_walls(5);
        assert_eq!(blocked_rect(&two_bars[0]), rect_of_cells(86, 62, 113, 77));
        assert_eq!(blocked_rect(&two_bars[1]), rect_of_cells(86, 272, 113, 287));
    }

    #[test]
    fn r8_2_a_point_is_in_a_blocked_rectangle_exactly_when_its_cell_is_blocked_by_that_wall() {
        for number in 1..=DUEL_WALL_LAYOUTS {
            for one_wall in layout_walls(number) {
                let rect = blocked_rect(&one_wall);
                let alone = [one_wall];
                // Every cell, by its centre and its four extreme points.
                for row in 0..DUEL_ARENA.rows {
                    for col in 0..DUEL_ARENA.cols {
                        let c = cell(col, row);
                        let blocked = is_blocked(&alone, c);
                        let left = Fx::from_int(i32::try_from(col).unwrap() * 10);
                        let top = Fx::from_int(i32::try_from(row).unwrap() * 10);
                        let right = left + Fx::from_int(10) - RAW_1;
                        let bottom = top + Fx::from_int(10) - RAW_1;
                        let points = [
                            cell_centre(c),
                            Vec2 { x: left, y: top },
                            Vec2 { x: right, y: top },
                            Vec2 { x: left, y: bottom },
                            Vec2 {
                                x: right,
                                y: bottom,
                            },
                        ];
                        for p in points {
                            assert_eq!(cell_of(DUEL_ARENA, p), c);
                            let inside = rect.min.x <= p.x
                                && p.x <= rect.max.x
                                && rect.min.y <= p.y
                                && p.y <= rect.max.y;
                            assert_eq!(inside, blocked, "wall layout {number}, {c:?}, {p:?}");
                            let found = blocking_wall(&alone, p);
                            assert_eq!(found, blocked.then_some(0), "wall layout {number}, {c:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn section_12_5_blocked_rectangles_are_at_least_40_apart_and_40_from_the_edge() {
        let forty = Fx::from_int(40);
        let width = Fx::from_int(2_000);
        let height = Fx::from_int(3_500);
        for number in 1..=DUEL_WALL_LAYOUTS {
            let rects: Vec<Rect> = layout_walls(number).iter().map(blocked_rect).collect();
            for (i, a) in rects.iter().enumerate() {
                // The far edges are raw 1 short of the cell edge.
                assert!(a.min.x >= forty && a.min.y >= forty, "wall layout {number}");
                assert!(width - (a.max.x + RAW_1) >= forty, "wall layout {number}");
                assert!(height - (a.max.y + RAW_1) >= forty, "wall layout {number}");
                for b in &rects[i + 1..] {
                    let gap_x = (b.min.x - (a.max.x + RAW_1)).max(a.min.x - (b.max.x + RAW_1));
                    let gap_y = (b.min.y - (a.max.y + RAW_1)).max(a.min.y - (b.max.y + RAW_1));
                    assert!(gap_x.max(gap_y) >= forty, "wall layout {number}");
                }
            }
        }
    }

    #[test]
    fn blocking_wall_names_the_first_wall_whose_blocked_rectangle_holds_the_point() {
        let walls = layout_walls(2);
        assert_eq!(blocking_wall(&walls, point(1_000, 1_050)), Some(0));
        assert_eq!(blocking_wall(&walls, point(1_000, 2_450)), Some(1));
        assert_eq!(blocking_wall(&walls, point(1_000, 1_750)), None);
        // (920, 910) is the corner of the first blocked cell, column 92 and
        // row 91; raw 1 left of it is the cell before.
        assert_eq!(blocking_wall(&walls, point(920, 910)), Some(0));
        let p = Vec2 {
            x: Fx::from_int(920) - RAW_1,
            y: Fx::from_int(910),
        };
        assert_eq!(blocking_wall(&walls, p), None);
        // The wall grown by 15 ends at y 1,190, but the cell of y 1,190 (row
        // 119, centre 1,195) is not blocked.
        assert_eq!(blocking_wall(&walls, point(1_000, 1_190)), None);
        assert_eq!(blocking_wall(&[], point(1_000, 1_050)), None);
        // Two walls that both hold the point: the first one is named.
        let twice = [wall(point(480, 840), 40, 80), wall(point(480, 840), 40, 80)];
        assert_eq!(blocking_wall(&twice, point(480, 840)), Some(0));
    }

    // ----- The field's values --------------------------------------------

    #[test]
    fn r8_2_one_enemy_on_open_ground_gives_10_straight_and_14_diagonally() {
        // Team 1's unit 9 stands in cell (0, 0). With no walls the cheapest
        // path to (col, row) takes min(col, row) diagonal steps and the rest
        // straight.
        let state = duel(Vec::new(), vec![unit(9, 1, point(5, 5))]);
        for row in 0..DUEL.rows {
            for col in 0..DUEL.cols {
                let expected = 14 * col.min(row) + 10 * col.abs_diff(row);
                let got = at(&state, 0, col, row);
                assert_eq!(u32::from(got.dist), expected, "column {col}, row {row}");
                assert_eq!(got.label, UnitId(9));
            }
        }
        assert_eq!(dist(&state, 0, 0, 0), 0);
        assert_eq!(dist(&state, 0, 1, 0), 10);
        assert_eq!(dist(&state, 0, 1, 1), 14);
        assert_eq!(dist(&state, 0, 2, 1), 24);
        // The far corner, cell (95, 167): 95 diagonal steps and 72 straight,
        // 95 x 14 + 72 x 10.
        assert_eq!(dist(&state, 0, 95, 167), 2_050);
    }

    #[test]
    fn r8_2_the_sources_of_a_field_are_the_living_enemies_of_its_team() {
        let mut dead = unit(3, 1, point(505, 505));
        dead.alive = false;
        let units = vec![unit(1, 0, point(5, 5)), unit(2, 1, point(5, 1_005)), dead];
        let state = duel(Vec::new(), units);
        // Team 0's field: only unit 2 (team 1, alive), in cell (0, 100), is a
        // source. Cell (0, 0) is 100 straight steps from it; cell (50, 50) is
        // 50 diagonal steps, 50 x 14 = 700.
        assert_eq!(
            at(&state, 0, 0, 100),
            FieldCell {
                dist: 0,
                label: UnitId(2)
            }
        );
        assert_eq!(
            at(&state, 0, 0, 0),
            FieldCell {
                dist: 1_000,
                label: UnitId(2)
            }
        );
        assert_eq!(
            at(&state, 0, 50, 50),
            FieldCell {
                dist: 700,
                label: UnitId(2)
            }
        );
        // Team 1's field: only unit 1 (team 0) is a source.
        assert_eq!(
            at(&state, 1, 0, 0),
            FieldCell {
                dist: 0,
                label: UnitId(1)
            }
        );
        assert_eq!(
            at(&state, 1, 0, 100),
            FieldCell {
                dist: 1_000,
                label: UnitId(1)
            }
        );
    }

    #[test]
    fn r8_2_a_team_with_no_living_enemy_has_no_reachable_cell() {
        let state = duel(Vec::new(), vec![unit(1, 0, point(5, 5))]);
        let field = field_of(&state, TeamId(0)).expect("team 0 has a field");
        assert_eq!(field.cells.read().len(), 96 * 168);
        assert!(field.cells.read().iter().all(|&c| c == NO_PATH));
    }

    #[test]
    fn r8_2_a_source_cell_is_labelled_with_the_lowest_id_in_it() {
        let units = vec![
            unit(4, 1, point(52, 58)),
            unit(7, 1, point(51, 51)),
            unit(9, 1, point(59, 59)),
        ];
        let state = duel(Vec::new(), units);
        assert_eq!(
            at(&state, 0, 5, 5),
            FieldCell {
                dist: 0,
                label: UnitId(4)
            }
        );
        assert_eq!(
            at(&state, 0, 6, 5),
            FieldCell {
                dist: 10,
                label: UnitId(4)
            }
        );
    }

    #[test]
    fn r8_2_a_cell_takes_the_label_of_the_nearest_source_and_the_lowest_on_a_tie() {
        // Unit 20 in cell (2, 0) and unit 10 in cell (8, 0), on row 0.
        let units = vec![unit(10, 1, point(85, 5)), unit(20, 1, point(25, 5))];
        let state = duel(Vec::new(), units);
        assert_eq!(
            at(&state, 0, 3, 0),
            FieldCell {
                dist: 10,
                label: UnitId(20)
            }
        );
        assert_eq!(
            at(&state, 0, 4, 0),
            FieldCell {
                dist: 20,
                label: UnitId(20)
            }
        );
        // Column 5 is 30 from both: the lower ID wins.
        assert_eq!(
            at(&state, 0, 5, 0),
            FieldCell {
                dist: 30,
                label: UnitId(10)
            }
        );
        assert_eq!(
            at(&state, 0, 6, 0),
            FieldCell {
                dist: 20,
                label: UnitId(10)
            }
        );
        // Straight below column 5 every cell is tied too: 3 diagonal steps
        // from either side once past row 3, the rest straight.
        assert_eq!(
            at(&state, 0, 5, 3),
            FieldCell {
                dist: 42,
                label: UnitId(10)
            }
        );
        assert_eq!(
            at(&state, 0, 5, 10),
            FieldCell {
                dist: 112,
                label: UnitId(10)
            }
        );
        // One column to the left the higher ID is nearer.
        assert_eq!(
            at(&state, 0, 4, 10),
            FieldCell {
                dist: 108,
                label: UnitId(20)
            }
        );
        assert_matches_reference(&state, 0);
    }

    #[test]
    fn r8_2_the_tie_rule_holds_whichever_unit_has_the_lower_id() {
        // The same positions with the IDs swapped: the tie goes the other way.
        let units = vec![unit(10, 1, point(25, 5)), unit(20, 1, point(85, 5))];
        let state = duel(Vec::new(), units);
        assert_eq!(
            at(&state, 0, 5, 0),
            FieldCell {
                dist: 30,
                label: UnitId(10)
            }
        );
        assert_eq!(
            at(&state, 0, 5, 10),
            FieldCell {
                dist: 112,
                label: UnitId(10)
            }
        );
        assert_eq!(
            at(&state, 0, 6, 10),
            FieldCell {
                dist: 108,
                label: UnitId(20)
            }
        );
        assert_matches_reference(&state, 0);
    }

    /// A 60 x 60 arena with one wall: the point (25, 25) grown by 15 is 10 to
    /// 40 each way, so cells 1 to 3 in each direction are blocked: a 3 x 3
    /// block in a 6 x 6 grid, with a ring of open cells around it.
    fn small_arena_with_block(units: Vec<Unit>) -> BattleState {
        let mut state = battle(60, 60, vec![wall(point(25, 25), 0, 0)], &[0, 1], units);
        build_fields(&mut state);
        state
    }

    #[test]
    fn r8_2_blocked_cells_have_dist_65535_and_label_0() {
        let state = small_arena_with_block(vec![unit(5, 1, point(5, 5))]);
        for row in 1..=3 {
            for col in 1..=3 {
                assert_eq!(at(&state, 0, col, row), NO_PATH, "column {col}, row {row}");
            }
        }
        assert_eq!(UNREACHABLE, 65_535);
    }

    #[test]
    fn r8_2_a_diagonal_step_may_not_pass_a_blocked_cell() {
        // The enemy is in cell (0, 0). Along the top row: (3, 0) is 30 and
        // (4, 0) is 40. Cell (4, 1) is diagonal to (3, 0), but that step
        // passes between (4, 0) and the blocked (3, 1), so it is not allowed
        // and (4, 1) costs 40 + 10 = 50, not 30 + 14 = 44.
        let state = small_arena_with_block(vec![unit(5, 1, point(5, 5))]);
        assert_eq!(dist(&state, 0, 3, 0), 30);
        assert_eq!(dist(&state, 0, 4, 0), 40);
        assert_eq!(dist(&state, 0, 4, 1), 50);
        // (5, 1) is reached diagonally from (4, 0): both cells beside that
        // step, (5, 0) and (4, 1), are open.
        assert_eq!(dist(&state, 0, 5, 1), 54);
        // Down the right side, straight: (4, 4) is 80 either way round, and
        // (5, 5) is 54 + 4 x 10 = 94 on both sides.
        assert_eq!(dist(&state, 0, 4, 4), 80);
        assert_eq!(dist(&state, 0, 5, 5), 94);
        // The mirror image down the left side.
        assert_eq!(dist(&state, 0, 0, 4), 40);
        assert_eq!(dist(&state, 0, 1, 4), 50);
        assert_eq!(dist(&state, 0, 1, 5), 54);
        assert_matches_reference(&state, 0);
    }

    #[test]
    fn r8_2_a_cell_no_path_reaches_has_dist_65535_and_label_0() {
        // A wall across the whole 100 x 100 arena: (50, 50) with half width
        // 50, grown by 15, is x -15 to 115 and y 35 to 65: rows 3 (centre 35)
        // to 6 (centre 65) are blocked in every column.
        let units = vec![unit(1, 0, point(55, 95)), unit(2, 1, point(55, 5))];
        let mut state = battle(100, 100, vec![wall(point(50, 50), 50, 0)], &[0, 1], units);
        build_fields(&mut state);
        // Team 0's unit is below the wall and its enemy above.
        for col in 0..10 {
            for row in 0..3 {
                assert_eq!(at(&state, 0, col, row).label, UnitId(2));
            }
            for row in 3..10 {
                assert_eq!(at(&state, 0, col, row), NO_PATH, "column {col}, row {row}");
            }
            for row in 0..7 {
                assert_eq!(at(&state, 1, col, row), NO_PATH, "column {col}, row {row}");
            }
        }
        assert_eq!(
            at(&state, 0, 5, 2),
            FieldCell {
                dist: 20,
                label: UnitId(2)
            }
        );
        assert_eq!(
            at(&state, 1, 5, 7),
            FieldCell {
                dist: 20,
                label: UnitId(1)
            }
        );
        // A unit on the cut-off side does not move.
        assert_eq!(follow_field(&state, TeamId(0), point(55, 95)), None);
    }

    #[test]
    fn r8_2_the_field_holds_the_rules_values_in_every_wall_layout() {
        // Units of both teams spread over the arena, some sharing a cell,
        // some dead, none in a blocked cell: every wall's blocked cells lie
        // in x 860 to 1,140, and no unit stands there.
        let mut units = vec![
            unit(1, 0, point(150, 150)),
            unit(2, 0, point(625, 2_915)),
            unit(3, 0, point(710, 1_750)),
            unit(4, 0, point(717, 1_757)),
            unit(5, 0, point(30, 3_470)),
            unit(6, 1, point(1_790, 150)),
            unit(7, 1, point(1_540, 2_992)),
            unit(8, 1, point(1_290, 1_750)),
            unit(9, 1, point(1_297, 1_751)),
            unit(10, 1, point(1_985, 3_485)),
            unit(11, 1, point(1_335, 45)),
            unit(12, 0, point(500, 45)),
        ];
        units[1].alive = false;
        units[6].alive = false;
        for number in 0..=DUEL_WALL_LAYOUTS {
            let walls = if number == 0 {
                Vec::new()
            } else {
                layout_walls(number)
            };
            for u in &units {
                assert_eq!(blocking_wall(&walls, u.pos), None);
            }
            let state = duel_arena(walls, units.clone());
            assert_matches_reference(&state, 0);
            assert_matches_reference(&state, 1);
        }
    }

    /// The next value of a fixed sequence, for the many small arenas of the
    /// test below: the same in every run.
    fn next_value(seed: &mut u64) -> i32 {
        *seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((*seed >> 33) % 100_000) as i32
    }

    /// The passes of the field give the rule's values whatever the walls
    /// and wherever the sources: 400 small arenas with up to four walls
    /// anywhere (over each other, on an edge, closing a corner off) and up
    /// to six units of each team, some dead.
    #[test]
    fn r8_2_the_field_holds_the_rules_values_on_any_walls_and_sources() {
        let mut seed = 2_026;
        for case in 0..400 {
            let width = 60 + 10 * (next_value(&mut seed) % 15);
            let height = 60 + 10 * (next_value(&mut seed) % 20);
            let mut walls = Vec::new();
            for _ in 0..next_value(&mut seed) % 5 {
                let centre = point(
                    next_value(&mut seed) % width,
                    next_value(&mut seed) % height,
                );
                walls.push(wall(
                    centre,
                    5 + next_value(&mut seed) % 40,
                    5 + next_value(&mut seed) % 40,
                ));
            }
            let mut units = Vec::new();
            for team in [0u8, 1] {
                for _ in 0..1 + next_value(&mut seed) % 6 {
                    let pos = point(
                        next_value(&mut seed) % width,
                        next_value(&mut seed) % height,
                    );
                    let id = units.len() as u32 + 1;
                    let mut one = unit(id, team, pos);
                    one.alive = next_value(&mut seed) % 7 != 0;
                    units.push(one);
                }
            }
            let mut state = battle(width, height, walls, &[0, 1], units);
            build_fields(&mut state);
            for team in [0, 1] {
                let field = field_of(&state, TeamId(team)).expect("the team has a field");
                assert_eq!(
                    field.cells.read(),
                    reference_field(&state, team),
                    "case {case}, team {team}: arena {width} x {height}, walls {:?}",
                    state.walls
                );
            }
        }
    }

    /// One source in a corner or on an edge of the duel arena, with walls:
    /// the places a pass leaves last, on a grid of the real size.
    #[test]
    fn r8_2_the_field_holds_the_rules_values_from_a_source_in_a_corner() {
        let cases: [(i32, i32, u8, (i32, i32)); 2] = [
            (2_000, 3_500, 2, (1_995, 3_495)),
            (2_000, 3_500, 4, (5, 1_750)),
        ];
        for (width, height, number, (x, y)) in cases {
            let units = vec![unit(1, 1, point(x, y))];
            let mut state = battle(width, height, layout_walls(number), &[0, 1], units);
            build_fields(&mut state);
            assert_matches_reference(&state, 0);
        }
    }

    #[test]
    fn r8_2_the_way_round_the_centre_block() {
        // Centre block blocks columns 90 to 109 and rows 157 to 192. The
        // enemy stands in cell (115, 175), right of the block; cell (84, 175)
        // is left of it, on the same row.
        let state = duel_arena(layout_walls(1), vec![unit(2, 1, point(1_155, 1_755))]);
        // With no wall it would be 31 straight steps, 310. The cheapest way
        // round goes under the block, along row 193, which is 18 rows down
        // (row 156, above it, is 19 rows up). The 21 column steps from column
        // 89 to column 110 are straight, because a diagonal step may not pass
        // a blocked cell; the other 10 column steps are diagonal and cover
        // 10 of the 36 row steps: 21 x 10 + 10 x 14 + 26 x 10 = 610.
        assert_eq!(dist(&state, 0, 84, 175), 610);
        assert_eq!(at(&state, 0, 90, 175), NO_PATH);
        assert_eq!(at(&state, 0, 109, 192), NO_PATH);
        assert_eq!(dist(&state, 0, 110, 175), 50);
        // Above the block, row 156 is open. (110, 156) is 5 columns and 19
        // rows from the enemy: 5 diagonal steps and 14 straight; (109, 156)
        // is one straight step further.
        assert_eq!(dist(&state, 0, 110, 156), 5 * 14 + 14 * 10);
        assert_eq!(dist(&state, 0, 109, 156), 5 * 14 + 14 * 10 + 10);
        assert_matches_reference(&state, 0);
    }

    // ----- Building and reading fields -----------------------------------

    #[test]
    fn r8_14_one_field_per_team_with_a_player_in_ascending_team_order() {
        let units = vec![unit(1, 0, point(5, 5)), unit(2, 3, point(95, 5))];
        let mut state = battle(1_680, 960, Vec::new(), &[3, 0, 3, 0], units);
        build_fields(&mut state);
        let teams: Vec<TeamId> = state.fields.iter().map(|field| field.team).collect();
        assert_eq!(teams, [TeamId(0), TeamId(3)]);
        for field in &state.fields {
            assert_eq!(field.cells.read().len(), 168 * 96);
        }
        assert_eq!(
            at(&state, 0, 9, 0),
            FieldCell {
                dist: 0,
                label: UnitId(2)
            }
        );
        assert_eq!(
            at(&state, 3, 0, 0),
            FieldCell {
                dist: 0,
                label: UnitId(1)
            }
        );
        assert!(field_of(&state, TeamId(1)).is_none());
        assert!(field_of(&state, TeamId(2)).is_none());
        assert_eq!(field_cell(&state, TeamId(1), point(5, 5)), None);
        assert_eq!(follow_field(&state, TeamId(1), point(5, 5)), None);
    }

    #[test]
    fn r8_14_building_again_replaces_the_fields() {
        let units = vec![unit(1, 0, point(5, 5)), unit(2, 1, point(95, 5))];
        let mut state = duel(Vec::new(), units);
        let first = state.fields.clone();
        state.fields.push(DistanceField {
            team: TeamId(7),
            cells: Vec::new().into(),
        });
        build_fields(&mut state);
        assert_eq!(state.fields, first);
    }

    #[test]
    fn r8_2_every_other_team_is_an_enemy() {
        // Three teams (the `test-8` layout has up to eight): team 0's field
        // has the units of teams 1 and 2 as sources.
        let units = vec![
            unit(1, 0, point(5, 5)),
            unit(2, 1, point(105, 5)),
            unit(3, 2, point(5, 105)),
        ];
        let mut state = battle(1_680, 960, Vec::new(), &[0, 1, 2], units);
        build_fields(&mut state);
        assert_eq!(
            at(&state, 0, 10, 0),
            FieldCell {
                dist: 0,
                label: UnitId(2)
            }
        );
        assert_eq!(
            at(&state, 0, 0, 10),
            FieldCell {
                dist: 0,
                label: UnitId(3)
            }
        );
        assert_eq!(
            at(&state, 0, 0, 0),
            FieldCell {
                dist: 100,
                label: UnitId(2)
            }
        );
        assert_eq!(
            at(&state, 1, 10, 0),
            FieldCell {
                dist: 100,
                label: UnitId(1)
            }
        );
        assert_eq!(
            at(&state, 2, 0, 0),
            FieldCell {
                dist: 0,
                label: UnitId(1)
            }
        );
        for team in 0..3 {
            assert_matches_reference(&state, team);
        }
    }

    #[test]
    fn r8_2_a_rebuild_reads_the_positions_at_that_moment_and_changes_one_team() {
        let units = vec![unit(1, 0, point(5, 5)), unit(2, 1, point(95, 5))];
        let mut state = duel(Vec::new(), units);
        let team_1_before = field_of(&state, TeamId(1))
            .expect("team 1 has a field")
            .clone();
        // Both units move; only team 0's field is rebuilt.
        state.units[0].pos = point(5, 55);
        state.units[1].pos = point(195, 5);
        rebuild_field(&mut state, TeamId(0));
        assert_eq!(
            at(&state, 0, 19, 0),
            FieldCell {
                dist: 0,
                label: UnitId(2)
            }
        );
        assert_eq!(
            at(&state, 0, 9, 0),
            FieldCell {
                dist: 100,
                label: UnitId(2)
            }
        );
        assert_eq!(field_of(&state, TeamId(1)), Some(&team_1_before));
        assert_eq!(
            at(&state, 1, 0, 0),
            FieldCell {
                dist: 0,
                label: UnitId(1)
            }
        );
        // Then team 1's.
        rebuild_field(&mut state, TeamId(1));
        assert_eq!(
            at(&state, 1, 0, 5),
            FieldCell {
                dist: 0,
                label: UnitId(1)
            }
        );
        assert_eq!(
            at(&state, 1, 0, 0),
            FieldCell {
                dist: 50,
                label: UnitId(1)
            }
        );
        assert_eq!(state.fields.len(), 2);
        assert_eq!(state.fields[0].team, TeamId(0));
        assert_eq!(state.fields[1].team, TeamId(1));
    }

    #[test]
    fn r8_2_a_rebuild_drops_a_source_that_died() {
        let units = vec![
            unit(1, 0, point(5, 5)),
            unit(2, 1, point(95, 5)),
            unit(3, 1, point(5, 95)),
        ];
        let mut state = duel(Vec::new(), units);
        assert_eq!(
            at(&state, 0, 0, 8),
            FieldCell {
                dist: 10,
                label: UnitId(3)
            }
        );
        state.units[2].alive = false;
        rebuild_field(&mut state, TeamId(0));
        assert_eq!(
            at(&state, 0, 0, 9),
            FieldCell {
                dist: 9 * 14,
                label: UnitId(2)
            }
        );
        // A team that has no field is left alone.
        let before = state.clone();
        rebuild_field(&mut state, TeamId(5));
        assert_eq!(state, before);
    }

    #[test]
    fn field_cell_reads_the_cell_of_a_point() {
        let units = vec![unit(1, 0, point(5, 5)), unit(2, 1, point(95, 5))];
        let state = duel(Vec::new(), units);
        let expected = Some(FieldCell {
            dist: 60,
            label: UnitId(2),
        });
        assert_eq!(field_cell(&state, TeamId(0), point(30, 0)), expected);
        assert_eq!(field_cell(&state, TeamId(0), point(39, 9)), expected);
        let own = Some(FieldCell {
            dist: 0,
            label: UnitId(1),
        });
        assert_eq!(field_cell(&state, TeamId(1), point(5, 5)), own);
        // The far corner of the arena reads the last cell.
        let last = Some(at(&state, 0, 95, 167));
        assert_eq!(field_cell(&state, TeamId(0), point(960, 1_680)), last);
    }

    // ----- Following the field -------------------------------------------

    #[test]
    fn following_the_field_steps_to_the_centre_of_the_neighbour_with_the_smallest_dist() {
        // The enemy is in cell (0, 0).
        let state = duel(Vec::new(), vec![unit(2, 1, point(5, 5))]);
        // From (3, 3), dist 42: north-west (2, 2) is 28, north and west 38.
        assert_eq!(
            follow_field(&state, TeamId(0), point(35, 35)),
            Some(point(25, 25))
        );
        // Anywhere in the cell gives the same answer.
        assert_eq!(
            follow_field(&state, TeamId(0), point(30, 39)),
            Some(point(25, 25))
        );
        // From (3, 0), on the top row: west (2, 0) is 20, south-west 24;
        // north does not exist.
        assert_eq!(
            follow_field(&state, TeamId(0), point(35, 5)),
            Some(point(25, 5))
        );
        // From (2, 1), dist 24: north 20, west 14, north-west 10.
        assert_eq!(
            follow_field(&state, TeamId(0), point(25, 15)),
            Some(point(15, 5))
        );
        // From (0, 4), on the left edge: north.
        assert_eq!(
            follow_field(&state, TeamId(0), point(5, 45)),
            Some(point(5, 35))
        );
        // From the far corner, whose point is in the last cell: north-west.
        let from_corner = follow_field(&state, TeamId(0), point(960, 1_680));
        assert_eq!(from_corner, Some(point(945, 1_665)));
    }

    #[test]
    fn following_the_field_does_not_move_a_unit_whose_cell_has_dist_0() {
        let state = duel(Vec::new(), vec![unit(2, 1, point(5, 5))]);
        assert_eq!(follow_field(&state, TeamId(0), point(5, 5)), None);
        assert_eq!(follow_field(&state, TeamId(0), point(9, 0)), None);
    }

    #[test]
    fn following_the_field_does_not_move_a_unit_with_no_path() {
        // No enemy: every cell is 65,535.
        let state = duel(Vec::new(), vec![unit(1, 0, point(505, 505))]);
        assert_eq!(follow_field(&state, TeamId(0), point(505, 505)), None);
    }

    #[test]
    fn following_the_field_breaks_ties_in_the_order_n_e_s_w_ne_se_sw_nw() {
        // Enemies in the cells north (5, 4), east (6, 5), south (5, 6) and
        // west (4, 5) of cell (5, 5), all with dist 0: north is first.
        let all_four = vec![
            unit(11, 1, point(55, 45)),
            unit(12, 1, point(65, 55)),
            unit(13, 1, point(55, 65)),
            unit(14, 1, point(45, 55)),
        ];
        let state = duel(Vec::new(), all_four.clone());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(55, 45))
        );
        // Without the northern one: east, then south, then west.
        let state = duel(Vec::new(), all_four[1..].to_vec());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(65, 55))
        );
        let state = duel(Vec::new(), all_four[2..].to_vec());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(55, 65))
        );
        let state = duel(Vec::new(), all_four[3..].to_vec());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(45, 55))
        );
    }

    #[test]
    fn following_the_field_breaks_diagonal_ties_in_the_order_ne_se_sw_nw() {
        // Enemies in the four diagonal neighbours of (5, 5), all dist 0; the
        // straight neighbours are 10 each, so a diagonal one is chosen.
        let all_four = vec![
            unit(11, 1, point(65, 45)),
            unit(12, 1, point(65, 65)),
            unit(13, 1, point(45, 65)),
            unit(14, 1, point(45, 45)),
        ];
        let state = duel(Vec::new(), all_four.clone());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(65, 45))
        );
        let state = duel(Vec::new(), all_four[1..].to_vec());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(65, 65))
        );
        let state = duel(Vec::new(), all_four[2..].to_vec());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(45, 65))
        );
        let state = duel(Vec::new(), all_four[3..].to_vec());
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(45, 45))
        );
    }

    #[test]
    fn following_the_field_skips_a_diagonal_step_past_a_blocked_cell() {
        // The 6 x 6 arena with cells 1 to 3 blocked each way and the enemy in
        // (0, 0). From (4, 1), dist 50: north-west (3, 0) has the smallest
        // dist, 30, but the step passes the blocked (3, 1); north (4, 0) is
        // 40 and is taken.
        let state = small_arena_with_block(vec![unit(5, 1, point(5, 5))]);
        assert_eq!(
            follow_field(&state, TeamId(0), point(45, 15)),
            Some(point(45, 5))
        );
        // From (1, 4), the mirror image: north-west (0, 3) is 30 but passes
        // the blocked (1, 3); west (0, 4) is 40.
        assert_eq!(
            follow_field(&state, TeamId(0), point(15, 45)),
            Some(point(5, 45))
        );
        // From (5, 1), dist 54: north-west (4, 0) is 40 and both cells beside
        // the step are open.
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 15)),
            Some(point(45, 5))
        );
        // From (4, 4), dist 80: north (4, 3) and west (3, 4) are both 70;
        // north-west is blocked. North comes first.
        assert_eq!(
            follow_field(&state, TeamId(0), point(45, 45)),
            Some(point(45, 35))
        );
    }

    #[test]
    fn following_the_field_never_enters_a_blocked_cell_and_always_lowers_dist() {
        // From every open cell of every wall layout, the chosen neighbour is
        // open, is next to the cell, and has a smaller dist; and a cell with
        // a path always has such a neighbour.
        for number in 1..=DUEL_WALL_LAYOUTS {
            let walls = layout_walls(number);
            let state = duel_arena(walls.clone(), vec![unit(2, 1, point(1_875, 1_745))]);
            for row in 0..DUEL_ARENA.rows {
                for col in 0..DUEL_ARENA.cols {
                    let from = cell(col, row);
                    let here = at(&state, 0, col, row).dist;
                    let next = follow_field(&state, TeamId(0), cell_centre(from));
                    if here == 0 || here == UNREACHABLE {
                        assert_eq!(next, None);
                        continue;
                    }
                    let to = cell_of(DUEL_ARENA, next.expect("a cell with a path has a way on"));
                    assert_eq!(cell_centre(to), next.unwrap());
                    assert!(!is_blocked(&walls, to));
                    assert!(to.col.abs_diff(col) <= 1 && to.row.abs_diff(row) <= 1);
                    let step = if to.col != col && to.row != row {
                        14
                    } else {
                        10
                    };
                    assert_eq!(at(&state, 0, to.col, to.row).dist + step, here);
                }
            }
        }
    }

    // ----- Cases the second reader asked for ------------------------------

    #[test]
    fn r8_2_an_arena_that_is_not_a_multiple_of_10_has_only_whole_cells() {
        // 105 / 10 is 10 whole cells; the strip from 100 to 105 belongs to
        // the last cell, like the far edge.
        let size = field_size(Fx::from_int(105), Fx::from_int(99));
        assert_eq!(size, FieldSize { cols: 10, rows: 9 });
        assert_eq!(cell_of(size, point(104, 98)), cell(9, 8));
        assert_eq!(cell_of(size, point(99, 89)), cell(9, 8));
        assert_eq!(cell_of(size, point(89, 79)), cell(8, 7));
    }

    #[test]
    fn a_coordinate_below_0_reads_the_first_column_or_row() {
        assert_eq!(cell_of(DUEL, point(-1, 25)), cell(0, 2));
        assert_eq!(cell_of(DUEL, point(25, -30)), cell(2, 0));
        let just_below = Vec2 {
            x: Fx::ZERO - RAW_1,
            y: Fx::ZERO - RAW_1,
        };
        assert_eq!(cell_of(DUEL, just_below), cell(0, 0));
    }

    #[test]
    fn an_arena_with_no_cells_has_empty_fields_and_nobody_moves() {
        let units = vec![unit(1, 0, point(0, 0)), unit(2, 1, point(5, 5))];
        let mut state = battle(9, 9, vec![wall(point(5, 5), 1, 1)], &[0, 1], units);
        build_fields(&mut state);
        assert_eq!(state.fields.len(), 2);
        assert!(
            state
                .fields
                .iter()
                .all(|field| field.cells.read().is_empty())
        );
        assert_eq!(field_cell(&state, TeamId(0), point(0, 0)), None);
        assert_eq!(follow_field(&state, TeamId(0), point(0, 0)), None);
        rebuild_field(&mut state, TeamId(0));
        assert!(state.fields[0].cells.read().is_empty());
    }

    #[test]
    fn r8_2_a_dead_enemy_with_a_lower_id_does_not_label_the_cell() {
        let mut dead = unit(3, 1, point(51, 51));
        dead.alive = false;
        let units = vec![dead, unit(8, 1, point(55, 55)), unit(9, 1, point(58, 52))];
        let state = duel(Vec::new(), units);
        assert_eq!(
            at(&state, 0, 5, 5),
            FieldCell {
                dist: 0,
                label: UnitId(8)
            }
        );
        assert_eq!(at(&state, 0, 5, 6).label, UnitId(8));
    }

    #[test]
    fn r8_2_a_blocked_cell_stays_blocked_even_if_a_unit_were_in_it() {
        // The rules keep every living unit out of blocked cells. Should one
        // be there all the same, "every blocked cell has dist 65,535 and
        // label 0" holds: the unit is no source.
        let units = vec![unit(5, 1, point(25, 25)), unit(6, 1, point(55, 55))];
        let state = small_arena_with_block(units);
        assert_eq!(at(&state, 0, 2, 2), NO_PATH);
        assert_eq!(
            at(&state, 0, 5, 5),
            FieldCell {
                dist: 0,
                label: UnitId(6)
            }
        );
        assert_eq!(at(&state, 0, 0, 0).label, UnitId(6));
        assert_matches_reference(&state, 0);
        // With only the unit in the blocked cell, nothing is reachable.
        let state = small_arena_with_block(vec![unit(5, 1, point(25, 25))]);
        let field = field_of(&state, TeamId(0)).expect("team 0 has a field");
        assert!(field.cells.read().iter().all(|&c| c == NO_PATH));
    }

    #[test]
    fn following_the_field_prefers_a_straight_neighbour_to_a_diagonal_one_on_a_tie() {
        // Enemies in (5, 4), north of (5, 5), and in (6, 4), north-east of
        // it: both have dist 0, and north comes before north-east.
        let units = vec![unit(11, 1, point(55, 45)), unit(12, 1, point(65, 45))];
        let state = duel(Vec::new(), units);
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(55, 45))
        );
        // West (4, 5) against north-west (4, 4): west, the last straight
        // one, still comes before every diagonal one.
        let units = vec![unit(11, 1, point(45, 45)), unit(12, 1, point(45, 55))];
        let state = duel(Vec::new(), units);
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(45, 55))
        );
        // West against north-east.
        let units = vec![unit(11, 1, point(65, 45)), unit(12, 1, point(45, 55))];
        let state = duel(Vec::new(), units);
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(45, 55))
        );
    }

    #[test]
    fn following_the_field_does_not_move_when_no_neighbour_has_a_smaller_dist() {
        // A field written by hand, which no search produces: every cell has
        // dist 50, so no neighbour's dist is smaller than the cell's own.
        let mut state = duel(Vec::new(), vec![unit(2, 1, point(5, 5))]);
        let mut cells = state.fields[0].cells.read().into_owned();
        for one_cell in &mut cells {
            one_cell.dist = 50;
        }
        state.fields[0].cells = cells.clone().into();
        assert_eq!(follow_field(&state, TeamId(0), point(55, 55)), None);
        // One neighbour lower than the rest, but equal to the unit's cell,
        // is not enough; one lower than the cell is.
        let south_west = (6 * DUEL.cols + 4) as usize;
        cells[south_west].dist = 49;
        state.fields[0].cells = cells.clone().into();
        assert_eq!(
            follow_field(&state, TeamId(0), point(55, 55)),
            Some(point(45, 65))
        );
        let own = (5 * DUEL.cols + 5) as usize;
        cells[own].dist = 49;
        state.fields[0].cells = cells.clone().into();
        assert_eq!(follow_field(&state, TeamId(0), point(55, 55)), None);
    }

    #[test]
    fn the_cell_side_and_wall_growth_come_from_the_constants_table() {
        // The numbers the hand calculations above use (section 12.4).
        assert_eq!(rule_constants().field_cell, Fx::from_int(10));
        assert_eq!(rule_constants().wall_growth_paths, Fx::from_int(15));
    }
}

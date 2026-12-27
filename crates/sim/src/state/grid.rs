//! The uniform grid for neighbour lookups (SPECS.md rule R8.4).

use super::{BattleState, Unit};
use crate::num::{Fx, UnitId, Vec2, within};

/// The side of a grid cell (R8.4: an implementation value, 50 to start
/// with). It never changes a result.
const CELL_SIDE: Fx = Fx::from_int(50);

/// R8.4, "uniform grid": the index every neighbour lookup uses (separation,
/// target search, splash, auras), so that no step of the tick compares every
/// unit with every other unit (HR4).
///
/// It is rebuilt by a counting sort of the units in ID order. Its cell size
/// is an implementation value and never changes a result: every rule is
/// defined by distances, not by cells. It is working memory of the tick, not
/// part of the state or its digest.
///
/// Its cells are those of the arena's grid that the units stand in and the
/// ones between them, not the whole arena's: a rebuild goes over every cell
/// it has, and on a large board a small battle stands in a few of them.
#[derive(Clone, Debug, Default)]
pub struct UniformGrid {
    /// The raw x and y of the corner of the grid's first cell: a multiple
    /// of the cell's side, so the cells are those of a grid over the arena.
    origin: (i64, i64),
    /// How many cells the grid is wide; 0 before the first rebuild.
    cols: usize,
    /// How many cells the grid is high.
    rows: usize,
    /// For cell number n (row x `cols` + column), `entries[starts[n] ..
    /// starts[n + 1]]` are its units. One item longer than that needs: the
    /// counting sort uses the extra one while it fills the cells.
    starts: Vec<usize>,
    /// The living units at the last rebuild, sorted by cell and, inside a
    /// cell, by ascending ID.
    entries: Vec<GridEntry>,
    /// The units added since the last rebuild ([`UniformGrid::add`]), in
    /// no order; every lookup reads all of them, so the list is kept short.
    added: Vec<GridEntry>,
}

/// One unit as the grid saw it at the last rebuild.
#[derive(Clone, Copy, Debug, Default)]
struct GridEntry {
    /// Its ID.
    id: UnitId,
    /// Its place in `state.units` at the rebuild.
    index: usize,
    /// Its position at the rebuild.
    pos: Vec2,
}

impl UniformGrid {
    /// Rebuilds the grid from the positions of the living units of `state`.
    /// The grid then answers for those positions until the next rebuild:
    /// whoever moves or adds units and needs them found rebuilds it.
    pub(crate) fn rebuild(&mut self, state: &BattleState) {
        self.rebuild_with(state, |_| true);
    }

    /// [`UniformGrid::rebuild`] for the living units of `state` that `keep`
    /// accepts, and no others: a grid of one sort of unit, for a lookup that
    /// only ever wants that sort and would otherwise read past all the rest.
    pub(crate) fn rebuild_with(&mut self, state: &BattleState, keep: impl Fn(&Unit) -> bool) {
        // The cells from the lowest to the highest the kept units stand in,
        // along each axis; one cell when there is no such unit.
        let side = i64::from(CELL_SIDE.raw());
        let mut bounds: Option<[i64; 4]> = None;
        for unit in state.units.iter().filter(|unit| unit.alive && keep(unit)) {
            let (x, y) = (i64::from(unit.pos.x.raw()), i64::from(unit.pos.y.raw()));
            bounds = Some(match bounds {
                Some([low_x, high_x, low_y, high_y]) => {
                    [low_x.min(x), high_x.max(x), low_y.min(y), high_y.max(y)]
                }
                None => [x, x, y, y],
            });
        }
        let [low_x, high_x, low_y, high_y] = bounds.unwrap_or([0; 4]);
        let first = (low_x.div_euclid(side), low_y.div_euclid(side));
        self.origin = (first.0 * side, first.1 * side);
        self.cols = cells_between(first.0, high_x.div_euclid(side));
        self.rows = cells_between(first.1, high_y.div_euclid(side));
        let cell_count = self.cols * self.rows;

        // A counting sort in three passes over the units in ID order, so the
        // units of a cell stay in ID order. Pass 1 counts the units of cell n
        // into `starts[n + 2]`.
        self.starts.clear();
        self.starts.resize(cell_count + 2, 0);
        let mut living = 0;
        for unit in state.units.iter().filter(|unit| unit.alive && keep(unit)) {
            let cell = self.cell_of(unit.pos);
            self.starts[cell + 2] += 1;
            living += 1;
        }
        // Pass 2 turns the counts into running totals: `starts[n + 1]` is now
        // where the units of cell n begin.
        for n in 1..self.starts.len() {
            self.starts[n] += self.starts[n - 1];
        }
        // Pass 3 puts each unit at the next free place of its cell, moving
        // `starts[n + 1]` up to where cell n ends, which is where cell n + 1
        // begins: `starts[n]` is then where cell n begins.
        self.added.clear();
        self.entries.clear();
        self.entries.resize(living, GridEntry::default());
        for (index, unit) in state.units.iter().enumerate() {
            if !unit.alive || !keep(unit) {
                continue;
            }
            let cell = self.cell_of(unit.pos);
            let next_free = &mut self.starts[cell + 1];
            self.entries[*next_free] = GridEntry {
                id: unit.id,
                index,
                pos: unit.pos,
            };
            *next_free += 1;
        }
    }

    /// Adds `unit`, which appeared since the last rebuild (R8.10, R21.16),
    /// so that the lookups find it as they would after a rebuild, without
    /// the cost of one: step 8 can add a unit before each of many lookups.
    /// The caller rebuilds once [`UniformGrid::added`] is no longer small.
    pub(crate) fn add(&mut self, unit: &Unit) {
        self.added.push(GridEntry {
            id: unit.id,
            // Its place is found by its ID.
            index: usize::MAX,
            pos: unit.pos,
        });
    }

    /// How many units were added since the last rebuild.
    pub(crate) fn added(&self) -> usize {
        self.added.len()
    }

    /// Clears `out` and fills it with the position in `state.units` of every
    /// unit that was in the grid at the last rebuild or added since, is alive in `state`
    /// now, and whose centre is within `radius` of `centre` (R6.12, so the
    /// distance `radius` itself counts). The list is in ascending ID order
    /// (R6.5). A rule that says "closer than" tests its candidates again with
    /// the strict comparison.
    pub(crate) fn units_within(
        &self,
        state: &BattleState,
        centre: Vec2,
        radius: Fx,
        out: &mut Vec<usize>,
    ) {
        out.clear();
        self.for_each_within(state, centre, radius, |index| out.push(index));
        // Places in `state.units` ascend with the IDs (section 6.5).
        out.sort_unstable();
    }

    /// Calls `visit` once with the position in `state.units` of every unit
    /// that [`UniformGrid::units_within`] would list for the same arguments,
    /// in the order the cells hold them, which is no order of the rules. It
    /// saves the sorting, and is only for a caller whose result is the same
    /// in whatever order it meets the units (R6.5): one that takes a minimum
    /// with the ID as tie-break, for example.
    pub(crate) fn for_each_within(
        &self,
        state: &BattleState,
        centre: Vec2,
        radius: Fx,
        mut visit: impl FnMut(usize),
    ) {
        if radius < Fx::ZERO {
            return;
        }
        for entry in &self.added {
            if within(entry.pos, centre, radius)
                && let Some(index) = living_index(state, entry)
            {
                visit(index);
            }
        }
        if self.entries.is_empty() {
            return;
        }
        // The cells the circle's bounding square touches. A position outside
        // the grid counts as in the nearest cell, here as in `rebuild`, so
        // every unit within the radius is in one of these cells.
        let reach = i64::from(radius.raw());
        let (x, y) = (
            i64::from(centre.x.raw()) - self.origin.0,
            i64::from(centre.y.raw()) - self.origin.1,
        );
        // A circle that ends before the first cell or begins after the last
        // holds no unit of the grid: every one stands inside its cells.
        if x + reach < 0 || y + reach < 0 {
            return;
        }
        let side = i64::from(CELL_SIDE.raw());
        if x - reach >= to_i64(self.cols) * side || y - reach >= to_i64(self.rows) * side {
            return;
        }
        let (first_col, last_col) = (
            cell_along(x - reach, self.cols),
            cell_along(x + reach, self.cols),
        );
        let (first_row, last_row) = (
            cell_along(y - reach, self.rows),
            cell_along(y + reach, self.rows),
        );

        for row in first_row..=last_row {
            let first_cell = row * self.cols + first_col;
            let last_cell = row * self.cols + last_col;
            // The cells of one row are neighbours in `entries` too.
            let (Some(&from), Some(&to)) =
                (self.starts.get(first_cell), self.starts.get(last_cell + 1))
            else {
                continue;
            };
            for entry in self.entries.get(from..to).unwrap_or_default() {
                if !within(entry.pos, centre, radius) {
                    continue;
                }
                if let Some(index) = living_index(state, entry) {
                    visit(index);
                }
            }
        }
    }

    /// The number of the cell that holds `pos`.
    fn cell_of(&self, pos: Vec2) -> usize {
        let col = cell_along(i64::from(pos.x.raw()) - self.origin.0, self.cols);
        let row = cell_along(i64::from(pos.y.raw()) - self.origin.1, self.rows);
        row * self.cols + col
    }
}

/// Where the unit of `entry` is in `state.units` now, if it is still alive.
/// Its place at the rebuild is tried first; when units were added since (R8.10)
/// and the list has shifted, the unit is found by its ID.
fn living_index(state: &BattleState, entry: &GridEntry) -> Option<usize> {
    let index = match state.units.get(entry.index) {
        Some(unit) if unit.id == entry.id => entry.index,
        _ => state.unit_index(entry.id)?,
    };
    state
        .units
        .get(index)
        .filter(|unit| unit.alive)
        .map(|_| index)
}

/// How many cells there are from cell `first` to cell `last` along an axis:
/// at least one.
fn cells_between(first: i64, last: i64) -> usize {
    usize::try_from(last - first + 1).unwrap_or(1).max(1)
}

/// `count` as an `i64`; a count that does not fit is as large as one can be.
fn to_i64(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

/// The column (or row) of the raw coordinate `raw`, counted from the grid's
/// origin, in a grid of `count` columns (or rows): the cell it falls in, or
/// the nearest one when it lies outside the grid.
fn cell_along(raw: i64, count: usize) -> usize {
    crate::num::cell_along(raw, i64::from(CELL_SIDE.raw()), count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::UnitKind;
    use crate::num::{Rng, within};
    use crate::testing::{SLOT_1, battle_of, point, unit_on_team, whole};

    fn built(units: Vec<Unit>) -> (BattleState, UniformGrid) {
        let state = battle_of(&[0, 1], Vec::new(), units);
        let mut grid = UniformGrid::default();
        grid.rebuild(&state);
        (state, grid)
    }

    fn found(grid: &UniformGrid, state: &BattleState, centre: Vec2, radius: Fx) -> Vec<u32> {
        // The list is cleared first, whatever it held.
        let mut out = vec![usize::MAX; 3];
        grid.units_within(state, centre, radius, &mut out);
        out.iter().map(|&index| state.units[index].id.0).collect()
    }

    /// Units spread over the whole arena, the edges and corners included, by
    /// a generator with a fixed seed.
    fn scattered(count: u32) -> Vec<Unit> {
        let mut rng = Rng::from_seed(42);
        let mut coordinate = |limit: u64| {
            let raw = rng.next_u64() % (limit * 65_536 + 1);
            Fx::from_raw(i32::try_from(raw).unwrap())
        };
        (1..=count)
            .map(|n| {
                let pos = Vec2 {
                    x: coordinate(960),
                    y: coordinate(1_680),
                };
                let id = if n % 2 == 0 { n } else { SLOT_1 | n };
                unit_on_team(id, (id >> 24) as u8, UnitKind::Chaff, pos)
            })
            .collect::<Vec<_>>()
            .into_iter()
            .fold(Vec::new(), |mut sorted: Vec<Unit>, u| {
                let at = sorted.partition_point(|other| other.id < u.id);
                sorted.insert(at, u);
                sorted
            })
    }

    /// R8.10: units that appear after a rebuild and are added one by one
    /// are found as a rebuild would find them, wherever they stand in the
    /// unit list, also in a grid that held no unit, and a rebuild forgets
    /// the list of the added.
    #[test]
    fn units_added_since_the_rebuild_are_found_as_after_a_rebuild() {
        let all = scattered(300);
        // Every third unit appears later.
        let (later, first): (Vec<Unit>, Vec<Unit>) =
            all.iter().cloned().partition(|unit| unit.id.0 % 3 == 0);
        for start in [first, Vec::new()] {
            let (mut state, mut grid) = built(start);
            for unit in &later {
                let at = state.units.partition_point(|other| other.id < unit.id);
                state.units.insert(at, unit.clone());
                grid.add(unit);
            }
            assert_eq!(grid.added(), later.len());
            let mut rebuilt = UniformGrid::default();
            rebuilt.rebuild(&state);
            for centre in [
                point(0, 0),
                point(480, 840),
                point(960, 1_680),
                point(333, 77),
            ] {
                for radius in [0, 60, 250, 3_000] {
                    assert_eq!(
                        found(&grid, &state, centre, whole(radius)),
                        found(&rebuilt, &state, centre, whole(radius)),
                        "{centre:?} {radius}"
                    );
                }
            }
            // An added unit that has died is found no more.
            let victim = later[0].id;
            state.unit_mut(victim).unwrap().alive = false;
            assert!(!found(&grid, &state, point(480, 840), whole(3_000)).contains(&victim.0));
            grid.rebuild(&state);
            assert_eq!(grid.added(), 0);
        }
    }

    #[test]
    fn an_empty_grid_finds_nothing() {
        let (state, grid) = built(Vec::new());
        assert!(found(&grid, &state, point(100, 100), whole(5_000)).is_empty());
        // A grid that was never rebuilt finds nothing either.
        let (state, _) = built(vec![unit_on_team(1, 0, UnitKind::Chaff, point(100, 100))]);
        let never_built = UniformGrid::default();
        assert!(found(&never_built, &state, point(100, 100), whole(50)).is_empty());
    }

    #[test]
    fn r6_12_the_distance_itself_counts() {
        let (state, grid) = built(vec![
            unit_on_team(1, 0, UnitKind::Chaff, point(100, 100)),
            unit_on_team(2, 0, UnitKind::Chaff, point(130, 140)),
            unit_on_team(3, 0, UnitKind::Chaff, point(160, 100)),
        ]);
        // Unit 2 is exactly 50 from (100, 100); unit 3 is 60 away.
        assert_eq!(found(&grid, &state, point(100, 100), whole(50)), [1, 2]);
        assert_eq!(
            found(&grid, &state, point(100, 100), whole(50) - Fx::from_raw(1)),
            [1]
        );
        assert_eq!(found(&grid, &state, point(100, 100), whole(60)), [1, 2, 3]);
        // A radius of 0 finds what stands on the centre.
        assert_eq!(found(&grid, &state, point(130, 140), Fx::ZERO), [2]);
        assert!(found(&grid, &state, point(131, 140), Fx::ZERO).is_empty());
        // A negative radius finds nothing.
        assert!(found(&grid, &state, point(100, 100), whole(-1)).is_empty());
    }

    #[test]
    fn r6_5_the_list_is_in_ascending_id_order_across_cells_and_teams() {
        // Listed by ID; the positions run the other way across several cells.
        let (state, grid) = built(vec![
            unit_on_team(1, 0, UnitKind::Chaff, point(390, 300)),
            unit_on_team(2, 0, UnitKind::Chaff, point(210, 300)),
            unit_on_team(3, 0, UnitKind::Chaff, point(300, 210)),
            unit_on_team(SLOT_1 | 1, 1, UnitKind::Chaff, point(300, 390)),
            unit_on_team(SLOT_1 | 2, 1, UnitKind::Chaff, point(300, 300)),
            unit_on_team(SLOT_1 | 3, 1, UnitKind::Chaff, point(300, 300)),
        ]);
        assert_eq!(
            found(&grid, &state, point(300, 300), whole(90)),
            [1, 2, 3, SLOT_1 | 1, SLOT_1 | 2, SLOT_1 | 3]
        );
        let mut out = Vec::new();
        grid.units_within(&state, point(300, 300), whole(90), &mut out);
        assert_eq!(out, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn only_living_units_are_found() {
        let mut units = vec![
            unit_on_team(1, 0, UnitKind::Chaff, point(100, 100)),
            unit_on_team(2, 0, UnitKind::Chaff, point(105, 100)),
            unit_on_team(3, 0, UnitKind::Chaff, point(110, 100)),
        ];
        // Dead at the rebuild.
        units[0].alive = false;
        let (mut state, grid) = built(units);
        assert_eq!(found(&grid, &state, point(100, 100), whole(30)), [2, 3]);
        // Dies after the rebuild: no longer found, with no rebuild.
        state.units[2].alive = false;
        assert_eq!(found(&grid, &state, point(100, 100), whole(30)), [2]);
    }

    #[test]
    fn the_grid_answers_for_the_positions_at_the_last_rebuild() {
        let (mut state, mut grid) =
            built(vec![unit_on_team(1, 0, UnitKind::Chaff, point(100, 100))]);
        state.units[0].pos = point(900, 500);
        assert_eq!(found(&grid, &state, point(100, 100), whole(10)), [1]);
        assert!(found(&grid, &state, point(900, 500), whole(10)).is_empty());
        grid.rebuild(&state);
        assert!(found(&grid, &state, point(100, 100), whole(10)).is_empty());
        assert_eq!(found(&grid, &state, point(900, 500), whole(10)), [1]);
    }

    #[test]
    fn a_unit_added_after_the_rebuild_is_not_found_and_shifts_nothing() {
        let (mut state, mut grid) = built(vec![
            unit_on_team(5, 0, UnitKind::Chaff, point(100, 100)),
            unit_on_team(SLOT_1 | 5, 1, UnitKind::Chaff, point(110, 100)),
        ]);
        // A spawned unit of slot 0 sorts between the two (R6.19).
        let spawned = unit_on_team(0x0080_0001, 0, UnitKind::Chaff, point(105, 100));
        state.units.insert(1, spawned);
        let mut out = Vec::new();
        grid.units_within(&state, point(100, 100), whole(30), &mut out);
        // The positions are those in `state.units` now.
        assert_eq!(out, [0, 2]);
        grid.rebuild(&state);
        grid.units_within(&state, point(100, 100), whole(30), &mut out);
        assert_eq!(out, [0, 1, 2]);
    }

    #[test]
    fn a_rebuild_forgets_the_units_of_the_one_before() {
        let (mut state, mut grid) = built(scattered(300));
        state.units.truncate(10);
        grid.rebuild(&state);
        let everything = found(&grid, &state, point(480, 840), whole(3_000));
        assert_eq!(everything.len(), 10);
        state.units.clear();
        grid.rebuild(&state);
        assert!(found(&grid, &state, point(480, 840), whole(3_000)).is_empty());
    }

    #[test]
    fn r8_4_the_grid_finds_exactly_what_comparing_every_unit_finds() {
        let (mut state, mut grid) = built(scattered(1_500));
        for unit in state.units.iter_mut().step_by(7) {
            unit.alive = false;
        }
        grid.rebuild(&state);

        let centres = [
            point(0, 0),
            point(960, 1_680),
            point(480, 840),
            point(959, 3),
            point(50, 50),
            point(100, 1_600),
            point(-40, 840),
            point(1_080, 1_720),
            Vec2 {
                x: Fx::from_raw(50 * 65_536 - 1),
                y: Fx::from_raw(100 * 65_536 + 1),
            },
        ];
        let radii = [
            Fx::ZERO,
            whole(1),
            whole(12),
            whole(50),
            whole(51),
            whole(120),
            whole(500),
            whole(2_500),
        ];
        let mut total = 0;
        for centre in centres {
            for radius in radii {
                let expected: Vec<u32> = state
                    .units
                    .iter()
                    .filter(|unit| unit.alive && within(unit.pos, centre, radius))
                    .map(|unit| unit.id.0)
                    .collect();
                total += expected.len();
                assert_eq!(found(&grid, &state, centre, radius), expected);
            }
        }
        assert!(total > 5_000);
        // Around every 50th unit, with the separation-sized radius.
        for unit in state.units.iter().step_by(50) {
            let expected: Vec<u32> = state
                .units
                .iter()
                .filter(|other| other.alive && within(other.pos, unit.pos, whole(40)))
                .map(|other| other.id.0)
                .collect();
            assert_eq!(found(&grid, &state, unit.pos, whole(40)), expected);
        }
    }

    #[test]
    fn units_outside_the_arena_are_still_found() {
        // No rule puts a unit there; the grid must not lose one all the same.
        let (state, grid) = built(vec![
            unit_on_team(1, 0, UnitKind::Chaff, point(-20, -20)),
            unit_on_team(2, 0, UnitKind::Chaff, point(980, 1_710)),
        ]);
        assert_eq!(found(&grid, &state, point(0, 0), whole(30)), [1]);
        // (980, 1,710) is 20 and 30 beyond the far corner (960, 1,680):
        // about 36.1 from it.
        assert_eq!(found(&grid, &state, point(960, 1_680), whole(40)), [2]);
        assert_eq!(found(&grid, &state, point(480, 840), whole(5_000)), [1, 2]);
    }

    #[test]
    fn the_unsorted_visit_meets_each_unit_of_the_sorted_list_once() {
        let (mut state, mut grid) = built(scattered(1_500));
        for unit in state.units.iter_mut().step_by(7) {
            unit.alive = false;
        }
        grid.rebuild(&state);
        // Some die after the rebuild, and a unit added since shifts the list.
        for unit in state.units.iter_mut().step_by(11) {
            unit.alive = false;
        }
        let spawned = unit_on_team(0x0080_0001, 0, UnitKind::Chaff, point(480, 840));
        let at = state.units.partition_point(|other| other.id < spawned.id);
        state.units.insert(at, spawned);

        let mut sorted = Vec::new();
        let mut total = 0;
        let mut out_of_order = 0;
        for centre in [
            point(480, 840),
            point(0, 0),
            point(960, 1_680),
            point(-40, 900),
            point(310, 1_205),
        ] {
            for radius in [
                whole(-1),
                Fx::ZERO,
                whole(12),
                whole(50),
                whole(120),
                whole(260),
                whole(2_500),
            ] {
                grid.units_within(&state, centre, radius, &mut sorted);
                let mut visited = Vec::new();
                grid.for_each_within(&state, centre, radius, |index| visited.push(index));
                out_of_order += usize::from(!visited.is_sorted());
                visited.sort_unstable();
                assert_eq!(visited, sorted);
                total += sorted.len();
            }
        }
        assert!(total > 2_500);
        // The visit really is in another order than the list: a caller that
        // needs the ID order must not use it.
        assert!(out_of_order > 0);
    }

    #[test]
    fn a_grid_of_one_sort_of_unit_finds_that_sort_and_nothing_else() {
        let mut units = scattered(1_200);
        for unit in units.iter_mut().step_by(3) {
            unit.kind = UnitKind::Sentinel;
        }
        for unit in units.iter_mut().step_by(5) {
            unit.alive = false;
        }
        let state = battle_of(&[0, 1], Vec::new(), units);
        let wanted = |unit: &Unit| unit.kind == UnitKind::Sentinel && unit.team.0 == 1;
        let mut grid = UniformGrid::default();
        // What an earlier rebuild held is forgotten.
        grid.rebuild(&state);
        grid.rebuild_with(&state, wanted);

        let mut total = 0;
        for centre in [
            point(480, 840),
            point(0, 0),
            point(960, 1_680),
            point(77, 1_300),
        ] {
            for radius in [Fx::ZERO, whole(50), whole(120), whole(400), whole(2_500)] {
                let expected: Vec<u32> = state
                    .units
                    .iter()
                    .filter(|unit| unit.alive && wanted(unit) && within(unit.pos, centre, radius))
                    .map(|unit| unit.id.0)
                    .collect();
                total += expected.len();
                assert_eq!(found(&grid, &state, centre, radius), expected);
            }
        }
        assert!(total > 300);
        // A grid of nothing finds nothing.
        grid.rebuild_with(&state, |_| false);
        assert!(found(&grid, &state, point(480, 840), whole(2_500)).is_empty());
    }
}

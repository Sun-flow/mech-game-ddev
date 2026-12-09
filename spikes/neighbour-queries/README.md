# Spike: neighbour queries for separation and targeting

- **Question:** what does it cost per tick to push overlapping units apart and to find each unit's nearest enemy, for 500 to 20,000 units, comparing the old prototype's all-pairs loops with a uniform grid?
- **Date:** 2026-12-09
- **Machine:** Linux cloud container, 4 virtual cores of an Intel Xeon at 2.30 GHz, 15 GB RAM, rustc 1.97.0, `cargo run --release`.
- **Run:** `cargo run --release` in this folder. No dependencies.

## Method

Two armies of mixed-size units (radius 5, 10 and 20) are packed along a front line, in an arena whose area grows with the unit count. One "tick" computes, for every unit, the separation push from every overlapping unit (the old prototype's rule: push apart by half the overlap, with 5% slack) and the ID of its nearest enemy.

- **All pairs:** every unit against every other unit, as in the old `update_movement` and `update_targeting`.
- **Grid:** units are bucketed into a uniform grid by counting sort, in ID order, so iteration order is the same on every machine. Separation looks at the 3 x 3 cells around a unit. Nearest enemy searches a per-team grid in growing square rings and stops when no farther cell can hold a closer enemy; ties go to the lower ID.

Each figure is the median of repeated runs. The program also checks that both methods choose the same targets and the same pushes (to within float rounding from a different summation order).

## Result

| Units | All pairs, ms | Grid, ms | Grid: separation only, ms | Grid: exact nearest enemy only, ms |
| --- | --- | --- | --- | --- |
| 500 | 0.49 | 0.16 | 0.07 | 0.09 |
| 1,000 | 1.89 | 0.44 | 0.16 | 0.30 |
| 2,000 | 7.40 | 1.23 | 0.35 | 0.91 |
| 5,000 | 45.71 | 5.01 | 0.94 | 4.19 |
| 10,000 | 180.40 | 15.53 | 1.94 | 13.70 |
| 20,000 | 720.67 | 51.74 | 4.06 | 48.02 |

Targets were identical in every case; the largest push difference was 0.000008.

## What it shows

- All-pairs work grows with the square of the unit count: at 5,000 units it alone is 46 ms, almost three 60 Hz ticks. It cannot stay.
- Grid separation is linear: about 0.2 ms per 1,000 units.
- An exact nearest-enemy search every tick for every unit is the expensive part even with a grid (4.2 ms at 5,000), because units behind the front line must search many empty cells. Targeting needs a cheaper method: re-target a fraction of units each tick, or take the nearest enemy from the distance field that pathfinding already floods (see the pathfinding spike).
- Summation order changes float results in the last bits, so the order of neighbour iteration must be fixed by the spec whatever number format is chosen.

### Second machine

The same program on a Windows 11 laptop (16-core x86-64 processor; model not recorded here, to keep machine details out of the repository), rustc 1.94.1 with the MSVC toolchain, run through a Remote Control session on 2026-12-09 gave the same picture, somewhat faster. At 5,000 units: all pairs 33.1 ms, grid 3.9 ms (separation 0.82 ms, exact nearest enemy 3.18 ms).

## Limits

One machine, one synthetic layout, single-threaded, units not moving between ticks. Rebuilding the grids is included in the grid times.

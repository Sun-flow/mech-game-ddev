# Spike: pathfinding for 1000s of units

- **Question:** what does pathfinding cost per tick for 1,000 to 10,000 units on a walled grid, comparing one A* search per unit (the old prototype's method) with one distance field per team?
- **Date:** 2026-12-09
- **Machine:** Linux cloud container, 4 virtual cores of an Intel Xeon at 2.30 GHz, 15 GB RAM, rustc 1.97.0, `cargo run --release`.
- **Run:** `cargo run --release` in this folder. No dependencies.

## Method

Two arena sizes on a 10-unit grid: 168 x 96 cells (the old arena, 16,128 cells) and 336 x 192 cells (four times the area, a guess at an 8-player arena, 64,512 cells). Walls with gaps run down the centre. Costs are integers (10 straight, 14 diagonal), with no cutting of wall corners.

- **A\* per unit:** binary-heap A* with an octile heuristic from a random cell on one side to a random cell on the other; 2,000 searches timed. The per-tick figure assumes every unit re-plans every 30 ticks (the old prototype's 0.5 s), spread evenly.
- **Distance field per team:** one Dijkstra flood from the cells of every enemy unit at once. Each cell ends with its distance to the nearest enemy and that enemy's ID (ties to the lower ID). A unit then steps to its lowest-cost neighbour cell: no search per unit. Per-tick figures assume each team's field is re-flooded every 10 ticks; "2 teams" is a 1v1, "8 teams" is an 8-player free-for-all.

## Result

| Arena cells | Units | A* per search, microseconds | A* per tick, ms | One flood, ms | Fields per tick, 2 teams, ms | Fields per tick, 8 teams, ms |
| --- | --- | --- | --- | --- | --- | --- |
| 16,128 | 1,000 | 110 | 3.7 | 1.46 | 0.29 | 1.17 |
| 16,128 | 2,000 | 129 | 8.6 | 1.52 | 0.30 | 1.22 |
| 16,128 | 5,000 | 129 | 21.5 | 1.65 | 0.33 | 1.32 |
| 16,128 | 10,000 | 114 | 38.1 | 1.81 | 0.36 | 1.45 |
| 64,512 | 1,000 | 446 | 14.8 | 6.23 | 1.25 | 4.98 |
| 64,512 | 2,000 | 443 | 29.5 | 6.23 | 1.25 | 4.99 |
| 64,512 | 5,000 | 451 | 75.2 | 6.38 | 1.28 | 5.10 |
| 64,512 | 10,000 | 456 | 151.8 | 6.58 | 1.32 | 5.26 |

## What it shows

- A* per unit grows with the unit count and with the arena: 21.5 ms per tick at 5,000 units in the old arena, more than a whole 16.7 ms tick, and 75 ms in the larger one.
- A distance field costs the same whatever the unit count (1.5 to 1.8 ms per flood in the old arena). For a 1v1 that is about 0.3 ms per tick amortized.
- The field also yields a nearest enemy for every cell, which answers the targeting cost found in the neighbour-queries spike.
- For 8 separate teams on the larger arena the fields cost about 5 ms per tick as measured; a coarser grid, a longer re-flood interval or a bucket queue would lower it. That belongs to the later milestone.
- Integer costs make the field identical on every machine by construction.

### Second machine

The same program on a Windows 11 laptop (16-core x86-64 processor; model not recorded here, to keep machine details out of the repository), rustc 1.94.1 with the MSVC toolchain, run through a Remote Control session on 2026-12-09 gave the same picture, somewhat faster. At 5,000 units in the old arena: A* 15.3 ms per tick, one flood 1.43 ms, fields 0.29 ms per tick for 2 teams; larger arena: A* 72.0 ms, one flood 5.66 ms, fields 4.52 ms per tick for 8 teams.

## Limits

One machine, one wall layout, single-threaded. The field gives "towards the nearest enemy", which is the old targeting rule; it does not by itself handle Taunt, minimum-range retreat or line of sight, which stay per-unit checks. Units larger than one cell need clearance handling that this spike does not model.

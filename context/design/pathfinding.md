---
title: Design note: pathfinding
topic: design
sources:
  - Brief B4.2, B5.3, B8; definition of done HR4, TC3, TC7, CQ11; legacy.md rows L10, L35, L52
  - spikes/pathfinding, run on Linux and on Windows, 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: pathfinding

## Summary

The old game runs one A* search per unit, which the spike measured at 21.5 ms per tick for 5,000 units, more than a whole 60 Hz tick. The recommendation is one distance field per team: a single flood over the arena grid from every enemy unit, refreshed a few times a second, after which each unit just steps to its cheapest neighbouring cell. The cost does not grow with the number of units (about 0.3 ms per tick for a 1v1 in the old arena), the field uses whole numbers so it is identical on every machine, and it also tells each cell which enemy is nearest.

## What it must do

- Move 1000s of units around walls towards enemies without a per-unit search (HR4, TC7). Replaces per-unit A* on a 10-unit grid (L35, L52).
- Work with terrain walls if treemom keeps them (L10), and with layouts for up to 8 players ([arena-and-player-layout.md](arena-and-player-layout.md)).
- Be researched and measured before adoption (CQ11, TC3).

## Constraints

- Results must be identical on every client: whole-number costs, a fixed tie-break, a fixed order of expansion.
- Units differ in size (radius 5 to 20), so a wide unit must not be routed through a gap it cannot fit.
- Behaviours that change where a unit wants to go (Taunt, keeping a minimum range, holding still for Entrench) sit on top of pathfinding as per-unit rules.

## Options

### A. One distance field per team (recommended)

- **How it works.** The arena is a grid. For each team, flood outward from the cells of all its enemies at once; every cell ends with its walking distance to the nearest enemy and that enemy's ID (ties go to the lower ID). Costs are whole numbers (10 straight, 14 diagonal), with no cutting of wall corners. A unit reads its cell and steps towards the cheapest neighbour. Each team's field is refreshed on a fixed schedule (for example every sixth of a second), staggered so no tick pays for more than one flood.
- **Costs.** One flood is 1.65 ms in the old arena (16,128 cells) whatever the unit count, so about 0.33 ms per tick for two teams. Memory is a few bytes per cell per team.
- **Risks.** All units of a team that stand in one cell head the same way, which can funnel them; separation ([physics-and-collision.md](physics-and-collision.md)) spreads them. "Nearest by walking distance" differs slightly from the old "nearest in a straight line" when a wall is between. Wide units need either walls thickened by their radius or a second field for large units: a detail for the spec, not measured in the spike.
- **Rules out.** Per-unit destinations chosen freely by a player. The game has none today (Q10); if commands during battle are ever added, they need fields per destination or a per-unit search for the commanded units only.

### B. A* per unit (the old stack)

- **How it works.** Each unit searches for its own path and re-plans every half second (L35).
- **Costs.** 129 microseconds per search in the old arena, 451 in an arena four times the area. At 5,000 units that is 21.5 and 75.2 ms per tick.
- **Risks.** It is the scaling limit named in L52. Spreading searches over more ticks makes units react late.
- **Rules out.** HR4 at 1000s of units.

### C. No pathfinding: steer straight and slide along walls

- **How it works.** Units walk straight at their target and slide along anything they hit.
- **Costs.** Almost nothing.
- **Risks.** Units get stuck in concave wall shapes. Acceptable only if terrain is dropped or every wall layout is convex and sparse.
- **Rules out.** Terrain layouts like today's (L10).

## Evidence

Spike [pathfinding](../../spikes/pathfinding/README.md), 2026-12-09, Linux cloud machine (4 virtual cores, single thread):

| Arena cells | Units | A* per tick, ms | One flood, ms | Fields per tick, 2 teams, ms | Fields per tick, 8 teams, ms |
| --- | --- | --- | --- | --- | --- |
| 16,128 | 2,000 | 8.6 | 1.52 | 0.30 | 1.22 |
| 16,128 | 5,000 | 21.5 | 1.65 | 0.33 | 1.32 |
| 64,512 | 5,000 | 75.2 | 6.38 | 1.28 | 5.10 |

The per-tick field figures assume a refresh every 10 ticks at 60 ticks per second. On the Windows laptop at 5,000 units: A* 15.3 ms per tick, one flood 1.43 ms, fields 0.29 ms per tick for two teams (old arena); A* 72.0 ms, one flood 5.66 ms, fields 4.52 ms per tick for eight teams (larger arena).

The spike's stated limits: one wall layout, single-threaded, no handling of unit size, and the field gives "towards the nearest enemy" only.

## Recommendation

Option A. It removes the unit count from the cost, it is exact on every machine by construction, and it hands targeting a nearest enemy for free. Eight separate teams in a large arena cost about 5 ms per tick as measured, which fits a 33 ms tick but is the first thing to tune when larger matches arrive (coarser grid, longer refresh interval). The trade-off treemom is choosing between is group movement that follows shared fields (A) against individual paths that cannot be afforded at this scale (B).

## Decision

treemom, 2026-12-09: option A, one distance field per team. Walls are in the first milestone as a host option; destructible cover waits.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q2 (whether terrain walls join the first milestone): without walls, option C would do for the first milestone, but A is still needed before 8 players or terrain.
- Q5 (unit counts and reference machine).

## Related

- [physics-and-collision.md](physics-and-collision.md) (targeting uses the field), [arena-and-player-layout.md](arena-and-player-layout.md) (teams and arena size set the cost), [number-representation.md](number-representation.md), [simulation-structure.md](simulation-structure.md)

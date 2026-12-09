---
title: Design note: physics, collision and targeting queries
topic: design
sources:
  - Brief B4.2, B5.3, B8; definition of done HR4, TC3, UN2, CQ11; legacy.md rows L4, L8, L36, L52
  - spikes/neighbour-queries and spikes/pathfinding, 2026-12-09
  - Rapier determinism guide and crates.io API for rapier2d and parry2d, checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: physics, collision and targeting queries

## Summary

"Physics" in this game is small: units push each other apart, walls stop them, projectiles hit things, splash damage finds what is in a radius, and every unit needs a target. The old code compares every unit with every other unit, measured at 45.7 ms per tick for 5,000 units. The recommendation is our own uniform grid, rebuilt each tick in ID order, with simple circle and box tests on fixed-point numbers. Separation then costs 0.94 ms at 5,000 units. Target search is the expensive query even with a grid, so the recommendation is to search exactly but only within a bounded radius and for a share of units each tick, and to fall back on the pathfinding field's nearest enemy.

## What it must do

- Unit separation, wall collision, arena bounds, projectile hits (including Shield barriers and Interceptor shoot-downs), splash damage and target selection for 1000s of entities, with no step that grows with the square of the count (HR4). Replaces the all-pairs loops (L36, L52).
- Keep each unit kind's defining behaviour working (UN2, L4).
- Be measured before adoption (CQ11, TC3).

## Constraints

- Same result on every client: a fixed neighbour order and the number format from [number-representation.md](number-representation.md). If fixed-point is chosen there, a float physics engine cannot be used here.
- The grid for neighbours and the grid for [pathfinding.md](pathfinding.md) can share cell size and layout.

## Options

### A. Our own uniform grid with simple shape tests (recommended)

- **How it works.** Each tick, units are bucketed into grid cells by a counting sort in ID order. Separation looks at the 3 by 3 cells around a unit and pushes overlapping circles apart. Walls are boxes; a unit overlapping one is pushed out. Projectiles are tested against the cells they pass through in the tick (a swept test, so fast shots cannot skip a small unit). Splash damage visits the cells its circle covers.
- **Targeting.** A unit keeps its target until the target dies or a rule overrides it (Taunt). A unit without a target, and a share of all units each tick, searches the grid exactly within its attack range plus a margin, preferring line of sight, ties to the lower ID. If nothing is in that radius it takes the nearest enemy recorded in its pathfinding cell and walks.
- **Costs.** Separation 0.94 ms and grid build included, at 5,000 units. An exact nearest-enemy search for every unit every tick would cost 4.19 ms; searching a bounded radius for a share of units costs a fraction of that (to be fixed by the build's benchmark).
- **Risks.** Dense clumps resolve over several ticks, as they do today. The targeting rule differs slightly from the old one for distant enemies behind walls (walking distance, not straight line): a visible behaviour change treemom should know about.
- **Rules out.** Nothing.

### B. A physics engine: Rapier or Parry

- **How it works.** `rapier2d` 0.36.1 simulates rigid bodies and collisions; `parry2d` 0.31.1 is its collision-query library.
- **Costs.** A large dependency doing far more than circle pushing (constraint solving, joints, friction).
- **Risks.** It is float-based. Its guide says that by default results on two different computers "may result in completely different results", and that cross-platform determinism needs the `enhanced-determinism` feature, which "cannot be enabled at the same time as the `simd-nightly`, `simd-stable`, and `parallel` features", plus care that no value fed in comes from platform maths functions.
- **Rules out.** Fixed-point simulation state. Our control over iteration order.

### C. All pairs (the old stack)

- **How it works.** Every unit against every other, each tick (L36).
- **Costs.** 45.7 ms per tick at 5,000 units; 7.4 ms at 2,000.
- **Rules out.** HR4.

## Evidence

Spike [neighbour-queries](../../spikes/neighbour-queries/README.md), 2026-12-09, Linux cloud machine, single thread, medians:

| Units | All pairs, ms | Grid, ms | Grid: separation only, ms | Grid: exact nearest enemy only, ms |
| --- | --- | --- | --- | --- |
| 1,000 | 1.89 | 0.44 | 0.16 | 0.30 |
| 2,000 | 7.40 | 1.23 | 0.35 | 0.91 |
| 5,000 | 45.71 | 5.01 | 0.94 | 4.19 |
| 10,000 | 180.40 | 15.53 | 1.94 | 13.70 |

Both methods chose identical targets; the largest difference in push was 0.000008, from summation order. On the Windows laptop at 5,000 units: all pairs 33.1 ms, grid 3.9 ms (separation 0.82 ms, exact nearest enemy 3.18 ms).

- The pathfinding spike shows the distance field records a nearest enemy per cell at no extra cost ([pathfinding](../../spikes/pathfinding/README.md)).
- Rapier determinism guide: https://github.com/dimforge/rapier.rs/blob/master/docs/user_guides/templates/determinism.mdx, checked 2026-12-09. `rapier2d` 0.36.1 (2026-10-10) and `parry2d` 0.31.1 (2026-09-18), both Apache-2.0: https://crates.io/crates/rapier2d, https://crates.io/crates/parry2d, checked 2026-12-09.
- Not measured: projectiles and splash queries, and the staggered targeting rule. The spike covers separation and exact nearest-enemy only.

## Recommendation

Option A. The game needs circles pushed apart and a few radius queries, the grid makes those linear, and writing them ourselves keeps order and number format under the spec's control. The trade-off treemom is choosing between is a small amount of our own geometry code (A) against a general physics engine whose determinism conditions conflict with the rest of the design (B).

## Decision

treemom, 2026-12-09: option A, our own uniform grid with simple shape tests.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q5 (unit counts): the share of units that re-target each tick is set from the benchmark.
- Whether "nearest by walking distance" for far targets is acceptable is part of this decision.

## Related

- [pathfinding.md](pathfinding.md), [number-representation.md](number-representation.md), [simulation-structure.md](simulation-structure.md)

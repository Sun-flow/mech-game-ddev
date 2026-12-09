---
title: Design note: simulation structure
topic: design
sources:
  - Brief B4.1, B4.2, B5.2, B5.4, B8; definition of done TC4, TC8, HR1 to HR4, CQ8, CQ12, DV1
  - legacy.md rows L8, L33, L34, L38, L43, L51, L53 and Lessons 1 to 6, 11, 13, 23, 24
  - spikes/neighbour-queries, spikes/pathfinding, spikes/fixed-vs-float (2026-12-09)
  - crates.io API for hecs and bevy_ecs, checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: simulation structure

## Summary

The question is how the battle simulation is laid out in code: where it lives, how it stores entities, in what order it works, and how often it steps. The recommendation is a separate library crate with no dependency on rendering, input, networking or files, holding entities in plain arrays kept in ID order, stepped at a fixed 30 ticks per second with the renderer interpolating between ticks. Planning choices reach it as a list of player actions, so the same record drives the local game, the network, logs and replays.

## What it must do

- Run a whole battle headless, apart from rendering, input, networking and I/O (TC8, DV1). Replaces the shared `GameContext` (L43).
- Produce the identical state on every client for the same inputs (HR1, HR2), so everything it reads must be in its own state: units, projectiles, obstacles, the random generator, the tick counter (Lessons 23, 24; L38, L51).
- Avoid any per-tick step that grows with the square of the entity count (HR4).
- Hold no assumption of exactly two players (TC4): players and teams are looked up by ID (L33, Lessons 1 to 3).
- Take every number from one data source (CQ12) and keep no global mutable state (CQ8).
- One fixed-step path for every mode, online or offline (L53).

## Constraints

- The number format chosen in [number-representation.md](number-representation.md) is used for every value in the simulation state.
- The netcode recommended in [netcode-model.md](netcode-model.md) depends completely on this crate being deterministic.
- Iteration order must be fixed by the spec, because summation order changes results (neighbour-queries spike).

## Options

### A. A plain library crate with arrays in ID order (recommended)

- **How it works.** A Cargo workspace with a `sim` library crate that depends on nothing but the standard library. State is a set of plain vectors (units, projectiles, obstacles), each kept sorted by a stable ID. One function advances the state by one tick, calling the steps in an order the spec lists (targets, movement, separation, attacks, projectiles, deaths, spawns). The function takes the state and the tick's inputs and touches nothing else. Events for logging, sound and visual effects are returned as data, never written from inside.
- **Entity IDs.** Every simulated thing has a stable ID, projectiles included (Lesson 6). A unit ID is 32 bits: the owner's player slot in the top 8 bits and a per-player counter in the rest, which gives 16 million IDs per player per match and cannot collide at 8 players (L34). Because planning actions are applied through one code path on every client, the IDs come out the same everywhere without being sent separately (Lesson 4).
- **Costs.** We write and own the storage code. It is small: a few vectors and a sort.
- **Risks.** Hand-written storage can grow ad hoc as behaviours are added. The spec names every field.
- **Rules out.** Nothing for other systems. Rendering and networking read the state through its public types.

### B. An entity-component-system library

- **How it works.** Units become entities with components in `hecs` 0.11.2 or `bevy_ecs` 0.20.1; systems query them.
- **Costs.** A dependency inside the one crate that must be bit-for-bit reproducible. Iteration order follows the library's internal storage (archetypes), which changes as components are added and removed, so every system would still have to sort by our own ID before doing anything order-sensitive.
- **Risks.** A library update can change iteration order and therefore outcomes. `bevy_ecs` is at 0.20, before 1.0, and each minor version is a breaking release (the matchbox README lists a separate compatible release for every Bevy minor from 0.10 to 0.19).
- **Rules out.** Nothing, but it buys flexibility the game does not need: there is one kind of entity that matters (a unit) with a fixed set of fields.

### C. Keep the old shape

- **How it works.** A `Vec<Unit>` of large structs inside the game binary, read and written by simulation, interface and networking alike (L8, L43).
- **Costs.** None up front.
- **Risks.** It is what made the old code untestable from `tests/` (Lesson 13) and let interface code share state with the simulation.
- **Rules out.** TC8 and DV1 as written.

### Sub-choice: tick rate

- **60 ticks per second** (the old rate). No change to how the old numbers were tuned. Half the time budget per tick: 16.7 ms.
- **30 ticks per second, rendering interpolates** (recommended). 33.3 ms per tick, so twice the headroom on the reference machine, and battles can be fast-forwarded or replayed at several times speed cheaply. Rendering must interpolate unit positions between ticks, but it has to do that anyway to look smooth on displays faster than the tick rate. All rule numbers are per second (speeds, attack rates), so they carry over; fast projectiles need a swept hit test at either rate (at 1,100 units per second a shot moves 18 units per tick at 60 and 37 at 30, both more than a small unit's width).

### Sub-choice: threads

- Single-threaded simulation in the first milestone (recommended). Every spike figure is single-threaded and fits the budget. Threads can be added later only inside steps whose result does not depend on order.

## Evidence

- Spikes on a 4-core cloud machine, single thread, 5,000 units: grid separation 0.94 ms per tick, distance fields 0.33 ms per tick for two teams, arithmetic kernel 0.02 ms (float) or 0.23 ms (fixed-point). See [neighbour-queries](../../spikes/neighbour-queries/README.md), [pathfinding](../../spikes/pathfinding/README.md), [fixed-vs-float](../../spikes/fixed-vs-float/README.md). These are separate kernels, not a whole simulation: the real per-tick cost is measured by the benchmark the build must ship (DV3).
- "Summation order changes float results in the last bits" (neighbour-queries spike): the largest difference between two iteration orders was 0.000008. Order therefore has to be part of the spec.
- `hecs` 0.11.2 (2026-10-04, MIT or Apache-2.0) and `bevy_ecs` 0.20.1 (2026-10-28, MIT or Apache-2.0): https://crates.io/crates/hecs and https://crates.io/crates/bevy_ecs, checked 2026-12-09.
- The old prototype desynchronized around frame 200 until units were sorted by ID each frame (Lesson 5), and its tests could not live outside the binary (Lesson 13).
- Mechabellum's client records planning as a list of named actions and replays files by re-running them ([reference-mechabellum.md](../reference-mechabellum.md)).

## Recommendation

Option A, at 30 ticks per second, single-threaded. It is the smallest thing that satisfies TC8 and HR1, it puts iteration order in our hands, and the spike figures leave room: the measured kernels add up to a few milliseconds of a 33 ms tick at 5,000 units. The trade-off treemom is choosing between is owning a little storage code (A) against adopting a library's storage and then working around its ordering (B).

## Decision

treemom, 2026-12-09: option A, our own dependency-free library with arrays in ID order, single-threaded, at 30 ticks per second with drawing smoothed between ticks. Randomness as proposed: one generator in the simulation state, seeded per round from a shared seed and included in the digest.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q5 (reference machine and unit counts) sets the budgets this structure is measured against.
- Q10 (no commands during battle): if that changes, per-tick inputs are added to the step function; the structure already allows it.

## Related

- [number-representation.md](number-representation.md), [pathfinding.md](pathfinding.md), [physics-and-collision.md](physics-and-collision.md), [netcode-model.md](netcode-model.md), [dev-tools-and-testing.md](dev-tools-and-testing.md)
- [domain.md](../domain.md): "Simulation state", consistency rules 1 and 2

---
title: Design note: dev tools and test environment
topic: design
sources:
  - Brief B1, B8, B9, B10.6; definition of done DV1 to DV6, CQ1 to CQ6, CQ9, HR1, TC7, W8; legacy.md rows L12, L44 and Lessons 12, 13, 20, 25
  - egui_kittest documentation; crates.io API for criterion, divan, proptest, insta. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: dev tools and test environment

## Summary

The brief calls for "a robust set of dev tools and test environment". Because the recommended netcode leans entirely on determinism, the tools that prove determinism are part of the product. The recommendation is a workspace in which the simulation is a library, with three small programs around it: a headless harness that runs a battle from a recorded match file and prints digests, a benchmark that checks each performance budget with one command, and an in-process two-client test with a simulated network. Golden digests committed to the repository make `cargo test` fail if Windows and Linux ever disagree.

## What it must do

- A headless determinism harness (DV1); a two-client test with simulated latency, loss and reordering and no real network (DV2); a one-command benchmark per budget (DV3); replay of a match from its recorded inputs (DV4); debug tools off by default in release (DV5); one command to type-check and one to run the gate (DV6).
- Support the testing rules: tests from the spec, no real clock, network or randomness, expected values by hand (CQ2 to CQ5).
- Keep the scenarios of the old determinism tests as the seed of the new ones (L44).

## Constraints

- Depends on the simulation being a library ([simulation-structure.md](simulation-structure.md), Lesson 13) and on the transport sitting behind an interface ([networking-transport.md](networking-transport.md), Lesson 12).
- Golden digests only work with a specified digest ([serialization.md](serialization.md)).

## Options

### A. Tools as crates and binaries in the workspace (recommended)

- **Harness.** A command-line program: given a match file (seed, settings, every player's actions per round), it runs the rounds headless and prints the digest at each second and at the end. Run twice, or on two machines, the output must be identical. The same file format is what the game writes for DV4 and what a mismatch report attaches.
- **Golden digests.** A handful of fixed scenarios (each unit kind against each, techs, walls, a large mixed battle) with their final digests committed. `cargo test` on any platform must reproduce them. A deliberate rule change updates them in the same commit as the spec change.
- **Two-client test.** Two copies of the client logic in one process, joined by the in-memory transport with seeded delay, loss and reordering. Scripted matches run to the end; an injected fault in one copy must produce the mismatch report on both.
- **Benchmark.** One program with fixed scenarios (2,000 units in a 1v1; 5,000 units across 8 teams) that prints time per tick against the budget and exits non-zero when over. Plain timing code, as in the spikes, so the scenario and pass mark are ours.
- **In-game tools.** A debug overlay (tick time, unit count, current digest, grid and distance-field views), a speed control for battles, and a sandbox screen that fields chosen armies. All behind a debug switch that is off in release builds unless started with a flag.
- **AI opponent as a tool.** A minimal opponent that produces planning actions like a player (L12) lets one person run whole matches offline and gives the two-client test its scripts.
- **Other checks.** Property tests on message decoding (CQ9); UI tests through the UI library's harness (W8); a test that compares the data tables with the spec's numbers (Lesson 20).
- **Costs.** A few small programs to maintain. Golden digests must be regenerated deliberately when rules change.
- **Risks.** A golden digest says that something changed, not what; the harness's per-second digests and the replay tool narrow it down.

### B. Tests inside the game binary (the old layout)

- **How it works.** Determinism tests live in `src/determinism.rs` because the crate is a binary (L44, Lesson 13).
- **Risks.** No headless program to run a recorded match, no benchmark without the window, nothing a playtester's log can be replayed into.
- **Rules out.** DV1, DV3 and DV4 as written.

### C. A benchmarking framework for budgets

- **How it works.** Use `criterion` or `divan` for all performance checks.
- **Costs.** These frameworks are built to compare runs statistically, not to pass or fail a fixed scenario against a budget in milliseconds, so a budget check would still be written on top (my understanding of both tools; not re-checked today). `divan`'s last release was 2025-04-10.
- **Risks.** None serious; it is a matter of fit. A framework can be added later for micro-benchmarks alongside the budget program.

## Evidence

All checked 2026-12-09.

- `egui_kittest` 0.38.0: a `Harness` that runs UI without a window, finds widgets by label and steps frames. https://docs.rs/egui_kittest
- `criterion` 0.8.2 (2026-02-04, Apache-2.0 or MIT): https://crates.io/crates/criterion. `divan` 0.1.21 (2025-04-10): https://crates.io/crates/divan. `proptest` 1.12.0 (2026-10-10): https://crates.io/crates/proptest. `insta` 1.49.0 (2026-10-03): https://crates.io/crates/insta.
- The old in-process harness with simulated latency "was enough to prove the old recovery broken and the new one sound" (Lesson 12); the old tests number 24 at the baseline (`cargo test --locked`, recorded in [setup.md](../setup.md)).
- The spikes already work the way the proposed benchmark does: fixed scenario, one command, a table of times ([spikes](../../spikes/pathfinding/README.md)). Their digests matched across Linux and Windows for fixed-point ([fixed-vs-float](../../spikes/fixed-vs-float/README.md)), which is the property golden digests rely on.
- Mechabellum stores replays as recorded actions and re-runs them ([reference-mechabellum.md](../reference-mechabellum.md)).

## Recommendation

Option A. Every tool on the list checks a definition-of-done item directly, and most of them are thin programs over the simulation library. The trade-off treemom is choosing between is a few extra small programs in the workspace (A) against keeping everything inside the game binary and losing the headless paths (B).

## Decision

treemom, 2026-12-09: option A, tools as small programs beside the game. The AI opponent comes over with both builders, the random one and the counter-picking one.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q15 (continuous integration): golden digests are most useful when a workflow runs them on Windows and Linux for every pull request.
- Q2 (whether a minimal AI opponent joins the first milestone).

## Related

- [simulation-structure.md](simulation-structure.md), [netcode-model.md](netcode-model.md), [serialization.md](serialization.md), [logging.md](logging.md), [build-and-packaging.md](build-and-packaging.md)

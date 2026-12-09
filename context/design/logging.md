---
title: Design note: logging
topic: design
sources:
  - Brief B7.5, B4.3; definition of done LG1 to LG4, HR7, DV4, TC8; legacy.md rows L41, L56, L61 and Lessons 10, 21, 26
  - reference-mechabellum.md (its logs as a counter-example for privacy)
  - README of tracing-appender; crates.io API for tracing, tracing-subscriber, tracing-appender, tracing-log, log, simplelog, serde_json. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: logging

## Summary

The brief asks for "robust and traceable logging for battles, matches, servers". The old logs are free-text lines, exist only in debug builds, and were mostly drowned out by a network library's own output. The recommendation is two layers: game events as a typed list defined in the spec, written one JSON object per line and carrying match, round, tick and player ID; and ordinary diagnostics through the `tracing` library, which also captures what dependencies log. Logs identify players only by their per-match player ID, so a player can share a log without sharing anything personal.

## What it must do

- Structured events for battles, matches and connections, in a format the spec defines, in release builds too (LG1). Replaces L41 and the behaviour in L56.
- Every event carries the identifiers needed to follow one match across both clients' logs (LG2), and a state mismatch logs enough to find the first differing tick and entity (LG3; Lesson 10).
- Level and location configurable; two clients on one machine write separate files (LG4; Lesson 21).
- No display names, addresses, user names or home paths in log files (HR7, Q12).

## Constraints

- The simulation crate does no I/O (TC8): it returns events as data and the application writes them ([simulation-structure.md](simulation-structure.md)).
- Network libraries log addresses at debug level (Lesson 26), which HR7 forbids in our files by default.
- If the transport decision introduces a server, it writes the same format (Q23; [networking-transport.md](networking-transport.md)).

## Options

### A. Typed game events as JSON lines, plus `tracing` for diagnostics (recommended)

- **How it works.** The spec lists every game event with its fields (match started, round started, build committed, build revealed, battle started, digest sent, digest received, round result, mismatch, connection opened, connection lost, and so on). The application writes each as one line of JSON with a wall-clock time, the match ID, round, tick and player ID. Free-form diagnostics from our own code and from dependencies go through `tracing` to a second file, with dependency output held at warning level unless the player turns on network diagnostics. A background writer keeps file writes off the game loop; files roll daily and old ones are removed.
- **Costs.** Three small logging crates and `serde_json`. An event list to keep in the spec.
- **Risks.** Verbose battle events could be large; per-unit events are off unless a "battle detail" level is chosen, and digests once a second are enough to localise a mismatch to a second before a replay narrows it down.
- **Rules out.** Nothing.

### B. `log` and `simplelog` (the old stack), enabled in release

- **How it works.** Text lines through the `log` macros to a file (L41), with the release cut-off removed.
- **Costs.** Almost none.
- **Risks.** Free text cannot be joined across two clients by match and tick without parsing prose. `simplelog`'s last release was 2024-03-04.
- **Rules out.** LG2 as written, unless a structured format is layered on by hand, which is option C.

### C. Our own event writer only

- **How it works.** The typed event list and JSON-lines writer from A, with no general logging library; dependency output is dropped.
- **Costs.** Smallest dependency set.
- **Risks.** When a connection fails inside a network library, its own diagnostics are the only clue, and this option throws them away.
- **Rules out.** Capturing dependency logs (Lesson 21).

### What identifies a match

The host generates a random match ID when the lobby starts the match and sends it to every client. Each log line carries it, so two players' files join on match ID, round and tick. Files are named by start time and an instance number, never by player name. The file path is not written inside the log.

## Evidence

All checked 2026-12-09.

- `tracing` 0.1.44 (2025-12-18), `tracing-subscriber` 0.3.23 (2026-03-13), `tracing-appender` 0.2.5 (2026-04-17), `tracing-log` 0.2.0 (2023-10-25), all MIT: https://crates.io/crates/tracing and the matching crates.io pages.
- tracing-appender README: it "allows events and spans to be recorded in a non-blocking manner through a dedicated logging thread" and provides a `RollingFileAppender` with hourly and daily rotation. https://github.com/tokio-rs/tracing/tree/main/tracing-appender
- `log` 0.4.35 (2026-10-30) and `simplelog` 0.12.2 (2024-03-04), both MIT or Apache-2.0: https://crates.io/crates/log, https://crates.io/crates/simplelog. `serde_json` 1.0.157 (2026-12-07): https://crates.io/crates/serde_json.
- The old code compiles logging out of release builds (`release_max_level_off` in `Cargo.toml`, L56). In the April session logs most lines were third-party WebRTC output (L61).
- Mechabellum's client log opens with machine details and contains other players' names and account numbers ([reference-mechabellum.md](../reference-mechabellum.md)): the pattern to avoid.
- Not measured: log volume per match and the cost of writing it. The build's benchmark runs with logging on (DV3).

## Recommendation

Option A. The typed event list is what makes a match traceable and what the spec can define and test; `tracing` underneath is the cheapest way to keep dependency diagnostics available without letting them into the event file. The trade-off treemom is choosing between is a defined event list plus a general logging library (A) against the smallest possible dependency set with no view into dependencies when something fails (C).

## Decision

treemom, 2026-12-09: option A, a defined list of game events written as JSON lines, plus `tracing` for diagnostics. Logs identify players by per-match ID only and never hold display names, addresses, user names, home paths or chat text (Q12).

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q12 (what logs may contain), Q23 (server logging).

## Related

- [netcode-model.md](netcode-model.md), [serialization.md](serialization.md), [dev-tools-and-testing.md](dev-tools-and-testing.md), [settings-and-display.md](settings-and-display.md)

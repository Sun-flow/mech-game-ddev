---
title: Design note: audio
topic: design
sources:
  - Brief B5.2; definition of done TC2; open question Q20
  - crates.io API for kira, rodio, cpal and macroquad, checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: audio

## Summary

The old game has no sound, and the first milestone does not list any. The brief still asks for an audio design note. The recommendation is no audio in the first milestone, with one provision made now: the simulation already returns its events as data for logging, and sound will later subscribe to the same events, so adding audio does not touch the simulation. When a later milestone adds sound, `kira` is the proposed library.

## What it must do

- Nothing in the first milestone (Q20). TC2 asks only that the options are written up.
- Later: play short effects for battle events and interface actions, and possibly music, with volume settings, without affecting the simulation or the frame budget.

## Constraints

- Sound must never feed back into the simulation: it listens to the event list that [simulation-structure.md](simulation-structure.md) returns each tick.
- With 1000s of units, effects must be limited and grouped (one "volley" sound, not five hundred shots).
- A new settings group appears when audio does ([settings-and-display.md](settings-and-display.md)).

## Options

### A. No audio in the first milestone; `kira` when it is added (recommended)

- **How it works.** Nothing is built now. Later, a small audio module turns presentation events into sounds through `kira`, which its description calls an "expressive audio library for games".
- **Costs.** None now.
- **Risks.** The game is silent in the first milestone.
- **Rules out.** Nothing.

### B. `rodio`

- **How it works.** A general audio playback library on top of `cpal`.
- **Costs.** Simple playback is easy; game-style mixing and fades are more our job.
- **Risks.** None particular.
- **Rules out.** Nothing.

### C. macroquad's built-in audio

- **How it works.** Available only if macroquad is the rendering choice ([rendering.md](rendering.md) option B).
- **Rules out.** Depends on that choice.

## Evidence

- `kira` 0.12.6, released 2026-10-28, MIT or Apache-2.0, described as "Expressive audio library for games": https://crates.io/crates/kira, checked 2026-12-09.
- `rodio` 0.23.0, released 2026-10-11, MIT or Apache-2.0: https://crates.io/crates/rodio. `cpal` 0.18.2, released 2026-08-16, Apache-2.0: https://crates.io/crates/cpal. Checked 2026-12-09.
- Neither library was run. No feature comparison beyond the crates.io descriptions was made, because nothing is built on this choice in the first milestone; the note is revisited with a fresh check when audio is scheduled.

## Recommendation

Option A: ship the first milestone silent, keep the event hook, and re-check libraries when audio is scheduled. The trade-off treemom is choosing between is a silent first milestone (A) against spending first-milestone time on sound that the brief does not ask for yet.

## Decision

treemom, 2026-12-09: option A, no sound in the first milestone; an event hook is kept, and `kira` is the library when sound is scheduled.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q20 (audio in the first milestone or not).

## Related

- [simulation-structure.md](simulation-structure.md), [logging.md](logging.md), [settings-and-display.md](settings-and-display.md)

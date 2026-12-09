---
title: Design note: settings and display modes
topic: design
sources:
  - Brief B7.4, B4.1, B4.3; definition of done ST1 to ST5, W5, W7, W10, LG4, HR7; legacy.md rows L24, L26, L58 and Lesson 15
  - winit source (window.rs, v0.30.x); crates.io API for toml, ron, serde_json and directories. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: settings and display modes

## Summary

The old settings menu is one slider, and nothing is saved. The brief asks for a fleshed-out menu with multiple display modes. The recommendation is three display modes (windowed, borderless fullscreen, exclusive fullscreen where the platform has it), settings grouped into Display, Controls, Interface, Network and Logging, each with a visible value and a reset, saved as a readable TOML file in the operating system's per-user configuration folder. Display changes that could leave a black screen ask "Keep these settings?" and revert on their own after a few seconds.

## What it must do

- Reachable from the main menu and from inside a match, showing the same client settings (ST1). Replaces L24.
- At least windowed, borderless fullscreen and exclusive fullscreen, switchable without restarting (ST2, Q6).
- Grouped settings with visible current values and a way back to defaults (ST3); saved between runs (ST4; L58).
- Never change simulation state or the match outcome (ST5). Match settings stay with the host in the lobby (Lesson 15).

## Constraints

- Display modes come from [windowing-and-input.md](windowing-and-input.md): on Wayland there is no exclusive fullscreen.
- The settings file's folder contains the operating-system user name on both platforms, so its full path is never written to a log or shown in a screenshot-prone place (HR7).
- Interface scale comes from [ui.md](ui.md); camera values from [camera.md](camera.md); relay address from [networking-transport.md](networking-transport.md); log level and folder from [logging.md](logging.md).

## Options: display modes

### A. Three modes, with a safe-revert prompt (recommended)

- **How it works.** Windowed (resizable, remembers size), borderless fullscreen on a chosen monitor, exclusive fullscreen at a chosen resolution and refresh rate. Changing mode, monitor or resolution applies at once and shows "Keep these settings?" with a countdown; no answer reverts. Where exclusive mode does not exist (Wayland) the option is not shown and a saved "exclusive" falls back to borderless. Vertical sync and a frame-rate cap sit beside them.
- **Costs.** Monitor and video-mode lists must be read from the window library and re-read when monitors change.
- **Risks.** Exclusive mode behaves differently across drivers; the revert prompt is the safety net.

### B. Two modes: windowed and borderless

- **How it works.** No exclusive mode at all.
- **Costs.** Less to build and test; identical on every platform.
- **Risks.** "Multiple display modes" is met only narrowly, and players cannot lower the resolution on a weak graphics card, which matters for "average hardware" (B5.7). A render-scale setting could cover that instead.

### C. The old behaviour

- **How it works.** A window and an F11 fullscreen toggle (L24).
- **Rules out.** ST2.

## Options: where settings are stored

### A. A TOML file in the per-user configuration folder (recommended)

- **How it works.** One file, written through `serde` with the `toml` crate, located with the `directories` crate. It carries a version number; unknown keys are ignored; a file that cannot be read is set aside and defaults are used, with a log event. Written when the player presses Apply or leaves the menu.
- **Costs.** Two small dependencies.
- **Risks.** Players can hand-edit invalid values; every value is clamped on load.

### B. RON or JSON

- Same shape with a different syntax (`ron` 0.12.3 or `serde_json` 1.0.157). TOML is the more familiar format for hand-editing; no other difference matters here.

### C. Nothing saved (the old behaviour)

- Rules out ST4.

## Proposed groups

| Group | Settings |
| --- | --- |
| Display | Mode, monitor, resolution and refresh rate (exclusive only), vertical sync, frame-rate cap, interface scale |
| Controls | The key list (read-only in the first milestone), pan speed, zoom speed, zoom anchor, edge scrolling, easing time |
| Interface | Reduced motion, team markers and patterns, health bars shown, damage numbers shown |
| Network | Display name, relay address (advanced) |
| Logging | Level, open the log folder, network diagnostics (off by default, with a note that it records addresses) |
| Audio | Appears when audio exists (Q20) |

Each group has "Reset this page"; the menu has "Reset everything".

## Evidence

All checked 2026-12-09.

- winit: `Fullscreen::Exclusive(VideoModeHandle)` and `Fullscreen::Borderless(Option<MonitorHandle>)`; "**Wayland:** Does not support exclusive fullscreen mode and will no-op a request." https://github.com/rust-windowing/winit/blob/v0.30.x/src/window.rs
- `toml` 1.2.3 (2026-11-25, MIT or Apache-2.0): https://crates.io/crates/toml. `directories` 6.0.0 (2025-01-12, MIT or Apache-2.0): https://crates.io/crates/directories. `ron` 0.12.3 (2026-10-28): https://crates.io/crates/ron. `serde_json` 1.0.157 (2026-12-07): https://crates.io/crates/serde_json.
- The old settings were read from `src/settings.rs` (legacy rows L24, L58).
- Mechabellum's settings menu could not be read from its files ([reference-mechabellum.md](../reference-mechabellum.md)).
- Not tested: mode switching on real hardware. `directories` has had no release since January 2025; it is small and does one stable job, but that is a judgement, not a check of its issue list.

## Recommendation

Three display modes with the revert prompt, and a TOML settings file. The trade-off treemom is choosing between is the full set of modes with per-platform differences to test (A) against a smaller set that behaves the same everywhere (B).

## Decision

treemom, 2026-12-09: option A, three display modes with a safe-revert prompt, and settings in a TOML file in the per-user configuration folder.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q6 (which display modes).
- Q11 (display name saved locally).

## Related

- [windowing-and-input.md](windowing-and-input.md), [ui.md](ui.md), [camera.md](camera.md), [logging.md](logging.md), [networking-transport.md](networking-transport.md)
- [wireframes/settings.md](wireframes/settings.md)

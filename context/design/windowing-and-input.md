---
title: Design note: windowing and input
topic: design
sources:
  - Brief B5.2, B5.6, B7.4, B8; definition of done TC6, ST2, W1, W6, W7, CA4; legacy.md rows L28, L42 and Lesson 17
  - winit source (window.rs on the v0.30.x branch), miniquad source, crates.io API. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: windowing and input

## Summary

The window layer decides which display modes are possible; the input layer decides whether every control can be listed, driven by keyboard, and one day rebound. The recommendation is `winit` for the window and raw events, with our own small input map that turns physical keys and mouse buttons into named game actions. winit offers borderless and exclusive fullscreen on Windows and X11; on Wayland it has no exclusive mode, so there the game offers borderless only.

## What it must do

- Create the window on Windows and Linux, X11 and Wayland (TC6, Q8), and switch between windowed, borderless fullscreen and exclusive fullscreen without restarting (ST2).
- Give every control a named action reachable by keyboard and listed in settings (W1, W7). Replaces key checks scattered through the code (L42).
- Let an open menu block game and camera input (W6, Lesson 17).
- Keep input out of the simulation: input produces planning actions and camera moves, nothing else (CA4).

## Constraints

- Chosen as a set with [rendering.md](rendering.md) and [ui.md](ui.md). The recommended UI library's winit integration needs winit 0.30.13 or later in the 0.30 series.
- Display-mode behaviour is used by [settings-and-display.md](settings-and-display.md).

## Options

### A. winit, with our own input map (recommended)

- **How it works.** `winit` creates the window, reports monitors and video modes, and delivers keyboard, mouse and window events. Our input layer keeps the current state, feeds the UI first, and translates what the UI did not consume into actions ("pan left", "rotate pack", "open menu") through one table of bindings.
- **Costs.** We write the input map (small) and handle platform differences that winit documents rather than hides.
- **Risks.** On Wayland an exclusive-fullscreen request does nothing, so the settings screen must not offer it there. winit 0.31 is in beta (0.31.0-beta.5 on 2026-12-08), so an API change is coming; the version is pinned to 0.30.
- **Rules out.** macroquad for rendering, which brings its own window.

### B. macroquad's window and input (the old stack)

- **How it works.** miniquad opens the window; input is read through global functions wherever needed.
- **Costs.** Nothing to write.
- **Risks.** Fullscreen is one on/off flag, with no choice of mode, monitor or resolution found in its source. Reading input from anywhere is how the old code ended up with keys handled in many files (L42).
- **Rules out.** ST2 as written; [ui.md](ui.md) option A.

### C. SDL3 through the `sdl3` bindings

- **How it works.** The SDL library handles windows, display modes, input and game controllers.
- **Costs.** A C library to build or ship alongside the game on both platforms.
- **Risks.** Packaging: the game is no longer a single self-contained Rust build ([build-and-packaging.md](build-and-packaging.md)).
- **Rules out.** Nothing, but the recommended UI library has no first-party SDL integration.

### The input map

One table lists every action with its default keys and mouse buttons. The settings screen shows it (W7). Key rebinding is in the first milestone (treemom's decision on L42, 2026-12-09; ST6), and the table is what makes it a small addition: a settings page that edits the table and saves it. Planning-phase actions that today need a mouse (placing and moving packs) get keyboard equivalents through a movable placement cursor; the wireframes show the keys.

## Evidence

All checked 2026-12-09.

- winit source, documentation of `Window::set_fullscreen`: "**Wayland:** Does not support exclusive fullscreen mode and will no-op a request." The `Fullscreen` type has two forms, `Exclusive(VideoModeHandle)` and `Borderless(Option<MonitorHandle>)`, and "Providing `None` to `Borderless` will fullscreen on the current monitor." https://github.com/rust-windowing/winit/blob/v0.30.x/src/window.rs
- `winit` 0.30.13, released 2026-03-02, Apache-2.0, about 20.9 million downloads; newest pre-release 0.31.0-beta.5, 2026-12-08: https://crates.io/crates/winit. `egui-winit` 0.38.0 depends on `winit ^0.30.13`: https://crates.io/crates/egui-winit.
- miniquad: `pub fullscreen: bool` in `Conf`, `set_fullscreen(fullscreen: bool)` in the window module, no borderless or exclusive distinction found. https://github.com/not-fl3/miniquad/blob/master/src/conf.rs and https://github.com/not-fl3/miniquad/blob/master/src/lib.rs
- `sdl3` 0.23.0, released 2026-11-28, MIT: https://crates.io/crates/sdl3. `gilrs` 0.11.2 (game controllers, if ever wanted): https://crates.io/crates/gilrs.
- Not tested: actual mode switching on treemom's Windows machine or on a Linux desktop. The final review walks each mode on both (ST2).

## Recommendation

Option A. It is by far the most used of the window libraries checked, it has the display modes the brief asks for, and the UI library integrates with it directly. The trade-off treemom is choosing between is handling a few documented platform differences ourselves (A) against a simpler layer that cannot do the display modes (B) or a C dependency (C).

## Decision

treemom, 2026-12-09: option A, winit with our own table of input actions. Key rebinding is in the first milestone. Selection uses a desktop-style drag box (her note on the camera row).

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q6 (which display modes), Q8 (X11 and Wayland both).

## Related

- [rendering.md](rendering.md), [ui.md](ui.md), [settings-and-display.md](settings-and-display.md), [camera.md](camera.md)

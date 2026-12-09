---
title: Design note: rendering
topic: design
sources:
  - Brief B5.2, B5.5, B5.6, B5.7, B7.4; definition of done TC5 to TC7, CA3, ST2, W3, W4; legacy.md rows L15, L27, L28
  - READMEs of wgpu, macroquad and bevy; miniquad source (conf.rs, lib.rs); crates.io API. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: rendering

## Summary

The game draws a few thousand flat shapes, some lines and an interface; nothing depends on advanced graphics. The choice is between a low-level graphics library with our own small 2D renderer (wgpu), the old all-in-one library (macroquad), and a full engine (Bevy). The recommendation is wgpu with a small instanced shape renderer of our own, because it is the only option of the three that leaves window and display-mode control with us, which the settings requirement needs, and it pairs with the recommended UI library. Rendering speed was measured on treemom's laptop on 2026-12-09: 2.7 ms per frame for 5,000 units and their projectiles on integrated graphics (see Evidence).

## What it must do

- Draw every unit, projectile, barrier, wall and effect as simple shapes, with each unit kind recognisable by shape as well as colour (TC5, W4; L27, L15).
- Hold the frame budget with the full first-milestone unit count on screen, on the reference machine (TC7, CA3).
- Run on Windows and Linux (TC6) and support the display modes in ST2.
- Interpolate between simulation ticks, and never write to simulation state.

## Constraints

- Tied to [windowing-and-input.md](windowing-and-input.md) and [ui.md](ui.md): the three are chosen as a set. The recommended UI library's wgpu integration needs wgpu 30, not the newest 31.
- Reads fixed-point simulation state and converts to floats at the boundary ([number-representation.md](number-representation.md)).

## Options

### A. wgpu with our own small 2D renderer (recommended)

- **How it works.** `wgpu` talks to the graphics card through Vulkan, Direct3D 12 or OpenGL. We write one pipeline that draws instanced shapes: each unit is one instance (position, size, rotation, shape, colours, health), so thousands of units are a handful of draw calls. Text and interface come from the UI library drawing into the same frame.
- **Costs.** We write the renderer: a few hundred lines of pipeline, buffers and shaders. wgpu has made a major release every three to five months, so the version is pinned and moved deliberately; version 30.0.2 is the one the UI library supports today.
- **Risks.** Older integrated graphics without Vulkan or Direct3D 12 fall back to OpenGL, which wgpu marks as a lower support tier. Not tested on such a machine.
- **Rules out.** Nothing.

### B. macroquad (the old stack)

- **How it works.** One crate gives a window, input, immediate-mode 2D drawing with automatic batching, and a simple UI (L28).
- **Costs.** Least code to write. Global state: drawing and input are free functions, which fits poorly with keeping modules apart (CQ8).
- **Risks.** Its window layer (miniquad) exposes fullscreen as a single on/off flag; I found no way to choose borderless against exclusive fullscreen, a monitor or a resolution, so ST2 would not be met as written. Its UI has no accessibility or keyboard-focus features to build W1 and W8 on.
- **Rules out.** [windowing-and-input.md](windowing-and-input.md) option A and [ui.md](ui.md) option A as they stand: macroquad brings its own window and input.

### C. Bevy

- **How it works.** A full engine: its own scheduler, entity storage, renderer, UI, audio and asset system.
- **Costs.** The largest dependency by far, and a breaking minor version every four to five months. The engine owns the main loop.
- **Risks.** The deterministic simulation would have to be kept apart from the engine's own entity storage and scheduling, so most of what the engine offers would go unused.
- **Rules out.** A simulation that is "just a library" becomes harder to keep honest; the temptation is to put game state in the engine.

Other libraries looked at and not proposed: `ggez` 0.10.0, `raylib` 6.0.0 (bindings to a C library), `sdl3` 0.23.0 (bindings to a C library), `notan` 0.14.0, `pixels` 0.17.2 (a pixel buffer, not shape drawing).

## Evidence

All checked 2026-12-09.

- wgpu README: "runs natively on Vulkan, Metal, D3D12, and OpenGL". Its support table marks Vulkan and DX12 on Windows and Vulkan on Linux as "First Class Support", and OpenGL ("GL 3.3+" on Windows, "GL ES 3.0+" on Linux) as "Downlevel/Best Effort Support". Minimum Rust version for `wgpu`: 1.87. https://github.com/gfx-rs/wgpu. `wgpu` 31.0.1 released 2026-12-05; 30.0.2 released 2026-11-12; MIT or Apache-2.0. Major versions by date: 27.0.0 2025-10-01, 28.0.0 2025-12-18, 29.0.0 2026-03-19, 30.0.0 2026-07-01, 31.0.0 2026-12-04. https://crates.io/crates/wgpu.
- `egui-wgpu` 0.38.0 depends on `wgpu ^30.0` (crates.io dependency list for egui-wgpu 0.38.0): https://crates.io/crates/egui-wgpu.
- macroquad README: "Efficient 2D rendering with automatic geometry batching", "Immediate mode UI library included". https://github.com/not-fl3/macroquad. `macroquad` 0.4.16, 2026-07-30; `miniquad` 0.4.11, 2026-06-03.
- miniquad source: `Conf` has `pub fullscreen: bool` ("If `true`, create the window in fullscreen mode") and the window module has `set_fullscreen(fullscreen: bool)` and `set_window_size`; a search of `src/conf.rs` and `src/lib.rs` for "borderless" and "exclusive" finds nothing. https://github.com/not-fl3/miniquad/blob/master/src/conf.rs
- `bevy` 0.20.1, 2026-10-28, MIT or Apache-2.0. Minor versions by date: 0.17.0 2025-09-30, 0.18.0 2026-01-13, 0.19.0 2026-06-19, 0.20.0 2026-10-08. https://crates.io/crates/bevy.
- The old game's own logs show render frames averaging about 10 ms with at most 90 units (legacy row L61), so it gives no evidence about 1000s of units.
- egui on macroquad (checked 2026-12-09 after treemom asked why option B puts the interface library out of reach): a community bridge exists, `egui-macroquad` 0.17.3 of 2025-05-21, which requires `egui ^0.31.1` (current is 0.38). So with option B the interface library is available only in an old version; whether its test harness works there was not checked. The display-mode limit above is the firmer reason. https://crates.io/crates/egui-macroquad
- Measured 2026-12-09 on treemom's Windows laptop ([render-speed spike](../../spikes/render-speed/README.md)): wgpu 30.0.2, one instanced pipeline, 1920 x 1080, vertical sync off, each unit plus one projectile. Integrated graphics: 2.3 ms per frame at 2,000 units, 2.7 ms at 5,000 (99% of frames under 7.3 ms), 5.4 ms at 20,000, 9.9 ms at 50,000. Discrete graphics: 0.7 ms up to 10,000 units, 1.8 ms at 50,000. The CPU side is about 0.2 ms per frame at 5,000 units.
- **Not measured:** the reference machine of the performance budget (the laptop's integrated graphics are newer), Direct3D 12, Linux, and a frame that also holds the interface and effects.

## Recommendation

Option A, pinned to the wgpu version the UI library supports. The deciding factor is not speed but control: display modes, monitor choice and a UI library with keyboard focus and accessibility hooks are all available on this path and not on the old one. The trade-off treemom is choosing between is writing a small renderer and owning it (A) against the least code now with display modes and UI the brief asks for out of reach (B).

## Decision

treemom, 2026-12-09: option A, wgpu with our own small renderer. She asked whether this would hold back unit models and a 3D look later, and agreed to two cheap protections: how each unit kind looks sits in a small per-kind table, so a flat shape can later become a model without changes outside the renderer, and the camera is designed as an orbit (see [camera.md](camera.md)). Her words: "i agree with your proposals regarding camera and unit drawing, we can use a simple layer for now in that regard too." Teams: a colour-blind-friendly palette plus a pattern or marker; she prefers patterns and wants markers explored only if they fit on the unit. Rendering speed was measured afterwards (see Evidence); the reference machine itself was not.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q5 (reference machine: integrated graphics from about 2018) decides whether the OpenGL fallback must be tested.
- Q22 (team colour as the only customization in the first milestone).

## Related

- [windowing-and-input.md](windowing-and-input.md), [ui.md](ui.md), [camera.md](camera.md), [settings-and-display.md](settings-and-display.md)

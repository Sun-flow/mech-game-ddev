---
title: Design note: UI library and accessibility approach
topic: design
sources:
  - Brief B5.2, B7.4, B8; definition of done W1 to W10, ST1, ST3, VZ1; legacy.md rows L17 to L24, L26 and Lessons 15, 17
  - egui README, accessibility guide and source (memory/mod.rs, context.rs); egui_kittest documentation; crates.io API. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: UI library and accessibility approach

## Summary

The interface has menus, a lobby, a shop, a tech panel, settings and result screens, and the brief's accessibility rules ask for keyboard-only use, visible focus, contrast, scaling and an automated check. The old game draws every button by hand. The recommendation is `egui`: it has keyboard focus built in (Tab, Shift+Tab and arrow keys), exposes widgets to the operating system's accessibility layer, scales with one setting, and comes with a test harness that can press buttons by label and check focus order inside `cargo test`. The battlefield itself (placing and selecting packs) is not a UI-library job; it needs our own keyboard cursor.

## What it must do

- Every screen in L17 to L24, redesigned for keyboard use and contrast.
- Keyboard-only operation in visual order, a visible focus indicator, Escape closing the open menu and returning focus (W1, W2, W6); text contrast and no information by colour alone (W3, W4); labels or tooltips on every control (W7); adjustable interface scale (W10; L26); reduced motion (W5).
- An automated check in `cargo test` that colour pairs pass and each screen's controls are reachable in focus order (W8).
- The same settings menu from the main menu and inside a match (ST1).

## Constraints

- Chosen as a set with [rendering.md](rendering.md) and [windowing-and-input.md](windowing-and-input.md). `egui` 0.38.0 integrates with `winit` 0.30.13 and `wgpu` 30.
- Player-facing text comes from one table (Q21, CQ12).

## Options

### A. egui (recommended)

- **How it works.** An immediate-mode library: each frame the code says "show a button here" and gets back whether it was clicked. It draws through `egui-wgpu` into our frame and takes input through `egui-winit`.
- **Costs.** Immediate-mode layout has known awkward spots (centring a window whose size is not yet known takes a frame). The look is egui's own unless themed; the mockups will show a themed version.
- **Risks.** A new minor version every one to three months (0.35 to 0.38 between June and December 2026), each allowed to break things; pinned together with wgpu. Its own README says immediate mode is "easier to use, but less powerful".
- **Rules out.** macroquad as renderer.

### B. Hand-drawn UI on the renderer (the old approach)

- **How it works.** Rectangles and text drawn directly, hit-tested by hand, as in `src/ui.rs`.
- **Costs.** Keyboard focus, focus order, text fields, sliders, scrolling, tooltips and the automated reachability check all have to be written and tested by us.
- **Risks.** It is exactly where W1, W2 and W8 would be earned the hard way; the old UI is mouse-driven (L17).
- **Rules out.** Nothing.

### C. iced

- **How it works.** A retained, message-driven UI library with its own wgpu renderer.
- **Costs.** It wants to own the application loop; embedding it under a game renderer is possible but more involved.
- **Risks.** Latest release 0.14.0 on 2025-12-07, a year before this note. It has a headless test crate (`iced_test` 0.14.0); I did not check its keyboard-focus or accessibility support.
- **Rules out.** Nothing.

### Accessibility approach (with option A)

| Rule | How it is met |
| --- | --- |
| W1, W2, W6 | egui focus handling for menus; our placement cursor for the battlefield; a focus ring style with at least 3:1 contrast; one "close" action bound to Escape |
| W3, W4 | One palette table in data; each team gets a colour and a pattern or marker; health shown by bar length, not colour |
| W5 | One "reduced motion" setting read by camera easing, screen effects and UI animation |
| W7 | Every control has a label; icon-only controls get tooltips; the key list is generated from the input map |
| W8 | A test computes contrast for every pair in the palette table; `egui_kittest` walks each screen by Tab and asserts every control is reached |
| W10 | egui's zoom factor, from the settings |
| Screen readers (Q16) | Not in the first milestone. egui's AccessKit support leaves the door open |

## Evidence

All checked 2026-12-09.

- With macroquad as renderer, egui is available only through `egui-macroquad` 0.17.3 (2025-05-21, `egui ^0.31.1`); see [rendering.md](rendering.md). Checked 2026-12-09.
- egui README: "simple, fast, and highly portable immediate mode GUI library"; features include "Accessibility via AccessKit"; "egui includes optional support for AccessKit, which currently implements the native accessibility APIs on Windows and macOS"; on immediate mode, "easier to use, but less powerful", with layout named as "the main disadvantage". https://github.com/emilk/egui. Note the README names Windows and macOS for AccessKit, not Linux.
- egui source, `crates/egui/src/memory/mod.rs`: focus moves with `Key::Tab` (next), Shift+Tab (previous) and the four arrow keys (`FocusDirection::Up`, `Right`, `Down`, `Left`). `crates/egui/src/context.rs` has `set_zoom_factor`, `set_pixels_per_point` and `set_visuals`. https://github.com/emilk/egui/tree/main/crates/egui/src
- egui accessibility guide: https://github.com/emilk/egui/blob/main/docs/accessibility.md. It covers labels and AccessKit; it does not describe keyboard navigation, which is why the source was read.
- `egui_kittest` 0.38.0: a `Harness` that runs UI code without a window, finds widgets with `get_by_label`, clicks them, steps frames with `run()`, and has snapshot tests behind features. https://docs.rs/egui_kittest
- `egui`, `egui-wgpu`, `egui-winit`, `egui_kittest` 0.38.0, all released 2026-12-01, MIT or Apache-2.0: https://crates.io/crates/egui. `accesskit` 0.25.2, 2026-10-25.
- `iced` 0.14.0, released 2025-12-07, MIT: https://crates.io/crates/iced. `iced_test` 0.14.0, "A library for testing iced applications in headless mode": https://crates.io/crates/iced_test.
- egui minor versions by date: 0.35.0 2026-06-25, 0.36.0 2026-08-05, 0.37.0 2026-10-15, 0.38.0 2026-12-01 (crates.io).
- Not verified by running: focus order across a real screen of ours, and theming effort. Both are first-build tasks with tests (W8).

## Recommendation

Option A. The accessibility rules are the expensive part of this UI, and egui supplies focus handling, scaling, OS accessibility hooks and a test harness that turn several of them into configuration and tests instead of new code. The trade-off treemom is choosing between is a library's look and layout quirks with accessibility mostly provided (A) against full control of appearance with every accessibility behaviour written by hand (B).

## Decision

treemom, 2026-12-09: option A, egui, themed. No screen-reader support in the first milestone (Q16).

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q16 (screen readers), Q21 (language), Q22 (customization).

## Related

- [rendering.md](rendering.md), [windowing-and-input.md](windowing-and-input.md), [settings-and-display.md](settings-and-display.md), [hosting-and-joining.md](hosting-and-joining.md)
- [wireframes/](wireframes/README.md)

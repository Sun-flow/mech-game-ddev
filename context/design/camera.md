---
title: Design note: camera
topic: design
sources:
  - Brief B7.2, B4.1, B8; definition of done CA1 to CA4, W5, W6; legacy.md row L25 and Lessons 1, 16, 17
  - Reading of the old camera code in src/main.rs at the baseline
  - reference-mechabellum.md (the install folder shows nothing about the camera)
updated: 2026-12-09
status: stable
---

# Design note: camera

## Summary

The brief asks for "fluid camera control ... crisp and intuitive like in Mechabellum". The old camera applies input instantly in fixed steps and zooms about the screen centre. The recommendation is a target-and-follow camera: input moves a target (position, zoom, rotation), the visible camera eases towards it over about a tenth of a second in real time, zoom is about the camera's focus point on the ground (the point it rotates around), and dragging the ground moves it exactly with the mouse. I could not find a public description of Mechabellum's camera controls and the install folder does not show them; treemom described its zoom on 2026-12-09 (see Evidence), and the remaining feel details are asked as Q25.

## What it must do

- Pan by mouse and keyboard, smoothly, at any zoom and rotation (CA1); zoom smoothly between limits about the camera's ground focus point (CA2, as changed by treemom's note on L25). Replaces the camera in L25.
- Run independently of the simulation rate and hold the frame budget with every unit on screen (CA3); never touch simulation state (CA4).
- Stop responding while a menu is open (W6, Lesson 17); drop easing when reduced motion is on (W5).

## Constraints

- The view is top-down in the first milestone ([rendering.md](rendering.md)). The camera is modelled as an orbit about a focus point on the ground, with top-down as its starting angle, so tilt can be added later as a setting without a redesign (treemom, 2026-12-09).
- "Which player am I" may only affect the starting angle (Lesson 1): each player starts with their own side at the bottom, by rotating the camera and not by mirroring the world (Lesson 16).
- Pan directions come from the camera's own transform, never hand-written trigonometry (Lesson 16).

## Options

### A. Target-and-follow camera (recommended)

- **How it works.** The camera is a small value: centre, zoom, rotation, and a target for each. Keys and edge scrolling move the target at a speed that scales with zoom, so the ground moves at the same apparent speed at every zoom level. The scroll wheel changes the target zoom by a fixed ratio per notch, about the camera's focus point on the ground, which is also the point it rotates around. Each frame the visible camera moves a fraction of the way to the target, computed from real elapsed time so it behaves the same at any frame rate. Dragging with the middle button moves the ground one-to-one with no easing, because a grabbed thing should not lag. Bounds are soft: the camera can overshoot the arena edge slightly and settles back.
- **Costs.** A little maths, all testable without a window (world-to-screen and back, zoom about a point, clamping).
- **Risks.** Easing that is too slow feels floaty, the opposite of crisp. The easing time is a setting with a short default, and reduced motion sets it to zero.
- **Rules out.** Nothing.

### B. Direct camera (the old behaviour)

- **How it works.** Each input changes the camera at once: scroll zoom of 4% per tick about the screen centre, key pan at a fixed rate, rotation at 90 degrees per second (L25).
- **Costs.** Nothing new.
- **Risks.** Zoom is tied to the tick rate; steps are visible. It is what the brief asks to improve.
- **Rules out.** Smooth zoom (CA2).

### C. Follow-and-frame camera

- **How it works.** The camera frames the action on its own (fits all living units), with manual control as an override.
- **Costs.** Framing logic and tuning.
- **Risks.** Takes control from the player in a game about watching your own plan; better as an optional "fit to battle" key on top of A.
- **Rules out.** Nothing.

### Sub-choices for treemom

| Choice | Old game | Proposed |
| --- | --- | --- |
| Rotation | Free, Q and E at 90 degrees per second | Keep Q and E, with easing; add a key to return to the starting angle |
| Edge scrolling (mouse at the screen edge pans) | None | Off by default, a setting |
| Zoom limits | 0.3x to 5x | Furthest: the whole arena fits with a margin; closest: about 5x. Set from the arena size |
| Zoom anchor | Screen centre | The camera's focus point on the ground, the point it rotates around (treemom's note on L25). Zoom towards the cursor is not proposed |
| Keys | WASD and arrows pan, Q and E rotate | Same, plus Home to recentre and fit the arena |
| Easing time | None | About 100 ms, a setting; zero under reduced motion |
| Bounds | Hard clamp at 140% of the arena | Soft clamp at about the same extent |

## Evidence

- The old values come from reading `src/main.rs` (legacy row L25); the game was not run, so its feel was not observed.
- Mechabellum: the install folder's logs and file names say nothing about the camera ([reference-mechabellum.md](../reference-mechabellum.md)). Two web searches on 2026-12-09 for its camera controls returned nothing about the game (one result was about a different game). This note therefore copies nothing from it.
- treemom, on legacy row L25, 2026-12-09: "mechabellum does not zoom towards cursor, it zooms towards the fixed point of reference on the ground it is rotating around." CA2 was changed to match, and this note with it ([decision note](../decisions/2026-12-09-legacy-fates.md)).
- One-to-one drag is kept from L25; the easing default is a starting value to tune by hand, not a measured number.
- Not measured: frame time while panning with the full unit count (CA3). That is a build benchmark.

## Recommendation

Option A, with the sub-choices in the "Proposed" column as starting values and every feel number exposed as a setting or a data value so treemom can tune it by hand. The trade-off treemom is choosing between is a short, tunable easing that hides steps (A) against instant response with visible steps (B).

## Decision

treemom, 2026-12-09, her own answer: "we discussed camera in the thread directly, so you should get context there. orbiting around a ground focus point, panning due to where the ground is grabbed by the mouse, etc. this should also include unit selection via windows desktop style grab box mechanic."

In the thread she agreed to the camera being designed as an orbit about a ground focus point, with top-down as its starting angle, so that tilt can be added later as a setting: "i agree with your proposals regarding camera and unit drawing, we can use a simple layer for now in that regard too."

So: option A (target-and-follow), modelled as an orbit. Zoom and rotation are about the ground focus point. Dragging pans by the point of ground that was grabbed, which stays under the cursor. The remaining feel values in the "Proposed" column stand as starting values and are settings. Selection by drag box is recorded under [windowing-and-input.md](windowing-and-input.md).

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q25: what "crisp and intuitive like in Mechabellum" means concretely for treemom.

## Related

- [windowing-and-input.md](windowing-and-input.md), [rendering.md](rendering.md), [settings-and-display.md](settings-and-display.md)
- [wireframes/battle.md](wireframes/battle.md), [wireframes/build.md](wireframes/build.md)

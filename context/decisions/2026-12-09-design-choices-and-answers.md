---
title: treemom's design choices and answers to the open questions
topic: decision
sources:
  - treemom, choices picked one by one on a private decision page, 2026-12-09 08:05 to 08:55 UTC
  - treemom, project thread, 2026-12-09 08:41 to 08:55 UTC
updated: 2026-12-09
status: stable
---

# treemom's design choices and answers to the open questions

## Summary

On 2026-12-09 treemom chose on every row of [the design index](../design/README.md) and answered every open question, by picking an option or writing her own answer for each on a private decision page, and in messages in the project thread. Most rows were decided as recommended. Six differ or carry her own words: the camera, team identity, the menu flow, the Chaff armour tech, reading the reference game, and the name the repository uses for her. With this note every design row and every open question has her decision, so `SPECS.md` can be written once the design pull request is merged.

## Details

### Her own words

- Camera (index row D11, question Q25), her own answer in place of the options:

  > we discussed camera in the thread directly, so you should get context there. orbiting around a ground focus point, panning due to where the ground is grabbed by the mouse, etc. this should also include unit selection via windows desktop style grab box mechanic.

- In the thread, after asking whether wgpu would hold the game back if units later get models and a 3D look. The two proposals she agrees to were: design the camera as an orbit about a ground focus point with top-down as its starting angle, so tilt later is a setting; and keep how each unit kind looks in a small per-kind table, so a flat shape can become a model without touching anything else:

  > i agree with your proposals regarding camera and unit drawing, we can use a simple layer for now in that regard too.

- Team identity (D26), choosing "palette plus a marker" over "palette only":

  > a pattern or marker is a good visual indicator i hadnt considered. as long as we keep it clear what specific unit something is (via differentiation in shape and size), patterns are a perfect method. markers could be valid and interesting too, i would like to explore that but worry it would visually bloat if it didnt fit on top of the unit.

- Screens and flow (D27), approving the proposal with this note:

  > we can streamline and improve this menu flow, as well. the spec should try to propose a user-friendly flow that is robust to many areas of the game.

- Reading the reference game (Q13), approving the proposal with this note:

  > you can decompile code for understanding how it was built and how it truly functions, in order to frame our understanding of the features we want to include. the goal here is not to copy mechabellum by any means, i just like many of the mechanics and  gameplay feels and want to be able to use them as direct reference.

- The name the repository uses for her (Q19), recorded in [2026-12-09-reviewer-name.md](2026-12-09-reviewer-name.md):

  > refer me as treemom anywhere that a name or reference to me is necessary.

- In the thread, at 08:55 UTC: "alright, answers have been updated on the spec decisions interface".

### Where a choice differs from the recommendation

| Row | Recommended | Chosen |
| --- | --- | --- |
| Chaff and the armour tech (under D22) | Follow the balance document: Chaff can buy it | Follow the code: Chaff cannot buy it |
| D26, team identity | Colour-blind-friendly palette only, read from her legacy note | Palette plus a pattern or marker, so W4 holds as written |
| D11, camera | Option A as described | Her own answer: an orbit about a ground focus point, grab-the-ground panning, and drag-box selection |

### Design index rows

| Row | Decision |
| --- | --- |
| D1 | Option A: our own dependency-free library, arrays in ID order, single-threaded, at 30 ticks per second with drawing smoothed between ticks |
| D2 | Option A: fixed-point everywhere in the simulation; floats only for drawing |
| D3 | Option A: one distance field per team |
| D4 | Option A: our own grid with simple shape tests |
| D5 | Option A: exchange plans (commit, then reveal), simulate locally, compare digests. Mismatch and disconnect rules as proposed (Q26, Q27) |
| D6 | Option A: iroh behind a transport interface, relay address in settings. More than two players: a star through the host, built and tested for 8 in the first milestone |
| D7 | Option A: invite code, copied and pasted |
| D8 | Option A: wgpu with our own small renderer. Unit looks sit in a small per-kind table, kept simple for now, so a shape can later become a model |
| D9 | Option A: winit with our own table of input actions, with key rebinding in the first milestone. Selection uses a desktop-style drag box |
| D10 | Option A: egui, themed |
| D11 | Her own answer: "we discussed camera in the thread directly, so you should get context there. orbiting around a ground focus point, panning due to where the ground is grabbed by the mouse, etc. this should also include unit selection via windows desktop style grab box mechanic." In the thread she agreed to an orbit about a ground focus point with top-down as its starting angle |
| D12 | Option A: three modes with a safe-revert prompt; settings in a TOML file |
| D13 | Option A: postcard in a versioned envelope, with the field-by-field BLAKE3 digest |
| D14 | Option A: a defined list of game events as JSON lines, plus `tracing` for diagnostics |
| D15 | Option A: tools as small programs beside the game |
| D16 | Option A: no sound in the first milestone; an event hook is kept |
| D17 | Option A: a workspace of small crates, a pinned toolchain, a zip per platform |
| D18 | Option A: layout as data; the duel now, "two sides" as the first larger mode later |
| D22 | As proposed: all 13 kinds, packs, 31 techs, economy and match rules with the code's numbers. Chaff cannot buy Armour Boost (as the code). Sentinel Barrier works as the balance document says (radius 40, 1,500 HP) |
| D23 | As proposed: walls in the first milestone as a host option; destructible cover later |
| D24 | Both builders, as today: the random builder and the counter-picking builder |
| D25 | As proposed: one generator in the simulation state, seeded per round from a shared seed, in the digest |
| D26 | Colour-blind-friendly palette plus a pattern or marker, so W4 holds as written. "a pattern or marker is a good visual indicator i hadnt considered. as long as we keep it clear what specific unit something is (via differentiation in shape and size), patterns are a perfect method. markers could be valid and interesting too, i would like to explore that but worry it would visually bloat if it didnt fit on top of the unit." |
| D27 | As proposed: the ten screens, with chat and a key-binding page added. "we can streamline and improve this menu flow, as well. the spec should try to propose a user-friendly flow that is robust to many areas of the game." |
| D28 | As proposed: chat as in the old game, in the lobby and in a match; only to players in that match; never in log files; 200 characters; per-player mute; no word filter |
| D19, D21 | Fixed by the brief |
| D20 | Fixed by the brief; versions as the answer to Q8 |

### Open questions

Every question from Q1 to Q27 is in the Answered table of [open-questions.md](../open-questions.md) with its answer. Q2 and Q18 were answered by the legacy decisions and confirmed here; Q19 has its own note. All others were approved as proposed on the decision page, with the wording shown there, except Q25 (her camera answer above) and Q13 (approved, with her note above).

### What this changes

- **Design index and notes:** the decision column is filled for every row; each of the 18 notes has its Decision section filled and is marked stable. The camera note models the camera as an orbit; the rendering and interface notes record what was checked about the interface library on the old stack; the build wireframe gains drag-box selection; the balance parity note records the two tech rulings.
- **Definition of done:** new items CA5 (orbit camera), UN16 (drag-box selection) and UI9 (unit looks in one table). Changed: HR5 (the handle), CA1 (grab-the-ground panning), UN6 (the two tech rulings), UN12 (both AI builders), UN14 (pattern or marker as well as colour), UI1 (a streamlined menu flow proposed by the spec), NE6 (star through the host, 8 players), NE7 (chat rules). W4 is unchanged.
- **Open questions:** all moved to Answered.
- **Plan:** the Phase 3 box for recording choices and the Gate 1 box for recording answers are ticked; the counter-picking AI leaves "Later".
- **Rule book:** `setup.md` notes that decompiling the reference game is allowed by treemom for understanding, has not been used, and stays under HR8.

### Still to do before or while writing the spec

- Two measurements that the notes list as missing: rendering speed on a real graphics card, and a connection between two real home networks.
- Team patterns and markers are explored in the mockups; treemom prefers patterns and wants a marker only if it fits on the unit.
- The spec proposes the streamlined menu flow for her to review.

## Open questions

None open. New questions raised while writing the spec go in `open-questions.md`.

## Related

- [design/README.md](../design/README.md), [open-questions.md](../open-questions.md), [definition-of-done.md](../definition-of-done.md)
- [2026-12-09-legacy-fates.md](2026-12-09-legacy-fates.md), [2026-12-09-reviewer-name.md](2026-12-09-reviewer-name.md)

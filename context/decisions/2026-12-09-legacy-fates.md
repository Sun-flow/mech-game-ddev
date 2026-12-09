---
title: treemom's decisions on every legacy row
topic: decision
sources:
  - treemom, choices picked one by one on a private decision page, 2026-12-09 06:11 to 07:32 UTC
  - treemom, project thread, 2026-12-09 UTC ("finished with the approvals on legacy decisions")
updated: 2026-12-09
status: stable
---

# treemom's decisions on every legacy row

## Summary

treemom decided the fate of every undecided row of [the legacy audit](../legacy.md) on 2026-12-09, by picking keep, change or drop and a milestone for each row on a private decision page, with a note in her own words on six rows. Seven rows differ from what was proposed or carry a note that changes the work: chat and key rebinding join the first milestone, the AI opponent is kept as it is, the camera zooms about its ground focus point, team identity uses colour-blind-friendly palettes, the bigger board waits while the networking must already handle more than two connections, and the menu flow stays close to the old game's. The Decision column of `legacy.md` now holds every choice, and each row decided as keep or change maps to a definition-of-done item listed below.

## Details

### treemom's notes, in her words

- L11 (**change**, later):

  > we can expand the board later, just make sure to build server setup that can support multiple unique connections now. if board expansion is easy feel free.

- L13 (**keep**, M1):

  > text chat is a very important part of multiplayer, and should be part of the M1 build

- L15 (**keep**, M1):

  > right now, let's try to just use colorblind friendly palettes

- L17 (**change**, M1):

  > much of the menu flow is likely to remain, so audit what a basic copy should have and include flow design for the basic menus in your initial spec

- L25 (**change**, M1):

  > mechabellum does not zoom towards cursor, it zooms towards the fixed point of reference on the ground it is rotating around.

- L42 (**change**, M1):

  > rebinding should go in the M1 build too, it's good infra

### Where the decision differs from the proposal

| Row | Proposed | Decided | What it means |
| --- | --- | --- | --- |
| L11 | change, M1 | change, later | The layout for more than two players waits. The networking layer supports up to 8 connections now (new item NE6); the two-player assumption rule stays (TC4). |
| L12 | change, M1 (random builder only) | keep, M1 | The AI opponent comes over as it behaves today, which includes the counter-picking builder. treemom is asked to confirm that reading in the design index row for the AI opponent. |
| L13 | change, later | keep, M1 | Text chat is in the first milestone (new item NE7). Its privacy rules are proposed in the design index row for chat and wait for her choice. |
| L15 | change, M1 (colour plus another marker) | keep, M1 | Colour choice stays; the palette is colour-blind-friendly (new item UN14). Whether teams also carry a marker, which W4 as written requires, is asked in the design index row for visual style. W4 is not changed until she answers. |

Notes on rows decided as proposed: L17 (the spec carries a flow design for the basic menus, kept close to the old game's: UI1), L25 (zoom about the camera's ground focus point, not the cursor: CA2 changed), L42 (key rebinding is in the first milestone: ST6).

### Every row

| Row | Decision | Definition-of-done item |
| --- | --- | --- |
| L1 | change, M1 | UN4 |
| L2 | keep, M1 | UN1 |
| L3 | keep, M1 | UN5 |
| L4 | keep, M1 | UN2 |
| L5 | keep, M1 | UN6 |
| L6 | keep, M1 | UN7 |
| L7 | keep, M1 | UN8 |
| L8 | change, M1 | UN9 |
| L9 | keep, M1 | UN10 |
| L10 | change, M1 | UN11 |
| L11 | change, later | TC4, NE6 |
| L12 | keep, M1 | UN12 |
| L13 | keep, M1 | NE7 |
| L14 | keep, M1 | UN13 |
| L15 | keep, M1 | UN14 |
| L16 | keep, M1 | UN15 |
| L17 | change, M1 | UI1 |
| L18 | change, M1 | UI2 |
| L19 | change, M1 | UI3 |
| L20 | change, M1 | UI4 |
| L21 | change, M1 | UI5 |
| L22 | change, M1 | UI6 |
| L23 | change, M1 | UI7 |
| L24 | change, M1 | ST3, ST4 |
| L25 | change, M1 | CA1, CA2 |
| L26 | change, M1 | W10 |
| L27 | keep, M1 | UI8 |
| L28 | change | S10 |
| L29 | change, M1 | NE1 |
| L30 | change, M1 | NE5 |
| L31 | change, M1 | NE3, HR3 |
| L32 | change, M1 | HR2, HR9 |
| L33 | keep, M1 | TC9 |
| L34 | change, M1 | TC10 |
| L35 | change, M1 | HR4 |
| L36 | change, M1 | HR4 |
| L37 | change, M1 | HR1 |
| L38 | change, M1 | HR10 |
| L39 | change | S10 |
| L40 | change | S10 |
| L41 | change, M1 | LG1 |
| L42 | change, M1 | ST6 |
| L43 | drop | none: on the out-of-scope list (S5) |
| L44 | change, M1 | DV1 |
| L45 | change | S11 |
| L46 | drop | none: on the out-of-scope list (S5) |
| L47 | change | P17 |
| L49, the `condense-repo` skill | keep | P18 |
| L49, `.claude/GUIDELINES.md` | drop | none: on the out-of-scope list (S5) |
| L50 | drop | none: on the out-of-scope list (S5) |
| L51 | drop | none: on the out-of-scope list (S5) |
| L52 | drop | none: on the out-of-scope list (S5) |
| L53 | drop | none: on the out-of-scope list (S5) |
| L54 | drop | none: on the out-of-scope list (S5) |
| L55 | change, M1 | NE4 |
| L56 | drop | none: on the out-of-scope list (S5) |
| L57 | drop | none: on the out-of-scope list (S5) |
| L58 | drop | none: on the out-of-scope list (S5) |
| L59 | drop | none: on the out-of-scope list (S5) |
| L60 | change, M1 | HR9, HR10 |
| L61 | drop | none: on the out-of-scope list (S5) |
| L62 | drop | none: on the out-of-scope list (S5) |
| L63 | drop | none: on the out-of-scope list (S5) |
| L48 | drop (decided earlier, in brief B3.4) | none |

### What this changes

- **`legacy.md`:** the Decision column is filled for every row.
- **Definition of done:** new items P17, P18, S11, TC9, TC10, HR9, HR10, UN4 to UN15, NE6, NE7, ST6 and the new group UI1 to UI8. CA2 changed from "the point under the cursor stays put" to zoom about the camera's ground focus point. Existing items that already covered a row name it in their Source column.
- **Deliverable checklists:** `deliverables/prototype.md` names the new items.
- **Plan:** chat and key rebinding leave "Later" in `todo.md`.
- **Design notes and index:** the camera note, the windowing and input note and the index rows for input, camera, the AI opponent and chat are revised to match.
- **Open questions:** Q2 (which sections join the first milestone) and Q18 (the old guidelines file) are answered by these choices and moved to Answered. Q25 keeps its remaining parts; its default now says zoom about the focus point.
- **Rows decided as drop** go on the out-of-scope list of `SPECS.md` (S5).

## Open questions

Q25 (the remaining camera feel details) and the readings of L12 and L15 described above were open when this note was written. All three were answered later the same day: see [2026-12-09-design-choices-and-answers.md](2026-12-09-design-choices-and-answers.md).

## Related

- [legacy.md](../legacy.md), [definition-of-done.md](../definition-of-done.md), [open-questions.md](../open-questions.md)
- [design/README.md](../design/README.md), [design/camera.md](../design/camera.md), [design/windowing-and-input.md](../design/windowing-and-input.md)

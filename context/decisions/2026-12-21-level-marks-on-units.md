---
title: treemom's ask that a pack's level show on its units (A188)
topic: decision
sources:
  - treemom, project thread, 2026-12-21 (brief B0.14)
updated: 2026-12-21
status: stable
---

# A pack's level on its units, and an arrow on units that can level

## Summary

After 0.6.0 a pack's level could be read only in the info box, one selected pack at a time.
treemom asked: "unit levels need to be visible in some way, perhaps placing the diamonds over the unit itself in the ui? and an upwards arrow over units that indicates it can level".
Recorded as A188 and definition-of-done item UI19: the info box's diamonds stand above each unit of a levelled pack, on the Build screen and in battle, and on the Build screen an upward arrow stands above each unit of an own pack that can level.

## Details

Her words fix two things: diamonds over the unit itself, and an upward arrow over units that can level.
The rest are our readings, for her to confirm or change:

| Point | Reading | Why |
| --- | --- | --- |
| Where | Above every unit of the pack, not once per pack | "over the unit itself"; in battle a pack's units part, so only a mark on each unit follows them |
| Which screens | The diamonds on the Build screen and in battle (so also in a replay); the arrow on the Build screen only | A level matters most where units fight; a level is bought only while planning |
| Level 1 | No diamond | Most packs are at level 1, and a diamond on every unit of the field would say nothing |
| Level 6 and more | One diamond and the level as a number | The info box draws no row past five (A171), and the field has no "Lv N" beside it |
| Whose arrow | The local player's own packs only, while planning | Only they can buy the level |
| The arrow and gold | The arrow shows whenever the experience is there, also without the gold | It says the pack is ready; Level up in the info box is faded and says "Not enough gold" |
| Colours | Diamonds in the light marks colour, the arrow in the success colour, each on a dark edge | The health bar's colour, and the colour of the experience bar and of a level's gains; the shapes differ, so neither relies on colour |
| This round's levels | An own pack shows the level it has with the levels bought this round, and its arrow goes once its experience no longer reaches the next threshold | As the info box counts them (Q139) |

The sizes and places are in `SPECS.md` section 12.9.

## Open questions

none

## Related

- [2026-12-20-playtest-2-readings.md](2026-12-20-playtest-2-readings.md): the info box's diamonds (A171).

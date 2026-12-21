---
title: treemom's ask that a pack's level show on the field (A188)
topic: decision
sources:
  - treemom, project thread, 2026-12-21 (brief B0.14)
updated: 2026-12-21
status: stable
---

# A pack's level on the field, and an arrow on packs that can level

## Summary

After 0.6.0 a pack's level could be read only in the info box, one selected pack at a time.
treemom asked: "unit levels need to be visible in some way, perhaps placing the diamonds over the unit itself in the ui? and an upwards arrow over units that indicates it can level".
Recorded as A188 and definition-of-done item UI19.
On the Build screen the label above each pack carries its level as diamonds and, for an own pack that can level, an upward arrow; in battle a row of small diamonds stands above each unit of a levelled pack.

## Details

Her words fix two things: the level's diamonds on the field, and an upward arrow on what can level.
The rest are our readings, for her to confirm or change:

| Point | Reading | Why |
| --- | --- | --- |
| Build screen: where | In the pack's label, after its name and round, not over every unit | The first build drew them over every unit: at the usual zoom the diamonds and arrows of a pack of Chaff or Scouts covered the units, each other and the label. She calls a pack a "unit" in B0.13, and the label is the pack's own mark on the field |
| Battle: where | Above every unit, over the health bar's place | A pack's units part in battle, so only a mark on each follows them |
| Battle: size | A diamond is a fifth of the unit's width and at least 2 pixels | Larger ones hid a swarm at the usual zoom; like the health bar they are read by zooming in |
| Level 1 | Nothing | Most packs are at level 1 |
| Level 6 and more | The label says "Lv N"; in battle five diamonds under a line | The info box draws no row past five (A171) |
| Whose arrow | The local player's own packs of earlier rounds, while planning | Only they can buy the level |
| The arrow and gold | The arrow shows whenever the experience is there, also without the gold | It says the pack is ready; Level up in the info box is faded and says "Not enough gold" |
| Colours | Diamonds in the text colour (label) and the light marks colour (battle), the arrow in the success colour | The colour of the experience bar and of a level's gains; the shapes differ, so neither relies on colour |
| This round's levels | An own pack's label counts the levels bought this round, and its arrow goes once its experience no longer reaches the next threshold | As the info box counts them (Q139) |

The sizes and places are in `SPECS.md` sections 10.5 and 12.9.

## Open questions

none

## Related

- [2026-12-20-playtest-2-readings.md](2026-12-20-playtest-2-readings.md): the info box's diamonds (A171).

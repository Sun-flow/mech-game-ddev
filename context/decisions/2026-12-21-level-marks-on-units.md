---
title: treemom's choices on showing a pack's level on the field (A188)
topic: decision
sources:
  - treemom, project thread, 2026-12-21 04:09 UTC (brief B0.14)
  - treemom, project thread, 2026-12-21 05:29 UTC, on pull request 169's first build (brief B0.15)
updated: 2026-12-21
status: stable
---

# A pack's level on the field, and an arrow on packs that can level

## Summary

After 0.6.0 a pack's level could be read only in the info box, one selected pack at a time.
treemom asked: "unit levels need to be visible in some way, perhaps placing the diamonds over the unit itself in the ui? and an upwards arrow over units that indicates it can level".
Shown the first build, she chose: the diamonds ("stars") and the level-up arrow once for a pack on the Build screen, beside each other, and in battle no diamonds but a colour border: "outline/highlight units that have taken levels with silver, gold, and then ruby red as they rise in levels", "anything above level 4 should just be a danger red".
Recorded as A188 and definition-of-done item UI19.

## Details

Hers:

- Build screen: the diamonds and the level-up arrow stand once for the pack, not on each unit, and side by side when both show.
- Battle: no diamonds, which clutter the view; a levelled unit has an outline in silver, then gold, then ruby red, and the highest levels are all the red.

Our readings, for her to confirm or change:

| Point | Reading | Why |
| --- | --- | --- |
| Where the pack's marks stand | In the pack's label, after its name and round | The label is the pack's own mark on the field, and labels already keep clear of each other |
| Which level takes which colour | Silver at level 2, gold at level 3, ruby from level 4 | Three colours "as they rise"; "anything above level 4 should just be a danger red" leaves level 4 itself open, and a fourth colour for it alone was not asked for |
| The outline's width | Wider with each colour | So the three do not differ by colour alone (R11.4), and gold on a yellow team still reads; the gold is a pale one (`#FFE680`) because a fuller gold was hard to tell from the amber team colour in the game |
| The outline's shape | The unit's own shape, larger, under it | It turns with the unit and tells kinds apart as before |
| Build screen outline | None | She kept the diamonds there "for the sake of the player" |
| Level 1 | Nothing | Most packs are at level 1 |
| Level 6 and more, Build screen | The label says "Lv N" | The info box draws no row past five (A171) |
| Whose arrow | The local player's own packs of earlier rounds, while planning | Only they can buy the level |
| The arrow and gold | The arrow shows whenever the experience is there, also without the gold | It says the pack is ready; Level up in the info box is faded and says "Not enough gold" |
| This round's levels | An own pack's label counts the levels bought this round | As the info box counts them (Q139) |

Tried and dropped: diamonds and arrows over every unit of the Build screen, which covered small units and the labels at the usual zoom; a row of small diamonds over every unit in battle, which she found cluttered.

The sizes, colours and places are in `SPECS.md` sections 10.5, 12.9 and 12.12.

## Open questions

none

## Related

- [2026-12-20-playtest-2-readings.md](2026-12-20-playtest-2-readings.md): the info box's diamonds (A171).

---
title: The duel board is wider than deep, with each player's half at the bottom
topic: decision
sources:
  - treemom, note on the review page "Mockup review", 2026-12-10 (row for the default view)
  - treemom, choice on a decision card in the mockups thread, 2026-12-10 08:31 UTC
updated: 2026-12-10
status: stable
---

# The duel board is wider than deep, with each player's half at the bottom

## Summary

The duel arena was 1,680 from one player's back edge to the other's and 960 across. With each player's own half at the bottom of the screen it stood upright in a wide window, so the field was small. treemom chose to reshape the board: it is now 960 from back edge to back edge and 1,680 across, and units still face up the screen. This answers Q62.

## What treemom said

- On the review page: "can we widen the board so it feels more \"screen sized\", or we should go with the left-display method. i think having your units facing upwards is good though."
- On the decision card "Choose how the board should fit a wide screen" she chose "Widen the board, keep units facing up", over "Lay the field on its side" and "Keep it upright as specified".

## How it was read

She chose the shape, not the numbers. The numbers below are Claude's reading; each is data and cheap to change.

- **Size.** The two sides of the old arena are swapped: 960 along x (towards the opponent) and 1,680 along y (across). The area, the number of cells and so the measured costs stay the same. The seats' camera directions do not change.
- **Deploy zones.** Each is 480 deep and 1,680 wide (was 840 deep and 960 wide), the same area as before.
- **Walls.** Each wall keeps its size and its distance from the centre line; its position across the board is spread by 7/4, the ratio of the new width to the old.
- **The `duel-2000` scenario.** The same armies, laid out in rows of 64 across the wider zone.
- **The `test-8` layout** (automated tests only) is not changed.

## What this changes for play

Not asked of treemom, and for her to judge when the game runs: armies start closer. The farthest two units can stand apart front to back is 960, not 1,680, and a zone is 480 deep. A Sniper (range 500) or Artillery (range 450) at its own back edge reaches just past the centre line; before, it had to be placed in the front half of its zone to do so. Slow units reach the centre line sooner (a Sentinel in about 7 s from the back edge, where it took about 13 s). No unit number changes.

## What this changes

- **Open questions:** Q62 is in Answered.
- **Definition of done:** no item names the arena's size; nothing changes.
- **The spec:** decision A98; sections 8.2 (the grid's size), 9.3 (`duel-2000`) and 12.5 (arena, zones, walls), in a commit of its own. Section 10.12 (the camera) needs no change: the fits are computed from the layout.
- **Code already built:** the layout and wall tables, the `duel-2000` scenario and any test or committed digest that uses them follow the spec in the build's own pull requests.
- **The mockups:** Build (both states), Battle and Round result are redrawn.

## Open questions

None.

## Related

- [treemom's review of the mockups](2026-12-10-mockup-review.md)
- [Arena and player layout](../design/arena-and-player-layout.md)
- [`SPECS.md`](../../SPECS.md) section 12.5

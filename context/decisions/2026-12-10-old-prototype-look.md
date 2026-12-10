---
title: Five things from the old prototype's look are kept in the new interface
topic: decision
sources:
  - treemom, note on the review page "Mockup review", 2026-12-10 (row for the main menu)
  - treemom, messages in the mockups thread, 2026-12-10 08:35 and 09:43 UTC
  - Fifteen screenshots of the pre-overhaul prototype (commit `e3d2a0f`), taken on treemom's machine on 2026-12-10; not committed
updated: 2026-12-10
status: stable
---

# Five things from the old prototype's look are kept in the new interface

## Summary

treemom asked for the pre-overhaul prototype's interface to be looked at as reference. The prototype was built at the baseline commit and run on her machine, and its screens were captured. Claude named four things worth carrying over; treemom agreed and added a fifth, the look of the room code. This answers Q82. The screenshots are reference only and are not in the repository.

## What treemom said

- On the review page, on the main menu: "check out the original UI (by actually playing the game) for reference images as well."
- "just to be clear, i wanted you to look at the UI of the pre-overhaul mech game for reference and inspiration."
- After the four proposals: "love it, thanks for pulling insights. looking at it again, i like our improvements a lot already, but there were definitely things I appreciated about the original aesthetic and you caught them. in particular, id also like to keep some of the aesthetic of the hosting/joining room code text, i jsut think it looks cool. make a few mild alterations to the relevant mockups, then pose any updated ones to me for review on their final changes."

## Her review of the redrawn images

The nine images that changed since her first review (main menu, lobby, both Build states, Battle, Round result, Game over, Chat, the look sheet) were put to her on a second review page. She approved each row as drawn, with no notes, and wrote: "all approved." (2026-12-10 09:53 UTC). That covers the redraws for her first review, the wider board and the old prototype's look.

## What is kept

| # | From the old prototype | In the new interface |
| --- | --- | --- |
| 1 | Each shop item carried a stripe in its tier's colour: grey, blue, gold | A stripe down the left edge of each shop item in its tier's colour. The tier headings stay, so the stripe is not the only sign |
| 2 | A placed pack carried a small label with its name and the round it was bought | The same label above each pack on the Build screen |
| 3 | A line of control hints ran along the bottom of the build screen | One line of hints in the Build toolbar, built from the keys currently bound |
| 4 | Thin bars, so the field took nearly the whole window; counts of living units in a lower corner during the battle | The top bar and the bottom row of a match screen are one line high; the counts of living units sit at the lower left of the arena view |
| 5 | The room code was large, in a fixed-width face, in light blue, on an underline while typing | The invite code is drawn large, in the monospace font, in the accent colour, on an underline, in the Join panel and in the lobby |

## How it was read

- "Mild alterations": nothing treemom approved in her review is undone. The result panel, the board with units facing up and the pack marks stay.
- The stripe colours are the muted text colour for tier 1, the accent colour for tier 2 and a gold added to the theme for tier 3. The gold is Claude's choice of value.
- The new invite code is far longer than the old four-letter room code, so it wraps onto a second line where it does not fit.

## What this changes

- **Open questions:** Q82 is in Answered.
- **Definition of done:** nothing changes; these are details of screens that UI items already cover.
- **The spec:** decision A99; sections 10.1, 10.2, 10.3, 10.5, 10.6 and 12.12, in a commit of its own.
- **The mockups:** main menu, lobby, both Build states, Battle and Round result are redrawn, and treemom reviews them.

## Open questions

None.

## Related

- [treemom's review of the mockups](2026-12-10-mockup-review.md)
- [The mockups](../design/mockups/README.md)
- [`SPECS.md`](../../SPECS.md) section 10

---
title: One source for each piece of data; everything else reads it
topic: decision
sources:
  - treemom, project thread, 2026-12-29 19:42 UTC
  - treemom, project thread, 2026-12-27 13:06 and 15:17 UTC
updated: 2026-12-29
status: stable
---

# One source for each piece of data; everything else reads it

## Summary

Each piece of data the game works out has one place that makes it.
Every other place looks it up there and does not make its own.
A reader is handed the piece it uses, not the whole it came from.

## Details

treemom's words, on five places found to make the same data twice (the match view per frame, the field's pack list, the buying position, the pack total of a card, the deploy zone):

> all 5 of these ideas are great improvements, and push us in a direction of tight, reusable code. as much as possible, the whole repo should follow tenets of source -> getting/lookup rather than different parts generating their own data that may overlap. this way single source is always the truth, And everything else is just representing it.

Two days before, on the Build screen's planning information, which the screen and the renderer each worked out:

> it seems like this should be easily reducable, so that there is one global render of this information that any client / player can draw from.

What it asks of a change:

- Before code works a value out from the match or the battle, look for the place that already does; read it there, or move the working-out to where both can read it.
- A value several crates read is made by the lowest crate that has what it needs (`sim` for a rule, `session` for what a client is shown) and kept or handed on, not made again per reader or per frame.
- A function takes the piece it reads: the AI reads the match through the view of its own seat (`ai::SeatView`), a stat through its getter (CQ16).
- Where two copies must stay for a reason (a measured cost, a crate that may not depend on the other), the code says so at the second copy and a test compares the two.

CQ17 in [definition-of-done.md](../definition-of-done.md).
Built on it so far: the stat getters (CQ16), the planning picture of the Build screen, the AI's seat view.
No rule of the game changes.

## Open questions

None.

## Related

[2026-12-27-ask-for-the-stat-you-need.md](2026-12-27-ask-for-the-stat-you-need.md).

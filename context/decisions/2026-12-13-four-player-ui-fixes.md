---
title: treemom's answers on five four-player UI fixes from a local test (Q321 to Q325)
topic: decision
sources:
  - treemom, page "4-player UI fixes from the local test" in the project thread, 2026-12-13 13:38 to 13:40 UTC
updated: 2026-12-13
status: stable
---

# Four-player UI fixes from a local test

## Summary

treemom watched a free-for-all of four people, four copies of the game on one Windows machine joined by invite code, and asked for fixes to four defects found there and for the Result screen to be looked at.
She took the proposal on three rows, the proposal with a note on one (Q325), and wrote her own answer on one (Q322).
The answers are decision A137 in `SPECS-decisions.md`.

## Details

- **Q321, the banner after locking in.** It read "Waiting for the other player" with three others, named no one and covered the army value.
  Picked as proposed: the banner names who is still building ("Waiting for Beta and Delta"; with three or more left, "Waiting for 3 players"), the standings show a lock mark beside each player locked in, and the banner has its own slot in the top bar so it covers nothing.
- **Q322, pack labels piled on each other.** New packs land at the free spot nearest the deploy zone's centre, touching each other, and at the free-for-all's zoom their labels overlapped.
  Proposed: hide labels that collide.
  treemom's own answer: "Provide more spacing to units when they are spawned in. keep a minimum radius around the unit, about the size of it's label box, that other units wont get spawned into."
  So a bought pack's drop spot keeps a clear margin, about a label's size, from the player's other packs; a pack the player moves may still go nearer.
- **Q323, small units on a field that fills part of the window.** Picked as proposed, both parts: the Build screen starts framed on the player's own deploy zone and the lane in front of it, the battle still starts on the whole field (A135), and the standings start folded in the build phase; and units and pack outlines are drawn at a minimum size on screen when zoomed out.
  Her note: "im hesitant about B, but down to try it. I think it's okay for units to be a bit small at high levels of zoom out. A is good for sure."
  So the minimum size is a trial: kept small, and easy to take out.
- **Q324, the lobby's Ready button.** Picked as proposed: Ready always draws as a button; pressed, it becomes a filled "✓ Ready" that is pressed again to stop being ready.
- **Q325, the Result screen.** It was never skipped: the event logs of the test show a Result phase of 4 s after every round, the round with no fighting included, which ended by itself while windows were being switched.
  Picked: a longer timer, with her note: "we can go to 10s for duel for now, shrink it later. as long as there is a continue button, that's fine."
  So the screen's timer is 10 s in every mode, and Continue still ends it early.

## Open questions

none

## Related

- [Larger battles: five follow-ups (A135)](2026-12-13-larger-battles-followups.md)
- [Larger battles decisions](2026-12-12-larger-battles.md)

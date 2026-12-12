---
title: treemom's first playtest feedback on the controls (right-drag pan, grabbed packs, the wheel)
topic: decision
sources:
  - treemom, project thread, 2026-12-11 23:36 UTC: feedback from the first playtest (brief B0.6), bullets 2 to 4
  - treemom, project thread, 2026-12-12 00:22 UTC, in review of pull request 98: a pack released on an invalid spot goes back
  - the old prototype at the baseline commit, `src/build_phase.rs`: its click-to-hold and box-to-hold packs
updated: 2026-12-11
status: stable
---

# treemom's first playtest feedback on the controls

## Summary

Three of the six points of treemom's first playtest feedback (brief B0.6) are about the mouse. Holding the right button drags the camera as the middle button does. Packs can be grabbed again, as in the old prototype: a click on a selected pack, or a drag box, grabs the movable packs of the selection, which follow the cursor with no button held until the next click places them. The wheel and the camera's buttons belong to what is under the cursor, so the Build screen's selected-pack panel scrolls without zooming the camera. The spec follows in decision A123 (sections 10.1, 10.5, 10.12, 12.10). The other three points (the unit encyclopedia and shop tooltip, no build timer against the AI, armour never below 1 damage) are recorded by their own threads.

## Her words, word for word

- "holding right click on the map should have the same functionality as holding middle click"
- "the original build had a difference between "selected" and "grabbed" units, and we seem to have lost the "grabbed" functionality. Behavior: If a unit that is already selected is clicked (or an unselected unit is double clicked, triggering selection first and then a second click for grab), or if any units are selected with the group selection tool, they should immediately become "grabbed", which is like dragging except you dont have to hold the mouse button. When you have a unit grabbed, it should follow the mouse (like when being dragged), and it should be placed when the player clicks."
- "unit bar on the right of battle window often requires scroll, but scrolling still also triggers zoom. we should develop context-sensitive controls wherever they are relevant."

- In review, 2026-12-12: "if a pack is released in an invalid location, it should return to its current valid location (the spot it was pre-drag)"

## Details

What changes, in `SPECS.md`: A123 in section 3; section 10.5 gains the state "Grabbed", the rows "Move", "Select several" and "Put grabbed packs back", and the paragraph "Grabbing"; section 10.12 gains "Whose the mouse is" and the right button in "Pan by dragging"; section 10.1 says the wheel belongs to what is under the cursor; section 12.10's mouse line replaces Q172's "the right button has no use".

Our readings, not hers, marked for her in the pull request:

- The "unit bar on the right of battle window" is the Build screen's selected-pack panel, which floats over the arena and scrolls; the Battle screen has no bar on its right. Every other list that scrolls over the arena (the chat, the result chart, the unit card) already floats in a layer of its own, where the wheel was already the interface's.
- Grabbed packs keep their offset from the cursor; they do not jump to it. The old prototype centred a single pack on the cursor and moved a boxed group by the box's centre.
- Settled by treemom in review: a click on a spot where the move would be refused ends the grab and leaves the packs where they were before, as a refused drag does and as the old prototype did; Escape puts them back too. The right button no longer cancels, as it did in the old prototype, because it now drags the camera.
- A drag box with Shift held grabs too. A left drag still moves packs while the button is held, as before.
- Rotate works on grabbed packs; buying a pack puts them back; selling them ends the grab.
- The hint line of the toolbar is unchanged ("Drag: move ...").

No question was opened: each reading follows her words or the old prototype, and she can change any of them in review.

## Open questions

none

## Related

- [brief.md](../brief.md), B0.6
- [legacy.md](../legacy.md), row L7 (the old build phase)

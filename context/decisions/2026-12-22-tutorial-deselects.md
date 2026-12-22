---
title: treemom's choices on the tutorial's steps, its checklists and three mouse controls
topic: decision
sources:
  - treemom, project thread, 2026-12-22 07:45 and 07:55 UTC and later that day (brief B0.22)
updated: 2026-12-22
status: stable
---

# The tutorial: deselecting, Chaff, checklists and three mouse controls

## Summary

treemom ruled on the tutorial of package 61 twice on 2026-12-22 (brief B0.22).
First, on a step that ended by itself because buying a pack selects it (P61.11): "in the tutorial, start with the pack unselected after it's bought (when the next tool tip comes up, automatically de-select the unit)".
Then, shown the twelve steps: the player buys Chaff and learns to use every deployment, and three new steps are checklists of controls, among them three the game did not have.
The tutorial has fourteen steps now (`SPECS.md` section 10.17).

## Details

Hers:

- The pack just bought is not selected when the step after the purchases comes up.
  "seems like it would be okay for dragging to work as a click here too, right?": within a step, a pack the player selects stays selected.
- The player buys Chaff, not Strikers: "it will allow them to use all their deploys turn 1. it is important the player understands that deployments are a valuable resource, and they should strive to spend them all each turn."
- An early step is a checklist of the camera: pan with W A S D, pan with the right button, zoom with the wheel, rotate with keys, "rehome" with Space.
- A step is a checklist of clicking and dragging: right click to deselect, click to select, click again to grab, click to place, and as optional rows right click while grabbing to put back, and click and hold to drag and drop.
- "advanced unit interaction": R or middle click turns a grabbed or dragged pack, a selection box grabs the packs in it, and a selected pack draws its arrow to its target.
- The checklists' rows are done in any order, each checked off when completed, and "when all required actions are completed, propose a next step button".
- So the game gains three mouse controls, in every match: a right click deselects, a right click while grabbing puts the packs back, and a middle click turns grabbed or dragged packs.
- "turn the group as a block": several packs turned together turn about the centre of the group and keep their places relative to one another, in every match (A230).

Our readings, for her to confirm or change:

| Point | Reading | Why |
| --- | --- | --- |
| How many Chaff | As many as the round deploys, 3: the step ends when no pack can be bought any more | "use all their deploys turn 1"; three packs of Chaff cost the 300 gold of round 1 |
| Click and drag | A right or middle click is a press and release without dragging; a drag still moves the camera | The right button has dragged the camera since A123 |
| Where a right click deselects | Anywhere on the field, on a pack too, and after Lock in; over the info box, a tile or Level up it keeps its meaning | "anywhere in the battle zone", read as the Build screen's field; in a battle a click away from the units or Escape deselects, as before |
| "its most recent location" | Where the packs were when grabbed, as Escape does; the selection stays | One meaning for both |
| Middle click | Turns only while packs are grabbed, or dragged with the left button held; nothing otherwise | Her words |
| How a block turns | A quarter turn clockwise on the screen each time, about the centre of the box around all its packs; the whole block moves the least distance that keeps it in the zone, and it all turns or none of it does | As one pack has turned until now; a block wider than the zone is deep has no room, and the screen says so |
| Order of the rows | Select, deselect, grab, place, put back, drag | A pack must be selected before it can be deselected |
| The select row | Ticked by a click on a pack that was not selected; a drag ticks only the drag row | Her rows tell the two apart |
| The deselect row | Ticked only by a right click, not by Escape or a click on empty ground | The row teaches the right click |
| The put back row | Ticked by a right click or by Escape while grabbing | Same act |
| A row counts when | The act happens while the step shows and takes effect: a move the plan refuses does not tick the drag row, a refused turn does not tick the turn row | A tick means it worked |
| The arrow | A step of its own in round 2, after the enemy's packs are shown: it ends when an own pack has been selected for 2 seconds while an enemy pack stands | In round 1 no enemy pack is shown, so no arrow is drawn; it is a thing to see, not to do |
| The box row | One pack in the box is enough | Three Chaff may stand apart |
| Keys | The camera rows name the keys bound now; a row whose action has no key reads "unbound" and does not hold the step; the zoom keys tick the wheel's row, a middle drag the right drag's | A step must always be finishable (R18.22) |
| The three checklist steps | Never passed over as already met; the two on packs also end with their build phase | A later round may have no pack that can move (P61.12) |
| Next | "Skip step" turns into "Next", in the accent colour, once the required rows are ticked; a done checklist also ends if the player locks in without pressing it | One button in one place |
| Step 6 | Deselects as step 4 does when it first shows | Its text says "Select a pack"; a box grab before it leaves packs selected, and it would end by itself, as she reported of the old step (P61.15) |
| The battle step | Its text now names the speed buttons | The camera has its own step |

## Decision

Specified in `SPECS.md` sections 10.5, 10.12, 10.17 and 12.10.
Changes UI26 of the definition of done; answers P61.11, P61.16 and P61.18 and replaces P61.7.

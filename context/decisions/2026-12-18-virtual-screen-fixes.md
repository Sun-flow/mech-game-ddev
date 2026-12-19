---
title: treemom's answers on the defects of the virtual-screen review
topic: decision
sources:
  - treemom, decision page "Virtual-screen review: what to fix", answered by 2026-12-18 22:18 UTC (rows vs-1 to vs-9; the defects are listed in log/2026-12-16-0400-virtual-screen-review.md)
updated: 2026-12-18
status: stable
---

# treemom's answers on the defects of the virtual-screen review

## Summary

The virtual-screen run of the final review found nine defects, vs-1 to vs-9.
treemom chose to fix eight now, to leave the cut Build top bar at 200% (vs-2), and to answer the 200% layout problems by lowering the largest interface scale to 150%.
On vs-1 she added that the focus ring should show only once the player uses the keyboard.
Recorded as A155 to A158; none changes the simulation.

## Details

| Row | Defect | treemom's choice | What changes |
| --- | --- | --- | --- |
| vs-1 | Focus lost after Apply and after Save match file | Fix now, with a note (below) | A155: focus goes to Back after Apply, stays on Save match file; the ring shows only while the keyboard is in use (`SPECS.md` 10.1, 10.8, 10.9, R11.2) |
| vs-2 | Build top bar cut at 200% | Leave it | none; with A156 the scale no longer reaches 200% |
| vs-3 | Lobby summary off the edge at 200% | Something else: "reduce max scale to 150%" | A156: the interface scale runs from 75% to 150% (`SPECS.md` 10.13, R11.8, 12.11, AC58); a settings file with more is clamped on loading, as any value outside its range is |
| vs-4 | Sandbox battle clock cut to "B" at 150% | Fix now | the caption, then "Round n", give way before the clock itself (section 10.1, "Bars": the left group is cut first) |
| vs-5 | "0 Hz" in the exclusive mode list | Fix now | a mode with no rate is shown without one (`SPECS.md` 10.9) |
| vs-6 | Labels of packs close together overlap | Fix now | A157: labels never overlap (`SPECS.md` 10.5) |
| vs-7 | Controls page: "Enter and Space: Activate" | Fix now | the fixed-keys text says where Space recentres instead (A116) |
| vs-8 | No left margin on Draft/ban cards and the Game over Rounds panel | Fix now | both screens keep the outer margin of the others, as their mockups do |
| vs-9 | A sent chat line fades over the shop | Fix now | A158: the closed chat lines sit at the lower left of the arena view, right of the shop on Build (`SPECS.md` 10.11) |

treemom's note on vs-1: "I think the autofocus when keyboard accessibility hasn't been activated doesn't need to show the light-up focus indicator. I noticed it was messing up some UI, like post-match or post-round results, because it was forcing a focus on a player who wasn't playing with keyboard. We can do some state detection perhaps, to notice whether the player is using the keyboard interface or not, and begin showing the immediate focus. Otherwise, only focusing when the player clicks is fine."

The reading of her note in A155, marked for her review: focus still starts where section 10.1 says, so a keyboard player's first Tab or Enter works as before; only the ring, the brighter outline a focused control otherwise shares with a hovered one, and the marks a chart draws on its focused item wait until the keyboard is in use.
The keyboard counts as in use from Tab or Shift+Tab, or an arrow key or Enter with a control focused outside the Build, Battle and Result screens (where the arrow keys pan and Enter is not used to move), until the next mouse button press; with "Arrow keys move packs" on it always is.
Definition-of-done item W2 changes to match: the indicator shows while the keyboard is in use.

## Open questions

none

## Related

- [Log of the virtual-screen run](../log/2026-12-16-0400-virtual-screen-review.md)
- A116, the Space rule that vs-7's text now follows

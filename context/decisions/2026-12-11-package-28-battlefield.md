---
title: treemom's answers on the readings of package 28, drawing the battlefield
topic: decision
sources:
  - treemom, answers on the approval page "Package 28: drawing the battlefield", 2026-12-11 (read at 03:24 UTC), 8 rows
  - pull request 50 (package 28), its description: the readings the page was made from
  - crates/render/src/world/palette.rs on main at af29055: the values of the painter's own colours, as built
  - context/design/mockups/mocklib.py: the colour outside the arena in the approved mockups
updated: 2026-12-11
status: stable
---

# treemom's answers on the readings of package 28, drawing the battlefield

## Summary

One approval page, eight rows, Q205 to Q212. treemom chose the proposed option on every row. Two rows change the look: the ground outside the arena is darkened, as the mockups draw it (Q207), and the colours the painter keeps as private constants (selection, light marks, grid, arena edge, three debug colours) move into the spec's colour tables, the selection in the theme's focus colour (Q212). Two rows add words to the spec where the code went beyond them: walls keep the mockups' hatch and one-pixel light edge (Q208), and projectiles are blended between ticks like units (Q210). Four rows stand as built and are written where the spec was silent (Q205, Q206, Q209, Q211). Her one note, on the colours, asks for files of aesthetic constraints; their form is not decided and is filed as Q213. The spec follows in decision A112.

## Her note, word for word

- Row 8 (selection, health-bar, grid and edge colours; "Move them into the tables"): "we should include aesthetic constraints files that can contain our palletes and rules"

## Details

Where a sentence says "our reading", it is ours and not hers.

| Question | Row | Her choice | Against the proposal |
| --- | --- | --- | --- |
| Q205 | 1: which way units face on the Build screen | "Face the arena centre" | as proposed |
| Q206 | 2: what a hit flash looks like | "Lighten, keep the pattern" | as proposed |
| Q207 | 3: outside the arena | "Darken the outside" | as proposed |
| Q208 | 4: walls | "Hatch and edge, as the mockups" | as proposed |
| Q209 | 5: health bars on the Build screen | "Battle only" | as proposed |
| Q210 | 6: projectiles between ticks | "Blend projectiles too" | as proposed |
| Q211 | 7: unit IDs in the debug view | "Full number" | as proposed |
| Q212 | 8: selection, health-bar, grid and edge colours | "Move them into the tables", with a note (above) | as proposed |

What changes:

- **Q205. Units on the Build screen face the arena centre.** The Build mockup draws every unit facing up the screen; section 12.9 already says a unit with no target that has not moved faces the arena centre, and the code applies that to planned packs. Section 12.9 now says so in words, so a unit does not turn when the battle starts. Our reading: this does not undo her answer to Q62, "Widen the board, keep units facing up", which set the board's orientation (each player's own half at the bottom, the opponent up the screen); a player's units still point up the screen, each angled toward the centre.
- **Q206. A hit flash lightens the fill and keeps the pattern.** The mockup draws a hit unit plain white. As built, the fill moves halfway to white for 100 ms and the team pattern stays, so the team never rests on colour alone. Section 10.6 gets the measure.
- **Q207. The ground outside the arena is darkened.** As built, only a thin edge line marked the arena and the outside was the ground colour. Now the view outside the arena is darker than the ground, as the mockups draw it. The option said the spec names a colour; which colour is our reading: `#14171C`, the interface background, which is what the mockups paint outside the arena. Also our reading: the one-pixel edge line in the divider colour stays on the arena's boundary, as the mockups draw it too. Section 12.12 gets the colour, in the new table of world colours.
- **Q208. Walls keep the mockups' hatch and light edge.** Section 12.12 gave walls one colour. As built, and now in section 12.12: a wall is filled in the wall colour, crossed by diagonal lines in the ground colour 2 pixels wide and 12 pixels apart along the screen's x, and edged by a one-pixel line in the light colour.
- **Q209. Health bars in battle only.** With the setting Health bars on "always", bars show over units in a battle and never over planned packs on the Build screen, where every bar would be full. Section 10.5 says so.
- **Q210. Projectiles are blended between ticks.** As built: a projectile is drawn between where it was at the previous tick and where it is now, by the fraction of a tick, like a unit; display only, the simulation is untouched. Section 6.8 gets the line.
- **Q211. Unit IDs in the debug view are the full number.** The debug view writes a unit's ID as the full number, the same as the logs and the match files, so that it can be searched for (slot 1's first unit is 16777217). Section 13.7 says so.
- **Q212. The painter's colours move into the tables.** Section 12.12 gets a table of world colours, held in `render`'s look table as the four world colours already are, with the values as built in the painter: the light marks `#E8ECF1` (health bars, splash rings, the arc of a barrier's HP, the cross on packs dragged onto an invalid spot, the edge of a wall, and the debug views' IDs and hit discs); the Build screen's grid `#262B33`; the arena's edge `#3A424E`, the divider colour; and three debug colours, a reachable cell of a distance field `#5AB0FF`, a cell no path reaches `#FF5C8A`, and the uniform grid `#E8B84A`. With them goes the colour outside the arena (Q207). The selection's brackets are drawn in the theme's focus ring colour, `#FFD23F`, as the mockups draw them and as the option said; the painter's own copy of that value goes. Our reading: the focus ring is a role of the `ui` theme, not a world colour, so it reaches `render` the way the success and warning colours of the Build screen already do: `game` hands it in with them each frame, and the value is said once, in the theme. These colours are not added to the pairs the automated contrast check computes (R11.8): none is text or a control, and the debug views are outside section 11, as before.

Her note on row 8 asks for "aesthetic constraints files that can contain our palletes and rules". What form those files take was put to her separately and is not decided. It is Q213 in the Open section of [open-questions.md](../open-questions.md), with three options; nothing in the spec changes for it until she answers.

The page also listed smaller readings that pull request 50 sets out (the bar's layout and notches, the barrier's arc, the projectiles' least sizes, the death mark's size, the ghost's opacity, the selection brackets' size, no anti-aliasing), asking for a note on any row if one should change. Her only note names none of them, so our reading is that they stand as built. Nothing in the spec changes for them.

No definition-of-done item is added or changed: UN14, UI8, UI9, W3 and W4 hold as written. The darkened outside and the hatch are looks within them, and the colours in the tables serve UI9 (one table the renderer reads).

## Open questions

Q213, raised here: the form of the aesthetic constraints files. Q81 and Q83 to Q85, as before. Readings marked above that she may wish to see: the colour outside the arena; the edge line kept on the boundary; the focus ring colour handed to `render` with the Build screen's other theme colours.

Noted for the code (it follows from package 28's thread, in a code pull request): crate `render` paints the outside of the arena in `#14171C`, and reads the light, grid, arena-edge, outside and debug colours from its world colours, where `palette.rs` holds them now, and draws the selection in the focus ring colour that `game` hands in with the Build screen's other theme colours; the test of section 12.12's world colours in `crates/render/tests/tables.rs` grows with them.

## Related

- [open-questions.md](../open-questions.md), Q205 to Q213
- [2026-12-10-mockup-review.md](2026-12-10-mockup-review.md): the approved mockups, which draw the darkened outside, the hatch and the selection in the focus colour
- [2026-12-11-controls-and-packages-23-24-27.md](2026-12-11-controls-and-packages-23-24-27.md): the record before this one, Q153 to Q204

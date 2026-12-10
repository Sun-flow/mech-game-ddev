---
title: treemom's answers on the choices package 11 made where the spec was silent
topic: decision
sources:
  - treemom, answers on the decision page "Package 11: choices the spec left open", 2026-12-10 (read at 11:12 UTC)
  - pull request 42 (package 11, the renderer base), its description: the readings the page was made from
updated: 2026-12-10
status: stable
---

# treemom's answers on the choices package 11 made where the spec was silent

## Summary

Building package 11 (the renderer base in `render`: the look and team tables, the unit shapes, the team patterns, the graphics device and the contrast tests) in pull request 42 left one real question, how bold team patterns are spaced, and four places where the spec said nothing and the code picked an answer. They were put to treemom on one page of five rows, Q100 to Q104 here in the page's order, each with the code's choice as the proposal. She approved rows 2 to 5 as proposed, with no notes. For row 1 she picked neither option and wrote a note instead. Our reading of that note is that nothing changes: the spec's bold spacing, as built, stays. The code of pull request 42 already does all five; the spec's text follows.

## Details

| Question | Row of the page | Her choice | Against the proposal | Her note |
| --- | --- | --- | --- | --- |
| Q100 | 1: how bold team patterns are spaced | neither option: a note of her own | differs in form, not in effect (our reading) | "the bolds look good too, i like them all. the last three look the same in normal and in bold." |
| Q101 | 2: which way the shapes point | "Keep it (as in the mockups)" | as proposed | |
| Q102 | 3: small shape details: trapezoid and arm ends | "Keep it" | as proposed | |
| Q103 | 4: the game asks only for what the OpenGL fallback can do | "Keep it: one feature level everywhere" | as proposed | |
| Q104 | 5: the other readings stand | "They stand" | as proposed | |

Row 1 offered two spacings for the "bold" setting of Team patterns: A, the spec's, as built, where bold doubles the width of the lines only; and B, the mockups', where bold also widens the gaps, the band and the dots, so that the numbers of section 12.6 would change.

What changes:

- **Q100.** Her words: "the bolds look good too, i like them all. the last three look the same in normal and in bold." The rest of this item is our reading of her words, not hers. She likes both spacings and chose neither, so nothing changes: the spec's bold spacing stays as built (option A), and no number of section 12.6 changes. "The last three" are read as half, quarters and rings, the last three patterns of the table: bold only thickens lines, so half and quarters, which have no lines, do not change at all, and the two thin circles of rings change too little to see. Whether bold should also change the half, quarters and rings patterns is **not decided**. The package's thread told her why they look the same and offered to extend bold to those three if she wants; she has not answered that offer. Until she does, section 12.6 only says that bold widens lines alone, which was already its rule.
- **Q101.** Section 12.9: the triangle, the pentagon, the hexagon and the star have a corner at the front, the way the unit faces; the square and the octagon have a side at the front. This is how the mockups drew them.
- **Q102.** Section 12.9: the trapezoid's base has its corners at 120 and 240 degrees from the front and its top is half as wide, all four corners on the circle; each arm of the plus sign and of the three-armed shape ends in a straight edge whose two corners lie on the circle. So no shape reaches outside its unit's circle, a rule the tests check; the mockup's plus reached 1.4% of the radius outside it, and its three arms overlapped at the centre, with the same outline.
- **Q103.** Section 2.3: `render` asks the graphics card only for the features that the OpenGL fallback also has (the WebGL2 level), on Direct3D 12 and Vulkan too, so whatever is drawn later also works on the fallback; thousands of units are drawn by instancing, which that level has. Later drawing code cannot use compute shaders or large storage buffers.
- **Q104.** The other readings listed in pull request 42 are written into the spec, as for Q94 (decision A101). Section 12.6: "r / 2 apart" and "3/4 r apart" are measured from the centre of one line to the next, and stripes and each set of cross-hatch have a line through the centre; the stripes run from the back left to the front right, so from lower left to upper right when the unit faces up the screen; the grid of the dots runs along and across the facing; a swatch's pattern fills its whole square, and a dot at the edge is cut off. Section 2.3: a graphics device that is lost is reported as no device, and an error of the window's surface as a surface error.

No definition-of-done item changes: UN14, UI8, UI9 and W4 ask for nothing these answers alter.

## Open questions

Q81 and Q83 to Q85, as before. Not a question with a number yet: whether bold should also change half, quarters and rings (Q100), offered to treemom and not answered.

## Related

- [open-questions.md](../open-questions.md), Q100 to Q104
- [2026-12-10-package-19-readings.md](2026-12-10-package-19-readings.md), the page before this one
- [2026-12-10-mockup-review.md](2026-12-10-mockup-review.md), Q58 to Q61: the shapes, the rim and the turning patterns

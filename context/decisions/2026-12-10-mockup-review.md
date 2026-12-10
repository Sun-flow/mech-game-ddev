---
title: treemom's review of the mockups: seven screens approved, four changed, seven findings
topic: decision
sources:
  - treemom, answers on the review page "Mockup review", 2026-12-10 01:16 to 08:06 UTC (18 rows)
  - treemom, message in the mockups thread, 2026-12-10 08:12 UTC ("I've reviewed the mockups")
updated: 2026-12-10
status: stable
---

# treemom's review of the mockups: seven screens approved, four changed, seven findings

## Summary

treemom went through the eleven screen images and the seven findings of `context/design/mockups/README.md`. Seven screens stand as drawn (one with a changed control). Four change: the Build screen marks the packs that can still be moved and no longer marks the locked ones; an invalid ghost turns red with no sentence; the result screens no longer say "Verified", which belongs in the logs, and gain a damage chart and post-match statistics. Six findings are decided; the shape of the board in a wide window (Q62) is still open. The spec changes first, then the images are redrawn.

## Details

### The screens

| Row | Screen | Her choice | Her note |
| --- | --- | --- | --- |
| 10.2 | Main menu and the Join panel | approved | "check out the original UI (by actually playing the game) for reference images as well." |
| 10.3 | Lobby | approved | |
| 10.4 | Draft/ban | approved | |
| 10.5 | Build: planning | change (Q65) | "\"locked packs\" don't need a lock indicator on them, just let the outline of the pack and perhaps the ground beneath the units have a green overlay on them, or some other form of highlighting that makes it clear a unit is available for moving, and in the future the \"locked\" units will just have no highlighting during the build phase, they will look lacklustre. Selected pack looks good." |
| 10.5 | Build: placing | change (Q66) | "dont need to show a text-based reason for invalid placement, just turn red during the drag over an invalid space." |
| 10.6 | Battle | approved | |
| 10.7 | Round result | change (Q67, Q68) | "no need to show a \"Verified\" indication, let that exist in logs. show a bar chart of damage bars for the round, stack ranking unit types (and even split up by pack) damage. Also, center this popup." |
| 10.8 | Game over | change (Q67, Q69) | "no need to show things like \"verified\" unless it is debug. that is log info. otherwise, i like the idea of \"post-match stats\". we could include graphs of army value over time, tech investment as a percentage of overall army value, damage of different units over rounds, etc." |
| 10.9 | Settings | approved | |
| 10.10 | Escape menu | approved | |
| 10.11 | Chat | approved, with a change (Q70) | "make mute button an image instead of a switch, with a visual depression and color change to indicate \"muted\"." |

### The findings

| Question | Finding | Her choice | Against the proposal |
| --- | --- | --- | --- |
| Q58 | Two pairs of unit kinds have the same shape | "Change two shapes" | as proposed |
| Q59 | The team marker on top of units | "Do not adopt it" | as proposed |
| Q60 | Patterns break up thin shapes | "Add an outline in the team colour" | as proposed |
| Q61 | Does the pattern turn with the unit? | "The pattern turns with the unit" | differs |
| Q62 | What the default camera shows | "Keep it as specified", with a note that asks for something else | open |
| Q63 | Which way a pack lies | "Across the owner's screen" | as proposed |
| Q64 | The pack panel with nothing selected | "Hide the panel" | differs |

Her notes on the findings:

- On Q61: "make sure that patterns are distinguishable by something other than orientation of the lines alone."
- On Q62: "can we widen the board so it feels more \"screen sized\", or we should go with the left-display method. i think having your units facing upwards is good though." The option she ticked and the note disagree, so the question is open: she was asked on a decision card to choose between a board that is wider than deep with units still facing up, the field on its side, and the layout as specified. Section 12.5 does not change until she answers.

### How the spec applies them, as the spec author's reading

Told to treemom in the thread on 2026-12-10; she can overrule any of it.

- **Q58.** The Ranger is a narrow diamond, as long as the unit's diameter and 11/20 of that wide. The Interceptor is three arms a third of the radius wide, 120 degrees apart, one pointing the way it faces.
- **Q60.** Every shape keeps a rim in its team colour, a tenth of the radius wide and never under one pixel, just inside its edge; the pattern is drawn inside the rim.
- **Q61.** Three of the eight patterns differed only by the direction of their lines (diagonal, horizontal and vertical stripes), and cross-hatch and checks are close once turned. The new set differs by what is drawn, whatever way it is turned: solid, stripes, dots, one band, cross-hatch, half, quarters, rings. (A disc at the centre was tried for the seventh and dropped: it falls inside the hole of the Scout's ring.) The colours do not change.
- **Q63.** Nothing changes in the rules of placement (R8.23). The interface starts a ghost turned so that the pack's width runs across the owner's screen; for the two seats of `duel` that is the rotated state.
- **Q64.** The panel shows only while a pack is selected, and the arena view takes its space otherwise.
- **Q65.** A pack of this round that the player can still move, rotate or sell has an outline in the success colour and a tint of that colour on the ground of its box. A locked pack has neither. So the difference is whether the mark is there, not which colour it has (W4). The selection brackets stay.
- **Q66.** An invalid ghost, and a selection dragged to an invalid spot, is drawn in the warning colour and carries a cross (W4: not the colour alone). No sentence is shown. The reasons a shop item or a tech cannot be bought, and the reason a sale is refused, stay as words: they are not placement.
- **Q67.** The result screens show nothing for a round that is verified. The status and the result code of every round go to the log and to the debug overlay. A round that is not verified or not confirmed still says so on the Result screen, with an icon and a sentence, because the round does not count and the player must know why; and a match that could not be verified still ends with that headline. This keeps B4.1 (the result is confirmable: in the log and the overlay) and HR3 (a mismatch is surfaced on every client). The sync line of the Battle screen, which she approved as drawn, stays.
- **Q68.** The Result panel is centred. In place of "Top packs this round" it shows the damage dealt in the round as bars, one per unit kind and owner, ranked, each bar divided by pack.
- **Q69.** Game over keeps the table of rounds and the best packs and gains three charts: army value by round, tech share by round, and damage by unit kind and round. The "etc." is not read as more charts.
- **Q70.** Mute is an icon button (a speaker). Muted, it looks pressed in, changes colour and carries a slash, and the name is marked "muted" as before.
- **Main menu note.** Looking at the reference game's interface by playing it needs a session on treemom's machine (B2.3, Q13); asked for a time. Nothing from that game is committed.

### What this changes

- **Open questions:** Q58 to Q61 and Q63 to Q70 are in Answered. Q62 is in Open.
- **Definition of done, changed first:** HR3 (how it is checked), UI3 (movable packs marked, invalid ghost by colour and cross), UI6 (the result screens show a mismatch, not the agreement), UI8 (two shapes), UN14 (no marker; a rim; patterns that survive turning). New UI10 (the round's damage chart) and UI11 (post-match statistics).
- **The spec:** sections 3, 6.7, 7.5, 10.1, 10.5, 10.7, 10.8, 10.11, 11, 12.6, 12.9, 13.7, 14 and 15.5, in a commit of its own.
- **The mockups:** Build (both states), Round result, Game over, Chat, the look sheet and every image that shows units are redrawn after the spec change.

## Open questions

Q62, answered later the same day: [the board is wider than deep](2026-12-10-board-shape.md).

## Related

- [The mockups and their findings](../design/mockups/README.md)
- [Definition of done](../definition-of-done.md): HR3, UI3, UI6, UI8, UI10, UI11, UN14
- [`SPECS.md`](../../SPECS.md) sections 10 and 12

---
title: treemom's answers to the second batch of build questions
topic: decision
sources:
  - treemom, answers on the decision page "Build questions, batch 2", 2026-12-10 09:25 to 09:30 UTC
  - treemom, message in the build thread, 2026-12-10 09:30 UTC ("updates are in")
updated: 2026-12-10
status: stable
---

# treemom's answers to the second batch of build questions

## Summary

After Q73 the readings treemom was likely to have a view on were put to her on a second page, seven rows. Four stand as built. Three change: a too-long name or chat line is refused, not cut; the keys of the debug views are free for other actions while debug tools are off, and Enter also opens chat; and a player who is out no longer has units in later battles. The first two change code already on `main` (packages 5 and 6); the third changes package 14.

## Details

| Question | Row | Her choice | Against the proposal | Her note |
| --- | --- | --- | --- | --- |
| Q74 | A name or chat line that is too long | "Refuse it" | differs | |
| Q75 | Keys that can never be given to another action | "Free the debug keys when debug tools are off" | differs | "let chat button be rebound. also, chat should be openable by pressing enter (the same button as sending a message, which also closes active chat input)" |
| Q76 | Camera details the spec left open | "Keep them until I can try the camera" | as proposed | |
| Q77 | A player who is out, in a match of more than two | "Decide it now" | differs | "dead players units should stop spawning in future rounds. they can continue to spectate the match, having full view of other players during build phase, or leave to the end-of game screen for themselves with current progress. leaving early would lead them back to the main menu." |
| Q78 | Rotating or selling several selected packs | "All or none, and one Undo step" | as proposed | |
| Q79 | Effects for a blow that lands on nothing | "Show both" | as proposed | |
| Q80 | All the other readings | "They stand" | as proposed | |

What changes:

- **Q74.** `SPECS.md` R7.3, R7.6, R7.15, section 10.1 and the display-name row of 12.11: a name of more than 24 characters or a chat text of more than 200 arriving from the network is bad input and closes the connection with code 1; a too-long name in the settings file is replaced by the default. Code to change: the decoder of `protocol` and the loading of `settings`, which cut today.
- **Q75.** Section 12.10: an action active only when debug tools are on takes part in key conflicts only while that setting is on. Section 10.11 and decision A17: Enter also opens chat. The chat key was already rebindable, which the text now says. Two readings of mine that she has not seen: Enter opens chat only while no control of the interface has keyboard focus, because Enter otherwise presses the focused control; and when debug tools are switched on while another action holds one of their keys, the other action keeps the key and the debug action's slot is emptied. Code to change: the conflict rule in `settings`.
- **Q76.** Nothing changes. The camera details are looked at again when the game has a window.
- **Q77.** R8.14: a battle is created from the players who are not out. In a duel this never arises. Watching on and the early Game over screen belong to matches of three or more players and are added to the Later list in section 15.2. Reading of mine: a player who is out takes no further part in planning, so the gold they would receive does not matter. Code to change: battle creation in `sim`.
- **Q78.** Section 10.5 says it for move, rotation and sale. Package 22 was built this way.
- **Q79.** R6.6 says it. Packages 17 and 18 were built this way.
- **Q80.** A later pull request writes the remaining readings into the spec.

No definition-of-done item changes.

## Open questions

Q81, raised by package 22.

## Related

- [open-questions.md](../open-questions.md), Q74 to Q81
- [2026-12-10-build-questions-batch-1.md](2026-12-10-build-questions-batch-1.md)

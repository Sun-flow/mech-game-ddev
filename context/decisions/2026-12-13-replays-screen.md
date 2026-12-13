---
title: treemom's answers on the Replays screen
topic: decision
sources:
  - treemom, cleanup proposals page, 2026-12-13: cleanup proposal CL-13 chosen "Add it to the main menu", with a note
  - treemom, answers on an approval page with pictures, 2026-12-13 01:37 to 02:00 UTC: Q310 to Q315, two with her own words
updated: 2026-12-13
status: stable
---

# treemom's answers on the Replays screen

## Summary

The main menu gains a "Replays" button that opens a list of recorded matches, saved ones and recent ones in two groups, from which the player watches a match in the game and goes back to the list after it. A recent match can be saved from the list. A match from another version is listed, faded, and cannot be watched. Match files now keep the players' names, and the list and the replay show them. The look is approved as drawn. `SPECS.md` A133 and section 10.16 hold the rules.

## Her words

On CL-13: "The \"Watch a saved match\" menu button can be a button that says \"replays\" and leads to an interface that allows the user to select and launch replays from their saved replays folder (without leaving game)".

| Question | Proposed | Her choice |
| --- | --- | --- |
| Q310 Which matches the list shows | Saved and recent, in two groups | as proposed |
| Q311 Saving a recent match from the list | Yes, a Save button | as proposed |
| Q312 What each row shows | When, mode, players, rounds, result; players "Player 1" and "Player 2", as the file holds no names | her own answer, below |
| Q313 Where leaving a replay goes | Back to the list | as proposed |
| Q314 Matches from an older version | Listed, faded, Watch disabled | as proposed, with her note below |
| Q315 The main menu button and the screen | Approve | as proposed |

Q312: "replays don't need to be anonymized further than the actual game already is. they should show the names of the players (in 1v1, group modes might be a lot), the date, the mode, etc. If match files don't keep player names, they should, i think that is a safe form of information to collect."

Q314: "later on, we can have some amount of backwards compatibility, but for now versions should match."

## What changes

- `SPECS.md`: A133; 10.1 and 10.2 (the button); new 10.16 (the screen); 10.8 and 10.10 (leaving a replay); 13.3 (each seat's name in the match file, names in a replay); 13.4 and 13.10 (copies sent to us carry no names); 2.2 (`chrono`, for the local time); AC6; AC82.
- Our readings, marked for treemom in the pull request: a duel row names both players, a larger match shows its player count; the mismatch report's copy of the match file and the copy in a feedback file have the names emptied, so AC70 and HR7 hold for what a tester sends us; a replay's view stays slot 0's.
- Definition of done: UI14 added.
- Q310 to Q315 move to [questions-answered.md](../questions-answered.md).
- Later list: replaying a match file from another version (her note on Q314).

## Open questions

None.

## Related

The cleanup proposals note (CL-13), once the cleanup work records it; mockups `design/mockups/10-16-*.png`.

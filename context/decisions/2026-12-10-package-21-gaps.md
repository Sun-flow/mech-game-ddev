---
title: treemom's answers on the gaps package 21 left open
topic: decision
sources:
  - treemom, answers on the decision page "Package 21: open gaps", 2026-12-10 (read at 10:31 UTC)
  - pull request 38 (package 21, a match against the AI, headless), its description: the readings and gaps the page was made from
updated: 2026-12-10
status: stable
---

# treemom's answers on the gaps package 21 left open

## Summary

Building package 21 (a match against the AI, headless, in `session`) left three gaps in the spec, three choices a player could notice, and three housekeeping points. They were put to treemom on one page of nine rows, Q86 to Q94 here in the page's order. Seven rows she approved as proposed, as built in pull request 38. For row 1 and row 3 she wrote her own answer: a player who leaves or is removed is a dead player, like one at 0 LP, and the match goes on; and the two functions of a host's lobby are to be where the spec puts them. Both agree with the code of pull request 38; they change the spec's text, not the code.

## Details

| Question | Row of the page | Her choice | Against the proposal | Her note |
| --- | --- | --- | --- | --- |
| Q86 | 1: three or more players, a round that does not count, with the match still open | her own answer | differs | "any player who leaves/is kicked should count as a player who has reached 0hp. they are just a dead player, from whatever point they were at, and the existing lobby can treat them as such." |
| Q87 | 2: when an online joiner's match counts as started | "Keep it: the match starts with its first phase" | as proposed | |
| Q88 | 3: a file of package 21 that package 23 must also touch | her own answer | differs | "where should these functions live in the end, according to the spec? we should move them there, and either way I dont mind if this package modifies outside of itself in this instance so long as the functions are in the right place." |
| Q89 | 4: leaving from the round result screen against the AI | "Keep it: leaving there is a forfeit, reason \"left\"" | as proposed | |
| Q90 | 5: what a new lobby against the AI starts with | "Keep: walls off, draft/ban off, random builder" | as proposed | |
| Q91 | 6: battle speed and slow frames | "Keep all three" | as proposed | |
| Q92 | 7: the match file when a match ends | "Keep both" | as proposed | |
| Q93 | 8: three pieces with code but no test | "Draw and fault tests now, host lobby with package 23" | as proposed | |
| Q94 | 9: the other readings | "They stand" | as proposed | |

What changes:

- **Q86.** Her words: a player who leaves or is kicked "should count as a player who has reached 0hp", "a dead player, from whatever point they were at". The rest of this item is our reading of her words. "0hp" is read as 0 LP, the match's life points. The spec has no kick; "kicked" is read as a player the rules remove: one who is gone (connection closed, waiting allowance run out, protocol error) or who sent a plan that breaks the rules. Such a player is out, as after a surrender (R8.30, section 7.12 already say so), and the match goes on while two or more teams are left. So, with three or more players: after an invalid plan that leaves the match undecided, the battle is not run and every client goes on to the next build phase by itself (R7.11, and the Reveal row of section 4.1); after a round that is not confirmed, the absent player forfeits and the host sends the next build phase (R7.7, R7.22, the Result row of 4.1). "Game over" after a round that is not confirmed holds in a duel. "The existing lobby can treat them as such" is read as: the match flow already handles a player who is out (Q77), so nothing else is added. The code of pull request 38 already does this. A duel never meets the case.
- **Q87.** Section 7.3 and the `match_started` row of 13.2: a joiner stays in the lobby after `Start`; its match begins, on screen and in the log, when the first `Phase` arrives.
- **Q88.** The answer to her question is our reading of the spec: section 5.1 gives `session` "the lobby and the match state machine", and section 15.6 gives the lobby to package 21's row. So the right place for `open_online_lobby` and `seat_joiner` is where they are, in `match_flow`, and they are package 21's to fill in, not package 23's. Package 21 filled them in and tested them in pull request 38, and the header of `flow.rs` says package 23 calls them and changes nothing in that file. Her leave for a package to edit outside its own files was not needed. Section 15.6, row 21, now names the host's lobby.
- **Q89.** R7.21: Leave on the Result screen, also against the AI, is a forfeit with the reason "left", unless the round already settled the match.
- **Q90.** Sections 4.3 and 10.3: a new lobby against the AI opens with terrain walls off, draft/ban off and the random builder.
- **Q91.** R7.18: `SetSpeed` is accepted only while the battle runs, and the chosen speed is kept for the next round; with no person in the match the speed is 1x. Section 5.4 step 3: beyond 8 owed ticks all the leftover time is dropped. Section 13.5: in a match between two AIs the Result screen ends in the same update.
- **Q92.** Section 13.3: a Result screen that ends in Game over gives one save of the match file, holding the outcome. Section 13.2: `match_file_saved` is written by `game` (package 29), which writes the file.
- **Q93.** Nothing changes in the spec. The tests of a draw with both players at 0 LP and of a replay under fault injection were added to pull request 38; the host lobby's message handlers are tested with package 23.
- **Q94.** The other readings listed in pull request 38 are written into the spec, as for Q80 (decision A100).

No definition-of-done item changes: the first milestone is a duel, where the case of Q86 never arises, and the other rows keep the behaviour the items already ask for.

## Open questions

Q81 and Q83 to Q85, as before.

## Related

- [open-questions.md](../open-questions.md), Q86 to Q94
- [2026-12-10-build-questions-batch-2.md](2026-12-10-build-questions-batch-2.md), Q77 and Q80

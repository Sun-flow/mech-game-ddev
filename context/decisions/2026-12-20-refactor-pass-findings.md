---
title: treemom's answers on what the refactor pass found and did not change
topic: decision
sources:
  - treemom, the page "Refactor pass: what the agents found and did not change", answered by 2026-12-20 10:36 UTC (16 rows)
  - treemom, project thread, 2026-12-20 10:36 UTC: "answers updated."
  - treemom, project thread, 2026-12-20 10:48 UTC: "13 and 15, sounds good"
  - treemom, a card in the project thread, 2026-12-20 11:55 UTC, and her messages of 11:56 UTC ("removing offender is ok") and 12:26 UTC ("remove offending player")
  - the pass's log entry, [2026-12-19-1830-consolidation-refactor.md](../log/2026-12-19-1830-consolidation-refactor.md)
updated: 2026-12-20
status: stable
---

# What the refactor pass found and did not change

## Summary

The consolidation and refactor pass kept behaviour as it was and put to treemom every place where one implementation would have changed what the game does, sixteen in all.
She took thirteen as proposed and changed three: a rule is to be designed for a plan that breaks the rules and for a round that cannot be confirmed with more than two players (Q385), which she then settled as "remove offending player", the round still counting for everyone else (Q398), a zero change on the Result screen reads as a number for life points too (Q387), and the settings table loses its unused step (Q396).
Each answer is built in a small pull request of its own group, with the spec change first where it changes what the game does: the rules (Q382, Q385, Q393), the screens (Q383, Q384, Q386, Q387, Q389), the small fixes (Q390 to Q392, Q394 to Q396), and the pass over the simulation's rule code (Q397) after package 53.

## Her answers

| # | Question | Answer | Her note |
| --- | --- | --- | --- |
| Q382 | A round robin's boards always stop at 90 seconds, whatever longest battle the host chose? | Fix it: a board runs as long as the host chose (A174) | |
| Q383 | A dialog that went away unanswered can open the next time without focus on its safe button? | One focus rule for both kinds of dialog, checked on a screen first | |
| Q384 | The very first frame is drawn before the theme is applied? | Apply the theme first, after checking on a screen whether the difference shows at all | |
| Q385 | With more than two players, a plan that breaks the rules and a round that cannot be confirmed? | Design a rule. **Differs from the proposal (write down what the code does).** | "offending player should lose the round, and take damage as such. I think this case is unlikely, but in the event of DCs or some sort of cheating behavior, i think it's best to just continue play and cause a loss for them." The page's row left out that R7.11 and R7.13 already put that player out of the match; the rule's form is Q398. |
| Q398 | Asked on a card once that was found: is that player out of the match with the round still fought and counted for everyone else, do they stay in and take the loss of a full defeat, or does today's rule stay? | That player is out of the match, and the round is fought and counts for everyone else | She first pressed "Stays in, loses that round", then wrote "removing offender is ok", and asked which she meant: "remove offending player". |
| Q386 | A pressed icon button has two looks? | Both outlines in the text colour | |
| Q387 | A zero change on the Result screen reads "no change" for life points and "+0" for points? | A number for both. **Differs from the proposal (keep both).** | |
| Q388 | A timeout has three wordings? | Keep all three | |
| Q389 | One kind of dialog wraps its buttons and the other never does? | Both wrap | |
| Q390 | Three readers disagree on which file names are a match file? | One rule: the form the game writes, in either letter case | |
| Q391 | A failed settings save leaves a temporary file? | Remove it on failure | |
| Q392 | One closed connection writes two warning lines? | One line with both numbers | |
| Q393 | A replayed free-for-all round still lists life-point losses? | The replay drops them too (A175) | |
| Q394 | The whole number at or below, and at or above, a fixed-point number is worked out by hand in six places? | Add the two operations to the number type and to section 6 | "I'm not sure I fully understand, but this seems like it could and should be a function?" Answered in the thread: yes, two functions of the number type, which the six places call; "sounds good". |
| Q395 | The sandbox has its own copy of the AI's placement search? | The sandbox uses the AI's search, after checking that it places as before on the duel layout | |
| Q396 | The step of a number setting is written in two places? | Remove the unused field. **Differs from the proposal (the table holds the real steps).** | "it seems like unnecessary bloat? im also feeling like the steps being stored as a table seems unnecessary, is there no way to do settings like a continuous integer slider or something?" Answered in the thread: a slider is possible; a mockup is shown to her before anything is built; "sounds good". |
| Q397 | A second pass over the simulation's rule code? | Yes, after the playtest 2 packages merge, with the golden digests as the check | |

## What changes

- Q382 to Q398 move to [questions-answered.md](../questions-answered.md).
- Q382: R16.6 (section 16.3) says that a board is fought under the match's settings; the known problem in the pass's log entry is fixed (A174).
- Q393: one function gives a board's result to the live match and to a replay; in a free-for-all neither lists a life-point loss (A175).
- Q385 and Q398: R7.11 and R7.13 change in a pull request of their own, spec first: with more than two players the round is fought without the player who is put out, and a round counts when the players still there confirm it.
  Until it merges they stand as written.
- Q387: the form of the number for life points ("0" or "-0") is shown to her with the screens' pull request.
- Q388: nothing changes.

## Open questions

none

## Related

- [The pass's log entry](../log/2026-12-19-1830-consolidation-refactor.md), which lists each finding with its place in the code.
- [The cleanup pass's proposals](2026-12-13-cleanup-proposals.md), the same kind of batch a week earlier.

---
title: treemom's answers to the first batch of build questions
topic: decision
sources:
  - treemom, answers on the decision page "Build questions, batch 1", 2026-12-10 08:40 to 08:45 UTC
  - treemom, message in the build thread, 2026-12-10 08:45 UTC ("updated the build questions review form")
updated: 2026-12-10
status: stable
---

# treemom's answers to the first batch of build questions

## Summary

The first build packages raised seven questions, and treemom answered them on a decision page. Six stand as proposed: the 28 crates under five other permissive licences are accepted, the build plan is corrected, the test layout gets camera directions, `gamelog` may read `sim`'s types, the network library may ask the player's router to open a port, and an invite code that is not a valid key gets the invalid-code message. On the seventh she asked to see the readings she is likely to have a view on before they are written into the spec.

## Details

The page numbered its last three rows 58, 59 and 60. Those numbers were taken in the repository by questions from the review of the mockups, so the three are recorded here as Q71, Q72 and Q73.

| Question | Row | Her choice | Against the proposal | Her note |
| --- | --- | --- | --- | --- |
| Q54 | Libraries under licences outside the list of six | "Accept all 28" | as proposed | |
| Q57 | The logging crate may read the simulation's types | "Keep it" | as proposed | |
| Q55 | Two missing arrows in the build plan | "Correct the plan" | as proposed | |
| Q56 | Camera start direction in the 8-seat test layout | "Each seat looks across the middle" | as proposed | |
| Q71 | Asking the player's router to open a port | "Leave it on" | as proposed | "how safe is it to open a port on a player's router? and how feasible?" |
| Q72 | Message for an invite code that is well formed but not a real key | "Show the invalid-code message" | as proposed | |
| Q73 | The smaller readings listed in the merged pull requests | "Show me each one" | differs | "show me the high priority ones, or the ones that i might be likely to have input on." |

What changes:

- **Q54.** `SPECS.md` section 2.4 names the five accepted licences and the use each was accepted for. A crate under another licence, or under one of these in a new use, is listed for her again.
- **Q55.** Section 15.6: package 15 needs 13 and reads section 8.2; package 28 needs 15; package 21 needs 22 (found by package 2: the match flow creates the draft plan that package 22 writes; it is the same kind of correction, made with this one). The wave table follows: wave 4 is 12 and 13; wave 5 is 14, 15, 25 and 27; wave 6 is 16, 17, 20, 22 and 28; wave 7 is 18, 21 and 26; wave 8 is 19, 23 and 29; wave 9 is 24 and 30. The longest chain is unchanged.
- **Q56.** Section 12.5 gives the directions. The data table already holds them.
- **Q57.** Section 5.1 already lists `sim` for `gamelog`; nothing more changes.
- **Q71.** Sections 2.4 and 7.11 list the port request. The answer given to her question: the request goes only to the router of the player's own network, asks it to pass one port to this machine while the game runs, and lapses afterwards; what then reaches the game from outside is the same encrypted, key-checked connection traffic a direct connection carries anyway. It works only where the router has such a feature switched on, which many home routers do and some do not; where it does not answer, the connection is made as before, directly where possible and through the relay otherwise.
- **Q72.** The connect error of the `Transport` interface gains a case for an invalid invite, in a pull request of its own that changes the interface and its one use.
- **Q73.** A second decision page lists the readings she is likely to have a view on. The others stand and are written into the spec with the answers to that page.

No definition-of-done item changes.

## Open questions

none

## Related

- [open-questions.md](../open-questions.md), Q54 to Q57 and Q71 to Q73
- [setup.md](../setup.md), "Code conventions for parallel work"

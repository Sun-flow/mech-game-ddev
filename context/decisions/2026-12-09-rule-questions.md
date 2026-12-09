---
title: treemom's answers to the rule questions raised while writing the spec
topic: decision
sources:
  - treemom, answers to Q28 to Q41 written on a private decision page ("Rule questions"), read 2026-12-09 10:34 UTC
  - treemom, option picked on a decision card for Q28, 2026-12-09 10:24 UTC
  - treemom, message "answered !", 2026-12-09 10:33 UTC
updated: 2026-12-09
status: stable
---

# treemom's answers to the rule questions raised while writing the spec

## Summary

Writing `SPECS.md` turned up fourteen questions that the recorded decisions did not settle: five places where the baseline code and its own tech descriptions disagree, five match rules the old game leaves open, the proposed menu flow and unit shapes, a batch of starting values, and build signing. treemom answered all of them on 2026-12-09. Nine answers are the proposed option as it stood. Three are a different option (Q34, Q35, Q38), one is her own wording (Q33) and one is the proposal with two values changed (Q41). No question is open, so the spec can be written from recorded decisions only (S2).

Three answers needed turning into an exact rule. Those readings are marked "Reading" below and are the spec author's, not her words: they were shown to her in the work thread on 2026-12-09 and stand until she corrects them.

## Details

Each row gives the option she picked, with its text as shown on the page. Quotation marks hold her own typing.

| # | Topic | Her answer |
| --- | --- | --- |
| Q28 | Signing Windows builds | As proposed: unsigned for now. Signing is decided before a build goes to playtesters beyond her own machines. Picked on the page and on the card. |
| Q29 | Death Throes | It hurts the Berserker's enemies. |
| Q30 | Expendable | Any Chaff death counts. |
| Q31 | Shell splash on the unit that was hit | Once. |
| Q32 | Pierce and Evasion | Once per shot and unit. |
| Q33 | Entrench and standing still | Her own answer: "want this to feel forgiving without allowing constant motion , ie , stacks aren't lost from micro movements but only large movements" |
| Q34 | Wall layout | The host picks: off, random, or one of the five layouts. (The proposal was a random layout per match.) |
| Q35 | Both players at 0 life points in the same round | Always a draw. (The proposal was that the player with more life points left wins.) |
| Q36 | The AI opponent's rules | Same rules as a player. |
| Q37 | A plan that breaks the rules | That player forfeits the match. |
| Q38 | Battle speed buttons | Online too, when all players agree. (The proposal was offline only.) |
| Q39 | Menu flow | Streamlined. |
| Q40 | Unit shapes | As proposed: Shield a trapezoid, Interceptor an X, Skirmisher a chevron; Scout a ring; Chaff a small dot; the other eight unchanged. |
| Q41 | Starting values | As proposed, with her note: "4 second post round result. 60 second timeout window, accumulating throughout game." |

### Readings

- **Q33, reading.** Every unit remembers the spot where it settled. It builds and keeps Entrench stacks while it stays within 10 of that spot (the distance is data, to be tuned), so being pushed by neighbours or shuffling costs nothing. Moving further away drops the stacks to zero and makes the new position the settled spot. A unit that keeps walking never holds a stack.
- **Q38, reading.** Each player has a speed choice of 1x, 2x or 4x. The battle runs at the lowest speed chosen by the players in the match, so it runs faster only when every player has asked for it, and any player can bring it back to 1x at once. There is no request-and-accept dialog. Against the AI only the person's choice counts. Speed changes pacing and nothing in the simulation.
- **Q41, reading.** The round result screen lasts 4 seconds (the proposal was 10). The fixed 15-second connection timeout of the proposal is replaced by a waiting allowance: each player has 60 seconds for the whole match, which runs down only while the match is waiting on that player (their connection is silent, or their plan or last digest is overdue) and never refills. A player whose allowance reaches zero forfeits. The other values of the proposal are unchanged: ban timer 30 s; the "Keep these display settings?" prompt reverts after 10 s; display names up to 24 characters; chat lines stay on screen 8 s with the last 50 kept; camera easing 100 ms, a quarter per wheel notch, closest zoom 5x, rotation 90 degrees per second; budgets on the reference machine of 8 ms average and 16 ms worst per simulation tick at 2,000 units, 16.7 ms per frame at 1080p, 500 MB of memory, and under 1 KiB per second per player during a battle.

### What this changes

- **Open questions:** Q28 to Q41 are in Answered; nothing is open.
- **Definition of done, changed first:**
  - UN7: both players at 0 life points in the same round is a draw (Q35).
  - UN11: the host picks no walls, random, or a named layout; one layout per match; no pack on a wall (Q34).
  - UN12: the AI plays by a player's rules (Q36).
  - NE4: the 60-second waiting allowance (Q41).
  - UI1: the approved streamlined flow (Q39).
  - UI8: no two kinds share a shape (Q40).
  - New UN17: the five battle rulings (Q29 to Q33).
  - New UN18: every client checks every revealed plan; a plan that breaks the rules forfeits (Q37).
  - New UN19: battle speed at the lowest speed chosen, online and offline (Q38).
- **Checklists:** `deliverables/prototype.md` and `deliverables/final-review.md` name the three new items; the last "before writing" box in `deliverables/specs.md` is ticked.
- **Domain:** rule 13 in `domain.md` gains the draw case.
- **Wireframes:** the Play online screen is replaced by the streamlined flow; the note at the top of `design/wireframes/README.md` and of `play-online.md` says so. The wireframe files are not redrawn: `SPECS.md` section 10 carries the screens as decided.
- **Build and packaging:** the design note records Q28 as answered. Nothing in the build depends on signing.
- **Balance, to watch in play:** Q31 makes Artillery weaker against single large targets than at the baseline, Q32 makes Evasion and Pierce stronger than they were in practice, and Q36 makes the AI weaker in late rounds. All three follow the written tech descriptions; none changes a number in the data tables.

## Open questions

None.

## Related

- [open-questions.md](../open-questions.md)
- [definition-of-done.md](../definition-of-done.md)
- [2026-12-09-design-choices-and-answers.md](2026-12-09-design-choices-and-answers.md): the earlier batch (Q1 to Q27, D1 to D28)
- [design/wireframes/README.md](../design/wireframes/README.md)
- [domain.md](../domain.md)

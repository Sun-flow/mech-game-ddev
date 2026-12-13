---
title: treemom's answers to five follow-ups of the larger battles (Q316 to Q320)
topic: decision
sources:
  - treemom, page "Larger battles: five follow-ups" in the project thread, 2026-12-13 06:53 to 06:59 UTC
updated: 2026-12-13
status: stable
---

# Larger battles: five follow-ups

## Summary

After packages 37 to 44 merged, five points left open by their log entries went to treemom on one page.
She took the proposal on four.
On the fifth, Q317, she wrote "not sure what is being asked here"; asked again on a decision card in plainer words, she picked "Yes, count them" (07:19 UTC).
The answers are decision A135 in `SPECS-decisions.md`.

## Details

- **Q316, a player who surrenders after locking in.** Found by the second reading of A134: a player's client could still send its `Reveal` after its surrender, and a client that resolved the round on its own `Reveal` before that one arrived disagreed with a client that held it, so the rounds' seeds differed.
  Proposed: ignore plans from players who are out.
  treemom picked it, with a note: "if a player sent a board, then surrendered later, the board should still arrive to everyone, and then the surrender. right? the round can still play out, but the player will no longer be a player in the game."
  That is the rule as written in R7.9: a `Commit` or `Reveal` that arrives after its sender is out is ignored, and an out player's client sends neither; a plan revealed before the surrender stays.
  Every client hears the host's messages in one order, so all agree.
- **Q317, budgets 11 to 13 and `mech-bench`'s exit code.** The card asked "Should the 4- and 8-player speed limits count as failures in our speed test?"; she picked "Yes, count them". Budgets 11 to 13 now fail the run when over, as the first milestone's do; budget 3 (`ffa-5000` on `test-8`) stays reported only, as the card named the new modes' limits.
- **Q318, the free-for-all timeout headline.** As the approved mockup (16-07): "Time ran out", with "Survivors give points to their owner" under it, in place of "Time ran out: draw".
  Duels and round-robin boards keep "Time ran out: draw".
  The Game over rounds table is not changed by this answer.
- **Q319, `out_at_end`.** Kept as A134 built it.
- **Q320, the battle field seen blank in round 1.** Look into it now; what was found is in the branch's log entry.

## Open questions

none

## Related

- [Match file pairs and outs (A134)](2026-12-13-match-file-pairs-and-outs.md)
- [Package 43 log entry](../log/2026-12-13-0400-package-43-larger-battle-screens.md)
- [Larger battles decisions](2026-12-12-larger-battles.md)

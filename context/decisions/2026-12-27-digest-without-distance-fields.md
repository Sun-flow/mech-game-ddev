---
title: The state digest leaves out the distance fields
topic: decision
sources:
  - treemom, project thread, decision card, 2026-12-27 05:24 UTC
updated: 2026-12-27
status: stable
---

# The state digest leaves out the distance fields

## Summary

treemom asked for a search for work that is done and not used.
The largest case after the distance fields themselves was the state digest: it wrote and hashed every cell of every team's field, every 30 ticks.
On a card she chose to leave the cells out of the digest, in 0.7.0 (A264).
No battle plays differently; every digest, result code and golden digest changes once.

## Details

The card asked "Leave the path-finding maps out of the battle's result check?" and she chose "Leave them out, in 0.7.0".

What was measured, on a 6-round duel of two Hard AI players with the fields filled only when a unit reads them: the digest was 68% of the match's instructions, the tick 30%.
With the cells in the digest every field must be filled every 30 ticks, read or not.

What the digest still holds: everything else of section 6.5.
A field is worked out from the walls and from where the enemies of its team stood at its last rebuild (R8.2), at most 5 ticks ago, and those positions were in the state then.
Two clients whose fields differ therefore differ in a unit's position as soon as a unit follows the field, and the next digest shows it.
What is lost: a difference in a field that no unit ever reads is not seen, and it changes no result.

What changes: HR9 in [definition-of-done.md](../definition-of-done.md); `SPECS.md` 6.5 and R6.26; `crates/sim/src/state/digest.rs`.
The match file and the mismatch report keep their layout: their digests are those of R6.27, with other values.

## Open questions

None.

## Related

[2026-12-15-golden-digests-derived.md](2026-12-15-golden-digests-derived.md); `SPECS.md` 6.5, 6.7 and 13.8.

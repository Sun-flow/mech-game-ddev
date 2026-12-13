---
title: treemom's choice to record each round's pairs and who was out in the match file
topic: decision
sources:
  - treemom, decision card in the project thread, 2026-12-13 04:23 UTC: the option picked on the question package 44 left open
updated: 2026-12-13
status: stable
---

# The match file records each round's pairs and who was out

## Summary

Asked "Record each round's pairings and who was out in the match file?", treemom picked "Yes, add it now". The match file gains a round's pairs and each attempt's out players, so that a replay in the game and `mech-harness run` and `verify` match the live match even when a player leaves mid-round. The limit that `SPECS.md` 16.9 named for such a match is gone. It is decision A134 in `SPECS.md` section 3.

## Details

- The option she picked read: "Yes, add it now — a small match-file and spec change so replays and harness verify always match the live match, even when a player leaves mid-round."
- The question came from the open points of packages 41 and 44: a replay worked the pairs out again and could not know when a player went out, so a round robin's later rounds, or a round fought again in either larger mode, could differ.
- What changes in `SPECS.md`: 16.9 (the fields, what the decoder refuses, how a replay uses them, the `pairs` lines of `run`, the re-run of a mismatch report), 13.3 and 13.4 (pointers), A134 in section 3. `context/deliverables/final-review.md` section G loses its caveat.
- The fields: each round's `pairs` as the `pairings` event has them, empty outside a round robin; each attempt's `out`, the players who were out when its battle or boards were created, in every mode.
- Our reading, marked for her in A134: the file also gains `out_at_end`, the players who were out when the match ended. Without it a player who surrenders during the last battle of a round robin that then ends on life points is still in for the replay, and `verify` would report a decision the match did not make.
- The answer came on a decision card with no question number, so nothing moves in `questions-answered.md`.
- Compatibility: the match file's layout changes (`match-file`). Files of 0.3.0 and earlier are already refused by their protocol version, 1.

## Open questions

none

## Related

- [Package 41 log entry](../log/2026-12-13-0330-package-41-round-robin.md)
- [Package 44 log entry](../log/2026-12-13-0415-package-44-harness-bench-golden.md)
- [Larger battles decisions](2026-12-12-larger-battles.md)

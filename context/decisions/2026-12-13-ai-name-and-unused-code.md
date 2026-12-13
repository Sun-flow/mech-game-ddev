---
title: treemom asks for the duel AI's name and the removal of unused code
topic: decision
sources:
  - treemom, project thread, 2026-12-13 10:32 UTC
updated: 2026-12-13
status: stable
---

# treemom asks for the duel AI's name and the removal of unused code

## Summary

The AI of a duel against the AI gets a made-up name from the list of section 16.4, as the AIs of larger matches already do.
The lobby, the match screens, the match file and the Replays screen then name it, where they showed "AI opponent" or "Player 2".
Code, strings and dependencies that nothing uses are removed, starting with the `bytemuck` pin that `status.md` listed as a known problem.
`SPECS.md` A136 holds the rule.

## Details

Her words: "lets do names, and remove any unused or deprecated code".

- "Names" is the follow-up the Replays screen work offered: a duel's AI seat had an empty name, so the replay list and the replay showed "Player 2" ([replays decision](2026-12-13-replays-screen.md)).
- What changes: `SPECS.md` 4.3, 10.3 and 16.4 name the duel's AI; the lobby's "AI opponent" text, which only a nameless AI seat used, goes.
- Our reading, in A136: the AIs of a match against the AI with no network skip a name the player holds, as an online host's added AI does.
- Unused code: `bytemuck` leaves `SPECS.md` 2.2 and 5.1 and the root manifest; what else the pass removed is listed in its log entry.
  Anything players could notice, or whose use was unclear, is asked first.

## Open questions

none

## Related

- [questions-answered.md](../questions-answered.md) is unchanged: this was a request, not an answer to a numbered question.

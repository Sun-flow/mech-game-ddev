---
title: treemom's answer on the verification words of Game over
topic: decision
sources:
  - treemom, message in the project chat, 2026-12-11 04:00 UTC, answering the question put to her with pull request 61
  - context/decisions/2026-12-11-controls-and-packages-23-24-27.md: her note on verification (Q203) and the wording of Game over she had approved as built (Q200)
updated: 2026-12-11
status: stable
---

# treemom's answer on the verification words of Game over

## Summary

Game over no longer says "not verified", "not confirmed" or "results could not be verified" to players. Those words show only with the debug tools on. Without them the screen says in plain words that the match could not be completed and which rounds did not count. This settles the one place Q203 had left as it was.

## Details

- On the page of package 27 treemom approved Game over's wording as built (Q200) and also wrote that players need no indication of verification (Q203). The two met in two texts of Game over: the headline "Match ended: results could not be verified" and the line "Did not count: rounds 2 (not verified), 4 (not confirmed)". Pull request 61 left them and asked her.
- Asked whether these should stay, treemom answered: "they can go, when not in debug menu". Recorded as Q214.
- Our reading, not her words: "debug menu" means the debug tools being on, the same condition as in Q203. With the debug tools off the headline reads "Match ended: it could not be completed", the line reads "Did not count: rounds 2, 4", and a round that did not count reads "Did not count" in the table of rounds, with the warning sign as before. With the debug tools on, the earlier texts show. The match file and the log are unchanged.

## Open questions

none.

## Related

- [2026-12-11-controls-and-packages-23-24-27.md](2026-12-11-controls-and-packages-23-24-27.md)
- `SPECS.md` section 10.8

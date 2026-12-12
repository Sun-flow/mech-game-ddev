---
title: treemom's answers on the larger battles
topic: decision
sources:
  - treemom, context message B0.8, project thread, 2026-12-12 11:14 UTC: a spec for a 4-player free-for-all and an 8-player round robin
  - treemom, answers on an approval page with pictures, 2026-12-12 12:10 to 12:16 UTC: Q242 to Q251, two with her own words
  - treemom, project thread, 2026-12-12 13:17 UTC: points in the free-for-all only, a tie is a draw
updated: 2026-12-12
status: stable
---

# treemom's answers on the larger battles

## Summary

treemom opened the second milestone, larger battles, and settled the ten questions of its spec (`SPECS.md` section 16, A129). Six she took as proposed. She chose random pairings with no recent repeats over a fixed round robin, a fight against a copy over a bye, and, in her own words, points in place of life points for the free-for-all, with placings that follow from the points.

## Her choices

| Question | Proposed | Her choice |
| --- | --- | --- |
| Q242 What "one board at a time" means | Four boards fought at the same time | as proposed |
| Q243 How opponents are paired | A fixed round robin | "Random, no recent repeats": a seeded random pairing that avoids the last three opponents |
| Q244 A player without an opponent | A bye | "Fight a copy": a copy of another player's army; only the real player can lose LP |
| Q245 The four-player arena | Zones in the middle of each edge | as proposed |
| Q246 LP lost by the losers of a free-for-all round | As in the duel | her own answer, below |
| Q247 Starting LP, gold, packs per round | Same as the duel | as proposed |
| Q248 Draft/ban with more players | A vote, at most 4 banned | as proposed |
| Q249 AI players online | Any empty seat | as proposed |
| Q250 Placings at Game over | Shared place on a tie | no option picked; her note, below |
| Q251 Which mode first | Both side by side | as proposed |

## Her notes, word for word

- On Q246: "surviving units give points to their owner, totaling at 3000. the first player to reach 3000 wins the game."
- On Q250: "by using aggregating points, the leaderboard is just whatever totals players ended up at"

## What it changes

- `SPECS.md` section 16: R16.3 (points in the free-for-all), R16.4 (random pairing), R16.5 (fighting a copy), R16.11 (placings), the screens, events and acceptance criteria that follow; A129 in section 3.
- Q242 to Q251 move to [questions-answered.md](../questions-answered.md).
- Asked on a card in the project thread, she confirmed (13:17 UTC): "round robin can still afford normal hp loss per player, and tie is okay". Points apply to the free-for-all only, the round robin keeps LP, and equal most points at 3,000 is a draw.
- Readings, marked for her in A129: the most points wins once anyone has 3,000; the pairing and copy procedures.
- No definition-of-done item changes: TC4 covers both modes.

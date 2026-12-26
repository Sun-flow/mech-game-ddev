---
title: Corrosive Darts by chance, and an AI that is efficient with cards (A249, A247)
topic: decision
sources:
  - treemom in the project thread, 2026-12-23 09:11 UTC
updated: 2026-12-23
status: stable
---

# Corrosive Darts by chance, and an AI that is efficient with cards

## Summary

After reading package 72's results treemom changed two things at once instead of waiting for the next build: Corrosive Darts and the way Medium and Hard choose a card.
The other proposals still waited then (answered 2026-12-25: [the answered rows](../questions-answered/2026-12-25-1115-card-balance-pass.md)) ([note](2026-12-23-card-balance-next-build.md)).

## Her words

"make corrosive dart cost 200, change its tier to match, and change it from being guaranteed to being a percent chance. change the AI ruling, too, make it smarter at being efficient with cards."

## What it changes

- **A249, Corrosive Darts (P72.7).** Cost 200 and first round 5, the round of every card of 200 gold (R20.12); a hit takes 2 armour by chance.
  She left the chance to us: 20%, from the table below, as the target of a card of 200 gold is a worth of 500 two rounds after it is first offered.
- **A247, the AI (P72.20).** Medium and Hard take the card with the most worth for its cost and skip when none beats the skip's 50 gold (R20.31, section 12.18).
  A level or experience from a card goes to the dearest pack (R20.32), and they score a kind higher for each card they hold that strengthens it (R19.17).
  In 120 duels each against the rule before, the new Hard won 88% and the new Medium 81%; Hard won 94% of 80 against a Hard that always skips.

| Chance | Worth in round 5 | Worth in round 7 |
| --- | --- | --- |
| every hit | 607 ± 61 | 952 ± 160 |
| 50% | 522 ± 55 | 818 ± 144 |
| 25% | 389 ± 47 | 605 ± 111 |
| **20%** | 341 ± 42 | 505 ± 95 |
| 10% | 181 ± 31 | 310 ± 61 |

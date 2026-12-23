---
title: Selling dropped packs
topic: decision
sources:
  - treemom, project chat, 2026-12-22 17:13 UTC, on the proposed default of P65.6
updated: 2026-12-22
status: stable
---

# Selling dropped packs

## Summary

treemom rejected the default of P65.6, by which the drops kept were always those of the highest levels.
Every dropped pack is a pack of its own: the one clicked is the one sold, for its normal value plus the value of its levels.

## Her words

"this idea sucks, each unit is independent and I should sell the one i want by clicking on it. the game doesn't need to record "how many scout drops are left", and doesn't consider them one unit. idk where that idea came from. if a level 2 unit come from a drop, it should sell for normal value + level value."

## What it changes

- A231. `SPECS.md` R20.8: an entry of a plan's `drops` gains its `level`, one byte, so each drop is told apart. Budget 9's plan grows by 3 bytes, to at most 643 of 700.
- R20.9 and R20.14: a drop's `paid` is its kind's cost of section 12.2 times its level, where it was the cost alone. It follows that Recon Drop's Scouts sell for 200, Marksman Drop's Sniper for 200, Veteran Drop's pack for 400 and Elite Drop's for 600.
- AC122 says the same.
- P65.6 is answered in [questions-answered/](../questions-answered/README.md).
- Reading, marked for her: "level value" is the normal cost of the levels (R17.10), whatever the player's cards. A level that a card grants to a pack the player already has (Veteran, Battlefield Promotion) still adds nothing to what it sells for (A205), as she spoke of drops only.

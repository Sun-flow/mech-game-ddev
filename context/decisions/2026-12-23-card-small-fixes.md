---
title: Small fixes to the reinforcement cards go into 0.7.0
topic: decision
sources:
  - treemom, project thread, 2026-12-23
updated: 2026-12-23
status: stable
---

# Small fixes to the reinforcement cards go into 0.7.0

## Summary

A review of all the card work, which treemom asked for on 2026-12-23, listed small defects to fix before the cards first ship and balance points for later.
treemom answered: "put the small card fixes into 0.7.0, and we can revisit the balance in the next build".

## Details

The small fixes the review listed, which her answer covers:

- Consolation Fund was offered in a free-for-all, where it never gives gold: it is left out of that pool.
- The first tech of a plan used up every unused Field Research, and the least price of 100 wasted part of them: each tech now uses up one card.
- Heavy Drop's free tech had no limit on its price while Prototype's had one of 400: Heavy Drop's has the same.
- Card texts that misled: the grounds of Toxic Canisters, Incendiary Shells and Toxic Pulse act on the holder's units too; Elite "costs 50% more"; Last Stand reads maximum HP; Scorch Flak and Flame Lance name the burn's size; Heavy Drop names its tech's limit.
- A sentence of `SPECS.md` section 21 that said the mark and armour loss were not built.

Not covered, and waiting for the next build: every card number, Investment's payout among them, the AI's choice of card and new cards.

## Decision

A243, specified in `SPECS.md` sections 8.9 (R20.3, R20.14, R20.16) and 12.17.

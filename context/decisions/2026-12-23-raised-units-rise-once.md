---
title: A unit raised by Necromancy rises only once (A232)
topic: decision
sources:
  - treemom, project thread, 2026-12-23 07:01 UTC, an option picked on a decision card
updated: 2026-12-23
status: stable
---

# A raised unit rises only once

## Summary

A copy made by Necromancy gives no soul essence when it dies and is not copied again.

## Details

R21.16 counted every death, a copy's too.
The second reading of package 77 showed that with nine or more Summoners a side the copies can outnumber the dead, and a measurement with 8 cheap packs and N Summoners a side, each player owning Necromancy alone, gave (cloud machine, `sim` as the tests build it):

| Summoners a side | Every death counts | A raised unit rises only once |
| --- | --- | --- |
| 9 | 186 copies, over at tick 706 | 93 copies, over at tick 549 |
| 20 | 25,148 copies, runs to the limit of 2,700 ticks | 229 copies, over at tick 898 |
| 30 | 42,199 copies by tick 1,376, up to 64 ms a tick against the 33 ms a tick has | 478 copies, over at tick 1,222 |

The card asked "Choose whether units raised by Necromancy can be copied again", with the options "A raised unit rises only once" (recommended) and "Keep it: every death counts".
treemom picked "A raised unit rises only once".

## Decision

- R21.16: the death of a copy, whoever's it is, and its fall under Undying give no essence and leave no copy (A232).
- Acidic Retort, Healing Spawns and Soul Link still act for every copy (A228), and a summoned Thrall's death still counts.
- P77.7 is answered.
  The limit of one copy a tick for each Summoner, which the branch had proposed so that one step 8 ends, is withdrawn: the copies of one step now come to an end by themselves.

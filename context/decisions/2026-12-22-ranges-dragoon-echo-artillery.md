---
title: treemom sets the ranges of the Dragoon, the Echo and the Artillery (A214)
topic: decision
sources:
  - treemom's messages in the project thread, 2026-12-22 06:52 and 06:57 UTC
  - "`mech-harness balance` reports, kept with the project's files as `balance/ranges-2026-12-22/`"
updated: 2026-12-22
status: stable
---

# The ranges of the Dragoon, the Echo and the Artillery

## Summary

treemom asked to see every kind's range from lowest to highest, then changed three of them: the Dragoon's 150 to 120, the Echo's 280 to 200 and the Artillery's 450 to 400.
Recorded as A214.
No other number changes with them.

## Details

Her words: "i want to normalize ranges a bit. show me a table with all the units and ranges, by lowest to highest."
After the table: "bring dragoons to 120, echo to 200, artillery to 400".

The table she read listed the fifteen kinds by range: Chaff 30, Berserker 60, Sentinel 80, Bruiser, Shield and Scout 100, Dragoon 150, Skirmisher and Striker 160, Seeder 220, Interceptor 250, Echo 280, Ranger 300, Artillery 450 with a minimum of 150, Sniper 500 with a minimum of 150.
With it she was told that the Dragoon, the Skirmisher and the Striker stood within 10 of each other, and that 150 lay between the Ranger and the Artillery.

What the three numbers measured afterwards, with `mech-harness balance` (`mixes` with 1,000 seeds at 2,000 gold and 500 at 4,000, the counter suite with 20 seeds); before is package 55's final run, on the same code but for the three numbers:

| Measure | Before | After |
| --- | --- | --- |
| Dragoon, worth per 100 gold at 2,000; at 4,000 | 1.7; 1.4 | 1.8; 1.3 |
| Echo, the same | -1.4; -1.3 | -1.8; -1.1 |
| Artillery, the same | -0.8; -0.1 | -0.8; 0.0 |
| Counter bands met | 20 of 21 | 19 of 21 |
| `dragoon-v-ranger`, Dragoons win; lose | 70%; 85% | 56%; 90% (band: 65% or more) |
| `mixed-even`, first side wins | 65% | 62% |
| `striker-v-echo`, Strikers win; lose | 94%; 78% | 100%; 73% |
| `berserker-v-artillery`, Berserkers win; lose | 78%; 64% | 81%; 60% |
| `interceptor-v-artillery`, Interceptors win; lose | 99%; 36% | 99%; 39% |

The Echo's other four checks and the Artillery's two against swarms pass as before.
The one new miss is `dragoon-v-ranger` (Q453); `melee-v-shield` misses as before.
A Dragoon range of 130 measures 61% there and 140 measures 63%, and each puts `mixed-even` over its band, at 68% and 66%.

The Echo's other four checks and the Artillery's two against swarms pass as before.
The one new miss is `dragoon-v-ranger` (Q453); `melee-v-shield` misses as before.
A Dragoon range of 130 measures 61% there and 140 measures 63%, and each puts `mixed-even` over its band, at 68% and 66%.
She has not seen these numbers; they go to her with the pull request.

## Decision

- **A214.** In section 12.1 of `SPECS.md` the Dragoon's range is 120, the Echo's 200 and the Artillery's 400.
  The Artillery's minimum range stays 150, and the Range tech still adds 40 to the kinds that can buy it.
- She gave numbers only: which line of an army the Echo stands in for the balance suites, and whether the AI still counts it as long-range (section 12.15), are not decided here and stay as they were.

## Open questions

Q453 and Q454.

## Related

- [The balance entry](../balance/2026-12-22-ranges-dragoon-echo-artillery.md), with what the change measured.
- [Package 55's note](2026-12-22-package-55-echo-and-chaff-bay.md): the Echo's other numbers, chosen while its range was 280.

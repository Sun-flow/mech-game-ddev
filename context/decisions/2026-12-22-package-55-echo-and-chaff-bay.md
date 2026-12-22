---
title: treemom's answers on package 55, the Echo's numbers and Chaff Bay (A211, A212)
topic: decision
sources:
  - treemom's answers on the decision page "Package 55: the Echo's numbers and Chaff Bay", 2026-12-22 05:23 to 05:32 UTC
  - "`mech-harness balance` reports of package 55, kept with the project's files as `balance/playtest-3-package-55-2026-12-22/`"
updated: 2026-12-22
status: stable
---

# Package 55: the Echo's numbers and Chaff Bay

## Summary

Package 55 built the Echo as one unit and Chaff Bay from treemom's answers on playtest 3, and measured both.
The Echo still measured below the band, so four choices went to her on a decision page.
She changed the Echo's numbers to the stronger set and kept Chaff Bay as built.
Recorded as A211 and A212.

## Details

Her answers, each an option she picked on the page; she wrote no notes:

| # | Choice | Her answer |
| --- | --- | --- |
| `P55.8` | Which numbers does the one Echo get? | "1,800 HP, 280 damage, radius 25" (the proposal) |
| `P55.9` | How many Chaff does a level 1 Sentinel leave? | "Keep 5" (the proposal) |
| `P55.2` | Does a Sentinel killed by Death Throes still leave its Chaff? | "Every death" (as built) |
| `P55.6` | Is the tech's name and text right? | "Keep Chaff Bay" (as built) |

What she saw with the choices, measured with `mech-harness balance`, `mixes` with 1,000 seeds at 2,000 gold and 500 at 4,000, and the counter suite with 20 seeds:

| Echo set | Worth per 100 gold at 2,000 | At 4,000 | In the band of -2.0 to 2.0 |
| --- | --- | --- | --- |
| `main`: two of 700 HP, 160 damage, 0.6 a second, radius 15 | -4.1 | -2.5 | no |
| Built: one of 1,600 HP, 240 damage, 1.0 a second, radius 20 | -3.0 | -2.1 | no |
| Chosen: one of 1,800 HP, 280 damage, 1.0 a second, radius 25 | -1.4 | -1.3 | yes |

With the chosen set the counter suite holds 20 of 21 bands, `melee-v-shield` missing as before, and the Echo's five checks pass:

| Check | First side wins | First side loses |
| --- | --- | --- |
| `echo-v-chaff` | 100% | 7% |
| `echo-v-skirmisher` | 100% | 13% |
| `striker-v-echo` | 94% | 78% |
| `dragoon-v-echo` | 100% | 39% |
| `berserker-v-echo` | 100% | 42% |

Chaff Bay in the `techs` suite adds 6 points of margin for its 200 gold, where 200 gold of Sentinels adds 32; a count of 8 adds 10 points and 10 adds 12.
She kept 5 knowing this.

## Decision

- **A211, the Echo's numbers.** 1,800 HP, 280 damage and splash radius 25, replacing the 1,600, 240 and 20 of A193.
  Attacks per second stay 1.0 and the range 280; the pack of one unit, its value and everything else stay as built.
- **A212, Chaff Bay.** The count stays 5 for a Sentinel at its base maximum HP.
  Every death leaves the Chaff: an attack, poison, a burn, burning ground and Death Throes.
  The name stays "Chaff Bay", with its letters and effect text as built.

What changes:

- The four rows move from the package's file of open questions to [questions-answered/](../questions-answered/README.md).
- A211 and A212 are added in `SPECS-decisions/`.
- `SPECS.md`: the Echo's row of section 12.1 and what follows from it (12.13, the breakpoint tables of 17.1, the record in 18.2); the places that called the Death Throes reading, the name and the count ours to confirm now cite her answer.
- The data table and the tests that pin the Echo's numbers follow, and the AI's counter table is run again (section 12.16).
- The balance entry and the patch notes of package 55, not yet merged, carry the final numbers.
- This adds to the [playtest 3 note](2026-12-21-playtest-3.md): its Q426 answer is replaced by A211, and its readings "Crawlers" and the text "Chaff Bay" are confirmed in part by A212.

## Open questions

The package's other five readings were not on the page and stay open with their defaults: the first, third, fourth, fifth and seventh rows of [open-questions/P55.md](../open-questions/P55.md).

## Related

- [The playtest 3 note](2026-12-21-playtest-3.md)
- [The balance entry](../balance/2026-12-22-echo-one-unit-and-chaff-bay.md)
- [The log entry of package 55](../log/2026-12-22-0500-package-55-echo-and-chaff-bay.md)

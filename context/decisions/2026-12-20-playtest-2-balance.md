---
title: treemom's answers on the numbers and checks that miss their target (Q399 to Q410)
topic: decision
sources:
  - treemom, page "Playtest 2 balance: the numbers that miss their target" in the project thread, read 2026-12-20 20:02 UTC
  - package 52's balance measurement of 2026-12-20 (its tables are in pull request 161 and in the log entry of package 52)
updated: 2026-12-20
status: stable
---

# The numbers and checks that miss their target

## Summary

Package 52 measured the first numbers of playtest 2 and listed twelve misses as Q399 to Q410; a page showed them to treemom with the measurement.
One game number changes: the Echo's attacks per second, 0.4 to 0.6 (A184).
Three counter checks change (A185): `berserker-v-artillery` places its Berserkers in the middle line, `shield-v-ranged` is rewritten as the same army with and without Shields, and `mixed-even` gets a side B that the `mixes` fit rates even with side A.
Six rows stand with no change, and two stay open: on Q406 she asked what it asks, and on Q407 she chose no option, and her note asks for a new rule.

## Details

Each row is the page's question, the option she chose, and her note word for word where she wrote one.

| # | The miss | Her choice | Proposed |
| --- | --- | --- | --- |
| Q399 | The Echo's worth, -4.6 and -3.1 per 100 gold | A, "Attacks per second 0.4 to 0.6" | A |
| Q400 | The Seeder's worth, -7.5 and -4.5 | C, "Leave it for the playtest" | A |
| Q401 | Cryo Canisters and Wide Canisters | A, "No change" | A |
| Q402 | Twin Launch adds 3 points | A, "Leave it for the tech redesign pass" | A |
| Q403 | The Echo's Range, Hardened Frame and Slow Shells | A, "Leave them for the tech redesign pass" | A |
| Q404 | `dragoon-v-echo` misses by one point | A, "No change of its own" | A |
| Q405 | `berserker-v-artillery` on the flank | A, "The check places them in the middle line" | A |
| Q406 | `melee-v-shield` wins 50% | none | A |
| Q407 | `interceptor-v-artillery`'s band | none | A |
| Q408 | `shield-v-ranged` wins 0% | A, "Rewrite the check: the same army with and without Shields" | A |
| Q409 | `mixed-even` wins 95% | A, "Replace side B with an army the fit rates even" | B |
| Q410 | Spread of the first 13 kinds, 1.09 | A, "No change" | A |

- **Q399.** The Echo's attacks per second become 0.6; no other number of its row changes.
  The measurement's scratch run of this change gave a worth of -4.0 and -2.6, still outside the band of -2.0 to 2.0, with all five Echo checks passing.
- **Q400.** The Seeder keeps its numbers, and the burning ground stays at 20 each 15 ticks; the playtest judges it.
- **Q404.** `dragoon-v-echo` keeps its band; with Q399's change the Dragoons lose 20% where 15% is asked.
- **Q405.** The Berserkers of `berserker-v-artillery` stand in the middle line, behind their Sentinels, where the measurement had them win 79% and lose 67% of their value; this replaces the flank of A167.
- **Q406.** No option chosen. Her note: "what is this asking?"
  The question stays open; she has been given an explanation in the project thread.
- **Q407.** No option chosen. Her note: "interceptor efficiency should decrease with continued interception, gaining a chance to fail interception and allow artillery through"
  She chose no option; her note asks for a new rule, and on a card the same day she chose to have it built before version 0.6.0, from measured variants; its numbers are not decided.
  The question stays open, reworded as the rule, and the band and the Interceptor stay as they are until she decides.
- **Q408.** `shield-v-ranged` is rewritten: a mixed army with Shields must beat a ranged army, and the same gold without Shields must do worse.
- **Q409.** `mixed-even` stays, with a new side B that the `mixes` fit rates even with side A; the proposal had been to drop it.

What changes: Q399 to Q405 and Q408 to Q410 move to [questions-answered.md](../questions-answered.md); Q406 and Q407 stay in [open-questions.md](../open-questions.md).
`SPECS.md` sections 10.15, 12.1, 12.13 and 13.5 change, and the balance entry is [2026-12-20-echo-attacks.md](../balance/2026-12-20-echo-attacks.md).
No definition-of-done item changes.

## Open questions

Q406 and Q407.

## Related

- [The Interceptor's fading interception](2026-12-20-interceptor-fading.md), her later choice on Q407
- [The balance review](2026-12-19-balance-review.md), whose A167 put the Berserkers on the flank
- [The second playtest's answers](2026-12-18-playtest-2.md)
- `SPECS.md` sections 12.1, 12.13, 13.5 and 17.4

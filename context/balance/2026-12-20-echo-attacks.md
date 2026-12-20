# The Echo attacks 0.6 times a second

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Echo | Attacks/s | 0.4 | 0.6 |
| 12.13 | Echo | Attacks/s raw; nominal interval; interval raw; damage per second | 26,214; 75; 4,915,275; 64 | 39,322; 50; 3,276,766; 96 |

- Reason: package 52 measured the Echo's worth at -4.6 and -3.1 per 100 gold at 2,000 and 4,000 gold, against a band of -2.0 to 2.0, and `dragoon-v-echo` one point under its band; treemom chose this step on Q399.
- Evidence: `mech-harness balance` before and after, the same commands as package 52's measurement.
  Worth -4.0 and -2.6; all five Echo checks pass, `dragoon-v-echo` at 100% with 20% lost; the spread of the first 13 kinds is 1.09 and 0.89 (1.09 and 0.88 before).
  The Echo is still outside the band.
  The counter suite meets 19 of 21 bands (14 of 20 before), with the three checks of A185 changed: `berserker-v-artillery` 79% with 67% lost, `shield-v-ranged` 91% with 64% lost against 25% without the Shields, `mixed-even` 56%.
  `interceptor-v-artillery` and `melee-v-shield` still miss (Q407, Q406).

| Effect | Value |
| --- | --- |
| Golden digests changed | yes (CI compares with `main`, A144) |
| Versions raised | none in this pull request |
| Ships in version | 0.6.0 |
| Patch-notes row added | yes: the unreleased row of the Echo in package 46's file, corrected |
| Decision note | [the numbers and checks that miss](../decisions/2026-12-20-playtest-2-balance.md) |

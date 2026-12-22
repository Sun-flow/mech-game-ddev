# Ranges: Dragoon 120, Echo 200, Artillery 400

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Dragoon | Range | 150 | 120 |
| 12.1 | Echo | Range | 280 | 200 |
| 12.1 | Artillery | Range | 450 | 400 |
| 12.16 | Counter table | Striker against Dragoon; the reverse | -2; +2 | 0; 0 |
| 12.16 | Counter table | Sentinel against Echo; the reverse | -2; +2 | 0; 0 |
| 12.16 | Counter table | Skirmisher against Echo; the reverse | 0; 0 | -2; +2 |

- Reason: treemom's choice after reading every kind's range in order, in her words to "normalize ranges a bit" (A214).
- Evidence: `mech-harness balance`, `mixes` with 1,000 seeds at 2,000 gold and 500 at 4,000, the counter suite with 20 seeds, `matrix --seeds 2` and `techs`; before is package 55's final run, on the same code but for the three numbers.
  The reports are kept with the project's files as `balance/ranges-2026-12-22/`.
  The Echo's worth per 100 gold went from -1.4 and -1.3 to -1.8 and -1.1, inside the band; the Dragoon's and the Artillery's moved by 0.1 at most.
  The counter suite meets 19 of 21 bands where it met 20: `dragoon-v-ranger` is the new miss, at 56% (Q453); the decision note has the table.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes (CI compares with `main`, A144) |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | yes |
| Decision note | [2026-12-22-ranges-dragoon-echo-artillery.md](../decisions/2026-12-22-ranges-dragoon-echo-artillery.md) |

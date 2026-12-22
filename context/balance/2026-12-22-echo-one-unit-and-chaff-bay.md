# The Echo is one unit; Chaff Bay, the Sentinel's tech 40

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Echo | HP; damage; attacks/s; splash radius | 700; 160; 0.6; 15 | 1,800; 280; 1.0; 25 |
| 12.2 | Echo (was Echoes) | Columns; size; unit value; width | 2; 2; 100; 54 | 1; 1; 200; 24 |
| 12.3 | Chaff Bay (tech 40) | Applies to; effect | none | Sentinel; Chaff appear when it dies |
| 12.4 | Chaff Bay | Chaff at 2,200 maximum HP | none | 5 |
| 12.7 | Chaff Bay | Spawn offsets | none | 20 |
| 12.16 | Counter table | Echo against Shield, Sentinel, Chaff; each against Echo | -2; +2 | +2; -2 |
| 12.16 | Counter table | Echo against Skirmisher; the reverse | -2; +2 | 0; 0 |

- Reason: treemom's list after playtest 3; she chose the Echo's set (A212) and the count of 5 (A213) on this package's measurement.
- Evidence: `mech-harness balance`; the log entry of package 55 has the numbers.
  The Echo's worth per 100 gold went from -4.1 and -2.5 to -1.4 and -1.3, inside the band; its five counter checks pass.
  Chaff Bay adds 6 points of margin for 200 gold; 200 gold of Sentinels adds 32.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes (CI compares with `main`, A144) |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | yes |
| Decision note | [playtest 3](../decisions/2026-12-21-playtest-3.md), [package 55](../decisions/2026-12-22-package-55-echo-and-chaff-bay.md) |

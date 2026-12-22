# The Echo is one unit; Chaff Bay, the Sentinel's tech 40

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Echo | HP; damage; attacks/s; splash radius | 700; 160; 0.6; 15 | 1,800; 280; 1.0; 25 |
| 12.2 | Echo (was Echoes) | Columns; size; unit value; width | 2; 2; 100; 54 | 1; 1; 200; 24 |
| 12.3 | Chaff Bay (tech 40) | Applies to; effect | none | Sentinel; Chaff appear when it dies |
| 12.4 | Chaff Bay | Chaff at 2,200 maximum HP | none | 5 |
| 12.7 | Chaff Bay | Spawn offsets | none | 20 |
| 12.16 | Counter table | Echo against Shield; Shield against Echo | -2; +2 | +2; -2 |

- Reason: treemom's list after playtest 3; she chose the Echo's set on Q426 and the count on Q427, then, with this package's measurement, the stronger Echo set (A211) and to keep the count of 5 (A212).
- Evidence: `mech-harness balance` on `main` and on this branch; the numbers and commands are in the log entry of package 55.
  The Echo's worth per 100 gold went from -4.1 and -2.5 to -1.4 and -1.3, inside the band of -2.0 to 2.0; its five counter checks pass.
  Her first set, 1,600; 240; 1.0; 20, measured -3.0 and -2.1.
  Chaff Bay adds 6 points of margin for its 200 gold, where 200 gold of Sentinels adds 32.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes (CI compares with `main`, A144) |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | yes |
| Decision note | [playtest 3](../decisions/2026-12-21-playtest-3.md), [package 55](../decisions/2026-12-22-package-55-echo-and-chaff-bay.md) |

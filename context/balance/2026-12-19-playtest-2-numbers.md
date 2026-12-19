# Playtest 2 numbers

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Chaff | HP | 100 | 110 |
| 12.1 | Sentinel | Damage; splash radius | 100; 20 | 85; 12 |
| 12.1 | Bruiser | Splash radius | 25 | 15 |
| 12.1 | Berserker | Damage; attacks/s; splash radius | 200; 1.0; 12 | 135; 1.5; 0 |
| 12.1 | Striker | Damage; range; move speed | 220; 200; 120 | 210; 160; 140 |
| 12.1 | Ranger | Damage | 200 | 185 |
| 12.1 | Scout; Artillery; Dragoon | HP | 350; 800; 1,000 | 340; 850; 900 |
| 12.1 | Shield | Barrier HP | 2,500 | 3,500 |
| 12.1 | Sniper | Projectile; speed | laser; 1100 | instant; 0 |
| 12.3 | Splash | Splash radius | + 15 | + 10, + 10, = 12, + 15 |
| 12.4 | Overwhelm | Chaff counted | 10 | 6 |
| 12.4 | Melee splash; pass-through | Share of damage | all | 7/10 |

- Reason: playtest 2 and treemom's balance review (`SPECS.md` 17.1).
- Evidence: `mech-harness balance` at `903f284` with these rules: Chaff +0.8 per 100 gold at 2,000 gold, spread 1.78 to 1.49, counters 10 of 15; package 52 measures the set.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes (CI compares with `main`, A144) |
| Versions raised | none in this pull request |
| Ships in version | 0.6.0 |
| Patch-notes row added | yes |
| Decision note | [playtest 2](../decisions/2026-12-18-playtest-2.md), [balance review](../decisions/2026-12-19-balance-review.md), [Chaff HP](../decisions/2026-12-19-chaff-hp-110.md) |

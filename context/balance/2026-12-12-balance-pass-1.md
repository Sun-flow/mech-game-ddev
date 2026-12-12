# Balance pass 1: six kinds and Death Throes

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Scout | Damage | 100 | 80 |
| 12.1 | Striker | Attacks/s | 1.5 | 1.25 |
| 12.1 | Ranger | HP | 750 | 850 |
| 12.1 | Ranger | Damage | 170 | 200 |
| 12.1 | Sniper | HP | 500 | 650 |
| 12.1 | Sniper | Attacks/s | 0.25 | 0.3 |
| 12.1 | Skirmisher | HP | 70 | 90 |
| 12.1 | Skirmisher | Damage | 25 | 30 |
| 12.1 | Dragoon | HP | 1,100 | 1,000 |
| 12.3, 12.4 | Death Throes | Damage, radius | 150 within 40 | 250 within 60 |

- Reason: Scouts won every one-kind matchup and Strikers were the best value per gold; Rangers, Skirmishers and Snipers were well below average; Death Throes added nothing measurable.
- Evidence: `mech-harness balance` on 2026-12-12. Spread of kind worth per 100 gold (`mixes`, 2,000 battles at 2,000 gold and 1,000 at 4,000): 2.04 and 1.52 before, 1.67 and 1.10 after (the Shield and Artillery stay below average by choice). Scout matrix mean 100 to 87; six Scout packs against six Chaff packs: win 100% to 12%.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes |
| Versions raised | none |
| Ships in version | unreleased |
| Patch-notes row added | yes |
| Decision note | [2026-12-12-balance-pass-1.md](../decisions/2026-12-12-balance-pass-1.md) |

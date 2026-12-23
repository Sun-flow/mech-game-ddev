# The Thrall: groups of 4, 400 HP, 120 damage

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Thrall | HP | 300 | 400 |
| 12.1 | Thrall | Damage | 45 | 120 |
| 12.4 | Summoning | Thralls at once | 1 | 4 |
| 12.4 | Summoning | First group, tick | 210 | 1 |

- Reason: at its first numbers the Summoner won no battle against the same gold of other packs; treemom gave these numbers after package 79's measurement (A239).
- Evidence: `mech-harness balance` on this branch.
  `mixes`: the Summoner's worth per 100 gold went from -6.5 to -2.5 at 2,000 gold and from -4.3 to -1.5 at 4,000; a kind should be within 2.0.
  `matrix --seeds 2`: alone it beat only the Seeder and beats the Sentinel, the Shield and the Seeder now.
  The counter suite: its four new checks are met; the two misses it had before (`dragoon-v-ranger`, `melee-v-shield`) are unchanged.
  The reports are kept with the project's files as `balance/summoner-2026-12-23/`.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes: every scenario with a Summoner, and `summoners-200` is new |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | the Summoner's row of packages 76 and 78, not yet released, now holds these numbers |
| Decision note | [2026-12-23-summoner-numbers.md](../decisions/2026-12-23-summoner-numbers.md) |

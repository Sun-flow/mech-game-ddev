# Regeneration: 2% a second on the Sentinel

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.4 | Regeneration, the Sentinel | Maximum HP healed each 15 ticks | 2/100 | 1/100 |

- Reason: at 4% a second Regeneration was the strongest tech in the `techs` suite, on the Sentinel only (P75.6, A234).
- Evidence: `mech-harness balance`, the armies of `techs` for the four kinds with 4 seeds.
  It added 53 points of margin to a Sentinel army and adds 24 now, as much as Armour; the same gold in packs adds 31.
  The Bruiser's 17, the Dragoon's 16 and the Seeder's 0 are unchanged.
  The counter suite is unchanged: 19 of 21 bands met.
  The reports are kept with the project's files as `balance/new-techs-2026-12-23/`.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes: the scenarios with the tech on Sentinels (`tech-regeneration`, `techs-sentinel`, `duel-2000`) |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | yes, in the row of package 74 that is not yet released |
| Decision note | [2026-12-23-regeneration-and-techs-per-kind.md](../decisions/2026-12-23-regeneration-and-techs-per-kind.md) |

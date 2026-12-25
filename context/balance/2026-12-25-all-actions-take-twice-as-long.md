# All actions take twice as long, and the arenas are larger

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Every kind, 17 rows | Attacks per second | the row's | half of it |
| 12.1 | Every kind, 17 rows | Projectile speed | the row's | half of it |
| 12.1 | Every kind, 17 rows | Move speed | the row's | half of it |
| 12.3 | Rapid Fire | Attacks per second added | 0.4, then 0.2 a level | 0.2, then 0.1 a level |
| 12.3 | Frenzy | Attacks per second added | 0.5, then 0.25 a level | 0.25, then 0.125 a level |
| 12.3 | Ranged Spawns | Projectile speed | 350 | 175 |
| 12.4 | Longest battle | Ticks, to start | 2,700 | 5,400 |
| 12.4 | Longest battle | A host's choices | 90 s, 2 min, 3 min | 3 min, 4 min, 6 min |
| 12.5 | `duel`, `rr-8` | Arena | 1,440 x 2,520 | 2,000 x 3,500 |
| 12.5 | `ffa-4` | Arena | 2,880 x 2,880 | 4,000 x 4,000 |
| 12.5 | Deploy zones, walls 1 to 8 | Places and sizes | the row's | 25/18 of it, walls to the nearest 5 |
| 12.16 | The AI's counter table | Numbers | 16 of 240 | from the matrix at the new pace |
| 12.19 | What a tech is worth to the AI | Numbers | the table's | from `techs` at the new pace |

- Reason: treemom found that "due to battle speed, matches end very quickly" and wants a battle to last more ticks, sped up on screen at the player's will (A253).
  Nothing measured in ticks changes, on purpose: such effects gain.
- Evidence: 40 matches of Hard against Hard, seeds 1 to 40: a battle of median length lasts 45.1 s (22.4 s before), nine in ten end within 69.1 s, none of 334 ran out of time, and a match has 8.3 rounds (7.2).
  `matrix --seeds 2`: alone, the Summoner now beats the Ranger, the Dragoon, the Interceptor and the Echo and draws with the Sniper.
  The counter suite: 18 of 25 checks are met (23 before).
  `melee-v-shield` is met now; `dragoon-v-ranger` is still missed (33%, 62% before).
  Newly missed: `scout-loses-to-chaff` (75% for the Scouts, at most 35 wanted), `chaff-v-skirmisher` (54%, 65 wanted), `sniper-v-sentinel` (41%, 50 wanted), `striker-v-summoner` (50%), `echo-v-summoner` (8%), `summoner-v-sniper` (the Summoners win all and lose nothing).
  `mixes --seeds 300`, worth per 100 gold, with the card balance pass of A255 merged in: the Summoner from -2.6 to 1.9, the Chaff from -1.3 to -2.9, the Skirmisher from 0.1 to 2.4, the Berserker from 3.2 to 1.8; no other kind moved by more than 1.1.
  `techs`: Regeneration, Toxin, Overwhelm, Healing Spawns and, at the burn of A255, Incendiary Rounds gain most, and the table of section 12.19 is filled again from it.
  The reports are kept with the project's files as `balance/longer-battles-2026-12-25/` (`after-with-card-pass` holds the runs with A255), the measurements before the choice as `balance/battle-length-2026-12-25/summary.md`.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes: every scenario |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | yes |
| Decision note | [2026-12-25-longer-battles-and-larger-boards.md](../decisions/2026-12-25-longer-battles-and-larger-boards.md) |

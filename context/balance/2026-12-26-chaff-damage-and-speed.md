# The Chaff hits for 45 and moves at 100

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.1 | Chaff | Damage | 30 | 45 |
| 12.1 | Chaff | Move speed | 75 | 100 |
| 12.16 | The AI's counter table | Numbers | 10 of 240, all the Chaff's | from the matrix with these numbers |
| 12.19 | What a tech is worth to the AI | Numbers | the table's | from `techs` with these numbers and the burn of A256 |

- Reason: at the pace of A253 the Chaff lost to Scouts alone and was the third worst kind for its gold; treemom chose to fix it and to leave the Summoner for now (A257).
- Evidence: the counter suite meets 21 of 25 checks (18 before): `scout-loses-to-chaff` (the Scouts win none, 75% before), `chaff-v-skirmisher` (100%, 54%) and `sniper-v-sentinel` (66%, 41%) are met again.
  Still missed: `striker-v-summoner`, `echo-v-summoner`, `summoner-v-sniper` and `dragoon-v-ranger`.
  `mixes --seeds 300`, worth per 100 gold: the Chaff from -3.3 to -1.7, the Sentinel from 2.7 to 1.4, the Skirmisher from 1.6 to 0.5, the Sniper from -1.2 to -2.2; no other kind moves by more than 0.7.
  `matrix --seeds 2`: alone, the Chaff now beats the Scout, the Dragoon, the Berserker, the Echo and the Shield, and loses only to the Sentinel and the Bruiser; no cell without Chaff changes.
  The runs, with 30, 50 and 60 damage beside them, are the project's files `balance/chaff-2026-12-26/`.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes: every scenario |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | yes |
| Decision note | [2026-12-26-chaff-and-true-dps.md](../decisions/2026-12-26-chaff-and-true-dps.md) |

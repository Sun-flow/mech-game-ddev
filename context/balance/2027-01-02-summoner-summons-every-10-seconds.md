# The Summoner summons every 10 seconds, and Swift Summoning takes a second off per level

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.4 | Summoning | Ticks between two groups | 210 | 300 |
| 12.3, 12.4 | Swift Summoning (tech 53, new) | Ticks off per level, three levels | - | 30 |
| 12.16 | The AI's counter table | Numbers | six of the Summoner's | from the matrix with these numbers |
| 12.19 | What a tech is worth to the AI | The Summoner's row | eight numbers | nine, from `techs` with these numbers |

- Reason: since every action takes twice as long (A253) a Summoner summoned twice the groups in a battle; treemom found it overtuned and gave the numbers (A281).
- Evidence: the counter suite meets 24 of 25 checks (21 before): `striker-v-summoner` (87%, 50% before), `echo-v-summoner` (87%, 8%) and `summoner-v-sniper` (91% with 22% of its value lost, 100% and none) are met again; `dragoon-v-ranger` is still missed.
  `mixes --seeds 300`, worth per 100 gold: the Summoner from 1.7 to -0.6 at 2,000 gold and from 1.0 to -0.6 at 4,000.
  `matrix --seeds 2`: alone, its mean win share falls from 51% to 36%; it now loses to the Sniper and the Echo and draws with the Interceptor.
  `techs`: Swift Summoning's first level adds 7 points of margin to 600 gold of Summoners.
  The runs are the project's files `balance/summoner-2027-01-02/`, `before/` and `after/`.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes: every scenario (a player's tech levels are 53) |
| Versions raised | none in this pull request |
| Ships in version | unreleased |
| Patch-notes row added | yes |
| Decision note | [2027-01-02-summoner-summoning-time.md](../decisions/2027-01-02-summoner-summoning-time.md) |

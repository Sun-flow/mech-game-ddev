# Corrosive Darts: 200 gold from round 5, and a chance of 20%

| Table (SPECS.md 12.x) | Item | Stat | Old | New |
| --- | --- | --- | --- | --- |
| 12.17 | Corrosive Darts | Cost | 50 | 200 |
| 12.17 | Corrosive Darts | First round | 2 | 5 |
| 12.4 | Corrosive Darts | Chance that a hit takes 2 armour | every hit | 3,355,443 in 16,777,216 (20%) |

- Reason: it was worth 599 gold in round 5 for a cost of 50, the furthest over its target of all the cards measured (P72.7, A249).
- Evidence: `mech-harness balance` with the method of [balance-testing.md](../design/balance-testing.md), "What a card is worth in gold".
  At 20% it is worth 341 ± 42 gold in round 5 and 505 ± 95 in round 7; the target of a card of 200 gold is 500.
  Kept with the project's files as `balance/cards-2026-12-23/`.

| Effect | Value |
| --- | --- |
| Golden digests changed | yes: the scenarios in which a Skirmisher's owner holds the card (`variants-1`) |
| Versions raised | none in this pull request |
| Ships in version | 0.7.0 |
| Patch-notes row added | no: the card is in no released version, and no row names its numbers |
| Decision note | [2026-12-23-corrosive-darts-and-ai-card-choice.md](../decisions/2026-12-23-corrosive-darts-and-ai-card-choice.md) |

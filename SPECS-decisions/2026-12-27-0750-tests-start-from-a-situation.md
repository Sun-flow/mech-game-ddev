# Tests start from the situation they need

| # | Decision | Source | Specified in |
| --- | --- | --- | --- |
| A265 | A situation: the state of a match at the start of a round's build phase, written down with no limits on gold, packs, prices or places, from which a match runs on by the normal rules with a seed. A tool for tests and work on the game; no lobby and no message carries it. treemom, 2026-12-27 ([decision note](../context/decisions/2026-12-27-tests-start-from-a-situation.md)). | DV1, DV4 | 13.11 |
| A266 | A match file may hold the situation its match started from, as its last field, and every replay of it starts there. It changes the match file's layout, so it ships only in a new game version, after 0.7.0. | DV4 | 13.3, 13.11 |
| A267 | A test starts from the situation it needs instead of playing or searching its way to it; it replaces the search for a seed of A262. Tests of a limit keep the normal rules, and a few whole matches of each mode are still played. treemom, 2026-12-27 ([decision note](../context/decisions/2026-12-27-tests-start-from-a-situation.md)). | CQ4, CQ5 | 13.8 |

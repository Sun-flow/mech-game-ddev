# Replay files get names a person can read

| # | Decision | Source | Specified in |
| --- | --- | --- | --- |
| A236 | A match file is named `PLAYERS_MODE_DATE.mgm`, as `rikuriku-Zob_duel_2026-12-21.mgm`, in place of a time and an ID. treemom: "name it in the format [players]_[game_mode]_[date]. I think going forward, we should update to a replay name schema that is human-readable like this." The people only, the start time for a second match of a day, the local date and the clean-up's rule are readings (Q473 to Q476). Our readings too: any file ending in `.mgm` is a match file and is known by what it holds, so a renamed one stays in the list; the file gains the field `started`; and since the name holds display names, no log and no feedback file carries it: `match_file_saved` has `kept` in place of `file` ([decision note](../context/decisions/2026-12-23-replay-file-names.md)). | treemom, project thread, 2026-12-23 | 2.2, 5.1, 10.14, 10.16, 13.2, 13.3, 13.10 |

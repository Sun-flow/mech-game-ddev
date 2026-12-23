# Names of replay files (A236): what the format leaves open

Each default is what the branch built; it holds until treemom answers.

| # | Question | Proposed default |
| --- | --- | --- |
| Q473 | Who stands in the players' part when there are AI seats or many players? | The people only, in slot order; a duel with the AI has the mode `duel-vs-ai`. Names that do not fit in 100 bytes are counted, as `gromb-Zob+6`; four names of the longest allowed length fit. |
| Q474 | What tells two matches of the same people, mode, day and version apart? | The second gets its start time after the date, `_0448`, and a number after that if it must. The first keeps the short name. |
| Q475 | Which day is the date, the computer's or UTC's? | The computer's, as the Replays screen shows it. An evening match in America therefore carries that evening's date, where the old names had the next day's. |
| Q476 | Which files in `matches/` does the clean-up to the 20 newest delete? | Only files named as the game names them. A file she renames in her own way is listed and never deleted. |

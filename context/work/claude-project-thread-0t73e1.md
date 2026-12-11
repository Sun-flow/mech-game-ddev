# Memory bank: status, notes, playtest, balance and release records in `context/`

- Branch: `claude/project-thread-0t73e1`. PR: not opened yet.
- State: claimed. `context/` stays the project's memory. It gains what the memory bank format has and this folder lacks (a status file, a notes file, a word limit per file, dated items) and what a game in playtest needs (playtest findings, balance changes, release records, a link from each log entry to the patch notes).
- Next action: write the new files, extend `check.py`, open the pull request and put the format choices to treemom.
- Tried and ruled out: a second folder `memory-bank/` beside `context/`; two memories would drift, and every link in the log and the decisions points into `context/`.
- Waiting on treemom: the format choices, asked when the pull request opens.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-11.

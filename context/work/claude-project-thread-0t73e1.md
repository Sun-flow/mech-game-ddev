# Memory bank: status, notes, playtest, balance and release records in `context/`

- Branch: `claude/project-thread-0t73e1`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/90 (draft).
- State: written and checked. `context/` stays the one memory (brief B0.3). New: `status.md`, `notes.md` (the gotchas moved out of `setup.md`), `playtests/`, `balance/` and `releases/` with their formats and no entries, a Limit column in the index, two fields in the log format (Player-facing, Compatibility), checks 10 to 13 in `check.py` with tests, and root agent files that import four files.
- Next action: record treemom's answers to the format choices in a decision note and under "Approved departures" in `brief.md` (the root agent files no longer match B10.4), apply what she changes, then close with the log entry.
- Tried and ruled out: a second folder `memory-bank/` beside `context/` (two memories would drift, and every link in the log and the decisions points into `context/`); a second check script (two commands, two sets of rules); severity codes written as a capital letter and a number (check 4 reads them as definition-of-done IDs).
- Waiting on treemom: the format choices on the decision page, and the departure from B10.4.
- Last verified: `python3 context/test_check.py`, 38 tests passed; `python3 context/check.py`, all checks passed, no warnings, 2026-12-11.

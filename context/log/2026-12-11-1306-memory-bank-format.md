# Memory bank: status, notes, limits, playtest, balance and release records

- Date and who: 2026-12-11, Claude (Fable 5.2) with five Opus agents working in parallel, one each on the status file, the notes file, the record formats, the check and the report to the memory bank prompt.
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/90, `claude/project-thread-0t73e1`.
- Input: treemom's message of 2026-12-11 (brief B0.3) and her choices on rows M1 to M13 ([decision note](../decisions/2026-12-11-memory-bank-format.md)).
- Changed: new `context/status.md` and `context/notes.md` (the gotchas moved out of `setup.md`; three stale items dropped); new `context/playtests/`, `context/balance/` and `context/releases/` with formats and no entries; `context/log/README.md` gains the fields below; `context/README.md` has a new reading list and a Limit column; `context/setup.md` (routine step 6, where things go, which source wins, keeping the folder small); `context/check.py` checks 10 to 13 with warnings, and `test_check.py`; root `AGENTS.md` and `CLAUDE.md`; `context/brief.md` B0.3 and departure 3; CQ14 in `definition-of-done.md`.
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/test_check.py`: 38 tests passed. `python3 context/check.py`: all checks passed, no warnings. The golden digest steps in `balance/README.md` were run and reproduce `crates/sim/golden-digests.txt`. Not run: the test gate, since no file under `crates/` changed; a cold read by a fresh session.
- Open: M11 (move the Answered table of `open-questions.md` to its own file) and M12 (a script for the golden digests) are separate pull requests. The report with 20 proposed changes to the memory bank prompt is pull request 1 of its repository.

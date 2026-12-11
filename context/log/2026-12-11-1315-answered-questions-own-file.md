# The answered questions moved to their own file

- Date and who: 2026-12-11, Claude (Fable 5.2).
- PR and branch: pull request "Move the answered questions to their own file", `claude/project-thread-0t73e1`.
- Input: treemom's choice "Move Answered to its own file", row M11 of [the decision note](../decisions/2026-12-11-memory-bank-format.md).
- Changed: the Answered table of `context/open-questions.md` (225 rows, unchanged) is now `context/questions-answered.md`; `open-questions.md` keeps the Open table and points to it (143 words, was about 12,700). Check 5 in `context/check.py` accepts a question's row in either file. `context/README.md` (index rows and limits, reading table), `context/setup.md` ("Where things go"), `context/decisions/README.md` and `context/brief.md` (approved departure 4) say where an answered row goes. `context/status.md`: no question is open.
- Player-facing: none
- Compatibility: none
- Verified: the new file holds 225 question rows, the number the old table held. `python3 context/test_check.py`: 38 tests passed. `python3 context/check.py`: all checks passed, no warnings.
- Open: nothing.

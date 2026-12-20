# Open questions in one file per package, numbered by package, so two pull requests never write the same line

- Branch: `claude/project-thread-tl717r`. PR: not opened yet.
- State: claimed; treemom chose "Package numbers, a file per package" on a card on 2026-12-20.
- Next action: the decision note, then the folder `context/open-questions/` with the rows open today, `check.py` reading it (checks 4, 5, 15 and a new 19) with tests, and the rules in `setup.md`.
- Sim: no
- Numbers: none
- Tried and ruled out: `merge=union` for `open-questions.md`: it brings back a row that one side removed, and GitHub's merge ignores it.
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed; `python3 context/test_check.py`, 52 passed (2026-12-20)

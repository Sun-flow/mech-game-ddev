# Remove the remaining merge conflict hotspots between parallel branches

- Branch: `claude/project-thread-68fsfg`. PR: not opened yet.
- State: claimed. Measured: without `merge=union`, which GitHub ignores, `SPECS-decisions.md` and `context/questions-answered.md` are the files left that every branch appends to.
- Next action: new decision rows and answered rows go in one file per branch, gathered at release; `check.py` predicts conflicts with `main` and with other open branches.
- Sim: no
- Numbers: none
- Tried and ruled out: deriving the hand-computed sizes in the sim's digest tests, since those tests check the spec's numbers by hand on purpose.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py` passes on `main` at `460c519d` (2026-12-20).

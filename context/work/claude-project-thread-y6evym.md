# Fill the damage chart and the match statistics in the session's views

- Branch: `claude/project-thread-y6evym`, restarted from `main` after pull request 38 (package 21) merged. PR: not opened yet.
- State: nothing written yet. The build thread asked for this follow-up: no row of `SPECS.md` section 15.6 fills `ResultView::damage` (UI10, section 10.7) or `GameOverView::statistics` (UI11, section 10.8), which pull request 39 added to the view; both are built in package 21's files under `crates/session/src/match_flow/`.
- Next action: write the tests in `crates/session/src/match_flow/flow/`, see them fail, then fill the two fields from the battle's final state and the match state.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10.

# The planning picture holds the field's packs and the buying position; one sum of a pack's damage (CQ17)

- Branch: `claude/project-thread-2nxi8c`. PR: not opened yet.
- State: claimed; built and tested on a local branch before the seat view's pull request merged.
- Next action: bring the commits onto this branch, the log entry, the pull request.
- Sim: no
- Numbers: none
- Tried and ruled out: one match view per frame in `crates/game`; a view takes 150 ns to make in a release build and only borrows from the session, so it is a read of the source already.
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-31

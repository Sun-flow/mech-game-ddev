# Build package 5: messages and files (`protocol`)

- Branch: `claude/project-thread-y2tf55`. PR: not opened yet.
- State: branch cut from `claude/project-thread-rq6hjq` (package 1, PR 14, not merged yet), so this work is stacked on it. Nothing written yet.
- Next action: write the tests of `SPECS.md` sections 7.2, R7.5, R7.8 to R7.10, R6.27, 13.2 to 13.4 and 13.8 for the `protocol` crate, see them fail, then fill the function bodies. Only files inside `crates/protocol/src` (not `lib.rs`) and `crates/protocol/tests` change.
- Tried and ruled out: nothing yet.
- Waiting on treemom: the merge of PR 14; then `origin/main` is merged into this branch.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10.

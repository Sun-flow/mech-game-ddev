# Build package 10: network transport (`net`)

- Branch: `claude/project-thread-peg7h9`. PR: not opened yet.
- State: branch cut from `claude/project-thread-y2tf55` (package 5, PR 19, not merged yet), which is itself stacked on package 1 (PR 14), so this work is stacked on both. Nothing written yet.
- Next action: read the source of the pinned network library, write the tests of `SPECS.md` sections 5.2, 7.1, R7.3 and R7.5 for the network transport, see them fail, then fill the bodies in `crates/net/src/network.rs`. Only that file and new test files under `crates/net/tests` change. Tests must not need the internet.
- Tried and ruled out: nothing yet.
- Waiting on treemom: the merges of PR 14 and PR 19; then `origin/main` is merged into this branch.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10.

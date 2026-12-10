# Build package 9: the in-memory transport

- Branch: `claude/project-thread-111lpf`. PR: not opened yet.
- State: branch cut from `claude/project-thread-rq6hjq` (package 1, PR 14, not merged yet), so this work is stacked on it. Nothing written yet.
- Next action: write the tests for `crates/net/src/memory.rs` from `SPECS.md` section 15.6 row 9 and the sections it lists, then fill in the bodies. Only that file changes.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing. PR 14 has to merge before this one can.
- Last verified: `python3 context/check.py`, see the commit, 2026-12-10 UTC.

# Fewer merge conflicts between parallel branches

- Date and who: 2026-12-13, Claude (Opus 5.5) for treemom
- PR and branch: see the pull request of `claude/project-thread-mae67s`
- Input: treemom, 2026-12-13 03:10 UTC, conflicts after nearly every merge; her answers to rows mc1 to mc9 ([decision note](../decisions/2026-12-13-merge-conflicts.md))
- Changed: `SPECS.md` section 3's table moved to `SPECS-decisions.md`, its hand-kept index replaced by `context/spec_index.py`; `.gitattributes` union merges; `check.py` checks 14 to 16 with tests; `setup.md` "Parallel branches"; the work file's `Numbers:` line; the test gate row of `status.md` without a count; README index row for the script
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/check.py` OK, 0.3 s slower than before (2.35 s to 2.67 s); `python3 context/test_check.py` 47 passed; `spec_index.py` matched all 348 entries of the old index and adds 27 it missed (Q260 to Q286); a union merge of two appended rows tried in a scratch repository. No Rust changed, so the test gate was not run.
- Open: reflowing `SPECS.md` and `context/` to one sentence per line and the session crate's re-exports to one per line (mc9) is a pull request of its own, when no other branch is open. Branches open today that add rows to `SPECS.md` section 3 (113, 118) need their rows moved to `SPECS-decisions.md` when they merge `main`, or this pull request merges after them and moves them.

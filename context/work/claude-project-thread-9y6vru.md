# Build package 22: the draft plan

- Branch: `claude/project-thread-9y6vru`. PR: not opened yet.
- State: branch cut from package 2's branch (`claude/project-thread-cdoqw3`, pull request 24) with package 15's branch (`claude/project-thread-vohwgm`, pull request 28) merged in; neither is on `main` yet, so this work is stacked on both. Nothing of the package is written yet.
- Next action: an Opus agent at high effort (tier Standard) writes the tests of `crates/session/src/draft/plan.rs` and `preview.rs` from `SPECS.md` sections 6.3, 8.9 and 10.5, sees them fail, then fills in the bodies. Only those two files (and private submodules beneath them) change.
- Tried and ruled out: nothing yet.
- Waiting on treemom: section 10.5 says a move of several packs is all or none, and is silent on rotating or selling several and on what one undo step is for them. Until she answers, rotating or selling several is treated as all or none, and a rotation of several is one undo step, like a group move.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10 UTC, before this commit.

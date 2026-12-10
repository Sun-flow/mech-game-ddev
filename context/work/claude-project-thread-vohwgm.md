# Build package 15: match rules

- Branch: `claude/project-thread-vohwgm`. PR: not opened yet. Stacked on package 13 (PR 21), package 4 (PR 20), package 3 (PR 15) and package 1 (PR 14).
- State: branch cut from package 13's branch; nothing written yet.
- Next action: write the tests of `crates/sim/src/rules/` from `SPECS.md` (sections 6.3, 8.8 to 8.11, 8.13 examples 14 to 17 and 19, 12.2, 12.4, 12.8), then fill the bodies of `bans.rs`, `economy.rs`, `match_state.rs`, `plan.rs` and `result.rs`. The placement check uses `field::blocked_rect` from package 13 (Q55).
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10.

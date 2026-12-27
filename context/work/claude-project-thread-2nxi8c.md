# The state digest leaves out the distance fields' cells

- Branch: `claude/project-thread-2nxi8c`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/219 (it already holds the drop spot's search).
- State: treemom chose it on a card, for 0.7.0 (2026-12-27 05:24 UTC); claimed.
- Next action: the decision note and row, `SPECS.md` 6.5 and R6.26, then `crates/sim/src/state/digest.rs` and its tests.
- Sim: yes (no battle plays differently, but every digest and golden digest changes)
- Numbers: A264
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py` passes, 2026-12-27

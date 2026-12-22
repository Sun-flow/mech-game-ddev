# The AI reads each kind's range (after the ranges of A214)

- Branch: `claude/project-thread-45bvit`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/186, which also holds the ranges of A214 (closed out in `context/log/2026-12-22-0700-ranges-dragoon-echo-artillery.md`); package 55's pull request 182 merges first.
- State: claimed.
- Next action: the decision note and row, then `SPECS.md` R19.10, R19.14, R19.15 and section 12.15, then `crates/sim/src/data/roles.rs` and `crates/ai/src/field.rs`.
- Sim: yes
- Numbers: A215, Q455
- Tried and ruled out: nothing yet.
- Waiting on treemom: Q453 and Q454 of the ranges; neither blocks.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-22.

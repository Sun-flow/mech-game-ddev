# The small fixes of the refactor pass (Q390 to Q392, Q394 to Q396)

- Branch: `claude/project-thread-56qx1i`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/157 (this work is its second part).
- State: all six are built, each in a commit of its own after the spec commit: one rule for a match file's name (Q390), a failed settings save removes its temporary file (Q391), one `connection closed` line with both numbers (Q392), `Fx::floor` and `Fx::ceil` (Q394, A178), the sandbox places with `ai::find_position` after three pin tests recorded from its own copy (Q395), `ValueRange` has no `step` (Q396).
  Not pushed.
- Next action: the second reading, then the close-out: log entry, patch notes, this file deleted.
- Sim: no
- Numbers: A178 (and A176, A177 and Q399, written by this branch's first part)
- Tried and ruled out: sharing one write-then-rename function between `settings` and `gamelog`: `settings` may depend on no crate of the workspace (`SPECS.md` 5.1).
  Calling `Fx::floor` from `session/src/draft/plan/drop.rs`: it rounds widened sums of raw values, not an `Fx`.
- Waiting on treemom: nothing
- Last verified: `cargo fmt --check`, `cargo clippy --all-targets -j 4 -- -D warnings` and `cargo test --workspace -j 4` (3,076 passed, 0 failed, 2 ignored), `python3 context/golden_digests.py` (the 1091 lines match the base's), `python3 context/check.py` (all checks passed), Linux, 2026-12-20

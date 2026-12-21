# Package 62: the AI's three levels (roles, counter table, level numbers, the rules)

- Branch: `claude/project-thread-nj45jc`. PR: not opened yet.
- State: package 62 is built and committed on the branch, not pushed. `SPECS.md` holds the levels in sections 4.4, 7.2, 8.12, 12.15, 12.16, 13.3 and 13.5; `sim` has the roles and the counter table; `protocol` is version 6 with a level per seat; `ai` plays Easy, Medium and Hard and keeps the random builder; `session` and `harness` hand each AI the opponent of R19.5; the lobby's "AI builder" row and the settings key `ai_builder` are gone, and every AI seat a lobby makes plays at Medium. Package 64 is built and committed too: `mech-harness ladder` is in `SPECS.md` section 13.5 and in `harness`, and its table of 100 seeds was run.
- Next action: treemom reads the questions of [package 62](../open-questions/P62.md), and of [package 64](../open-questions/P64.md), then package 63 (the level per seat in the lobby, the key `ai_level`, a rematch keeping levels); the closing commit adds the log entry and the patch note.
- Sim: no. The AI's plans are inputs; the battle result for the same inputs does not change. `crates/sim/src/data/roles.rs` is read by `ai` only.
- Numbers: none (package questions are numbered by the package: `P62.1` to `P62.10`, and `P64.1`).
- Tried and ruled out: protocol version 5 as section 19 wrote it, which `SetName` already took (`P62.1`).
- Waiting on treemom: the readings section 19 marks "our reading", `P62.1` to `P62.10` and `P64.1`.
- Last verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (3,227 passed, 0 failed, 2 ignored), `python3 context/golden_digests.py` (1,122 lines match the base's), `python3 context/check.py`, Linux, 2026-12-21.

# Packages 62 to 64: the AI's three levels, the level per seat in the lobby, the ladder

- Branch: `claude/project-thread-nj45jc`. PR: not opened yet.
- State: packages 62, 63 and 64 are built and committed, not pushed; `SPECS.md` holds them in sections 4.3, 4.4, 7.2, 8.12, 10.3, 12.11, 12.15, 12.16, 13.3, 13.5 and 16.4. 62: roles and counter table in `sim`, protocol version 6 with a level per seat, Easy, Medium and Hard in `ai`. 63: the lobby's owner gives each AI seat its level (`SetAiLevel`, the control in `ui`); a new AI seat starts at the settings file's `ai_level` (file version 2); a rematch keeps the levels. 64: `mech-harness ladder`. The second reader's points on package 62 are fixed: the flank test pins eleven places, the round of eight checks each AI's `Opponent`, `ai_opponent` serves live play and replay, and a seat at level 0 is never encoded.
- Next action: treemom reads the questions of [package 62](../open-questions/P62.md), [package 63](../open-questions/P63.md) and [package 64](../open-questions/P64.md); the closing commit adds the log entry and the patch note.
- Sim: no. The AI's plans are inputs; the battle result for the same inputs does not change. `crates/sim/src/data/roles.rs` is read by `ai` only.
- Numbers: none (package questions are numbered by the package: `P62.1` to `P62.10`, `P63.1` to `P63.3`, and `P64.1`).
- Tried and ruled out: protocol version 5 as section 19 wrote it, which `SetName` already took (`P62.1`).
- Waiting on treemom: the readings section 19 marks "our reading", `P62.1` to `P62.10`, `P63.1` to `P63.3` and `P64.1`.
- Last verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (3,251 passed, 0 failed, 2 ignored), `python3 context/golden_digests.py` (1,122 lines match the base's), `python3 context/check.py`, and the lobby seen on a virtual display, Linux, 2026-12-21.

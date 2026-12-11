# Build package 31: debug tools, sandbox, bench scene, replay, fault injection

- Date and who: 2026-12-11, Claude (Opus at high effort writes, tier Standard; no second reading)
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/74, `claude/project-thread-nhnx3c` (stacked on PR 73, `claude/project-thread-2mzmm2`, itself on PR 69)
- Input: SPECS.md 15.6 package 31; sections 9.3, 13.3, 13.7
- Changed: `game/src/tools.rs` and `game/src/tools/` (runner, sandbox, replay, bench, views); wiring in `game/src/core.rs`, `shell.rs`, `main.rs`, `scene.rs`; `ui/src/debug/overlay.rs`, `ui/src/debug/panel.rs`, `ui/src/screens/sandbox.rs`; tests beside each
- Verified: `cargo fmt --check` clean; `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked` 2,150 passed, 0 failed, 2 ignored (50 new); `python3 context/check.py` OK. Not run: bench budgets 5 to 7 on a real display and GPU, replay and sandbox on screen, two-machine `--debug-corrupt` (AC3)
- Open: gaps G31-1 (`ai` placement R8.34 is private; sandbox carries a copy), G31-2 (escape menu lacks "Leave replay"), G31-3 (replay walk written again in `game`, harness not a dependency); readings R31-a to R31-r in the PR body

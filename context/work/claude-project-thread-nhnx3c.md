# Build package 31: debug tools, sandbox, bench scene, replay, fault injection

- Branch: `claude/project-thread-nhnx3c`. PR: not opened yet. Stacked on package 30's branch `claude/project-thread-2mzmm2` (PR 73, itself on PR 69's `claude/project-thread-vdessk`); retarget to `main` once both merge.
- State: built and committed locally (game: tools.rs with replay, sandbox, bench, runner, views; core, shell, main, scene wiring; ui: debug overlay, debug panel, Sandbox screen); not pushed.
- Next action: the main session reviews, writes the log entry, pushes and opens the PR.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: 2026-12-11, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` (2150 passed, 0 failed, 2 ignored); `python3 context/check.py` passed.

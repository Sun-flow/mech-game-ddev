# Build package 30: online play in the game

- Branch: `claude/project-thread-2mzmm2`, stacked on package 29's branch `claude/project-thread-vdessk` (PR 69, not merged yet). PR: not opened yet.
- State: built and tested locally, not pushed. `Online` in `crates/game/src/transport.rs` owns the transport, made fresh per hosting or connect with the relay setting in effect, dropped on its own thread when replaced or after 6 s without a network session; every command reaches the session; tests in `transport/tests.rs` and `core/tests/online.rs` (two games on one in-memory network; one ignored test over the real network). A separate commit makes the frame lay the interface out with `run_pass`, without which the Join panel never read the clipboard. Scope from SPECS.md 15.6 row 30: the network transport wired into `game` (`crates/game/src/transport.rs` and the calls in `core.rs`), hosting and joining, network diagnostics; sections 7.1, 7.3, 7.6, 7.11, 10.9, 12.11, 13.2.
- Next action: push, open the pull request stacked on PR 69; run the ignored test `real_network` on treemom's machine.
- Tried and ruled out: the real-network test cannot run in a cloud session (the network library's hosts are refused).
- Waiting on treemom: nothing.
- Last verified: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --workspace --locked`, 2,100 passed, 0 failed, 2 ignored; `python3 context/check.py` OK; 2026-12-11.

# Build package 30: online play in the game

- Branch: `claude/project-thread-2mzmm2`, stacked on package 29's branch `claude/project-thread-vdessk` (PR 69, not merged yet). PR: not opened yet.
- State: claimed. Scope from SPECS.md 15.6 row 30: the network transport wired into `game` (`crates/game/src/transport.rs` and the calls in `core.rs`), hosting and joining, network diagnostics; sections 7.1, 7.3, 7.6, 7.11, 10.9, 12.11, 13.2.
- Next action: tests first for the transport seam, on the in-memory transport; then the network transport behind it.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: not yet.

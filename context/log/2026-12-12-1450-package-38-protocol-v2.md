# Package 38: protocol version 2

- Date and who: 2026-12-12, an Opus agent at high effort (Standard tier), run by the package 38 thread
- PR and branch: [PR 107](https://github.com/Sun-flow/mech-game-ddev/pull/107), `claude/project-thread-k8uauk`
- Input: `SPECS.md` 16.11, package 38; treemom asked for packages 37 to 44 to start (project thread, 2026-12-12)
- Changed:
  - `protocol`: `PROTOCOL_VERSION` 2; `Lobby`, `Welcome` and `Start` take `walls` 0 to 8 and `layout` 0 to 3; `Digest` gains `board` (0 to 4) after `attempt`; the match file gains `placings` right after the `outcome` byte and takes `walls_in_use` 0 to 8; the events `battle_started`, `digest_sent`, `mismatch` and `round_result` gain `board`, `round_result` gains `points` (null outside a free-for-all), `match_ended` gains `placings`, and the event `pairings` is new; the mismatch report gains `board`.
  - `gamelog`: `json.rs` writes the new fields and event; reading a report back needs `board`.
  - `session`, `game`, `harness`: callers pass `board: 0`, no points and empty placings, and tests expect version 2. No behaviour of the new modes is built.
- Player-facing: none yet; the modes reach players with packages 39 to 43.
- Compatibility: `protocol`, `match-file`, `events`, `report`
- Verified: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` (2,418 passed, 0 failed, 2 ignored; 2,441 after merging package 37), `python3 context/check.py` OK, Linux, 2026-12-12. Golden digests unchanged.
- Open:
  - Readings to confirm in `SPECS.md` 13.3, 13.4 and 16.9: `placings` sits right after the `outcome` byte; `points` is written as null and `board` as 0 outside the modes that use them; a 0.2.0 mismatch report no longer loads in `mech-harness compare`.
  - For package 41: one report per differing board needs the board in the report's file name, and `digest_received` and `battle_ended` carry no `board`, so four boards cannot be told apart in the log. Both need a spec line first.
  - Package 37 also edits `protocol/src/hash.rs` and `match_file.rs`; whichever merges second resolves the overlap, including the `is_layout` and `is_walls_setting` checks.
  - For packages 39 and 41: the `last` digest per board, the board check against the round, the host's 16 KiB/s limit, and the hashes `mgd/pairs/1`, `mgd/board/1`, `mgd/ainonce/1`, `mgd/bans/1`.

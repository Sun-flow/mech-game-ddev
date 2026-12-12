# Package 37: the larger-battle layouts, wall layouts 7 and 8, and two benchmark scenarios

- Date and who: 2026-12-12, written by a Fable agent at medium effort (moved up from Standard while treemom allowed Fable more freely), read by an Opus agent at high effort, closed by the thread "Build the larger battles modes".
- PR and branch: see the pull request of `claude/project-thread-xekqve`.
- Input: treemom's message of 2026-12-12 starting packages 37 to 44 (`SPECS.md` 16.11).
- Changed:
  - `crates/sim/src/data/layouts.rs`: layouts `ffa-4` (2) and `rr-8` (3) as 16.1; wall layouts 7 and 8; `WallLayoutId::MAX` is 8; `LayoutRow::allows_walls` and `random_wall_layout` (R16.1). Every `rr-8` seat holds the planning-frame zone x 0 to 480 with the duel slot 0's camera.
  - `crates/sim/src/data/constants.rs`: points that win a free-for-all (3,000), most kinds banned (4).
  - `crates/protocol/src/hash.rs`: `random_wall_layout` and `walls_in_use` take the layout; for the duel the result is R7.10 unchanged. `match_file.rs`: `walls_in_use` 0 to 8 but 6. Callers in `session` and `harness` updated.
  - `crates/ai/src/placement.rs`: R8.34 along the zone's longer side (16.2); the duel is unchanged.
  - `crates/sim/src/scenario/`: `ffa4-3000` through `build`, `rr8-4000` through the new `build_boards` (four boards). Not yet in `names()`, the harness, bench or golden file (package 44).
  - Duel-only loops over wall layouts kept at 1 to 5 in sim, ai, ui, game and harness.
  - `SPECS.md` 16.9: the readings of the two scenarios pinned (66 per row, quarter turns, the boards, every tech, seed 1).
- Player-facing: none (no screen offers the modes yet).
- Compatibility: none for duels: golden digests unchanged. A `test-8` match with walls on now has no walls (R16.1).
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked` 2,430 passed, 0 failed, 2 ignored; `python3 context/golden_digests.py` 795 lines match; `check.py` passed. Linux only; Windows by CI.
- Open: the `SPECS.md` 16.9 commit came after the code, as the readings surfaced in the second reading; treemom to confirm them. A duel or `test-8` match file naming wall layout 7 or 8 is accepted and replayed with those walls clipped to the duel arena (no writer makes one); the replay guards check only the range. Package 38 (PR 107) also edits `hash.rs` and `match_file.rs`: the second to merge resolves it. For 39 to 41: a board is the pair's players kept from an `rr-8` match; the half turn of R16.6 is not built. For 43: the lobby's wall list should follow `walls_allowed`; layout and wall names go in `ui`'s text table.

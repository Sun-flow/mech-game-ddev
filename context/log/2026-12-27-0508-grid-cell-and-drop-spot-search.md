# The uniform grid's cell at 100, and a drop spot search that reuses a row's answer

- Date and who: 2026-12-27, Claude (Fable 5.2) for treemom
- PR and branch: opened with this entry, `claude/project-thread-2nxi8c`
- Input: treemom, project thread, 2026-12-27 04:39 UTC: find what is worked out and not used, or worked out more than once, in play and in tests
- Changed: `SPECS.md` 8.4 (the cell size, an implementation value, is 100); `crates/sim/src/state/grid.rs` (`CELL_SIDE`); `crates/render/src/world/debug.rs` and its test (the debug view's copy of the cell size); `crates/session/src/draft/plan/drop.rs` (`nearest_free_centre` keeps the answer of the last row searched on each side of the centre, and gives it again for a row the same obstacles reach)
- Player-facing: none
- Compatibility: none
- Verified: two matches of AI players (`mech-harness play`, a duel of 6 rounds and `ffa-4` of 5) give byte-identical match files before and after; `cargo test -p sim --lib` 1,272 passed; `cargo test -p session --lib draft` 144 passed; `cargo test -p render debug` passed; `cargo clippy -p sim -p session -p render --all-targets` clean; `python3 context/check.py` passes. The whole gate and the golden digests are GitHub's (A259).
- Measured: with the grid's cell at 100 the tick of a 6-round duel of AI players takes 10% fewer instructions (callgrind, with the distance fields filled only when read) and `mech-bench steps` is unchanged; `r8_25_a_pack_with_no_room_is_faded_and_says_so` of `ui` takes 5 s in place of 34 s, and the drop tests of `session` under 1 s together.

## Found and not changed here

| Where | What | Why not here |
| --- | --- | --- |
| The state digest (`SPECS.md` 6.5) | It holds every cell of every distance field. With the fields filled only when read, the digest every 30 ticks is 68% of a match of AI players, the tick 30% | It changes every digest: treemom's choice |
| `create_battle` and step 1 of tick 0 | Team 0's field is filled twice from the same positions; `first_targets_on_board` builds every field, moves the units and builds them again | Gone once fields are filled only when read (branch `claude/project-thread-4nuqiy`) |
| `movement/walk.rs` | A unit's effective stats are copied five times a tick and once for each neighbour, and its beacon point is worked out twice | That branch changes the file; about 1% of a small battle's tick |
| `render`'s `Memory::first_targets` | The Build screen clones the match state every frame to ask whether the targets are still those of the last frame | Small; no measurement on a real machine |
| `render/src/world/debug.rs` | It repeats the grid's cell size, which `sim` keeps private | Left as it was built |

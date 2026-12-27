# A drop spot search that reuses a row's answer

- Date and who: 2026-12-27, Claude (Fable 5.2) for treemom
- PR and branch: opened with this entry, `claude/project-thread-2nxi8c`
- Input: treemom, project thread, 2026-12-27 04:39 UTC: find what is worked out and not used, or worked out more than once, in play and in tests
- Changed: `crates/session/src/draft/plan/drop.rs` (`nearest_free_centre` keeps the answer of the last row searched on each side of the centre, and gives it again for a row the same obstacles reach)
- Player-facing: none
- Compatibility: none
- Verified: `cargo test -p session --lib draft` 144 passed; `cargo test -p ui --lib` for the two "No room" tests passed; `cargo clippy -p session --all-targets` clean; `python3 context/check.py` passes. The whole gate is GitHub's (A259).
- Measured: `r8_25_a_pack_with_no_room_is_faded_and_says_so` of `ui` takes 5 s in place of 34 s, and the drop tests of `session` under 1 s together.
- Tried and taken out: the uniform grid's cell at 100 in place of 50. It takes 10% off the tick of a small battle, where the two rebuilds of a tick go over every cell of the board, but `mech-bench` reads 6% more for `rr8-4000` and 8% more for the slowest tick of `summoners-200`, which sits at its limit. A grid over the units' bounding box only would keep the gain without that cost; not built.

## Found and not changed here

| Where | What | Why not here |
| --- | --- | --- |
| The state digest (`SPECS.md` 6.5) | It holds every cell of every distance field. With the fields filled only when read, the digest every 30 ticks is 68% of a match of AI players, the tick 30% | It changes every digest: treemom's choice |
| `create_battle` and step 1 of tick 0 | Team 0's field is filled twice from the same positions; `first_targets_on_board` builds every field, moves the units and builds them again | Gone once fields are filled only when read (branch `claude/project-thread-4nuqiy`) |
| `movement/walk.rs` | A unit's effective stats are copied five times a tick and once for each neighbour, and its beacon point is worked out twice | That branch changes the file; about 1% of a small battle's tick |
| `render`'s `Memory::first_targets` | The Build screen clones the match state every frame to ask whether the targets are still those of the last frame | Small; no measurement on a real machine |

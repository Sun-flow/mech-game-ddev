# Cleanup follow-ups, group 1: treemom's answers on record, narrower public items, unused dependencies, the Tab walk

- Date and who: 2026-12-13, a Claude Opus 5.5 agent at high effort for the code and a Claude Fable 5.2 session for the record, for treemom
- PR and branch: see the pull request of `claude/project-thread-ra550j`
- Input: treemom's answers on the cleanup proposals page, 2026-12-13 ([decision note](../decisions/2026-12-13-cleanup-proposals.md)); this group builds Q289, Q291 and Q292
- Changed: `SPECS.md` first: A132 in section 3 with Q287 to Q304, and 5.1 says a row is a ceiling (Q291). `context/`: the decision note, eighteen rows in `questions-answered.md`, two Later items in `todo.md`.
  - Q292: `ui/src/base/access/harness.rs` loses `Checks::TAB_AT_EVERY_SCALE`; the debug-tools checks of Battle and Round result and three Settings tests walk the Tab order at every fifth scale, as every other screen does. Layout and target sizes are still checked at all 126 scales.
  - Q291: the tests of section 5.1 (`harness/tests/workspace.rs`, `ai/tests/ground_rules.rs`) check "at most" a crate's row; `camera/tests/isolation.rs` checks its manifest parser on `render`'s manifest. Removed from manifests: `tracing` in `protocol`, `ai`, `bench`, `harness`, `session` and `camera`; `net` in `harness`; `serde` in `gamelog` and `settings`; `ai` in `game`; `bytemuck` in `render`. `Cargo.lock` lost only those lines.
  - Q289: about 760 lines of `pub` items in ten crates became `pub(crate)` (604 in `ui`, 107 in `sim`, 38 in `gamelog`); re-exports no crate used were dropped; six items only tests use are compiled for tests only; `ScreenContext::text` in `ui`, which nothing used, is deleted.
- Player-facing: none
- Compatibility: none
- Verified: on Linux on top of `main` with the cleanup merged: `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass; `cargo test --workspace --locked`: 2,481 passed, 0 failed, 2 ignored; `python3 context/golden_digests.py`: OK, unchanged; `python3 context/check.py`: OK. `cargo test -p ui` went from 4 min 53 s to 4 min 47 s: the layout checks at 126 scales, not the Tab walk, are what takes the time. Not run: Windows.
- Open: `bytemuck` is now used by no crate, and cargo warns about its entry in the root manifest; section 2.2 still lists it, so it stays until treemom says. Narrowing found far less dead code than hoped: one function. Groups 2 to 5 of the answers follow in their own pull requests.

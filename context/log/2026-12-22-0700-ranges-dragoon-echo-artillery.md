# Ranges: Dragoon 120, Echo 200, Artillery 400

- Date and who: 2026-12-22, Claude (Fable, medium effort) for treemom; the diff read a second time by Opus at high effort
- PR and branch: the pull request of `claude/project-thread-45bvit`, cut from package 55's branch (pull request 182) at `647a606d`, which merges first
- Input: treemom, project thread, 2026-12-22: "i want to normalize ranges a bit", then "bring dragoons to 120, echo to 200, artillery to 400" ([decision note](../decisions/2026-12-22-ranges-dragoon-echo-artillery.md), A214).
- Changed: `SPECS.md` 12.1 (the three ranges), 12.14 rule 10, 12.16 (six numbers of the AI's counter table, from the matrix run again), and a dated sentence where 17.9 and 18.2 cite the Echo's old range; the row of A214 in `SPECS-decisions/`; `crates/sim/src/data/units.rs` and `roles.rs`; the tests that pinned the old numbers in `sim`, `ai` and `ui`; the [balance entry](../balance/2026-12-22-ranges-dragoon-echo-artillery.md); Q453 and Q454 in [open-questions/ranges.md](../open-questions/ranges.md).
- Player-facing: `patch-notes/2026-12-22-0700-ranges-dragoon-echo-artillery.md`: three Changed, Balance rows, one per range.
- Compatibility: sim
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test --no-fail-fast` 3,425 passed, 0 failed, 2 ignored (Linux, 2026-12-22), and the `ui` tests touched after it run again; `python3 context/golden_digests.py`: 2,146 lines changed, as a branch with `Sim: yes` may; `mech-harness balance` `mixes` at 2,000 and 4,000 gold, the counter suite, `matrix` and `techs`, reports kept with the project's files as `balance/ranges-2026-12-22/`.
  Not run: Windows (CI runs it), `mech-bench`, and the game on a screen.
- Open: Q453, `dragoon-v-ranger` misses its band at 56%; Q454, the Echo's line in the balance formation (its place on the AI's long-range list was settled by A215, in the next entry).
  The Units guide still says the Dragoon fires "at medium range", which 120 no longer is among the ranged kinds; the wording waits for treemom.
  The game version is raised by the 0.7.0 release.

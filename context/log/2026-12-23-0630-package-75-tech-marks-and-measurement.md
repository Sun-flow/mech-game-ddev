# Package 75: the marks, card texts, golden scenarios and measurement of the seven new techs

- Date and who: 2026-12-23, Claude (Opus 5.6 at high effort) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/198, `claude/project-thread-9n1zhj`
- Input: treemom's tech list of 2026-12-22 (brief B0.22), and package 75 of `SPECS.md` 21.16.
- Changed: `SPECS.md`, before the code: the marks and the unit card's states of section 21.6 moved into 10.6 and 12.9, with where the haste chevrons stand and how large they are; the seven `tech-` scenarios in 13.8.
  `crates/render`: `world/state_marks.rs` draws the dashed outline, the filling health bar, the shroud's ring, the second hexagon and the haste chevrons.
  `crates/ui`: the unit card names the seven states.
  `crates/sim`: `scenario/new_techs.rs`, one golden scenario per tech, and a test that each shows its tech at work; no rule or number changes.
  Two older tests that took `ffa4-1` as the last scenario now look for it by name.
- Player-facing: `patch-notes/2026-12-23-0630-package-75-tech-marks-and-measurement.md`: the marks, and the states on the unit card.
- Compatibility: none
- Verified: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean; every workspace test, 3,981 passed, 0 failed, 2 ignored (Linux, `main` with pull request 194 merged in); `python3 context/golden_digests.py`: the 1,229 lines of the base's scenarios match, and the seven new scenarios are not compared.
  On a virtual screen with the card screens in: each mark, the card's states, the techs in the Units guide, and a Bruiser's nine tech tiles, which stand in two rows (seven and two) and fit in its info box.
  `mech-bench`: budgets 1 to 4 and 10 to 12 hold.
  Budget 13 (`rr8-4000`, limit 12 ms) went over in most runs in this cloud container, for the released 0.6.1 too: the best of five runs is 11.0 ms for 0.6.1, 11.2 before the new techs and 11.4 on this branch, and the worst 15 to 17 for all three.
  So the container is too slow and uneven to judge it, and the techs and cards add about 0.4 ms at the best.
  `mech-harness balance`, the four suites on the same simulation code as this branch: the tables are in the pull request.
  Every new tech but one meets the target of `design/balance-testing.md`, more than 3 points against at least one army; Regeneration on the Seeder adds nothing.
  `counters.json`: 19 of 21 checks met; the two misses, `dragoon-v-ranger` (62%) and `melee-v-shield` (50%), field none of the new techs.
  Not run: Windows (CI runs it).
- Open: P75.1 to P75.5, readings of the marks; P75.6 and P75.7, Regeneration's rate on the Sentinel and its place on the Seeder, on a decision page for treemom.

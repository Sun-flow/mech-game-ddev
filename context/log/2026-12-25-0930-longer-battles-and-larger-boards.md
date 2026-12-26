# Battles last twice as long, on larger arenas

- Date and who: 2026-12-25, a cloud session of an agent, run for treemom; the tests were brought up by five agents on the same model and the diff was read a second time by an agent on the next model down.
- PR and branch: the pull request of `claude/project-thread-h7j5dn`.
- Input: treemom, 2026-12-25: "matches end very quickly", then that a battle should last more ticks and be sped up on screen at will; her choices "All actions take 2x as long", no gap, boards about 40% larger in every mode, and that 0.7.0 waits for it ([decision](../decisions/2026-12-25-longer-battles-and-larger-boards.md), A253, Q477).
- Changed:
  - `SPECS.md`, first: 12.1, 12.3, 12.4, 12.5, 12.13, 16.1 and the worked examples of 8.13; the longest battle wherever it is named; 10.1, attack rates with up to three decimals; 12.16 and 12.19, the AI's two tables measured again; R8.2, how the field is filled; 9.3 and 13.8, what the benchmark runs hold now.
  - `crates/sim/src/data/`: every kind's attacks per second, projectile speed and move speed halved; Rapid Fire, Frenzy and Ranged Spawns; the longest battle 5,400 ticks; the arenas, zones and walls at 25/18; `roles.rs` and `tech_worth.rs`.
  - `crates/sim/src/field/distance.rs`: a field is lowered in passes down and up the grid until no cell changes, in place of the queue search.
    The values are those of R8.2: tests compare them with the rule written out on 400 small arenas and on the duel arena, and 12 recorded matches gave the same digests with either.
    On the larger arenas the queue search took 5.4 ms a rebuild, over budget 10's 3 ms.
  - `crates/sim/src/scenario/`, `crates/harness/src/scenarios.rs`: the golden and benchmark scenarios stand on the new arenas; `beacon-1`, `summoners-1` and `third-1` are placed again so that each still shows what section 13.8 says; the benchmark scenarios' golden runs are 600 ticks, from 300.
  - `crates/protocol`, `crates/settings`: the longest battle's choices 180, 240 and 360 s, 180 to start; a remembered 90 or 120 becomes 180.
  - `crates/ui`: `attack_rate` writes up to three decimals; Rapid Fire's and Frenzy's texts.
  - Tests in every crate: each pinned number worked out again from the spec, none removed or loosened; where a scenario no longer showed what its test's name says, its places or run length changed.
  - The card balance pass (`claude/project-thread-34vl4v`, A254 and A255) is merged into this branch at treemom's coordinator's word, so that it merges first: worked example 25, section 12.19 and five test files settled by hand, with its card numbers at this branch's pace.
- Player-facing: [patch notes](../../patch-notes/2026-12-25-0930-longer-battles-and-larger-boards.md): six rows, Changed: Balance three, Match two, Screens one.
- Compatibility: sim
- Verified, on Linux:
  - With the card balance pass merged in: `cargo fmt --check`, clippy and `cargo test`: 4,227 passed, 0 failed, 2 ignored.
  - `python3 context/check.py` passes.
  - 40 matches of `mech-harness play`, hard against hard, seeds 1 to 40: a battle of median length lasts 45.1 s (22.4 s on `main`), nine in ten end within 69.1 s, none of 334 ran out of time.
  - `mech-bench`, in turns with `main`'s: every line ok and none slower than `main`'s; budget 10 at 1.1 ms of 3, budget 13 at 5.4 to 9.1 ms of 12, `summoners-200` slowest tick 10.9 to 11.7 ms of 16 (`main` 11.8 to 12.8); not on reference hardware.
  - `mech-harness balance`: the matrix, the counter suite (18 of 25, 23 before), `mixes --seeds 300` and `techs`, the last two again with the card balance pass merged in; the reports are with the project's files as `balance/longer-battles-2026-12-25/`.
  - `python3 context/golden_digests.py` against `main` at `919d16c1`: 4,199 lines of the digests changed, as a branch that changes the simulation expects.
  - On a virtual screen, a match against the AI: the lobby's longest battle reads "3 min", the shop's stat block shows the Rangers' 0.375 attacks per second, the Build screen shows the larger zone, and the battle clock counts down from 3:00.
  - Not run: Windows; a free-for-all or a round robin on a screen; a join; budgets 5 to 7.
- Open:
  - Q478 to Q480, the benchmark runs' length, the counter checks newly missed and how a level's gain in DPS is rounded, were answered on 2026-12-26 and built on this branch: [log entry](2026-12-26-2110-chaff-and-true-dps.md).
  - Effects with a fixed length a hit (slow, freeze, marks, grounds) now cover half as much of a battle, and effects counted a second gain; cards and techs were not tuned for it.
  - The card worths of section 12.18 are measured at the old pace; the card balance thread measures them again once both branches are in.
  - The game version is raised by the release, which this change needs before it reaches players.

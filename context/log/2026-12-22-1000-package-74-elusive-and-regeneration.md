# Package 74: Elusive, the Scout's dodge, and Regeneration

- Date and who: 2026-12-22, Claude (Fable at medium effort, then Opus 5.6 from the spec move on, as treemom allowed while Fable's usage ran out) for treemom; the diff read a second time by Opus at high effort
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/190, `claude/project-thread-jsvcw7`
- Input: treemom's tech list of 2026-12-22 (brief B0.22) and her answers Q458 and Q461 ([decision note](../decisions/2026-12-22-new-techs-and-summoner.md), A227); `SPECS.md` 21.3, 21.5 and 21.16, package 74.
- Changed: `SPECS.md`: the rows of techs 41 to 47 in section 12.3 with every count of 47 techs (shared with package 73, which holds the same three commits); R21.7, R21.8 and R21.11 moved into section 8.5, with their places in R8.8, R8.11 and sections 6.4 to 6.6 and their numbers in 12.4.
  `crates/sim`: the seven rows of `data/techs.rs`; the dodge in `attack/evasion.rs`, asked by flying shots, instant shots and melee blows; `attack/regeneration.rs`, last in step 4; the unit fields `elusive` and `shrouded`.
  `crates/ui`: the seven names, effects and letters its arrays need, and two tests' counts; `crates/protocol`: the largest round plan, 494 bytes at most with five packs.
- Player-facing: `patch-notes/2026-12-22-1000-package-74-elusive-and-regeneration.md`: two New techs, and that every player needs this version.
- Compatibility: sim
- Verified: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean; every workspace test, 3,449 passed, 0 failed, 2 ignored (Linux, 2026-12-22, `main` merged in); `python3 context/golden_digests.py`: 2,121 lines changed, declared.
  AC137's second half: the end tick, event count, generator, and every unit's position, HP, damage, kills and experience of 68 golden scenarios compared between `main` and this branch; only `techs-scout`, `techs-sentinel`, `techs-bruiser`, `techs-dragoon` and `techs-seeder`, whose players own a new tech, end differently.
  Not compared that way: `duel-2000` and `ffa-5000`, and `rr8-4000`, `rr8-1` and `third-1`, which the harness builds.
  Not run: Windows (CI runs it), the benchmark and the balance suites (package 75).
- Open: techs 41 to 43, 45 and 46 do nothing until package 73 merges, though the shop sells them, so no build is made between the two merges.
  Whichever of the two merges second puts `elusive` and `shrouded` after package 73's fields, calls Regeneration after its step 4 timers, and tests that a Scout dodges a counterattack.
  The marks, the unit card lines, the golden scenario of each tech and the measurement are package 75's; an info box with nine tech tiles has not been seen on a screen.

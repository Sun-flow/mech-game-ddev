# Package 73: the Berserker's and the Bruiser's new techs

- Date and who: 2026-12-22, an agent session for treemom; the rules' code written by Fable, the last tests and the close-out by Opus 5.6 as treemom allowed that day when Fable's usage ran out; the diff read by a second agent, Opus at high effort
- PR and branch: [pull request 189](https://github.com/Sun-flow/mech-game-ddev/pull/189), `claude/project-thread-na81hi`
- Input: `SPECS.md` 21.1, 21.2, 21.4, 21.6 and row 73 of 21.16, from treemom's list of 2026-12-22 and her answers of A227 ([decision note](../decisions/2026-12-22-new-techs-and-summoner.md)).
- Changed:
  - `SPECS.md`, in commits before the code: R21.1 to R21.6, R21.9 and R21.10 moved into 6.4 to 6.6, 8.3 to 8.8, 12.4 and 12.14 ("Moved by package 73" in section 21 lists the places); domain rule 11's exception in `context/domain.md`.
  - `sim`: seven unit fields in the state and the digest; `attack/damage.rs` (which blows strike, the amount's order, the fall, the shares of HP, Toxic Skin's roll); `attack/counters.rs`, new, for Retribution at the end of steps 5, 6 and 7; the timers of step 4; haste; intangible units left out of targets, shots, areas and grounds; the fire of a ground on its own side now goes through the one damage function. Tests in `attack/new_techs_tests.rs`.
  - Three commits shared with package 74, the same on both branches: rows 41 to 47 in 12.3 and the data table, their names and effects in `ui`, and the tests that count techs.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0930-package-73-berserker-and-bruiser-techs.md): the five techs.
- Compatibility: `sim`. The game version must be raised before a zip reaches players.
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean before the last shared commit, which changes numbers in two tests only. `cargo test`: 3,470 passed, 2 failed, 2 ignored; the two were `ui` tests that count techs, and both pass with that commit, run on their own. `python3 context/check.py` passed. The outcome of all 69 scenarios against `main` (tick, generator, and each unit's HP, place and statistics): 66 the same; `duel-2000`, `techs-berserker` and `techs-bruiser`, whose players own the new techs, differ. Not run: `golden_digests.py` locally (CI does), `mech-bench`, the balance suites, Windows, the game on a screen.
- Open:
  - Elusive and Regeneration can be bought and do nothing until package 74 merges.
  - Six readings for treemom in [P73.md](../open-questions/P73.md).
  - AC147 is covered for armour and Bulk Up; the mark, armour loss, Last Stand, the shield and acid join its test with their packages.
  - Package 75: the marks, unit card lines, golden scenarios, the benchmark and the measurement. A reviving unit shows neither "Frozen" nor its look until then, as the screen reads `frozen_ticks`.

# Package 55: the Echo as one unit, and Chaff Bay, the Sentinel's sixth tech

- Date and who: 2026-12-22, an agent session for treemom; written by an agent at medium effort and read by a second, lower-tier model
- PR and branch: [pull request 182](https://github.com/Sun-flow/mech-game-ddev/pull/182), `claude/project-thread-w4t6ms`
- Input: `SPECS.md` 18.2, 18.3 and row 55 of 18.13, from treemom's answers to Q426 and Q427 ([decision note](../decisions/2026-12-21-playtest-3.md)), and her word in the project thread on 2026-12-22 to build packages 54 to 61.
  Then her four answers on the page "Package 55: the Echo's numbers and Chaff Bay", 2026-12-22 ([decision note](../decisions/2026-12-22-package-55-echo-and-chaff-bay.md); A212, A213): the Echo's set of 1,800 HP, 280 damage and splash radius 25; Chaff Bay's count kept at 5; every death leaves the Chaff; the name kept.
- Changed:
  - `SPECS.md`, in commits before the code: R18.2 and R18.3 moved into 6.5, 7.2, 8.7 (R8.10, a fourth kill effect), 8.8, 9.3, 10.15, 12.1 to 12.4, 12.7, 12.13, 13.5, 13.8 and 17.1; 12.16's counter table from the matrix run again.
  - `sim`: the Echo's rows, finally 1,800 HP, 280 damage, 1.0 attacks per second and splash radius 25 (A212; first built as 1,600, 240 and 20); tech 40 `chaff_bay` and its count in the constants; `data/chaff_bay.rs`, the 20 offsets; the kill effect in `projectile/kill_effects.rs`, sharing Scavenge's way of creating a Chaff; 40 tech levels a kind in the state; `kinds-striker-vs-sentinel` owns Chaff Bay; eight cells of `data/roles.rs`: the Echo against the Shield, the Sentinel, the Chaff and the Skirmisher, and each of them against the Echo.
  - `harness`: the suite file `suites/chaff-bay.json`. `ui`: the pack's name, the guide's sentence, the tech's name, letters and effect.
  - Pins worked again from the spec in `ai`, `protocol`, `game` and `harness` tests; the wide placement pin of `game` now leaves the Echo out and was recorded on `main`'s code.
  - After her answers: `SPECS.md` 12.1, 12.13, 12.16, 17.1 and 18.2 first; then the data row and the pins worked again in `sim` (`data/units.rs`, the delayed blast's test), `harness` (a level 2 Echo's HP), `ui` (the guide's stat lines) and `ai` (the order of R19.18 against Sentinels and Chaff, which the Echo joins); four of the package's questions moved to the answered ones.
  - `context/`: the balance entry, `design/balance-testing.md` and `balance/README.md` name the new suite and data file.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0500-package-55-echo-and-chaff-bay.md): the Echo as one unit with its four numbers, Chaff Bay, the AI's reading of the Echo against four kinds.
- Compatibility: `sim`. The game version must be raised before a zip reaches players; the `tech` field allows 40, the protocol version is unchanged (the last question of this package's file).
- Verified: on the final code, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test` 3,375 passed, 0 failed, 2 ignored. `python3 context/golden_digests.py`: 2,139 lines changed, as a `Sim: yes` branch may. `python3 context/check.py` passed. After merging `main` with packages 56 to 60: format and lint clean, and the tests of `harness`, `game`, `ui`, `protocol`, `gamelog` and `ai` again (1,563 passed, 0 failed); `sim` did not change in that merge. Before her answers, on the first numbers: 3,277 passed, 0 failed, 2 ignored. Not run: Windows; the game on a screen.
- Open:
  - The Echo's worth per 100 gold, `mixes` with 1,000 seeds at 2,000 gold and 500 at 4,000, on the final code: -1.4 and -1.3, inside the band of -2.0 to 2.0 (her first set: -3.0 and -2.1; `main`: -4.1 and -2.5); its five counter checks pass.
  - Chaff Bay stays at 5 by her choice, though in `techs` it adds 6 points of margin for its 200 gold, where 200 gold of Sentinels adds 32.
  - The counter table's matrix with the final numbers is `balance/ai-counter-table-2026-12-22/matrix-echo-1800.md` with the project's files: the Echo now beats Sentinels and Chaff and draws with Skirmishers there.
  - Counter suite on the final code: 20 of 21 bands, as on `main`; `melee-v-shield` still misses.
  - `mech-bench` on the final code: every budget holds; budget 13, the nearest to its limit, read 9.2 ms of 12.
  - Five readings of this package's file in `context/open-questions/` still wait for treemom.
  - The reports are kept with the project's files as `balance/playtest-3-package-55-2026-12-22/`.

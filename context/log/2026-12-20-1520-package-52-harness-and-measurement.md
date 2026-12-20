# Package 52: the harness for playtest 2, the golden scenario and the balance measurement

- Date and who: 2026-12-20, Claude (Fable 5.2 agents at medium effort wrote it; an Opus 5.5 agent at high effort read the diff), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/161, `claude/project-thread-k76unc`
- Input: `SPECS.md` 17.13, package 52 (17.11, 17.12, AC96); treemom's word of 2026-12-20 to carry on through the night and take small readings.
- Changed: `SPECS.md` first, in its own commits: the harness rules of 17.11 moved into sections 9.3, 13.5 and 13.8; the Seeder's dash in 10.4. Then:
  - `harness`: a pack in a suite file may carry a level and a flank; the `melee` reference army; `mixes` over fifteen kinds; the Echo's five counter checks; the Berserkers of `berserker-v-artillery` on the flank (A167); `mech-harness xp`; `play --starting-gold`; the golden scenario `third-1`, with pack and tech levels, the Echo, the Seeder, poison, burn and freeze.
  - `session`: `Session::start_ai_only_match_with`, for the flag.
  - `ui`: the Draft/ban detail line writes the Seeder's damage as a dash.
  - `context/golden_digests.py`: a scenario its base does not list is new and is not compared; `context/test_golden_digests.py`.
  - `context/deliverables/final-review.md`: section H, the third milestone's results on Linux.
  - `context/open-questions.md`: Q399 to Q410, the numbers and checks that miss; `context/todo.md`: packages 45 to 53 ticked.
- Player-facing: 1 row in `patch-notes/2026-12-20-1520-package-52-harness-and-measurement.md` (Screens)
- Compatibility: none. No game number changed; the older golden digests match the base.
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt and clippy pass; 3,084 passed, 0 failed, 2 ignored. `python3 context/check.py` passes. `python3 context/golden_digests.py`: 1,091 older lines match, `third-1` is new. `mech-bench`: budgets 1 to 4 and 10 within limits. Not run: Windows; AC95 on screen; tech levels 2 and 3 in the balance suites.
- Open: AC96 is not met: the counter suite exits 1 with 14 of 20 bands. Q399 to Q410 wait on treemom, on a decision page; a number she changes follows `context/balance/README.md` in a pull request of its own. The readings in the notes of 17.9 and 17.11 wait on her too.

## Measurement

The reports are outside the repository, and their tables before and after are in the pull request (AC96).

| Measure | Target | Before section 17 | Now | Hit |
| --- | --- | --- | --- | --- |
| Spread of worth at 2,000 gold, first 13 kinds | 1.0 or less | 1.66 | 1.09 | false |
| The same at 4,000 gold | 1.0 or less | 1.10 | 0.88 | true |
| Older kinds inside -2.0 to 2.0, against the first 13 | all | 8 of 13 | 13 of 13 | true |
| Echo's worth, 2,000 and 4,000 gold | -2.0 to 2.0 | new | -4.6, -3.1 | false |
| Seeder's worth | -2.0 to 2.0 | new | -7.5, -4.5 | false |
| Counter bands met | all | 10 of 15 | 14 of 20 | false |
| New techs adding more than 3 points, on an army that wins about half | 8 of 8 | new | 7 of 8 | false |

## Second reading

No defect in the game.
Fixed after it: the flank's distance took the far side of a line that the seed had moved; a flank pack with no place was left out while its gold counted, and is now an error; the `xp` tests are worked by hand; `third-1` has techs above level 1 and checks that fire did damage.
The measurement was corrected with it: the Echo's and the Seeder's techs were first measured on armies that lost every battle, and were measured again on armies that win about half.

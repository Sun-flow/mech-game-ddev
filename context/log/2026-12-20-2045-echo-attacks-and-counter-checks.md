# The Echo attacks 0.6 times a second, and three counter checks changed

- Date and who: 2026-12-20, Claude (a Fable 5.2 agent), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/162, `claude/project-thread-k76unc`
- Input: treemom's answers of 2026-12-20 on the page of package 52's misses, Q399 to Q410 ([decision note](../decisions/2026-12-20-playtest-2-balance.md)).
- Changed: `SPECS.md` first, in its own commit: the Echo's attacks per second 0.6 in sections 12.1 and 12.13 with its derived values, the guide's text in 10.15, the three checks in 13.5, notes in 17.4, 17.11 and AC96. Then:
  - `sim`: the Echo's row of `data/units.rs` and the two tests that pin it.
  - `ui`: the Units guide's text for the Echo and its test.
  - `harness`: `suites/counters.json`: `berserker-v-artillery` in the middle line; `shield-v-ranged` rewritten, with `shield-v-ranged-without` beside it; a new side B for `mixed-even`; a test for each.
  - `context/`: the decision note, decisions A184 and A185, ten rows moved to `questions-answered.md`, Q407 reworded, the [balance entry](../balance/2026-12-20-echo-attacks.md).
  - `patch-notes/2026-12-19-1310-package-46-echo.md`: its unreleased row gave the Echo's rate in words, corrected.
- Player-facing: no file of its own: the Echo is new in the coming version, so its unreleased row in `patch-notes/2026-12-19-1310-package-46-echo.md` is corrected to the new rate
- Compatibility: sim
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt and clippy pass; 3,086 passed, 0 failed, 2 ignored. `python3 context/check.py` passes. `python3 context/golden_digests.py`: 2,038 lines of the comparison changed, which is 1,019 of the 1,091 older digest lines, as `Sim: yes` declared; `third-1` is new. `mech-harness balance`: the counter suite, `matrix`, `techs` and `mixes` at 2,000 and 4,000 gold, table below. Not run: Windows; `mech-bench`; the game on screen, so the guide's new text has not been seen.
- Open: AC96 is still not met: the counter suite exits 1 with 19 of 21 bands. Q406 and Q407 wait on treemom. The Echo's worth is still outside its band. Three readings wait on her: the guide's wording "it fires only three shots every five seconds"; the armies of `shield-v-ranged` and the two bands, 65% or more with and 50% or less without, that stand for "does worse"; side B of `mixed-even`, chosen by measurement among armies the fit rates within 2.0 points of side A, as the side it replaces was rated even too and lost 95%.

## Measurement

The reports are outside the repository.
Worth is per 100 gold in `mixes`; a check's result is side A's win % and the value it lost.

| Measure | Target | Before | After | Hit |
| --- | --- | --- | --- | --- |
| Echo's worth, 2,000 and 4,000 gold | -2.0 to 2.0 | -4.6, -3.1 | -4.0, -2.6 | false |
| The Echo's five checks | all | 4 of 5 | 5 of 5 | true |
| `dragoon-v-echo` | win 65+, lost 15+ | 100 / 14 | 100 / 20 | true |
| `berserker-v-artillery`, middle line | win 65+, lost 15+ | 20 / 91 on the flank | 79 / 67 | true |
| `shield-v-ranged`: 2 Shields in front, 2 Strikers, 2 Rangers against 2 Sentinels, 5 Rangers | win 65+, lost 15+ | 0 / 100, the old armies | 91 / 64 | true |
| `shield-v-ranged-without`: 3 Sentinels for the Shields | win 50 or less | new | 25 / 96 | true |
| `mixed-even`: against 2 Dragoons, 1 Strikers, 1 Rangers, 1 Artillery | win 35 to 65 | 95 / 40, the old side B | 56 / 75 | true |
| `interceptor-v-artillery` | win 65 to 90, lost 20+ | 100 / 19 | 100 / 19 | false |
| `melee-v-shield` | win 65+, lost 15+ | 50 / 79 | 50 / 79 | false |
| Counter bands met | all | 14 of 20 | 19 of 21 | false |
| Spread of worth, first 13 kinds, 2,000 and 4,000 gold | 1.0 or less | 1.09, 0.88 | 1.09, 0.89 | false, true |

The Shields win only in the front line: with the Shields in the middle line the same army wins 33%.
With 3 packs of Bruisers or Dragoons for the Shields it wins 0% and 10%.

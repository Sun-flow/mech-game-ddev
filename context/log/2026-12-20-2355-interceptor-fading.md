# The Interceptor's interception fades, and a missed rocket flies on

- Date and who: 2026-12-20, Claude (a Fable 5.2 agent), for treemom
- PR and branch: not opened yet when this entry was written; the commits were made on a local branch on top of pull request 162 and are meant for `claude/project-thread-k76unc`
- Input: treemom's note on Q407 and her choice of 2026-12-20 on a card of measured variants, "-20 per kill, floor 20%, miss is final" ([decision note](../decisions/2026-12-20-interceptor-fading.md)).
- Changed: `SPECS.md` first, in its own commit: R8.7 rewritten, the unit's `intercepts` and the projectile's `missed` in section 6.5, the event `InterceptionMissed` in R6.6, the rolls in R6.22 and R6.25, R8.11 and worked example 18 for a miss, the card's line in 10.6, the guide's text in 10.15, the numbers in 12.4, `interception_missed` in 13.2, the check's band in 13.5. Then:
  - `sim`: the two fields, both in the digest; the roll and the miss in `attack/interception.rs`; `Unit::interception_chance`; two constants; the event.
  - `protocol`, `session`, `gamelog`: the detail event `interception_missed`.
  - `ui`: the card's line "Interception N%" for an Interceptor; the guide's sentence.
  - `harness`: `suites/counters.json`, the band of `interceptor-v-artillery`.
  - `render`: nothing drawn: a shot at a rocket was not drawn before either; its test fixtures gain the fields.
  - `context/`: the decision note, decisions A186 and A187, Q407 moved to a file of `questions-answered/`, the [balance entry](../balance/2026-12-20-interceptor-fading.md).
- Player-facing: `patch-notes/2026-12-20-2355-interceptor-fading.md`: Interceptors miss more with each rocket shot down; the card's line; the guide's text
- Compatibility: sim, events
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt and clippy pass; 3,150 passed, 0 failed, 2 ignored. `python3 context/check.py` passes. `python3 context/golden_digests.py`: 2,107 lines of the comparison with `main`'s base changed, as `Sim: yes` declared; against the commit before the code all 1,043 digest lines of the 79 scenarios changed, since the unit's bytes gain a field, and no `result` line. `mech-bench`: every budget ok before and after. `mech-harness balance`: table below. Not run: Windows; `balance matrix` and `techs`; the game on screen, so the card's line and the guide's sentence have not been seen.
- Open: the readings of R8.7 wait on treemom: a miss spends the cooldown; Dual Weapon on a miss; Flak Burst only on a rocket shot down; no recovery within a battle; no draw at 100%; what a player sees (the card's line for every Interceptor, the guide's sentence, the event, no mark and no drawn shot). So does the check's new band (A187). The match file's layout and the mismatch report's fields do not change; an older match file would replay differently, as with any `sim` change, and the game version is raised before players get this (0.6.0). `melee-v-shield` still misses (Q406), so the counter suite exits 1.

## Measurement

Release builds; the reports are outside the repository.
Worth is per 100 gold in `mixes`, at 2,000 and 4,000 gold; a check's result is side A's win % and the value it lost.

| Measure | Target | Before | After | Hit |
| --- | --- | --- | --- | --- |
| `interceptor-v-artillery` | win 65+, lost 20+ (before: win 65 to 90) | 100 / 19 | 100 / 32 | true |
| Counter bands met | all | 19 of 21 | 20 of 21 | false |
| The Interceptor's worth | -2.0 to 2.0 | 2.0, 2.0 | 1.2, 1.4 | true |
| The Artillery's worth | -2.0 to 2.0 | -1.2, -0.4 | -0.7, 0.1 | true |
| 3 packs of Interceptors and 1 of Strikers against 3 of Artillery | none set | 100 / 9 | 100 / 21 | |
| 3 packs of Interceptors in a mixed army against 1 pack of Artillery in one | none set | 81 / 65 | 62 / 81 | |

Every number equals the scratch run's for the variant she chose; its reports for `mixes` and for the suite of Interceptor packs are byte for byte the same.
The roll's n is rounded to the nearest whole number here, as Incendiary Rounds' is, where the scratch code rounded down; no battle measured came out differently.

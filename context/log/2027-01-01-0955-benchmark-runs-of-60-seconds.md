# The benchmark runs last 60 seconds of battle (Q478)

- Date and who: 2027-01-01, Claude (Opus 5.6) for treemom
- PR and branch: opened with this entry, `claude/project-thread-q0997q`
- Input: treemom's answer to Q478, "60 seconds after 0.7.0" ([decision](../decisions/2026-12-26-chaff-and-true-dps.md)), and "run speed benchmarks whenever" (project thread, 2027-01-01)
- Changed: `SPECS.md` 9.3 and 16.9 first (A272; the commits say A268, which another open branch had claimed at the same hour), with the facts of each run measured again; `crates/sim/src/scenario/benchmark.rs`, runs of 1,800 ticks in place of 900; `crates/game/src/tools/bench.rs`, the bench scene of budgets 5 to 7 keeps runs of 900 ticks, or its second half would show a nearly empty arena and make those budgets easier; tests of `sim`, `game` and `bench`.
- Player-facing: none
- Compatibility: none. The golden digests cover the first 600 ticks as before.
- Verified: fmt and clippy clean; the 76 tests of `bench`, of `sim`'s scenarios, of the bench scene and of the harness's scenarios pass; `python3 context/check.py` passes. The whole suite is GitHub's (A259).
- Measured, in a 4-core cloud container at 2.3 GHz, not the reference machine, three full runs of each length, the middle value in ms:

  | Budget | Scenario | 900 ticks | 1,800 ticks | Limit |
  | --- | --- | --- | --- | --- |
  | 1 | `duel-2000`, average | 1.327 | 0.781 | 8 |
  | 2 | `duel-2000`, slowest | 2.980 | 2.893 | 16 |
  | 3 | `ffa-5000`, average | 1.719 | 0.986 | 20 |
  | 11 | `ffa4-3000`, average | 2.124 | 1.347 | 12 |
  | 12 | `ffa4-3000`, slowest | 10.526 | 10.601 | 24 |
  | 13 | `rr8-4000`, average | 3.823 | 3.743 | 12 |
  | 1 | `summoners-200`, average | 3.363 | 5.321 | 8 |
  | 2 | `summoners-200`, slowest | 9.198 | 15.604 | 16 |
  | 4 | `summoners-200`, digest | 0.477 | 1.159 | 2 |

  The digest's 1,800-tick value is from the trial runs before the commit, with the same scenario.
  Of 14 runs of `summoners-200` at 1,800 ticks, 12 had their slowest tick within the limit (11.4 to 15.6 ms) and 2 were over (19.0 and 20.0 ms).
  Five runs in one process all had the same slowest tick, 1,682, at 12.0 to 12.5 ms, so the higher readings look like interruptions of this shared machine and not the tick's own work; only a run on a machine of our own can confirm it.
- Open:
  - `mech-bench` and the bench scene on the reference-class machine, still not run.
  - Q478 joined the longer runs with making battles of many Summoners cheaper. The work since 0.7.0's review (A260, A264, the coarser grid) did part of it. A profile to tick 1,400 shows the rest spread over choosing targets, the distance field's passes and movement, with no single quick saving; it was not taken further here.

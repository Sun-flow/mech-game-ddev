# Arenas 1.5 times the size, and a wider zoom range (A139, A140)

- Date and who: 2026-12-14, the thread "Increase max zoom and board size" (Fable lead; Standard-tier change, so the tests are the review).
- PR and branch: see the pull request of `claude/project-thread-nb7kzx`.
- Input: treemom in the project thread, 2026-12-14, after playing 0.4.0: "increase max zoom and max board size" (brief B0.10). On the decision card she chose "Every arena 1.5x bigger".
- Changed:
  - `SPECS.md` 10.12 (zoom), 6 (R6.16), 8 (R8.2), 9.3 (`duel-2000`), 12.5 (duel arena and walls 1 to 5), 16.1 (`ffa-4`, `rr-8`, walls 7 and 8, `ffa4-3000`); `SPECS-decisions.md` A139 and A140; `brief.md` B0.10.
  - `camera`: the view height stays between the arena fit / 10 and 3 x the arena fit (was arena fit / 5 to the arena fit; first written as 1.5 x, widened to 3 x on treemom's word, B0.11).
  - `sim` data: duel and round robin 1,440 x 2,520, free-for-all 2,880 x 2,880, deploy zones, centre squares and wall layouts 1 to 8 scaled by 1.5; units, ranges and speeds unchanged; `test-8` unchanged. Benchmark and golden scenarios moved to the new centres; `golden-digests.txt` regenerated (955 lines).
  - Tests: `sim::testing` keeps the old 960 x 1,680 test arena and gains `test_arena_walls`, the old wall layouts at that size, so the edge and wall tests kept their geometry; tests that use the real layouts in `sim`, `ai`, `session`, `ui`, `render`, `game` and `harness` take the new coordinates; harness leaver fixtures regenerated.
  - `harness` balance armies stand at the new arena centre.
- Measured, before (`main`) and after, AI against AI with `mech-harness play`, counter builders unless named; battle length in seconds (median, 90th percentile), timeouts of all battles:

  | Mode | Matches | Median before | Median after | p90 before | p90 after | Timeouts before | Timeouts after |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | duel | 30 | 22.5 | 26.5 | 31.5 | 37.3 | 4 of 208 | 3 of 219 |
  | duel, random v counter | 30 | 21.5 | 26.0 | 31.6 | 37.5 | 2 of 203 | 2 of 220 |
  | free-for-all | 10 | 36.9 | 50.9 | 48.5 | 64.2 | 0 of 82 | 1 of 96 |
  | round robin | 5 | 24.5 | 31.1 | 36.0 | 47.2 | 2 of 183 | 3 of 184 |

  The 90 s battle timer is unchanged; matches run about half a round longer.
- `mech-harness balance matrix` against `main`: 7 of 91 matchups changed, all with snipers, artillery or shields (long range or long battles): sentinel v sniper 87 to 37% for sentinels, sniper v shield 75 to 100%, artillery v shield 0 to 31%, chaff v shield 93 to 100%.
- `mech-bench` after (cloud Linux, not the reference machine): budget 1 1.235 ms, 2 5.546, 4 0.284, 3 2.667, 10 1.615 (was 0.728; limit 3), 11 4.050, 12 10.300, 13 9.696 (was 7.518; limit 12): all within their limits.
- Player-facing: two Unreleased rows in `PATCH_NOTES.md` (Match: arenas 1.5 times as large; Camera: zoom further in and out to 3 x the arena).
- Compatibility: `sim` (golden digests change; 0.4.0 match files replay differently; the next release must raise the version).
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test --workspace --no-fail-fast` 2,740 passed, 0 failed, 2 ignored; `python3 context/golden_digests.py --write` on Linux; `check.py` passed.
  Not seen on screen.
- Open: budget 13 is at 81% of its limit on this machine; whether the longer free-for-all battles and the sniper and shield shifts want balance changes is treemom's call.

# Larger battles follow-ups: late plans, the free-for-all timeout headline and starting camera, budgets 11 to 13 (Q316 to Q320, A135)

- Date and who: 2026-12-13, written and closed by the thread "Build the larger battles modes" (Opus, high effort); no second reading, as the three changes are a few lines each with tests.
- PR and branch: see the pull request of `claude/project-thread-xekqve`.
- Input: treemom's answers on the page "Larger battles: five follow-ups", 2026-12-13 06:53 to 06:59 UTC ([decision note](../decisions/2026-12-13-larger-battles-followups.md)).
- Changed:
  - `SPECS.md` R7.9 (Q316): a `Commit` or `Reveal` that arrives from a player already out is ignored, and an out player's client sends neither; a plan revealed before the player went out stays. `session` match flow: `hear_reveal` checks it, as `hear_commit` already did; `start_reveal` skips out slots. Two tests in `match_flow/flow/points/tests.rs`, the first of which failed before the fix (the late plan was gone through).
  - `SPECS.md` 16.8 (Q318): a free-for-all's timeout headline is "Time ran out" with "Survivors give points to their owner" under it; `ui` round result, one test.
  - `SPECS.md` 16.8 (Q320): a free-for-all's camera starts on the whole field (`camera::Camera::start_on_field`, used by `game` for `ffa-4`); one camera test.
  - `SPECS.md` 9.3 and 16.9 (Q317): budgets 11 to 13 make `mech-bench` exit 1 when over their limits; `bench` `Measurement::fails`, its test changed. Budget 3 stays reported only.
  - `SPECS-decisions.md` A135; `questions-answered.md` Q316 to Q320.
- Found for Q320: not a drawing fault. The camera started at the zone fit of the player's corner, as 10.12 says for every mode; in a free-for-all the armies walk out of that view to meet in the middle, so the battle looked empty until `camera.recentre`. Seen and checked after the change on a virtual display (round 1's battle shows the whole field).
- Player-facing: three rows in `PATCH_NOTES.md`.
- Compatibility: none (no simulation, protocol or file change; golden digests unchanged).
- Verified: `cargo test --workspace --locked` 2,738 passed, 0 failed, 2 ignored; fmt, clippy clean; golden digests 906 lines match; `check.py` passed.
- Open:
  - Budgets 11 to 13 are now enforced, but have still not been run on the reference machine (AC80).
  - The Game over rounds table still reads "Time ran out: draw" for a free-for-all timeout; Q318 asked only about the Result headline.
  - On the Build screen at the arena fit, the selected pack's panel covers part of the field's right side; the camera pans as before.

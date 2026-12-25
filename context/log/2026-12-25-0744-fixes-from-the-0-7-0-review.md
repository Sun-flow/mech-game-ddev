# Fixes from the 0.7.0 review

- Date and who: 2026-12-25, a cloud session of an agent, run for treemom.
- PR and branch: the pull request of `claude/project-thread-uzwqf0`.
- Input: the review of `main` at `9ba75a4` before the release of 0.7.0, which `SPECS.md` 18.13 asks for; treemom's coordinator started it on 2026-12-25.
- Changed:
  - `SPECS.md` 10.3 and 10.5, first: where an AI seat's level control stands, and that a new match shows the shop from its top.
  - `crates/ui/src/screens/lobby.rs`: the level control takes the room left before READY and Remove, and stands on a line of its own under the seat where that is under 120 points.
    Before, in a lobby hosted online, it lay over READY.
  - `crates/ui/src/screens/build.rs`, `build/shop.rs`: the shop's list starts at its top in another match and in the same match started again.
    Before, the tutorial's step 3 could ask for Chaff with Chaff scrolled out of sight.
  - `SPECS.md` 10.17, then `crates/game/src/tutorial.rs`: the tutorial's match has reinforcement cards off.
    No step explains them, and their offer stood over the enemy's side that step 10 points at.
    The choice is ours, made in the review and not by treemom; a step about cards is left for a later build.
  - `context/release.py`: a patch-notes row that two pieces of work wrote word for word is listed once, and a log entry's link to a gathered `patch-notes/` file points to `PATCH_NOTES.md`; a rehearsal of `prepare 0.7.0` failed checks 2 and 14 on these.
- Player-facing: [patch notes](../../patch-notes/2026-12-25-0744-fixes-from-the-0-7-0-review.md): two rows, both Fixed, Screens.
- Compatibility: none
- Verified, on Linux:
  - On `main` at `9ba75a4`: `cargo fmt --check`, clippy and `cargo test`: 4,206 passed, 0 failed, 2 ignored; `python3 context/check.py` passes.
  - `mech-harness play` of 15 rounds, hard against medium, in `duel`, `ffa-4` and `rr-8`: `verify` exit 0, `run` twice the same.
  - `mech-bench`: every budget ok, not on reference hardware; budget 13 at 11.058 ms of 12, `summoners-200` slowest tick 15.315 ms of 16.
  - The counter suite: 23 of 25 bands; `dragoon-v-ranger` and `melee-v-shield` miss as before. `ladder --seeds 20` prints the same table twice.
  - On a virtual screen: a free-for-all of a person and three AIs with draft and ban (16 kinds), cards taken, a drop, held cards read on Build, Battle and Round result, a Summoner fielded; the tutorial to its step 14; the three feedback forms.
  - On this branch: the two new tests fail without the fixes and pass with them; the tests of `ui` and `game`: 1,215 passed, 0 failed, 1 ignored, `game`'s again with the tutorial's change; `python3 context/test_release.py`: 22 pass; the lobby seen on a virtual screen.
  - Not run: Windows; a join; Send and "Send on GitHub".
- Open:
  - Cards off in the tutorial is our choice, for treemom to confirm or change; a tutorial step about cards is not built.
  - In a hosted lobby a round robin's seven AI seats are now two lines each, so the seat list scrolls sooner.

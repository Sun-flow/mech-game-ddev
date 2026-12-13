# Four-player UI fixes from a local test (A137, Q321 to Q325)

- Date and who: 2026-12-13, the thread that ran four copies of the game on one Windows machine (Opus, high effort; Standard tier, so the tests are the review).
- PR and branch: see the pull request of `claude/project-thread-tozkux`.
- Input: treemom's answers on the page "4-player UI fixes from the local test", 13:38 to 13:40 UTC ([decision note](../decisions/2026-12-13-four-player-ui-fixes.md)).
- Changed:
  - `SPECS.md` 4, 10.1, 10.3, 10.5, 10.13, 12.4, 13.3, 16.8, R7.22, R8.25; `SPECS-decisions.md` A137.
  - `session`: the Result screen lasts 10 s (Q325); a bought pack drops 20 world units clear of the player's other packs where the zone has room, else at the nearest free spot as before (Q322); the online view says whom the waiting banner waits for and who has locked in (`waiting_for`, `locked_in`; Q321).
  - `ui`: the top bar lays out its left items before the banner, which takes the space between and keeps up to 240 points on a narrow bar; a larger match's banner names who is left ("Waiting for Beta and Delta", "Waiting for 3 players"); the Build standings start folded and mark "locked in"; the lobby's Ready is always a button, filled with the tick while ready (Q324).
  - `camera` and `game`: a free-for-all starts on the player's side (`Camera::start_on_side`, the side fit), eases to the whole field at each battle and back at each later build (Q323).
  - `render`: a unit is drawn at least 3 pixels in radius at 100% scale (Q323, a trial).
  - Tests: drop spots, flow and online timings follow the constants; new tests for the banner words, the banner's space, the Build standings, the side view.
- Player-facing: five rows in `PATCH_NOTES.md`.
- Compatibility: both sides of a match need this version, as the Result screen's timer is part of the flow (the protocol version is unchanged); golden digests unchanged.
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test --workspace --no-fail-fast` 2,739 passed, 0 failed, 2 ignored (built without debug info, as the machine's disk was nearly full); golden digests 906 lines match (run by hand: `golden_digests.py` looks for the harness in `target/`); `check.py` passed.
  Not seen on a screen: the new build's banner, standings, Ready, spacing and camera were not looked at in the game; four copies were started for treemom to try.
- Open: the 3-pixel minimum is a trial that treemom was unsure of; the Result screen's 10 s may be shortened for duels later ("shrink it later").

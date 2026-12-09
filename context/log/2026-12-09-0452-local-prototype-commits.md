# Found and published three unpushed prototype commits; audit extended

- Date and who: 2026-12-09 UTC, Claude (cloud session with approved folder access to treemom's PC), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/1 (`claude/project-thread-41bpda`) for the notes; https://github.com/Sun-flow/mech-game-ddev/pull/2 (`claude/local-prototype-commits`) for the commits
- Input: treemom, project thread: "you should look at the local commits for the game" and "feel free to push those commits" (brief B0.1, B0.2).
- Changed:
  - PR 2: the three commits of 2026-04-29 from treemom's local `main`, re-authored with the GitHub no-reply address because GitHub declined the original address. Content unchanged.
  - `context/brief.md`: B0.1, B0.2 and approved departure 1. `context/decisions/2026-12-09-local-prototype-commits.md` added.
  - `context/legacy.md`: rows L60 to L63, lessons 23 to 26, notes on L38 and L51.
  - `context/setup.md`: "Also treated as baseline" line, baseline test result with the commits, two gotchas. `context/check.py` honours that line.
- Verified:
  - On the three commits, Linux container, cargo 1.97.0: `cargo test --locked` 24 passed, 0 failed; fmt and clippy fail as before (same 6 clippy errors).
  - `git diff` between the local commits and the re-authored ones: empty.
  - `python3 context/check.py`: OK. `python3 context/test_check.py`: 14 tests, OK.
  - Not run: the game; nothing on Windows. The local logs were sampled with searches, not read in full. The local tool settings file was not read.
- Open: treemom merges PR 2 before PR 1; then the baseline line in `setup.md` is set to the new `main` commit. treemom's local `main` then needs a reset to `origin/main`. A small bundle file was left in the local clone's ignored `target/` folder (`local-main.bundle`); it can be deleted.

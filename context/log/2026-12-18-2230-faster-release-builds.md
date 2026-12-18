# Faster release builds: warm cache from main, build while CI runs

- Date and who: 2026-12-18, the thread "Automate builds and releases with GitHub Actions" (Opus).
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/140, `claude/project-thread-gwvcjp`; this closing pull request follows it, as 140 was merged before its closing commit.
- Input: treemom in the project thread, 2026-12-18: "go ahead on the improvements 1, 2, and 4" (warm the release build cache from `main`, build while CI runs, no cache save on tag runs).
- Changed: `SPECS.md` 13.9 (alone, first); `.github/workflows/release.yml`: runs on each push to `main` without publishing, a newer push cancels an older run, the wait for CI is its own job "CI passed" that only Publish needs, and only runs on `main` save the build cache; `DEVELOPING.md` "Making a release".
- Player-facing: none.
- Compatibility: none.
- Verified: `python3 context/check.py` passed. The first cold build of 2026-12-16 took 8.5 min on Windows and 4 min on Linux; a warm build took about 2 min. The push of 14a8083 to `main` is the first run on `main`, which fills the cache. Not seen: a tag run with the warm cache; the next release shows it.
- Open: removes the work file that PR 140 brought to `main`.

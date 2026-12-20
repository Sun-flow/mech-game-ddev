# Prepared the 0.6.0 release: script fix, a tech text, patch rows tidied

- Date and who: 2026-12-20, an agent session (thread "Build and release 0.6.0")
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/166, `claude/project-thread-uwqf3y`
- Input: treemom, project thread, 2026-12-20: prepare what can be prepared for 0.6.0 while the last package is finished. A rehearsal of `release.py prepare 0.6.0 --no-push` on a scratch branch gave the three findings below.
- Changed:
  - `context/release.py`: the Current release row that `prepare` writes into `context/status.md` is shorter ("tagged `vX.Y.Z` (record)", "once published (date)"). The old row took the file from 742 to 763 words, over its limit of 750, so check 10 failed and `prepare` stopped before pushing. What the row said is in the release record. `context/test_release.py` holds the row to at most four words more than the one it replaces.
  - `crates/ui/src/screens/build/texts.rs`: `build.effect.death_throes` says within 60 and 250 damage, as `SPECS.md` 12.3 (tech 26) and the simulation's constants do. It said 40 and 150.
  - Two patch rows that players would have read as wrong are removed: "Toxin and Incendiary Rounds now say what poison and burning do" (`patch-notes/`, both techs are new in this release and their own rows carry those numbers) and "The card of a tech that has levels keeps its cost and Buy" (`PATCH_NOTES.md`, Unreleased; the info box's tiles replaced that card before any release).
- Player-facing: `patch-notes/2026-12-20-2330-release-0-6-0-preparation.md`: Fixed, Techs, Death Throes' numbers.
- Compatibility: none
- Verified: `python3 context/test_release.py`, 20 passed; `cargo test -p ui --locked`, 542 passed, 0 failed; `python3 context/check.py`, passed. The full test gate was not run: one text and a script changed.
- Open: the release itself, after the Interceptor rule merges. To do in the release pull request: the record's known problem "Larger matches not yet played across separate machines" is out of date (treemom closed that check on 2026-12-18), and the acceptance check on balance bands that package 52 measured as not met belongs in the known issues.

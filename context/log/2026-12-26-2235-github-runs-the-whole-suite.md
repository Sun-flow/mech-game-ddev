# Threads test what they touched; GitHub runs the whole suite

- Date and who: 2026-12-26, Claude (Opus 5.6) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/216, `claude/project-thread-4nuqiy`
- Input: treemom, project thread, 2026-12-26 21:28 UTC ([decision note](../decisions/2026-12-26-github-runs-the-whole-suite.md))
- Changed: `SPECS.md` 2.1 and 13.8 (A259); CQ1 in `definition-of-done.md`; "Commands" and rule 9 in `setup.md`; step 6 of `balance/README.md`; "Tests" in `DEVELOPING.md`
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/check.py` passes; no code changed, so no test was run here
- Open: making the suite itself faster, proposed to treemom in the project thread

# Playtester README and patch notes

- Date and who: 2026-12-11, Claude (Opus 5.5) for treemom
- PR and branch: see the pull request of `claude/project-thread-iml07a`
- Input: treemom asked for a README for playtesters (install and launch) and a place for player-facing patch notes, assuming the game goes to playtesters at once.
- Changed: `README.md` rewritten for playtesters (download, start, Windows warnings, host, join, against the AI, a round, controls, settings, problems, reporting, file locations, tester options). `DEVELOPING.md` new, holding the former README's developer text (requirements, running, tests, tools, crates, making a release) with a new opening and a step to write the release's patch notes. `PATCH_NOTES.md` new: the rules for keeping it, an Unreleased table, and 0.2.0 with known issues. `release/README.txt`: Windows Firewall note and a link to the patch notes.
- Verified: every on-screen label quoted in the README checked against the text table in `crates/ui`; numbers and keys checked against `SPECS.md` sections 4.2, 7.3, 10.2, 10.9, 12.4 and 12.10. `python3 context/check.py` passed. No code changed, so the cargo gate was not run.
- Open: the Releases page has no release yet, so the README's download link leads to an empty page until one is published; no Linux zip has been built; `SPECS.md` 2.3 says signing is decided before builds go to playtesters beyond treemom's own machines.

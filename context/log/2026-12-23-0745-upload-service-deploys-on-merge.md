# The upload service deploys from `main` by itself

- Date and who: 2026-12-23, an agent session for treemom
- PR and branch: [pull request 203](https://github.com/Sun-flow/mech-game-ddev/pull/203), `claude/project-thread-9daq0x`
- Input: treemom saved the two repository secrets of P60.9 (project thread, 2026-12-23).
- Changed: `context/status.md`, the Feedback row, and `context/open-questions/P60.md`, P60.9: both said that the deploy workflow has no secrets.
- Player-facing: none
- Compatibility: none
- Verified: `deploy-server.yml` started by hand on `main`: run 51278657425 failed at the deploy with "No access to the specified service", as the token could not edit Workers scripts; after treemom changed the token, run 51279006891 deployed the Worker and the game's address answered 400 to a file of format 1, as it must. `python3 context/check.py` passed. No code changed, so the tests were not run.
- Open: P60.1 to P60.9 wait for treemom.

# Spec the "Report a problem" feedback feature

- Date and who: 2026-12-11, Claude (Opus 5.5), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/93, `claude/project-thread-e07gho`
- Input: treemom's message B0.4, "write a spec for adding a "feedback submission" feature"; her answers to Q226 to Q231 and her follow-up B0.5 ([decision note](../decisions/2026-12-11-feedback-submission.md))
- Changed: `SPECS.md` (new 10.14 Feedback, which takes problem reports, feedback and ratings and offers "Send on GitHub" or "Send it myself", and 13.10 The feedback file; entry points in 10.1, 10.2, 10.8, 10.10; `feedback.open` in 12.10; `feedback/` folder and the `INSTANCE.running` marker in 13.1; events `feedback_saved` and `unclean_exit` and the `network_diagnostics on` line in 13.2; `mech-harness feedback` in 13.5; 2.4, 5.1, 7.11; A119 to A121; AC69 to AC71 marked "Playtest"; package 36 in 15.6; the game uploading reports in 15.2). `brief.md` B0.4, B0.5. `playtests/README.md`: codes `FEEL`, `GEN`. `open-questions.md` and `questions-answered.md`: Q226 to Q231. `definition-of-done.md`: LG5, LG6; `deliverables/prototype.md` section 3b. `todo.md`: Phase 7 and a Later line.
- Player-facing: none; nothing is built yet
- Compatibility: none now; package 36 will add `events` (two new events)
- Verified: `python3 context/check.py` passed. No code changed, so the cargo gate was not run. GitHub's attachment limits (25 MB, `.json` accepted) read from GitHub's documentation on 2026-12-11; issues are enabled on the repository.
- Open: package 36 builds it, and then the root `README.md` "Report a problem" section changes. Testers who file issues on the public repository publish their own GitHub account (treemom chose this knowingly, Q226).

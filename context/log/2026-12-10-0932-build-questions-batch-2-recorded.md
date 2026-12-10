# treemom's answers to the second batch of build questions recorded

- Date and who: 2026-12-10 UTC, Claude (cloud session), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/29, `claude/project-thread-rq6hjq` (added while the pull request was open)
- Input: treemom answered the decision page "Build questions, batch 2" between 09:25 and 09:30 UTC and said so in the build thread.
- Changed: `decisions/2026-12-10-build-questions-batch-2.md` (new) holds her choices and notes. `open-questions.md`: Q74 to Q80 added to Answered; Q81 (reuse of a sold pack's counter across rounds, from package 22) is open with a proposed rewording. `SPECS.md`, in a commit of its own: R6.6, R7.3, R7.6, R7.15, R8.14, decision A17, sections 10.1, 10.5, 10.11, 12.10, 12.11 and 15.2. No definition-of-done item changed.
- Verified: `python3 context/check.py`, all checks passed. No Rust file changed; the cargo gate was not run.
- Open: the code on `main` still cuts too-long names and chat (packages 5 and 6), still counts the debug keys as taken with debug tools off (package 6) and still creates units for players who are out (package 14); a follow-up changes them, tests first. The remaining readings (Q80) are written into the spec in a later pull request. Q72 and Q81 are open as before.

# Baseline moved to main after PR 2 merged

- Date and who: 2026-12-09 UTC, Claude (cloud session), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/1, `claude/project-thread-41bpda`
- Input: treemom merged PR 2 (the three prototype commits from April 2026) into `main` as merge commit `e3d2a0f`.
- Changed: merged `origin/main` into this branch; `context/setup.md` baseline line now names `e3d2a0f` and the temporary "also treated as baseline" line is gone.
- Verified: `python3 context/check.py` OK; `python3 context/test_check.py` 14 tests OK. `cargo test --locked` on the same tree content was run earlier today: 24 passed.
- Open: treemom's answers and legacy decisions for Gate 1; merge of PR 1.

# Kickoff: brief, legacy audit and rule book (Gate 1)

- Date and who: 2026-12-09 UTC, Claude (cloud session), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/1, `claude/project-thread-41bpda`
- Input: treemom's kickoff message in the project thread (transcribed as `context/brief.md`), asking for Phases 0 to 2 and a stop at Gate 1.
- Changed:
  - Added `context/`: `brief.md`, `legacy.md` (59 rows, 22 lessons), `definition-of-done.md` (98 items), `open-questions.md` (24 open), `domain.md`, `todo.md`, `setup.md`, `deliverables/` (4 checklists), `decisions/`, `work/`, `log/`, `_templates/`, `check.py`, `test_check.py`.
  - Added root `AGENTS.md` and `CLAUDE.md` pointers.
  - Retired, per brief B3.4: `.claude/CLAUDE.md`, `TASKS.md`, `PLANNING.md`, `CHANGELOG.md`, `rules/session-hygiene.md`, skills `handoff` and `update-docs`. The last commit that still has them is the baseline `9c2f526`.
  - `README.md`: pointer to `context/`, skills table corrected. `.gitignore`: `__pycache__/`.
  - No raw inputs were stored in `context/_raw/`.
- Verified:
  - `python3 context/check.py`: OK, all checks passed.
  - `python3 context/test_check.py`: 14 tests, OK.
  - Baseline at `9c2f526`, Linux container, cargo 1.97.0: `cargo test --locked` 18 passed; `cargo fmt --check` fails; `cargo clippy --locked --all-targets -- -D warnings` fails with 6 errors (both known; old code exempt).
  - Past-build rule sources named in B8 were read from their public repositories (shallow clones, 2026-12-09), except Sun-flow/claude-testing-toolkit, which was read only through the copies in AgentHub-Dashboard.
  - Not run: the game itself (no display in the cloud container); nothing on Windows; the Mechabellum files were not read yet.
- Open: treemom's answers to Q1 to Q24 and a decision on each legacy row (L1 to L59, L48 already decided in the brief). Phase 3 starts on the proposed defaults in its own branch.

# Patch notes gathered at release; status.md and open-questions.md lines no branch rewrites

- Date and who: 2026-12-19, a Claude session in the project thread
- PR and branch: the pull request of `claude/project-thread-fhiot7`
- Input: treemom asked for fewer conflicts from the patch notes and memory files, for example by gathering each pull request's notes into the patch notes at release (project thread, 2026-12-19; [decision note](../decisions/2026-12-19-patch-notes-at-release.md))
- Changed: `patch-notes/README.md` (new: one file of rows per branch); `PATCH_NOTES.md` (its rule); `context/release.py` (`prepare` gathers `patch-notes/` and any Unreleased rows, deletes the files; `pending`); `context/check.py` (check 18; prints the open-question count) and both test files; `context/status.md`, `context/open-questions.md`, `context/setup.md`, `AGENTS.md`, `DEVELOPING.md`, `context/log/README.md`, `context/balance/README.md`, `context/releases/README.md`
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/test_release.py`, 13 passed; `python3 context/test_check.py`, 52 passed; `release.py pending` and `roll_patch_notes` on a scratch branch with one file in `patch-notes/`: the row joined the 0.6.0 section and Unreleased was gone; check 18 failed on a scratch branch that added an Unreleased row; `python3 context/check.py`, all checks passed (2026-12-19). Not run: `release.py prepare` end to end (it fetches `main`, which does not hold this change yet)
- Open: `SPECS-decisions.md` and `context/questions-answered.md` still conflict on GitHub, which ignores `merge=union`; `context/setup.md` is 2,761 words, over its 2,600 limit (2,704 before)

# treemom's statement on the blocked cells around walls recorded

- Date and who: 2026-12-10 UTC, Claude (cloud session), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/11, `claude/design-phase` (added while the pull request was open)
- Input: the spec had read her answer to Q50 as covering pushes only. At 00:26 UTC treemom said a unit should not enter there by a push or by its own choice.
- Changed: `definition-of-done.md` changed first: UN11 says no unit is ever inside the blocked cells around a wall, and no pack is placed in them. `open-questions.md` Q50 and `decisions/2026-12-10-before-the-spec-merges.md` quote her and list what follows from it.
- Verified: `python3 context/check.py` exits 0 on this branch. `python3 context/test_check.py` passes. No file outside `context/` changed.
- Open: the corrected `SPECS.md` is in #7, which merges after this.

# treemom's choice of model for each effort tier recorded

- Date and who: 2026-12-09 UTC, Claude (cloud session), for treemom
- PR and branch: opened with this entry, `claude/design-phase` (restarted from `main`)
- Input: at 18:14 UTC treemom chose Opus at high effort for the Standard packages of the build plan and Sonnet for the Light packages.
- Changed: `setup.md` "Code conventions for parallel work" has her values in the tier table and marks the Deep row and a move-up rule as proposals. `decisions/2026-12-09-effort-tier-models.md` is new and quotes her.
- Verified: `python3 context/check.py` exits 0 on this branch. `python3 context/test_check.py` passes. No file outside `context/` changed. The spec is not affected: it leaves the models to `setup.md`.
- Open: the Deep row and the move-up rule wait for treemom's word.

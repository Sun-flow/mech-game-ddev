# Show a pack's level on its units, and an arrow on units that can level

- Branch: `claude/project-thread-liuey9`. PR: not opened yet.
- State: claimed; treemom asked (project thread, 2026-12-21) that unit levels be visible on the field, perhaps as the info box's diamonds over the unit itself, with an upward arrow over units that can level.
- Next action: write the change in `SPECS.md` sections 10.5, 10.6 and 12.9, then build it in `crates/render`.
- Sim: no
- Numbers: A188
- Tried and ruled out: nothing yet
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed on `main` at `54c8a2e`, 2026-12-21

# Show a pack's level on the field: a thicker level outline, a least unit size

- Branch: `claude/project-thread-liuey9`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/169
- State: reopened; treemom found the level outlines hard to see and asked for a thicker outline and to consider a least unit size (project thread, 2026-12-21, brief B0.16).
- Next action: `SPECS.md` sections 10.13 and 12.9, then `crates/render`.
- Sim: no
- Numbers: A188, A189
- Tried and ruled out: a least radius of 2 pixels, where the level colour takes most of a pack of Chaff
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed at `9ff6e38`, 2026-12-21

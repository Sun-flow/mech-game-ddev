# Record treemom's statement that no unit enters the blocked cells around a wall

- Branch: `claude/design-phase`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/11 (still open; this work is added to it).
- State: after reading how the spec applied her answer to Q50, treemom said on 2026-12-10 that a unit should never enter there, by a push or by its own choice. It is being written into the decision note, Q50 and the definition of done.
- Next action: record it, run `python3 context/check.py`, close this file with a log entry; then the corrected `SPECS.md` in #7.
- Tried and ruled out: nothing.
- Waiting on treemom: merging #11, then #7.
- Last verified: `python3 context/check.py` exited 0 at `89eb401`, 2026-12-10 UTC.

# Record treemom's answers on the readings of package 28 (drawing the battlefield), and write them into the spec

- Branch: `claude/project-thread-rq6hjq`. PR: not opened yet.
- State: claimed. treemom answered the approval page "Package 28: drawing the battlefield" (pull request 50) on 2026-12-11, choosing the proposal on all eight rows. Two change the look: the ground outside the arena is darkened, as the mockups draw it; and the selection, light, grid, arena-edge and debug colours, now private constants in the painter, move into the spec's colour tables, the selection taking the theme's focus colour. Two add words to the spec: walls keep the mockups' hatch and one-pixel light edge, and projectiles are blended between ticks like units. Four stand as built and are written where the spec is silent: units on the Build screen face the arena centre, a hit flash lightens and keeps the pattern, health bars show in battle only, and the debug view writes a unit's full ID. Her note on the colours asks for files of aesthetic constraints that hold the palettes and rules; their form is put to her separately and is filed as one open question.
- Next action: add the decision note and the Answered and Open rows; then, in a commit of its own, change `SPECS.md` with decision A112; then close with a log entry.
- Tried and ruled out: nothing yet.
- Waiting on treemom: the form of the aesthetic constraints files (to be filed as an open question). Q81 and Q83 to Q85 stay open as before.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-11 UTC.

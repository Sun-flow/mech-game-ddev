# Package 61: the tutorial

- Branch: `claude/project-thread-epw2mp`. PR: not opened yet.
- State: built and committed on the branch, not pushed: the spec (10.1, 10.2, 10.17, 12.11), the readings in `open-questions/P61.md`, `tutorial_seen`, the Main menu's button and offer, the tutorial's match in `game`, the coach panel with its twelve steps, Game over's line.
  Seen on a virtual display: the Main menu, steps 1 to 7 and 9; step 8 on Round result and Game over only in tests.
- Next action: the reviewer's read, the push and the pull request; then the closing commit (log entry, patch note).
- Sim: no
- Numbers: none
- Tried and ruled out: a highlight drawn outside its region's clip is cut off (the life-point strip), so it is drawn inside (P61.8).
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py` passes on `main` at `7bd40712`, 2026-12-22.

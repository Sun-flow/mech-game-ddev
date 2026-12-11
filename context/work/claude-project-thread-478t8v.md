# Build package 36: the Feedback screen and the feedback file

- Branch: `claude/project-thread-478t8v`, stacked on PR 94's branch `claude/project-thread-349nlb` (both change the router, focus and input files), with `main` after PR 93 merged in. PR: not opened yet.
- State: claimed. Package 36 of `SPECS.md` 15.6, tier Standard (Opus at high effort): the feedback-file type in `protocol`, gathering and writing it in `gamelog`, the clean-close marker `INSTANCE.running` and the events `feedback_saved` and `unclean_exit`, the Feedback screen in `ui` with its entry points (main menu, escape menu, Game over, `feedback.open`), the browser and file-manager hand-offs in `game`, and `mech-harness feedback`.
- Next action: interface commit (new modules and types), then tests first from sections 10.14, 13.1, 13.2, 13.5 and 13.10.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py` passed on `main` at `786fe62`, 2026-12-11.

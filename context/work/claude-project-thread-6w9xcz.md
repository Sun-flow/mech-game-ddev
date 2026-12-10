# Build package 23: an online match, headless

- Branch: `claude/project-thread-6w9xcz`. PR: not opened yet. Stacked on package 21 (PR 38, branch `claude/project-thread-y6evym`); once that merges, merge `origin/main` in and target `main`.
- State: branch cut, work claimed.
- Next action: tests first from `SPECS.md` row 23 (sections 7.1 to 7.3, 7.5, 7.6, 7.8 to 7.12, 13.8), written by a Fable agent at high effort; then the bodies in `crates/session` (the `online` module and, with the build thread's leave, the `flow.rs` hooks `open_online_lobby` and `seat_joiner` only); then an Opus agent at high effort reads the diff.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: branch cut from `origin/claude/project-thread-y6evym` at 1888f84, 2026-12-10 UTC.

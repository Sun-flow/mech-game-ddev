# Build package 2: the presentation interfaces

- Branch: `claude/project-thread-cdoqw3`. PR: not opened yet.
- State: branch cut from `claude/project-thread-rq6hjq` (package 1, pull request 14, not merged yet), so this work is stacked on it. Nothing written yet. The package is row 2 of the build plan in `SPECS.md` section 15.6, tier Deep: the public interface of `session` (the view of the match, the commands, the presentation events, the module layout, command handling and the view as calls into one empty function per module), what `render` is handed each frame, and the screen list and module layout of `ui`. Sections to read: 4, 5, 6.8, 7.5 to 7.7, 10, 12.9, 13.7, plus 2.4, R5.1 to R5.6, 15.4 and the rules of 15.6.
- Next action: one agent (Fable) writes the structural tests first, then the types and signatures in `crates/session`, `crates/render` and `crates/ui` only; then a second agent reads the diff against the same sections.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing for this package. Pull request 14 must merge before this one.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10 UTC.

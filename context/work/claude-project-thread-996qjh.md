# Interface base follow-up: dialog focus, disabled opacity, chat placement

- Branch: `claude/project-thread-996qjh`. PR: not opened yet.
- State: tests and fixes written for the confirmation dialog's focus when opened by the mouse, and the theme's 50% disabled opacity (Q107).
- Next action: full gate, open the pull request, close with a log entry.
- Tried and ruled out: nothing.
- Waiting on treemom: where closed chat sits on the lobby (section 10.11 says lower left; the lobby mockup docks chat on the right), asked through the build thread.
- Last verified: `cargo test -p ui` for the new tests, 2026-12-10.

# Package 54: the Build screen after Lock in, the Timer alert

- Branch: `claude/project-thread-epw2mp`. PR: not opened yet.
- State: built, not closed: the spec commits, the `timer_alert` key and its settings row, the Build screen after Lock in, the round mark out of the info box, the 0:15 warning and the timer alert on Build and Draft/ban; `build.toggle_grid` and the pack stepping stay active after Lock in in `settings`' action table. Not seen on a screen yet.
- Next action: look at the locked Build screen and the alert on a virtual display; then the close-out (log entry, patch notes, this file's deletion) and the pull request.
- Sim: no
- Numbers: none
- Tried and ruled out: marking a faded control that keeps its stop as enabled for the test harness; instead the harness's Tab walk allows for stops that name themselves disabled.
- Waiting on treemom: nothing; the rows P54.1 to P54.5 hold as built until she answers.
- Last verified: `cargo test -p ui`, `-p settings` and `cargo clippy --workspace --all-targets` pass on this branch, Linux, 2026-12-22.

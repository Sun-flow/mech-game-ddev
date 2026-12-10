# Dock chat on the right of the lobby

- Branch: `claude/project-thread-996qjh`. PR: not opened yet; opened once the spec change for it has merged.
- State: router and chat draw a docked, always-open chat panel in the lobby (treemom's choice on the build thread, 2026-12-10); tests written and passing.
- Next action: match the code to the spec wording when the build thread's spec PR merges, merge `origin/main` in, run the gate, open the PR.
- Tried and ruled out: nothing.
- Waiting on treemom: nothing (the spec change is the build thread's).
- Last verified: `cargo test -p ui --locked`, 115 passed, 2026-12-10.

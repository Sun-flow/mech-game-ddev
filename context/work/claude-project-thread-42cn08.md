# Package 25 follow-up: the lobby's docked chat and the base confirmation dialog

- Branch: `claude/project-thread-42cn08` (restarted from `main` after PR 52 merged). PR: not opened yet.
- State: the lobby's Leave question uses the base `confirmation_dialog` (fixed in PR 53); the lobby lays out in `available_rect_before_wrap()`, so it sits left of the chat the router docks on the right (test with a 480-point right panel). Checked against package 12's router branch merged in: lobby and screen tests pass; that branch's router test `section_10_11_lobby_escape_gives_focus_back` finds two "Ready" buttons now that the lobby is real (its fix, not this branch's).
- Next action: once the router change is on `main`, merge `main` in, run the gate, close with a log entry and open the PR.
- Tried and ruled out: nothing.
- Waiting on treemom: nothing.
- Last verified: fmt, clippy, `cargo test --workspace --locked` 1625 passed 0 failed 1 ignored, check.py OK, 2026-12-10.

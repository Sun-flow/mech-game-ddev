# Package 25 follow-up: the lobby's docked chat and the base confirmation dialog

- Branch: `claude/project-thread-42cn08` (restarted from `main` after PR 52 merged). PR: not opened yet.
- State: the lobby's Leave question uses the base `confirmation_dialog` (fixed in PR 53) instead of the Settings screen's own dialog.
- Next action: once the router change that docks chat at the right of an online lobby is on `main` (after the spec change of PR 55), give the lobby the space left of it and drop its allowance for a lower-left chat; then open the PR.
- Tried and ruled out: nothing.
- Waiting on treemom: nothing (her lobby-chat choice is Q111).
- Last verified: `cargo test -p ui --locked lobby`, 22 passed, 2026-12-10.

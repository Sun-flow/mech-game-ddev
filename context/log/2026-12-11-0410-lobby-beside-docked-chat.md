# Package 25 follow-up: the lobby beside the docked chat, and the base dialog

- Date and who: 2026-12-11 UTC, Claude (cloud session) for treemom.
- PR and branch: opened with this commit (the pull request "Lobby: lay out beside the docked chat; use the base confirmation dialog"), `claude/project-thread-42cn08`
- Input: treemom's choice of a chat docked at the right of an online lobby (spec change of PR 55, router of PR 60), and PR 53's fix of `base::pieces::confirmation_dialog`, passed on by the build thread after package 25 (PR 52) merged.
- Changed: `crates/ui/src/screens/lobby.rs`: the lobby lays out in the space `context.ui` has left (`available_rect_before_wrap`), so it sits left of the chat panel the router docks on the right; the Leave question uses the base `confirmation_dialog` instead of the Settings screen's own dialog. `crates/ui/src/screens/lobby/tests.rs`: a test that no lobby control reaches under a 480-point panel docked on the right (it failed before the change).
- Verified: `cargo fmt --check`, clean; `cargo clippy --all-targets --locked -- -D warnings`, clean; `cargo test --workspace --locked`, 1917 passed, 0 failed, 1 ignored (the `net` test that needs the internet); `python3 context/check.py`, all checks passed. Toolchain 1.100.1, Linux, headless. Not run: how the lobby and the docked chat look in a real window, which waits for treemom's Windows PC.
- Open: nothing.

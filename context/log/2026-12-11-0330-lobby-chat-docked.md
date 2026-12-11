# Chat docked on the right of the lobby

- Date and who: 2026-12-11 UTC, Claude (cloud session) for treemom.
- PR and branch: opened with this commit (the pull request "Dock chat on the right of the lobby"), `claude/project-thread-996qjh`
- Input: treemom's choice on the build thread, 2026-12-10: chat in the lobby is docked on the right and always open, as the lobby mockup draws it; written into section 10.11 ("In the lobby") by the spec change of Q111 and A105.
- Changed: `crates/ui/src/base/pieces/chat.rs`: the open panel's body is shared by a new `show_docked_chat`, a right-docked panel drawn with the lobby, 480 points wide or half the window where narrower; Enter in its field sends and keeps focus there; Escape gives focus back to the control that had it before, or to none. `crates/ui/src/base/router.rs`: in the lobby the router draws the docked chat before the lobby, so the lobby lays out beside it and keeps its input; `chat.open` or Enter with nothing focused moves focus to the field. Tests in `base/router/tests.rs`.
- Verified: `cargo fmt --check`, clean; `cargo clippy --all-targets --locked -- -D warnings`, clean; `cargo test --workspace --locked`, 1748 passed, 0 failed; `python3 context/check.py`: one failure, check 6, from a work file of another branch that reached `main` (fixed by its own pull request), none from this branch. Linux, headless.
- Open: reading: the panel is half the window wide where 480 points would not leave the lobby room (at 200% the smallest window is 640 points wide).

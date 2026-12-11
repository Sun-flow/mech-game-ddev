# Package 27 follow-up: treemom's answers in the match screens

- Branch: `claude/project-thread-50roqv`, stacked on `claude/project-thread-rq6hjq` (PR 61, the spec wording of Q194 to Q204, A111) until it merges. PR: not opened yet.
- State: branch restarted, work claimed. Files: `crates/ui/src/screens/draft_ban.rs`, `battle.rs`, `round_result.rs`, `game_over.rs`, `escape_menu.rs` and their tests.
- Next action: tests from PR 61's SPECS.md wording (10.1, 10.4, 10.6 to 10.8, 7.5, 12.4, UI6), then the code: no match top bar on Draft/ban and Game over; Game over focus on the first control; verification text only with debug tools on.
- Tried and ruled out: nothing yet.
- Waiting on treemom: whether Game over's "(not verified)" and "results could not be verified" stay (asked by the build thread); kept as built until then.
- Last verified: branch cut from fc9facc, 2026-12-11.

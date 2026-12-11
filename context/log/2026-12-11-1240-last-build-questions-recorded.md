# treemom's answers to the last open questions recorded (Q81, Q83 to Q85, Q215 to Q225)

- Date and who: 2026-12-11 UTC, Claude (cloud session, Opus 5.5), for treemom
- PR and branch: not opened yet when this was written; `claude/project-thread-rq6hjq`
- Input: treemom's answers on an approval page of 2026-12-11 to the fifteen questions still open. Twelve she settled as proposed. On three she chose otherwise: Q216 ("Open with focus on the field", with a note that Space confirms in game only with the accessibility controls on), Q222 ("Only the bound keys pan") and Q223 ("Charts in replays too").
- Changed:
  - `context/decisions/2026-12-11-last-build-questions.md`: her choices and notes word for word, and our readings, each marked.
  - `context/open-questions.md`: the fifteen questions moved to Answered, in number order; the paragraph under "Open" says nothing is open.
  - `context/todo.md`: under Phase 5, the unticked line "Replays show the damage chart and match statistics (Q223)"; under Later, her strike-out animation for banned kinds (Q218).
  - `context/definition-of-done.md` is not changed: no item states the old rule for Space, the old rule for the field's arrow keys, or what a replay shows.
  - `SPECS.md`, in a commit of its own: sections 5.4, 6.3 (R6.19), 6.8, 7.3 (R7.6), 10.1, 10.4, 10.5, 10.6, 10.7, 10.9, 10.10, 12.10, 12.11 (the settings table, not the example file), 12.14, 13.1, 13.2, 13.3; decisions A116 (Q216, Q222), A117 (Q217, Q223 to Q225) and A118 (the other nine); the questions index.
- Code owed, not written yet:
  1. The Build screen opens with focus on the field, and Space on the Build, Battle and Result screens fires its binding (by default it recentres the camera) whatever has focus, unless "Arrow keys move packs" is on (`ui`, `game`).
  2. The Build field pans the camera only through the pan actions' bindings, not from the arrow keys themselves (`ui`, `game`).
  3. A replay's Result and Game over screens show the "Damage this round" chart and the match statistics (`game`, `session`).
  The tests that state the old rules change with that code: in `crates/game/src/core/tests.rs`, among others, `space_presses_the_focused_button_and_does_not_recentre`, `space_buys_from_the_focused_shop_and_does_not_recentre` and `the_arrow_keys_pan_from_the_field_at_one_speed`; in `crates/ui/src/screens/build/tests.rs`, `section_10_5_the_tab_order_is_shop_field_toolbar` and the tests that press Tab to reach the field; in `crates/ui/src/base/router/tests.rs`, `q156_space_on_a_focused_button_is_taken`.
- Not changed, and left for treemom: the Controls page's line under "Arrow keys move packs", "Accessibility: on the Build screen the arrow keys move the selected packs, not the camera" (section 10.9), does not mention that the setting also gives Space its press back on the Build, Battle and Result screens. Changing it is a text-table change, so it would come with item 1 if she wants it.
- Verified: `python3 context/check.py`, all checks passed before each commit. No code changed, so the test command was not run.
- Open: every question up to Q225 is answered. The three code changes above, and whether the Controls page's line should mention Space.

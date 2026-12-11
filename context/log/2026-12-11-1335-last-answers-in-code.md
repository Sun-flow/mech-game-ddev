# treemom's last answers applied to the code (Q216, Q222, Q223)

- Date and who: 2026-12-11 UTC, Claude (cloud session, Opus 5.5 leading; code written by Fable 5.2 subagents, second reading by Opus 5.5 at high effort)
- PR and branch: see the pull request of `claude/project-thread-349nlb`
- Input: decisions A116 and A117 (`context/decisions/2026-12-11-last-build-questions.md`); treemom confirmed the Space reading on 2026-12-11.
- Changed:
  - `crates/ui/src/base/router.rs`, `base/focus.rs`: on Build, Battle and Result, with no menu, dialog or chat panel over them and no text field focused, Space presses are dropped before any screen draws, so Space activates nothing and `game` fires its binding (by default `camera.recentre`); with "Arrow keys move packs" on, Space activates as before. New `focus::start_on`.
  - `crates/ui/src/screens/build.rs`, `build/field.rs`: the screen opens with focus on the field (only when nothing is focused, so a menu closing over Build keeps the focus given back); the field no longer pans with the arrow keys itself, so panning goes through the pan bindings; with the setting on, the arrow keys move the selected packs whatever they are bound to.
  - `crates/game/src/tools/replay.rs`: a replay's Result shows the "Damage this round" chart and Game over the match statistics and best packs, computed with the live match's functions; `session::match_flow::{damage_rows, at_battle_start}` became public for that.
  - Tests in `ui` router and build tests, `game` core, input and replay tests; old-rule tests rewritten.
  - `context/todo.md`: the Phase 5 line for charts in replays ticked.
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (2,286 passed, 0 failed, 2 ignored), `python3 context/check.py` all passed, on Linux. Not run on Windows.
- Open: the Controls page's fixed-keys texts in `crates/ui/src/screens/settings.rs` ("Enter and Space: Activate"; the arrow keys "on the field, pan the camera") and the line under "Arrow keys move packs" (10.9) do not yet say what Q216 and Q222 changed; wording is proposed in the pull request for treemom. `UiOutput::camera` is now never set by `ui` (kept; removing it is an interface change). Escape pressed with a control focused does not remember that control as the escape menu's opener (the library drops focus on Escape), so Resume gives focus to nothing; this predates this work.

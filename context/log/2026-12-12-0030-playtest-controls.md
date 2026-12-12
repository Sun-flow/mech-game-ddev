# Right-drag pan, grabbed packs and the wheel by what is under the cursor

- Date and who: 2026-12-12, a Claude Opus 5.5 session for treemom
- PR and branch: see the pull request of `claude/project-thread-3c3pp2`
- Input: treemom's first playtest feedback, bullets 2 to 4 (brief B0.6); [decision note](../decisions/2026-12-11-playtest-controls.md)
- Changed: `SPECS.md` (A123; sections 10.1, 10.5 "Grabbing", 10.12 "Whose the mouse is" and "Pan by dragging", 12.10 mouse line), in commits before the code. `crates/game`: the right button drags the camera like the middle button (`input.rs`, `core.rs`, `shell.rs`); the wheel and both buttons ignore the parts of the arena view the interface reports as covered. `crates/ui`: `UiOutput::arena_covers` (new field; the Build screen reports its selected-pack panel); `screens/build/field.rs` grabs packs (click on a selected pack, or the drag box), follows the cursor with no button held, places on the next click, keeps the grab on a refused spot; `build.rs` drops removed packs from a grab and Escape puts grabbed packs back; the fixed keys list names the right button and the wheel's new meaning. Tests: seven in `build/tests.rs`, two in `input/tests.rs`, one whole-game test in `core/tests.rs`; `un16_...` puts the grab back with Escape before its second box, and the fixed-keys test expects the new texts.
- Player-facing: three rows in `PATCH_NOTES.md` Unreleased (right-drag pan, grabbing, wheel over the pack panel)
- Compatibility: none
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass; `cargo test` on Linux: 2,269 passed, 1 failed, 2 ignored, then the one failure (`section_12_10_the_fixed_keys_name_no_ghost`, which pinned the old texts) fixed and re-run alone: passed. `python3 context/check.py`: OK. Not run: Windows, and on screen (a cloud session cannot open a game window).
- Open: treemom to confirm the readings listed in the decision note; feel on screen is untested.

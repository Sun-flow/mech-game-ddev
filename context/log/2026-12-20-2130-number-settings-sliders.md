# The number settings of the Settings screen are sliders

- Date and who: 2026-12-20, written by a subagent (Fable, medium effort) for a Claude session in the project thread, with a second reading by a subagent (Opus, high effort)
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/163, `claude/project-thread-56qx1i`
- Input: treemom's note on Q396 and her choice "Sliders as shown" on a card, after a mockup ([decision note](../decisions/2026-12-20-number-settings-sliders.md); Q412, A183)
- Changed:
  - `SPECS.md` 10.9 (Contents and Controls) and the Interface scale row of 12.11, in a commit before the code; `SPECS-decisions.md` A183
  - `crates/ui/src/base/controls.rs`: `slider`, with `SliderRange` for the places of a number (the frame-rate cap's "Off" is the place below 30) and `slider_track`; its tests in `controls/tests.rs`
  - `crates/ui/src/screens/settings.rs` and `settings/rows.rs`: the six number rows use the slider and take `Intent::Set`; `NumberSpec`, its step and the rule for a value between steps are gone
  - `crates/settings/src/values.rs`: one comment
- Player-facing: 1 row in `patch-notes/2026-12-20-2130-number-settings-sliders.md` (Settings)
- Compatibility: none. The settings file, its ranges and its defaults are unchanged
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`: 3,122 passed, 0 failed, 2 ignored before the second reading's fixes, and `ui`, `game` and `settings` again after them (Linux, 2026-12-20); `python3 context/golden_digests.py`; `python3 context/check.py`. Seen in a running game on a virtual display: a press and a drag set the number, the focus ring is around track and value, the Controls page's sliders. Not run: Windows (CI will); a touchpad
- Open:
  - Readings of the spec, for treemom's review: a press counts only where it begins on the track, not on the value's words; a pointer exactly between two places takes the higher; the handle has a thin dark outline; no hover or pressed look
  - The second reader held that a press and release within one frame, as a touchpad's tap sends, would set nothing. The slider now also reads the click, but the test of it passes without that change, so the test harness does not show the case
  - A press on the track does not give the slider keyboard focus, as a box with two arrows does not either
  - The slider tells a screen reader its value as words only; screen-reader support is on the Later list
  - The mockup of `context/design/mockups/10-09-settings` still shows boxes with arrows for the numbers

# The refactor pass's follow-ups, the screens: one dialog rule, the theme from the first frame, pressed icon outline, "-0"

- Date and who: 2026-12-20, a Claude session in the project thread (Fable, medium effort), with a second reading of the spec and code commits by a subagent (Opus, high effort)
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/158, `claude/project-thread-lb9kn5`
- Input: treemom's answers Q383, Q384, Q386, Q387 and Q389 on the page "Refactor pass: what the agents found and did not change" ([decision note](../decisions/2026-12-20-refactor-pass-findings.md))
- Changed:
  - `SPECS.md` 10.1 (three new items: Dialogs, Icon buttons, The first frame), 10.7, 10.11, 10.15, 16.8 and `SPECS-decisions.md` A179 to A182, in commits before the code
  - `crates/ui/src/base`: `pieces::dialog_buttons` is the button row of both dialogs (`confirmation_dialog`, `controls::dialog`): focus held on the safe button from each opening by `hold_first_focus`, buttons on a line that wraps; the screens' dialog's own "settled" mark is gone
  - `Ui::prepare` (`router.rs`) puts the theme and the interface scale on the context; `crates/game/src/core.rs` calls it before each pass begins, and `frame_in` themes its own first pass for a caller that did not; `small_muted_points` is `small_muted` again (24 sites)
  - `pieces::icon_button` takes `pressed: bool`; `icon_button_box` gives the pressed box the text colour's outline for Mute as for Units
  - `screens/round_result.rs`: a life-point change of zero in a round that counts reads "-0"; a round that does not count still reads "no change", points still "+0"
  - `context/notes.md`: the item on the unthemed first pass is removed, as it no longer holds
  - tests: `section_10_1_the_first_pass_is_drawn_with_the_theme`, `section_10_1_a_dialog_reopened_after_no_answer_starts_on_its_safe_button`, `section_10_1_a_dialogs_buttons_wrap`, `section_10_1_a_pressed_icon_button_is_outlined_in_the_text_colour`; four expectations of the Result screen's tests read "-0"
- Player-facing: 3 rows in `patch-notes/2026-12-20-1432-refactor-followups-screens.md` (Screens)
- Compatibility: none
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace -j 4`: 3,060 passed, 0 failed, 2 ignored (Linux, 2026-12-20; comments only changed after that run); `python3 context/golden_digests.py`: the 1,091 lines match the base's; `python3 context/check.py`.
  On a virtual screen (Xvfb, software graphics; pictures in the project's files, not committed):
  - Q384: with the first frame held for 4 s by a temporary change, `main` showed it unthemed (buttons borderless and smaller, the Display name field 20 points high, everything above its place); this branch's first frame is the same picture as every later frame. Unheld it is one frame, a flicker at start.
  - Q383: the gap was not seen. On `main`, "Keep these settings?" left to time out and opened again by a mouse click on Apply took Enter as Revert, so focus was on Revert; the new test passes on the old rule too. This branch behaves the same there (Shift+Tab went from Revert to Keep) and the dialogs are drawn as before (0 pixels differ).
  - Not seen on a screen: the pressed Mute button (it needs a second player), "-0" on the Result screen, a dialog wide enough to wrap (no text of today's is). Not run: Windows (CI will).
  The second reader found no fault in behaviour; its points on the scale in the spec's sentence, two comments and A179's wording are taken in.
- Open:
  - Two readings for treemom: the form "-0" (the other candidate was "0"), and that a round that does not count keeps "no change"
  - With the debug tools on, a pending change of zero shows the computed LP after, not "pending"; so it was before, and the spec does not say
  - Found on `main` and not part of this work: under a window manager on the virtual screen, Apply with Mode Borderless ends the game with a graphics validation error (`render/src/device.rs`, a scissor rectangle of the new window size on the old render target); it has a thread of its own
  - The slider for number settings waits for treemom's word on a mockup; the small fixes (Q390 to Q396) and the simulation pass (Q397) are other pull requests

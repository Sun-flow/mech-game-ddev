# An edit of the draft plan shows in the frame that asked for it

- Date and who: 2027-01-02, Claude (Opus 5.6) for treemom
- PR and branch: the pull request of branch `claude/project-thread-7lujy8`
- Input: treemom, project thread, 2027-01-02: players report flickering when dragging units in the build phase, with a recording; then "shouldn't the plan be updated immediately,and then any following frams have the correct plan too?" ([playtest entry](../playtests/2027-01-02-drag-flicker.md))
- Cause: the interface notices the release while it is laid out, and `game` applied what it asked for at the start of the next frame. The drag had ended and the plan did not hold the move yet, so one frame drew the pack at its old place. 0.6.1 does the same; it is not a matter of drawing only on a change, since every frame is drawn.
- Changed:
  - `SPECS.md` 5.4 and 10.5: an edit is applied before the frame that asked for it is drawn, and the interface is laid out again over the changed plan.
  - `game`: `Core::frame` applies the edits of the draft that the interface pass returns first and runs the pass again without events, as it did already for the first frame of a match. Every other command still waits for the next frame, and what follows one waits with it.
  - A first fix on the branch, in which the Build screen carried the packs through that frame, was taken out again.
- Player-facing: [patch-notes/2027-01-02-1555-edits-show-in-their-own-frame.md](../../patch-notes/2027-01-02-1555-edits-show-in-their-own-frame.md): units no longer flash back when let go
- Compatibility: none
- Verified:
  - `cargo nextest run --workspace --bins -E 'package(game)'`: 416 passed, 0 failed. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` clean; `python3 context/check.py` passes. The whole suite is GitHub's (A259).
  - Three new tests in `core/tests/buttons.rs` (a drop and its label, a drop over the shop, an edit counts once) fail without the change.
  - On a virtual display, recorded at 60 frames a second with the game capped at 30: without the change the pack is back at its old place for a frame after five drops of five, with it after none.
  - Not run: Windows, or a real graphics card.
- Open: the cost is one more layout of the Build screen in a frame with an edit; it was not measured.

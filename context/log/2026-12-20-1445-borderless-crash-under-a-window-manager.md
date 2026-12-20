# Borderless applied under a window manager no longer stops the game: every pass is drawn at the frame's own size

- Date and who: 2026-12-20, a Claude session in the project thread (Fable), with a second reading of the code commit by a subagent (Opus, high effort)
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/159, `claude/project-thread-vsnbx9`
- Input: another thread's report, passed on in the project thread (2026-12-20): on Xvfb with openbox, Settings > Display > Mode Borderless > Apply stops the game every time, with the graphics library's error "Scissor Rect { x: 0, y: 0, w: 1920, h: 1080 } is not contained in the render target (1280, 720, 1)"
- Changed:
  - `crates/render/src/device.rs`: `Frame::size`, the size of the texture a frame is drawn to; `crates/render/src/world.rs` reads it
  - `crates/game/src/shell.rs`: `View::draw` sizes the interface pass from the frame (`interface_screen`), where it read the window's size, and tells the renderer the window's size before each frame
  - test: `the_interface_is_drawn_at_the_frames_size_not_the_windows`
- Player-facing: 1 row in `patch-notes/2026-12-20-1445-borderless-crash-under-a-window-manager.md` (Settings)
- Compatibility: none
- Verified: on Xvfb with openbox and software graphics (Linux, 2026-12-20): the error reproduced at `616472f` every time; on the fixed build Borderless applied, left to revert, applied and kept, Windowed applied and F11 both ways give no error and the window takes each size; the frame's size alone, without the renderer following the window, gives no error either. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`: 3,057 passed, 0 failed, 2 ignored; `python3 context/check.py`. The second reader found no defect: the interface library cuts every clip rectangle to the screen it is given, the world pass already clipped to the texture, and a repeated size does not configure the surface again. Not run: Windows, a hardware graphics card, a release build
- Open:
  - The cause is the window manager's order of events: the window reports its new size before the resize event arrives. Only a debug build stops on the error (`watch_faults`); a release build logs it and loses the frame, which was read from the code and not seen
  - When the error first appeared was not looked for; the virtual-screen review of 2026-12-16 applied Borderless without it

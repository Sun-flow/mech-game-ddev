# The answers to package 60's questions; "Send on GitHub" opens through the `webbrowser` crate

- Date and who: 2026-12-23, an agent session for treemom; read by a second, lower-tier model
- PR and branch: [pull request 206](https://github.com/Sun-flow/mech-game-ddev/pull/206), `claude/project-thread-9daq0x`
- Input: treemom's answers to P60.1 to P60.9 on a decision page ([decision note](../decisions/2026-12-23-feedback-and-upload.md)): eight as built, P60.2 changed.
- Changed:
  - `SPECS.md` 2.2, 5.1 and 13.10 (R18.25), A244, in commits before the code; `context/open-questions/P60.md` is gone, its rows answered; `server/README.md` says what she kept.
  - `game`: `browser.rs`, which opens the issue page through `webbrowser` on a thread of its own and falls back to `xdg-open` on Linux; `launch_command` now starts the file manager only.
  - `harness`: `tests/workspace.rs` lists the crate. The lock file gained no crate.
- Player-facing: [patch notes](../../patch-notes/2026-12-23-0835-feedback-and-upload-answers.md): more ways to open the browser on Linux.
- Compatibility: none
- Verified:
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test --workspace` on Linux 4,029 passed, 0 failed, 2 ignored. After the `xdg-open` fallback was added: `cargo test -p game` 385 passed, `-p ui feedback` 40, `-p harness --test workspace` 6.
  - On Linux with stand-in programs: `BROWSER` and the `xdg-open` fallback each got the address whole, as one argument; a failing or missing `xdg-open` is an error.
  - `python3 context/check.py` passed. The golden digests were not compared here, as `sim` is untouched; CI compares them.
- Open: the browser opening through the crate has not been seen on a real Windows machine (AC118); what treemom saw on 2026-12-22 was `rundll32`.

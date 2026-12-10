# Main compiles again; a test that Enter on a focused control does not open chat

- Date and who: 2026-12-10 UTC, Claude (cloud session) for treemom.
- PR and branch: opened with this commit (the pull request "Package 12 follow-up: fix the build on main, test Enter and chat"), `claude/project-thread-996qjh`
- Input: the build thread asked, after treemom's note on chat in her answers to package 12's choices, to check that the router follows section 10.11 for Enter. It does; this adds the missing test of the negative case. The test was pushed just after the pull request "Package 12: the interface base" merged, so it comes in this follow-up.
- Changed: `crates/ui/src/base/pieces.rs` and its test fixtures: the pull request for render's interface (pattern_mesh takes the half side in pixels) and the interface base merged within minutes of each other, and main stopped compiling; the swatch now passes its half side in pixels. `crates/ui/src/base/router/tests.rs`: a test that Enter while a control has keyboard focus leaves chat closed. With the focus guard in `router.rs` removed, the test fails.
- Verified: `cargo fmt --check`, clean; `cargo clippy --all-targets --locked -- -D warnings`, clean; `cargo test --workspace --locked`, 1494 passed, 0 failed; `python3 context/check.py`, all checks passed. Linux, headless.
- Open: nothing.

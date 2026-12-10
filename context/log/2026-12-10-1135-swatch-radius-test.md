# A test that a swatch asks for its pattern in pixels

- Date and who: 2026-12-10 UTC, Claude (cloud session) for treemom.
- PR and branch: opened with this commit (the pull request "Test that a swatch asks for its pattern in pixels"), `claude/project-thread-996qjh`
- Input: the build thread asked for a test with the fix that made `main` compile again; the test was pushed a moment after that fix merged.
- Changed: `crates/ui/src/base/pieces/tests.rs` only: a swatch hands `render::team::pattern_mesh` its half side in physical pixels at display scales 1, 1.5 and 2 (section 12.6, the one-pixel minimum line).
- Verified: `cargo fmt --check`, clean; `cargo clippy --all-targets --locked -- -D warnings`, clean; `cargo test --workspace --locked`, 1495 passed, 0 failed; `python3 context/check.py`, all checks passed. Linux, headless.
- Open: nothing.

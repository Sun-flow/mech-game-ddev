# Crate settings follows the 1% interface scale step (Q119)

- Date and who: 2026-12-10 UTC, Claude (cloud session), for treemom
- PR and branch: pull request 55, `claude/project-thread-rq6hjq`
- Input: the spec change for Q119 earlier on this branch (section 12.11: no number has a step when it is loaded; the example settings file no longer says "in steps of 5"). The checks of pull request 55 failed on it: the test `the_default_file_is_the_block_of_the_spec_byte_for_byte` in crate `settings` compares the default file with the spec's block.
- Changed:
  - `crates/settings/tests/values.rs` and `crates/settings/tests/file.rs`, first: the range table expects a step of 1 for the interface scale; loading keeps 77, 78, 103 and 198 as they are; the clamp test uses 70, which is below the range. Seen to fail before the code changed (two tests in `values`, one in `file`).
  - `crates/settings/src/values.rs`: the interface scale's step in the range table is 1 and loading only clamps it. `crates/settings/src/file.rs`: the default file's comment reads "# per cent, 75 to 200".
- Verified: `cargo fmt --check` clean; `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked`: 1,546 passed, 0 failed, 1 ignored (the internet test of package 10); `python3 context/check.py`, all checks passed.
- Not done here: the accessibility check of package 12 still lays screens out at every fifth per cent (`every_scale`); its thread changes that in its next base pull request. The settings screen of package 25 (pull request 52) already steps by 1. Written by the session's own model without a second reader; the change is six lines of code.

# Ranges: Dragoon 120, Echo 200, Artillery 400

- Branch: `claude/project-thread-45bvit`, cut from package 55's branch (`claude/project-thread-w4t6ms`, pull request 182) at `647a606d`, as the Echo's numbers are there. PR: not opened yet.
- State: decision note and row, `SPECS.md` 12.1 and 12.16, the data table, the counter table and the tests that pinned the old numbers are committed; the balance suites are run and their reports kept as `balance/ranges-2026-12-22/` with the project's files.
- Next action: the second reading of the diff, then the closing commit and the pull request.
- Sim: yes
- Numbers: A214, Q453, Q454
- Tried and ruled out: a Dragoon range of 130 or 140 as a middle way; neither meets `dragoon-v-ranger` and both push `mixed-even` over its band.
- Waiting on treemom: Q453 and Q454; neither blocks the merge.
- Last verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean and `cargo test --no-fail-fast` 3,425 passed, 0 failed, Linux, 2026-12-22.

# The test gate runs in about a minute: optimized dependencies and `sim` in the dev profile, and a build cache in CI

- Date and who: 2026-12-12, an Opus agent at high effort, thread "Speed up the test runs".
- PR and branch: see the pull request of `claude/project-thread-7cfz62`.
- Input: treemom's message of 2026-12-12 asking to speed up the test runs, in general: the local gate, CI and agents' runs.
- Changed:
  - `SPECS.md` 13.8: the development profile compiles dependencies and `sim` at opt-level 2, with debug assertions and overflow checks on. 13.9: CI also runs on each push to `main` and keeps a build cache.
  - Root `Cargo.toml`: `[profile.dev.package."*"]` and `[profile.dev.package.sim]` at `opt-level = 2`. Release builds unchanged.
  - `.github/workflows/ci.yml`: `Swatinem/rust-cache@v2` after the toolchain step; trigger `push` to `main` added, so pull requests can read `main`'s cache.
  - `context/setup.md`, Commands: the first build's cost, and running only what failed with the same `-p` each time.
- Player-facing: none.
- Compatibility: none. Golden digests unchanged.
- Verified (Linux, 4 cores, 15 GB):

  | Step | Before | After |
  | --- | --- | --- |
  | Tests run, `cargo test --workspace --locked` after `--no-run` | 7 min 16 s | 54 s |
  | Interface tests (399) | 3 min 49 s | 21 s |
  | Slowest test (`round_result` R11.8 checks) | 2 min 13 s | under 21 s |
  | `sim` determinism tests (5) | 41 s | 4 s |
  | Rebuild after an edit to `ui` | 6 to 15 s | 4 to 6 s |
  | Rebuild after an edit to `sim` | 1 min 15 s | 20 s |
  | Cold build of the test targets, after clippy | 1 min 53 s | 5 min 35 s |
  | Tests passed, failed, ignored | 2,430, 0, 2 | 2,430, 0, 2 |

  `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` clean; `python3 context/golden_digests.py` 795 lines match; `check.py` passed. Windows and the cache by CI only.
- Open: the cache's effect is seen only from the second CI run on a pull request, or after this merges and `main` runs once. Not done: cargo-nextest (runs test programs in parallel; would change the 13.8 gate command for about 30 s more) and fewer scales in the interface checks (A26 asks for every scale).

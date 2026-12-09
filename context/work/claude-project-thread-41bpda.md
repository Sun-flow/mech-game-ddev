# Set up the brief, the legacy audit and the rule book (kickoff Phases 0 to 2, Gate 1)

- Branch: `claude/project-thread-41bpda`. PR: not opened yet.
- State: orienting done (repo read at baseline `9c2f526`, baseline test command run). Writing `context/`.
- Next action: write `brief.md`, `legacy.md`, then the rule-book files and `check.py`.
- Tried and ruled out: nothing yet.
- Waiting on Mae: nothing yet. Gate 1 will ask for answers to the open questions and a decision per legacy row.
- Last verified: `cargo test --locked` on the baseline, 18 passed, 0 failed; `cargo fmt --check` fails; `cargo clippy --all-targets -- -D warnings` fails with 6 errors (all known, old code is exempt). 2026-12-09 UTC.

# Fix the online match after package 23

- Branch: `claude/project-thread-6w9xcz`, restarted from `main` after pull request 56 merged. PR: not opened yet.
- State: branch restarted, work claimed.
- Next action: tests first, then three fixes in `crates/session`: (1) a player who goes while the local Result screen is already done forfeits at once (section 7.6 Outcome; `match_flow/flow/outcome.rs`, allowed by the build thread); (2) a player who is out is not watched for lateness (R7.14, treemom's answer of 2026-12-11); (3) a player who is out follows the host's later phases (R7.7, treemom's answer of 2026-12-11).
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: branch cut from `origin/main`, 2026-12-11 UTC.

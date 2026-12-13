# Build package 44: harness, benchmark and golden scenarios of the larger battles

- Branch: `claude/project-thread-xekqve`, after PR 117 (package 43) merges; built meanwhile on top of it. PR: not opened yet.
- State: claimed. Package 44 of `SPECS.md` 16.11: `mech-harness play --layout ffa-4|rr-8`, `run` and `verify` for both modes, round-robin replays in the game, benchmarks `ffa4-3000` and `rr8-4000` (budgets 11 to 13), golden scenarios `ffa4-1` and `rr8-1`; then the second-milestone review with four machines (AC81), which needs treemom's machines.
- Next action: write the package with a Fable agent (medium effort), then an Opus high reading.
- Tried and ruled out: nothing yet.
- Waiting on treemom: merges of PRs 115 and 117.
- Last verified: on top of `f78d33b`, 2,582 tests passed, 2026-12-13.

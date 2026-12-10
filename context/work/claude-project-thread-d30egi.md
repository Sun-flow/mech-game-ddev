# Build package 3: numbers and generator

- Branch: `claude/project-thread-d30egi`, cut from `claude/project-thread-rq6hjq` (package 1, pull request 14, not merged yet), so its pull request is stacked on that one. PR: not opened yet.
- State: claimed. `SPECS.md` section 15.6, row 3 (tier Deep): fill in the bodies of `crates/sim/src/num/` (`fx.rs`, `geom.rs`, `ids.rs`, `rng.rs`) from sections 6.2 to 6.4, tests first.
- Next action: write the tests from rules R6.7 to R6.25 and the test vectors, see them fail, then fill in the bodies.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10 UTC.

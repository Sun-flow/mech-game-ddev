# A balance command for the harness, a counter suite and the testing plan

- Date and who: 2026-12-12, Claude (balance pass thread)
- PR and branch: see the pull request of `claude/project-thread-d3kbjl`
- Input: treemom asked for a balance pass over units and techs: test scenarios of unit compositions, headless simulations with DPS averages and matchup tendencies, counters that work without shutting the other side down, and a plan for testing and balancing units as they are added and changed (project thread, 2026-12-12).
- Changed: `SPECS.md` 13.5 (the `balance` command, committed before the code); `crates/harness/src/balance/` (suites `matrix`, `techs`, `mixes` and JSON suites with bands; formation placement; per-matchup, per-kind, tech and fit tables; CSV); `crates/harness/src/main.rs` (the command and its usage line); `crates/harness/suites/counters.json` (15 counter and tier checks with bands); `crates/harness/tests/balance_command.rs`; `context/design/balance-testing.md` (the plan: suites, targets, limits, steps for a number change and for a new kind or tech, watch list) and its row in `design/README.md`; step 0 of `context/balance/README.md`; a row in `status.md`.
- Player-facing: none
- Compatibility: none (no game number changed; the simulation is untouched)
- Verified: `cargo fmt --check`, `cargo clippy -p harness --all-targets -- -D warnings`, `cargo test -p harness` (all passed, Linux, 2026-12-12); the four suites run on `main`'s numbers; `python3 context/check.py`. The full workspace test gate was not run, as no other crate changed; CI runs it.
- Open: the number changes the pass proposes are on a decision page for treemom and go in a pull request of their own once she answers. On `main`'s numbers 6 of the 15 counter checks pass, so `counters.json` exits with status 1 until the balance changes or the bands do.

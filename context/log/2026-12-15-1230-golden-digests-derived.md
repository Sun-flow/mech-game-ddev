# Golden digests derived instead of committed (A144)

- Date and who: 2026-12-15, the thread "Stop golden digest merge conflicts" (Opus lead).
- PR and branch: [PR 132](https://github.com/Sun-flow/mech-game-ddev/pull/132), `claude/project-thread-l71anb`.
- Input: treemom, project thread, 2026-12-14 and 2026-12-15: the golden digests conflict between parallel branches; "Is there a way to make these files derived, instead of copied"; "ok, we can implement your proposal" (page rows gd3, gd7, gd8; [decision note](../decisions/2026-12-15-golden-digests-derived.md)).
- Changed:
  - `SPECS.md` 5.1, 13.8, 13.9; `SPECS-decisions.md` A144.
  - `crates/sim/golden-digests.txt` and `crates/harness/tests/fixtures/` removed; `scenario_command.rs` checks each scenario prints its own lines; the harness's `leavers.rs` and `stepper_cross_check.rs` play the leaver matches with `session`'s test table (`net` a dev-dependency of `harness`); `session`'s fixture test removed.
  - `.github/workflows/ci.yml`: digests kept per system on pushes to `main`, compared on pull requests, job "Golden digests agree"; `context/golden_digests.py` rewritten (local comparison with the merge base, `--print`, `--base-build`, `--compare`).
  - `context/check.py` check 17 and its tests; `Sim:` line in `work/README.md`; `setup.md` "Parallel branches"; `balance/README.md` step 5; `notes.md` hazard; `log/README.md` code `sim`; `status.md` harness row; `DEVELOPING.md`; `context/README.md` index row.
- Player-facing: none.
- Compatibility: none.
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked` 2,739 passed, 0 failed, 2 ignored (one fewer: the fixture test went); `python3 context/golden_digests.py` 955 lines match the merge base; `--compare` fails on an undeclared change; `python3 context/test_check.py` 50 passed; `check.py` passed.
- Open: the first CI runs of the new steps are this PR's; `setup.md` was already over its word limit and is now 2,704 of 2,600 (warning).

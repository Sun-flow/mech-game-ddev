# Build package 18: projectiles in flight, barriers and kill effects

- Branch: `claude/project-thread-2pv58l`, cut from `claude/project-thread-02xwpd` (package 17, PR 27), so the pull request is stacked on PR 27. PR: not opened yet.
- State: claimed. Nothing written yet. The package fills `crates/sim/src/projectile/flight.rs` (tick step 7) and `crates/sim/src/projectile/kill_effects.rs` (tick step 8) and touches no other file under `crates/`.
- Next action: write the tests from `SPECS.md` (row 18 of section 15.6 and the sections it lists), then the bodies.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10.

# Build package 19: proof of the simulation (scenarios, golden digests, bench, harness scenario command)

- Branch: `claude/project-thread-x9nn0j`, stacked on `claude/project-thread-czu61w` (PR 35). PR: not opened yet.
- State: package built. `sim::scenario` builds `duel-2000`, `ffa-5000` and 58 golden scenarios (39 kind duels, 13 tech trials, 5 wall layouts, `ffa-8`); determinism, scenario and whole-battle tests in `crates/sim/tests/`; `mech-harness scenario`; `mech-bench`; golden digests in `crates/sim/golden-digests.txt`, written on Linux by the release harness and equal to the debug harness's output; CI step added. Windows values not yet compared: the first CI run on the pull request does that.
- Next action: open the pull request; check that the Windows job's golden step passes.
- Tried and ruled out: nothing.
- Waiting on treemom: nothing.
- Last verified: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --workspace --locked`, 1,220 passed, 0 failed; `python3 context/check.py` shows only the two known failures of 7bfa18f92 and a12758642; 2026-12-10.

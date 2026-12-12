# Make the test gate and CI faster without losing coverage

- Branch: `claude/project-thread-7cfz62`. PR: not opened yet.
- State: measured on `main` (Linux, 4 cores): `cargo test --workspace` runs its tests in 7 min 16 s, the interface's 399 tests in 3 min 49 s. With dependencies and `sim` at opt-level 2 the same 2,430 tests run in 54 s and the golden digests are unchanged.
- Next action: `SPECS.md` 13.8 first, then the dev profile in the root `Cargo.toml`, a build cache in CI, and the commands in `setup.md`.
- Tried and ruled out: fewer scales in the interface checks (A26 asks for every scale; not needed once egui is optimized); cargo-nextest (would change the gate command of 13.8 for about 30 s more).
- Waiting on treemom: nothing.
- Last verified: `cargo test --workspace --locked` 2,430 passed, 0 failed, 2 ignored, 2026-12-12.

# Consolidate and refactor the code: one implementation per behaviour, in every crate

- Branch: `claude/project-thread-56qx1i`. PR: not opened yet.
- State: two waves of agents (Fable, high effort) have refactored every crate, 89 commits, merged here with `main` at `5435ae5`; three second readings (Opus, high effort) found no behaviour difference; the gate passed with 2,821 tests and the golden digests match the base's.
  treemom asked (2026-12-19) for a pass over the whole repository that breaks behaviour into small named functions and removes code that is repeated for the same purpose, so that duel, free-for-all and round robin share one set of mechanics for what the interface shows, for battles and for deployment; networking, the interface, the balance tools and the rest are in scope too.
- Next action: a last agent removes the mode forks that crossed the waves' file boundaries (the own-pair rule, the scene's round robin fork, "played for points" in four places); then the second reading of that, the gate, the log entry and the pull request.
  The agents' findings, with what was left and why, are in the project files under `overhaul/refactor-2026-12-19/`.
- Sim: no.
  The battle result and the golden digests stay the same; `sim`'s rule code, which packages 46 to 49 and 53 own while they are open (`SPECS.md` 17.13), is surveyed and not moved.
- Numbers: none
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (2,821 passed, 0 failed, 2 ignored), `python3 context/golden_digests.py` (1,023 lines match), Linux, 2026-12-19.

# The Summoner's open points answered, and Death Throes sets off Death Throes

- Date and who: 2026-12-23, Claude (Opus 5.6 at high effort) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/200, which takes in `claude/project-thread-voepcn`
- Input: treemom's answers on the page "Summoner: ten open points" ([note](../decisions/2026-12-23-summoner-open-points.md)), and her word on Death Throes in the project thread ([note](../decisions/2026-12-23-death-throes-chain.md)).
- Changed: `SPECS.md` R21.19, R21.1, R21.14, 6.5 and 12.7 (A240, A241), R8.10 and R21.6 (A242), in commits before the code.
  `crates/sim`: `Unit::revived_hp`, read by the timers and wherever the count of spawns changes; `summoned` counts from 0 to 19 and starts over.
  The mark `by_death_throes` of a death and of a blow is gone, as no rule reads it.
  The open questions of packages 76 and 77 are answered or closed.
- Player-facing: `patch-notes/2026-12-23-0820-summoner-open-points.md`: one Changed tech; the Summoner has not been released, so its two changes are not listed.
- Compatibility: sim
- Verified: on the code merged with #200 at edaf95cd (Linux, 2026-12-23): every workspace test, 4,170 passed, 0 failed, 2 ignored; `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check` and `python3 context/check.py` pass.
  Not run: the benchmark, the balance suites and the golden comparison (CI runs the last).
- Open: nothing of packages 76 and 77.

# Package 49: Poison and Burn

- Date and who: 2026-12-19 and 2026-12-20, a Claude session in the project thread, with a subagent (Fable, medium effort) that wrote the spec move, the code and the tests, and a second reader (Opus, high effort)
- PR and branch: opened with this entry, `claude/project-thread-uwqf3y`, in one pull request with packages 46, 48 and 50 (treemom asked for them stacked so that they merge cleanly, project thread, 2026-12-20)
- Input: treemom asked for every package of `SPECS.md` 17.13 to be built by subagents on Fable at medium effort (project thread, 2026-12-19); package 49 is 17.8 (R17.14, R17.15)
- Changed: `SPECS.md`: 17.8 moved into 6.4 to 6.6, R8.8, R8.10, R8.11, R8.14, 8.13 (examples 21 to 23), 9.3, 10.6, 12.3, 12.4, 12.9; `crates/sim`: techs 33 Toxin and 34 Incendiary Rounds, `projectile/status.rs` (the rolls on a hit), `attack/timers.rs` (damage over time in step 4), five unit fields and two projectile fields in the state and the digest; `crates/render`: the two marks on the health bar; `crates/ui`: the two techs' texts; tests in `ai` and `protocol`
- Player-facing: 4 rows in `patch-notes/2026-12-20-1100-package-49-poison-and-burn.md` (Techs, Screens)
- Compatibility: sim
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast`: 2,955 passed, 0 failed, 2 ignored, Linux, on packages 46 to 50 together, 2026-12-20 (2,895 on 46, 47 and 49 alone); `python3 context/check.py`. The second reader found nothing to fix. Not run: the balance suites (package 52), the marks on a screen
- Open: readings for treemom in the "Moved by package 49" note of 17.8, among them: poison takes a share of the unit's own maximum HP at its level; the marks are drawn only when the health bar is, so "Never" hides them; a tech's effect text gives the chance and not what a stack or a burn does. The unit card's "Poison x3" and "Burning" are package 53's. Budget 9 is Q371

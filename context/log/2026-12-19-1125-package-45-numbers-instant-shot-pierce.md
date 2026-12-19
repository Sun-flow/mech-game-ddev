# Package 45: the playtest 2 numbers, melee splash at 70%, the Sniper's instant shot, the Ranger's pass-through shot

- Date and who: 2026-12-19, a Claude session in the project thread, with a subagent (Opus, high effort) that wrote the spec move, the code and the tests
- PR and branch: not numbered when written, `claude/project-thread-uwqf3y`
- Input: treemom asked for the playtest 2 packages of `SPECS.md` 17.13 to be built for the next full release (project thread, 2026-12-19); package 45 is its first row
- Changed: `SPECS.md`: 17.1 to 17.3 moved into 8, 10.15 and 12 (12.1 rows, the Splash tech per kind, Overwhelm at most 6, Pierce two more units, 12.8, 12.13, 12.14 rule 10, examples of 8.13 recomputed and example 20 added, AC72's Striker range); `crates/sim`: `data/units.rs`, `data/techs.rs`, melee splash at 7/10 (R17.1), `attack/instant.rs` (R17.2), pierce in `projectile/flight.rs` (R17.3), a `Shot` event, `Dodged` without a projectile for an instant shot; `crates/render`: the shot's line; `crates/ui`: unit texts and roles; `context/balance/2026-12-19-playtest-2-numbers.md`; `context/domain.md` rule 10; two `crates/session` test fixtures moved so their battles still last as the tests need
- Player-facing: 16 rows in PATCH_NOTES.md, Unreleased (Balance, Units, Techs)
- Compatibility: sim, events
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast`: 2,781 passed, 0 failed, 2 ignored, Linux, 2026-12-19; `python3 context/check.py`, all checks passed. Not run: `golden_digests.py` (the digests change; CI compares them), the balance suites (package 52), the shot's line on a screen
- Open: tech levels are package 47. The interface's Death Throes text says "within 40 take 150" where 12.3 says 250 within 60 (older than this branch; not fixed here). An instant shot's projectile kind is named `InstantShot` in code because the ground-rules test bans the word "Instant" there

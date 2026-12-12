# No build timer against the AI, and a hit removes at least 1 HP after armour

- Date and who: 2026-12-12, a Claude session for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/99, `claude/project-thread-0w4w9b`
- Input: treemom's first playtest feedback (brief B0.6), bullets 5 and 6; the other four bullets are other branches
- Changed: decision note `2026-12-11-playtest-rule-changes.md` (A126, A127); definition of done UN8 and UI3 (the build timer applies online only); `SPECS.md` 3, 4.1, 4.2, 4.3, R8.8, R8.12, R8.28, 8.13, 10.5, 12.4; `crates/sim` (`deal_damage`, rule constant `least_damage`, tests, golden digests); `crates/session` (the build phase's exchange has no timer against the AI; tests moved the online timer to `online.rs`); `crates/game` and `crates/harness` tests; balance entry `2026-12-11-least-damage-of-a-hit.md`
- Player-facing: two rows in Unreleased of PATCH_NOTES.md (Match: no build time limit against the AI; Balance: every hit removes at least 1 HP)
- Compatibility: sim
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test` 2,290 passed, 0 failed, 2 ignored (the harness both-out test failed in the full run and was re-run alone after its fix); `python3 context/golden_digests.py --write` on Linux, then compare clean; `python3 context/check.py` passed. Not run: the game on screen, Windows CI (runs on the pull request)
- Open: raise the game version before a build with this reaches players (hosts compare only the version text)

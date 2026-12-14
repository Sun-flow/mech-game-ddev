# Units at true size again, and guardrails against build bloat (A138)

- Date and who: 2026-12-14, the thread of the four-player UI fixes (Opus, high effort; Standard tier, so the tests are the review).
- PR and branch: see the pull request of `claude/project-thread-tozkux` after PR 126.
- Input: treemom in the project thread, 2026-12-14: "I think we could still let them be small" (after a four-window test of PR 126's build), and "lets clear the unnecessary build output, and place guardrails to prevent its bloat in the future".
- Changed:
  - `SPECS.md` 10.13 and 13.8, `SPECS-decisions.md` A138.
  - `render`: the 3-pixel minimum radius of A137 is gone; the test that nothing enlarges a unit is back.
  - `Cargo.toml`: the development profile keeps line tables only as debug information; a full check and test run's target folder was about 6 GB, against 8.4 GB before.
  - `context/clean_builds.py`: lists or deletes cargo's build output in the checkout and every worktree, keeping release zips, `dist` and bundles; in `context/README.md` and `context/setup.md`.
  - `context/golden_digests.py`: finds the harness under `$CARGO_TARGET_DIR` when it is set.
  - On treemom's PC (not in git): about 18 GB of build output deleted from the main checkout and two worktrees; the 0.2.0 zips, `dist` and `target/local-main.bundle` kept.
- Seen in the four-window test of PR 126 (2026-12-14): Ready toggles with its tick; the Build standings start folded and mark "locked in"; "Waiting for 3 players" sits clear of the army value; the Build screen opens on the player's zone; the Result screen counts down from 10 s.
  Not seen: "Waiting for Beta and Delta", the battle's ease to the whole field.
  Bought packs still looked stacked at the free-for-all zoom, labels overlapping (Q322's 20 units is a few pixels there).
- Player-facing: the Camera row of `PATCH_NOTES.md` no longer promises the minimum size.
- Compatibility: none (drawing only; golden digests unchanged).
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test --workspace --no-fail-fast` 2,739 passed, 0 failed, 2 ignored; `python3 context/golden_digests.py` 906 lines match; `check.py` passed.
- Open: the pack margin may need to be larger for a free-for-all (asked in the thread).

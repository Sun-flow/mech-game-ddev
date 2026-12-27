# Tests start from the situation they need

- Date and who: 2026-12-27 UTC, Claude (cloud session) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/221, `claude/project-thread-4nuqiy`
- Input: treemom asked for tests that start a match from given conditions instead of searching for a seed that leads to them ([decision](../decisions/2026-12-27-tests-start-from-a-situation.md)); the plan approved the same day.
- Changed:
  - A265, `crates/sim/src/rules/situation.rs`: `Situation`, the state of a match at the start of a round's build phase, with no limits on gold, packs, prices or places.
    `crates/session`: `Session::start_next_match_from`, for a session at the main menu; the match then goes on by the normal flow.
  - A266, `crates/protocol/src/situation.rs` and `match_file.rs`: the match file's last field holds the situation a match started from.
    `session`'s stepper and `harness`'s own replay start there, and so `verify`, `run`, `xp` and the game's replay do.
    The Replays screen shows "Rounds 3 to 6" for such a file (Q482).
  - `mech-harness play` and `cards` take `--situation FILE`, a JSON file; `harness` uses `serde` for it.
  - A267, tests: the duel with the gold cards, `xp`'s match with levels, the AIs that take cards and the lines of a Wild Drop start from a situation.
    The seven-round duel with cards takes whatever card it is offered, so any seed does.
    `first_that_gives` is gone from `harness`; it is left in `session/tests/support/leavers.rs`, for tests of how an offer is drawn after a player left: they need two draws that differ in a certain way.
- Player-facing: none; no match of the game starts from a situation.
- Compatibility: `match-file`
- Verified, Linux, 4 cores:
  - Accuracy (`harness/tests/situations.rs`): a played duel, free-for-all and round robin, cut at nine rounds in all and played on live from the situation there, give the same match file as the match played through: the same plans of the AIs, pairs, digests, places and outcome.
    The round robin has players out and an unpaired one.
  - The tests that no longer search passed with five other seeds each; one of the new tests failed that way at first and was changed.
  - `cargo nextest run`, all tests of `sim`, `protocol`, `session`, `harness`, `gamelog` and `game`, and the Replays screen's of `ui`: passed.
    The rest of the suite is left to GitHub's checks.
  - `cargo fmt --check`, clippy with `-D warnings`, `cargo test --workspace --doc --locked` and `python3 context/check.py`: passed.
- Open: Q482 and Q483, built on their defaults.
  A sandbox in which players set up boards of their own is later work (Q481).

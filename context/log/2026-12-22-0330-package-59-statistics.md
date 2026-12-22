# Package 59: the Spending chart, spent this round, and the measure switch

- Date and who: 2026-12-22, an agent session for treemom; the code written by an agent at medium effort and read by a second, lower-tier model at high effort
- PR and branch: the pull request of `claude/project-thread-6uejj7`
- Input: `SPECS.md` section 18.8 and package 59's row of 18.13 (pull request 173), built on treemom's "begin implementation" of 2026-12-22 in the project thread.
- Changed:
  - `SPECS.md`, in a commit before the code: R18.12 moved into section 10.8, R18.13 and R18.14 into 10.7 (the switch of "Damage by unit kind" in 10.8), "tech share" in 16.8 reads "spending"; after the build, the legend's names and the low rows for many players (10.8).
  - `context/open-questions/P59.md`: the four readings made on the way.
  - `session`: `PlayerRoundStatistics` gains `level_gold`; `PackDamage` gains `damage_soaked` and `kills`; `ResultView` gains `spent`, from the new public `round_spending`; `Place` carries a lint exception for its size.
  - `ui`: Game over's "Spending" (`game_over/spending.rs`) in place of "Tech share"; the Round result's "Spent" lines; the switch "Dealt, Soaked, Kills" on both (`round_result/measure.rs`); the router tells both screens when they open anew, so a menu over the screen keeps the choice.
  - `game`: the replay fills `spent` with the same function.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0330-package-59-statistics.md): Spending, spent this round, dealt or soaked or kills.
- Compatibility: none. The match file is unchanged; `sim` is untouched.
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test --workspace -j 2` 3,280 passed, 0 failed, 2 ignored, Linux. Each test added after the second reading was seen to fail with its guard broken. `python3 context/check.py` passed. A replay of a duel of five rounds was seen on a virtual display: the Spent lines, the switch, the Spending chart with units and techs. Not seen on screen: a levels part, Soaked and Kills, a free-for-all, a round robin, eight players' rows, 150%. Not run: Windows; `python3 context/golden_digests.py`, as `sim` is unchanged.
- Open:
  - The readings of `context/open-questions/P59.md` wait for treemom.
  - AC113's "a sold tech counting nowhere" is proven with a sold pack and an undone tech; a test with a real sale follows once package 56 has merged.
  - A player who leaves between a round's not-verified attempt and its replay has no "Spent" line on the second, by the rule of section 10.7.
  - Found, older than this package: after the Escape key opened the escape menu, closing it puts focus on the screen's first control, not where it was, so on the Round result the switch keeps its choice but not the focus.
  - Found, for `context/notes.md` when it has room: the round robin's Result panel slides in over about three frames, so a test that clicks in it steps frames first.

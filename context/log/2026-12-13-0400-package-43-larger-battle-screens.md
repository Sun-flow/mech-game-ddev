# Package 43: the screens of the free-for-all and the round robin

- Date and who: 2026-12-13, written by an Opus agent at high effort (Standard tier), closed by the thread "Build the larger battles modes".
- PR and branch: see the pull request of `claude/project-thread-xekqve`. Built on package 41 and package 40 (PR 115) merged together.
- Input: treemom's message of 2026-12-13 01:04Z starting packages 40 and 41, and the plan to start 43 on top of them (`SPECS.md` 16.11, row 43; mockups `context/design/mockups/16-*.png`, A130).
- Changed:
  - `SPECS.md` 12.10: `battle.next_board` (Page Down) and `battle.previous_board` (Page Up), active in Battle.
  - `crates/settings`: the two actions.
  - `crates/session` view: `MatchView.round_robin`, `PlayerView.went_out`, `GameOverView.placings`; `OutHow` and `WentOut` public.
  - `crates/ui`: lobby Mode, seats sized to the mode, Add AI and Remove, walls by `walls_allowed`, names of wall layouts 7 and 8, the three modes against the AI; the Ban reveal marks only kinds actually banned; standings list and top bars; Build "Board b against NAME"; board tabs; FFA and round-robin Result; Game over placings; `UiOutput.board_in_view`.
  - `crates/game`: draws the board in view and the planning frame (half-turned opponent packs); the camera follows the board.
- Player-facing: six rows in `PATCH_NOTES.md` Unreleased.
- Compatibility: `settings` (two new actions; older settings files gain their defaults).
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked` 2,582 passed, 0 failed, 2 ignored; golden digests match; `check.py` passed. `check_screen` passes every new state at 75% to 200%. Nothing seen on screen: no window in a cloud session.
- Open:
  - For treemom: the FFA Result headline keeps section 10.7's words ("Time ran out: draw") where the mockup shows "Time ran out" with a line about survivors scoring; R16.3 was followed.
  - Readings (in the PR): board keys wrap round; the Mode step skips layouts that cannot be chosen; damage numbers only on the own board; Game over shows LP below 0 as it is.
  - The lobby's close question still says "The other player" in larger lobbies.
  - For 44: replays build no `RoundRobinView`, placings or `went_out`, so a round-robin replay shows no tabs, blocks or placings. `Core::follow_board` has no test.

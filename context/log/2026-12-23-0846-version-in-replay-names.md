# The game version in a replay file's name, and replays in folders

- Date and who: 2026-12-23, Claude (Opus 5.6) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/207, `claude/project-thread-23wx86`
- Input: treemom in the project thread, 2026-12-23, after pull request 205: "maybe we should add the version number to the file name as well"; and "show them", on replays sorted into folders ([decision note](../decisions/2026-12-23-replay-file-names.md)).
- Changed: `SPECS.md` first (A245, A246): 10.14, 10.16, 13.3 and AC148; UI14.
  `crates/gamelog/src/matches.rs`: a name is `PLAYERS_MODE_DATE_vVERSION.mgm`, with a start time between the date and the version when the name is taken; the clean-up knows this form and the one up to 0.6.1.
  The Replays screen lists the match files in the player's folders in `matches/kept/` under the folder's name: a row has a `ReplayPlace` in place of `saved`; feedback finds a match's file there, and a new file gets no name one of them has.
- Player-facing: the row of pull request 205 in `patch-notes/2026-12-23-0830-replay-file-names.md` now has the version, and there is a row on folders.
- Compatibility: none
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; the tests of the three crates it touches (`gamelog`, `game`, `ui`) pass, 1,309 passed, 0 failed, 1 ignored (Linux); the other crates' tests are left to CI.
  In the running game on a virtual screen: two folders in `matches/kept/` were listed under their names, and a duel in one was watched.
  Not run: Windows by hand.
- Open: Q473 to Q476 still stand.
  A build of `main` made between the two pull requests names files without a version; the clean-up leaves those alone, as it does a player's own names.

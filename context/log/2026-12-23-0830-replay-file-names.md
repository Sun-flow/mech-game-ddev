# Replay files get names a person can read

- Date and who: 2026-12-23, Claude (Opus 5.6) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/205, `claude/project-thread-23wx86`
- Input: treemom in the project thread, 2026-12-23: replays named "[players]_[game_mode]_[date]" from now on ([decision note](../decisions/2026-12-23-replay-file-names.md)).
- Changed: `SPECS.md` first (A236): 13.3, with 2.2, 5.1, 10.8, 10.14, 10.16, 13.2, 13.10, AC82 and AC148.
  `crates/gamelog`: the new module `matches` names a match's file, says which files are match files and when a match started, and holds the clean-up; `save_match_file` takes the match file itself, fills in `started` and picks the name, and `keep_match_file` gives the name back.
  `crates/protocol`: the match file gains `started` as its last field; the event `match_file_saved` has `kept` in place of `file`.
  `crates/game`: the Replays screen lists every `.mgm` file, newest first by when the match started.
  `crates/ui`: the "Saved as" line stays on one line however long the name is.
  Notes: a playtest entry names a match file by its match ID, because the file's name now holds testers' names.
- Player-facing: `patch-notes/2026-12-23-0830-replay-file-names.md`: the new names, and renaming a file.
- Compatibility: `match-file`, `events`
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; every workspace test, 4,033 passed, 0 failed, 2 ignored (Linux, `main` with pull request 203 merged in).
  In the running game on a virtual screen: a match against the AI as "Zob: the/2nd", surrendered and saved, gave `Zob the2nd_duel-vs-ai_2026-12-23.mgm`; a copy renamed "that time I gave up.mgm" was listed; no log held the name.
  Not run: Windows by hand (CI runs the tests there); a replay with several people from a real online match.
- Open: Q473 to Q476, what the format leaves open.
  A match file of 0.6.1 that was renamed says nothing of when it was played, so the list shows the time the file was last changed.

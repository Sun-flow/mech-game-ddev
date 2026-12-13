# The Replays screen on the main menu

- Date and who: 2026-12-13, Claude (thread lead Opus; build by an Opus high-effort agent, second reading by Sonnet), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/113, `claude/project-thread-c5xb5v`
- Input: cleanup proposal CL-13, approved by treemom with a note asking for a "Replays" button and an in-game list of saved replays; her answers to Q310 to Q315 ([decision note](../decisions/2026-12-13-replays-screen.md)).
- Changed:
  - `SPECS.md`: A133, new 10.16, 10.1, 10.2, 10.8, 10.10, 13.3 (seat names in match files), 13.4, 13.10, 2.2 (`chrono`), 5.3, AC6, AC82; then the build's readings in 10.16. Definition of done UI14.
  - Mockups `design/mockups/10-16-*` from `make_mockups_replays.py`.
  - `protocol`: `FileSeat.name`, `MatchFile::without_names`, `read_game_version`. `session`: writes the names; the report's copy has none. `gamelog`: a feedback file's match copy has none.
  - `game`: `replays.rs` lists, sums up and saves match files on the worker thread, with local time from `chrono`; a replay started from the list returns to it, and names its players from the file.
  - `ui`: `screens/replays.rs`, the main menu button, the router, "Back to replays" on a replay's Game over.
- Player-facing: one New row in `PATCH_NOTES.md` (Screens).
- Compatibility: `match-file`. Files written by 0.3.0 list as "Cannot be read" until the game version is raised; then they list as "Made by version 0.3.0".
- Verified: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace`: 2,519 passed, 0 failed, 2 ignored (Linux). `python3 context/golden_digests.py`: unchanged. `python3 context/check.py`: OK. The second reading found no bug. Not seen: the screen in a real window (AC82 is a playtest check).
- Open: in a duel against the AI the AI seat has no name, so the list and the replay show "Player 2" where the mockup drew a made-up name. Giving that seat a name from the section 16.4 list would be a small follow-up.

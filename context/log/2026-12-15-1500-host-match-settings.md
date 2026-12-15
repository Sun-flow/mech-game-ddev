# Host match settings in the lobby (A142)

- Date and who: 2026-12-15, the thread "Add host match settings to setup" (Opus lead; the tests are the review).
- PR and branch: see the pull request of `claude/project-thread-8nga0t`.
- Input: treemom, project thread, 2026-12-15 (brief B0.12): the build timer as a host setting with longer choices and "No limit", and other settings worth giving the host. Her answers to Q326 to Q337 on the decision page are A142 ([decision note](../decisions/2026-12-15-host-match-settings.md)).
- Changed:
  - `SPECS.md` new 4.4 (settings table, R4.1 build and ban timer, R4.2 last player timer, R4.3 what the simulation reads); 4.1 to 4.3, 6.5, 7.2 (`Lobby` fields, protocol 3), 7.6, R7.14, 8 (R8.15, R8.20, R8.22, R8.28, R8.29, 8.12), 10.3 to 10.6, 12.4, 12.11 (`[lobby.*]` tables), 13.2, 13.3, R16.3, R16.10, 16.8; AC83, AC84; `SPECS-decisions.md` A142; UI15; `brief.md` B0.12; Q326 to Q337 answered.
  - `sim`: `MatchRules` in the match state (starting LP, gold, packs, bans, longest battle, points to win), `new_match_with`; the battle keeps its longest battle outside its canonical bytes.
  - `protocol`: `MatchSettings` gains eight fields, their value lists and `online_start`/`against_ai_start`; `PROTOCOL_VERSION` 3; `match_started` carries the settings.
  - `session`: timers from the settings (No limit: no build or ban timer), the last player timer (persons only), bans per player and the duel's ban list, points to win; `Command::Remember` and the lobby opening from the remembered settings per mode.
  - `settings`: `[lobby.online_*]` and `[lobby.ai_*]` tables, read and written; `FILE_VERSION` stays 1 (older builds ignore the tables).
  - `ui`: the lobby's list (Mode, Build timer, Terrain walls, Draft/ban) and the fold "More settings" with its heading of what differs, Custom life points 1 to 10,000; Start asks `game` to remember; the Draft/ban, Build and Battle screens, the points and the escape menu read the match's numbers; `game` writes the table.
- Player-facing: three Unreleased rows in `PATCH_NOTES.md` (Screens: match settings; Match: no ban timer with No limit; Settings: remembered per mode).
- Compatibility: `protocol`, `match-file`, `events`. Golden digests unchanged at the starting values (`python3 context/golden_digests.py`), so not `sim`.
- Verified: `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace --no-fail-fast` before merging main: 2,757 passed, 2 failed (two draft/ban text tests, fixed and re-run), 2 ignored; after merging main (PR 131 and 132): 2,758 passed, 0 failed, 2 ignored; golden digests match the base's (956 lines); `check.py` passed.
  Not seen on screen.
- Open: AC84 is a playtest check; the balance numbers and the AI builders were measured only at the starting values.

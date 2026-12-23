# Packages 76 and 78: the Summoner, its Thralls and its screens

- Date and who: 2026-12-22 to 2026-12-23, Claude (package 76 by Fable at medium effort and then Opus 5.6 at high effort, read a second time by Opus; package 78 by Opus 5.6 at high effort) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/200, `claude/project-thread-tdvenf`, which carries packages 76 (pull request 192), 77 (201, [its own entry](2026-12-23-0705-package-77-summoner-techs.md)) and 78 into `main` together
- Input: `SPECS.md` section 21, packages 76 and 78; treemom's answers P78.1 to P78.4 ([note](../decisions/2026-12-23-summoner-screens.md), A233, A238) and her word that the Summoner can go into 0.7.0 ([note](../decisions/2026-12-23-summoner-in-0-7-0.md), A237).
- Changed:
  - `SPECS.md`, in commits before the code: package 76's rules in sections 6 to 13; the Summoner's part of 10.4, 10.5, 10.6, 10.15 and 12.9; the release in section 21.
  - `sim`, `protocol`, `session` (package 76): kinds 15 and 16, summoning, Ranged Spawns and Soul Link, the stats of a Thrall from its Summoner's techs, level and cards, four golden scenarios.
  - `render`: the looks of both kinds, the zigzag edge of an acid ground and the mark of a unit on acid.
  - `ui`: sixteen kinds in the shop, the guide, the feedback form, the main menu and Draft/ban, whose layout is new; the Thrall's stats in the shop, the info box and the guide; "On acid", "Soul Link" and "Soul essence" on the unit card.
- Player-facing: `patch-notes/2026-12-23-0740-package-78-summoner-screens.md`: the Summoner, two of its techs, the Draft/ban screen.
- Compatibility: sim, report
- Verified, on the merged code with `main` at a7dd9b49, before the later merges that changed only texts (Linux, 2026-12-23): `cargo test --workspace --locked`: 4,167 passed, 1 failed, 2 ignored.
  The failure was made by the merge: package 75's "Regenerating" on the unit card read a Thrall's techs, of which there are none, so pointing at a Thrall would have ended the game.
  It is corrected, and the tests of `ui` run again: 801 passed.
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check` and `python3 context/check.py` pass.
  Seen in the running game with software graphics: every screen above, Draft/ban at 1280 x 720, 1920 x 1080 and at a scale of 150%, battles with Thralls, essence and acid, and a round against the AI on the merged code.
  Not seen: Windows, and a Summoner in a match of more than two players.
- Open:
  - P76.1 to P76.9 were answered before the merge ([entry](2026-12-23-0820-summoner-open-points.md)).
  - The AI never buys a Summoner until package 79, which also measures it: at its first numbers it wins no fair battle, so its numbers are likely to change.

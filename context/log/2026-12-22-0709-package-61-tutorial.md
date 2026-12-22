# Package 61: the tutorial

- Date and who: 2026-12-22, an agent session for treemom; written by an agent at medium effort and read by a second, lower-tier model
- PR and branch: [pull request 184](https://github.com/Sun-flow/mech-game-ddev/pull/184), `claude/project-thread-epw2mp`
- Input: `SPECS.md` section 18.13, package 61; treemom's "begin implementation" in the project thread, 2026-12-22.
- Changed:
  - `SPECS.md`, in commits before the code: R18.20 to R18.24 into sections 10.1, 10.2, 10.5, 10.8, the new 10.17 and 12.11; section 13.3 on log file names; a "Moved by package 61" note in section 18.
  - `settings`: the key `tutorial_seen`.
  - `game`: `tutorial.rs` starts the match through the session's ordinary commands, with the fixed match ID, and puts the player's lobby settings back.
  - `gamelog`: each `match_started` begins its own log file name, since every tutorial has the same match ID (P61.10).
  - `ui`: the coach (`base/pieces/coach.rs`, run by the router), the Main menu's button and offer, Game over's line and button.
  - `context/open-questions/P61.md`: 14 readings; UI26's check points at section 10.17.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0709-package-61-tutorial.md): the tutorial, its button and first-start offer; one known issue at large interface scales.
- Compatibility: none. The settings file gains a key with a default, and its version stays.
- Verified: `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` clean; every crate's tests after merging `main` with packages 56 to 60, 3458 passed, 0 failed, 2 ignored; the tests of `ui` and `game` again after the last fix, 1,081 passed, 0 failed; `python3 context/check.py` passes. Played on a virtual screen from the first-start offer to Game over: all twelve steps show and end as specified, `tutorial_seen` is saved when step 12 is reached, the leave question, and the lobby after "Play against the AI" has the player's own settings. That run found the line "NAME wants a rematch" on Game over, now left out.
- Open:
  - The readings P61.1 to P61.14 wait for treemom.
  - In a window of 1280 by 720 above about 110% scale the Round result covers part of the coach panel at step 8, and at 150% its buttons; the keyboard still reaches them and Continue ends the step. Moving either panel is a design choice.
  - AC116, a person who has never played finishing it without help, is a playtest check. Windows was not run here.
  - The milestone's review and release (0.7.0) wait for package 55 and the reinforcement cards; `context/todo.md`'s box for packages 54 to 61 stays open until package 55 merges.

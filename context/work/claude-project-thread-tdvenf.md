# Package 78: the Summoner's screens

- Branch: `claude/project-thread-tdvenf`, on package 77's `claude/project-thread-voepcn`, which is on package 76's `claude/project-thread-tg4o1z` (pull request 192). PR: 200, a draft with package 77's branch as its base.
- State: everything of `SPECS.md` 21.12 this package owns is built; the Draft/ban screen has its 16 cards in the layout it had.
- Next action: the Draft/ban layout treemom chooses (P78.2), in `SPECS.md` 10.4 and in code, with its mockup under `context/design/mockups/`; then the closing commit (log entry, patch note, this file deleted).
- Sim: yes, but only by what it carries of packages 76 and 77; nothing under `crates/sim` is changed here.
- Numbers: A232.
- Tried and ruled out: a second stat grid for the Thrall in the info box, which has no room at a scale of 150% (P78.1).
- Will meet package 75 (`statuses` of `ui`'s `battle.rs`, `render`'s `battle.rs`, `SPECS.md` 10.6 and 12.9): keep both.
- Waiting on treemom: P78.2, on a page sent 2026-12-23; the other three rows are answered. Not to merge before 0.7.0 is tagged.
- Last verified: tests of `render`, `ui`, `game` and `harness`, clippy and `python3 context/check.py` pass, 2026-12-23.

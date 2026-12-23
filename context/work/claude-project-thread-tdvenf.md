# Package 78: the Summoner's screens

- Branch: `claude/project-thread-tdvenf`, on package 77's `claude/project-thread-voepcn`, which is on package 76's `claude/project-thread-tg4o1z` (pull request 192). PR: 200, a draft with package 77's branch as its base.
- State: everything of `SPECS.md` 21.12 this package owns is built, the Draft/ban layout treemom chose included (A234).
- Next action: merge package 75's marks with package 77's branch; once 0.7.0 is tagged, the closing commit (log entry, patch note, this file deleted).
- Sim: yes, but only by what it carries of packages 76 and 77; nothing under `crates/sim` is changed here.
- Numbers: A233, A234.
- Tried and ruled out: a second stat grid for the Thrall in the info box, which has no room at a scale of 150% (P78.1).
- Will meet package 75 (`statuses` of `ui`'s `battle.rs`, `render`'s `battle.rs`, `SPECS.md` 10.6 and 12.9): keep both.
- Waiting on treemom: nothing. Not to merge before 0.7.0 is tagged.
- Last verified: tests of `render`, `ui`, `game` and `harness`, clippy and `python3 context/check.py` pass, 2026-12-23.

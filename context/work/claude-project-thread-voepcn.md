# Package 77: Necromancy, Acidic Retort and Healing Spawns

- Branch: `claude/project-thread-voepcn`, cut from package 76's `claude/project-thread-tg4o1z` at 36a2434b. PR: #201, a draft against package 76's branch.
- State: spec and code done, second reading done (Opus) and its findings fixed.
- Next action: once 0.7.0 is tagged and package 76 has merged, merge `main`, write the closing commit (log entry `2026-12-23-0705-package-77-summoner-techs`, patch note, this file deleted) and mark the pull request ready.
- Sim: yes
- Numbers: A232
- Tried and ruled out: a limit of one copy a tick for each Summoner; A232 made it needless.
- Waiting on treemom: the defaults of `context/open-questions/P77.md`, all built. The pull request must not merge before 0.7.0 is tagged (`SPECS.md` 21.12), nor before package 76's.
- Stopgap for package 78: an acid ground is drawn as a plain ring; "On acid" and "Soul essence N / 15" are not on the unit card.
- For package 79: `gather` walks the owner's Summoners for each death, and each copy moves the unit list and may rebuild the grid; measure budgets 1 to 4 with 100 Summoners a side.
- P76.1 and P76.8 (the kept tech numbers) are moot here: 49 to 51 are techs now.
- Last verified: `cargo fmt --check`, clippy, `cargo test --workspace` (4,091 passed, 0 failed, 2 ignored), `mech-bench` within every budget, `python3 context/check.py`, 2026-12-23.

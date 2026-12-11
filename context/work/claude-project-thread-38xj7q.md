# Follow-up fixes after package 24

- Branch: `claude/project-thread-38xj7q` (restarted from `main` after pull request 57 merged). PR: not opened yet.
- State: claimed. Scope: (1) `mech-harness run`/`verify` print the lines they could replay before the error when a decoded match file cannot be replayed (treemom's answer on package 24's readings); (2) `mech-harness` gives the usage text and status 2 on command-line arguments that are not UTF-8 (13.1); (3) a test that `verify` accepts a draw with reason "both out" and refuses a draw with reason "life points"; (4) `decode_match_file` refuses seats that are not unique or do not fit the layout, only if 13.3 or R7.3 makes that part of a valid file.
- Next action: tests first, then the fixes.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: branch cut from `origin/main` at 1aa6e16, 2026-12-11.

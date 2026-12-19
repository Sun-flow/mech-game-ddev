# Package 45, then package 47, then release 0.6.0

- Branch: `claude/project-thread-uwqf3y`. PR: not opened yet.
- State: claimed. Package 45 (`SPECS.md` 17.13): the changed numbers of 17.1, melee splash at 70% (R17.1), the Sniper's instant shot (R17.2), the Ranger's pass-through shot (R17.3). Package 47 (tech levels, 17.6) follows on this branch after 45 merges; then the 0.6.0 release pull request (`context/release.py prepare`).
- Next action: move 17.1 to 17.3 into sections 8 and 12 of `SPECS.md` in a commit of its own, then the code.
- Sim: yes
- Numbers: A168 to A170, Q371 to Q373
- Tried and ruled out: nothing yet
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-19

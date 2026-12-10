# Make package 2's presentation interfaces match the approved mockups

- Branch: `claude/project-thread-sev311`. PR: not opened yet. Stacked on pull request 13 (`claude/project-thread-kqpm8f`), which carries the spec changes; cut from `origin/main` with that branch merged in.
- State: claimed.
- Next action: change the types, signatures and plain data of `session`, `render` and `ui` to `SPECS.md` sections 10.1 to 10.3, 10.5 to 10.8, 10.11, 12.6, 12.9 and 13.7 as pull request 13 changes them (decisions A86 to A97 and A99). Interface only: no screen behaviour. The arena data in `sim` is left to `claude/project-thread-czu61w`.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10 UTC.

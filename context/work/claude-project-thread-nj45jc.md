# Package 62: the AI's three levels (roles, counter table, level numbers, the rules)

- Branch: `claude/project-thread-nj45jc`. PR: not opened yet.
- State: claimed. treemom merged the spec of section 19 (pull request 172) on 2026-12-21, after saying "build it" and then asking to read the spec first.
- Next action: package 62 of `SPECS.md` 19.9: move the rules it builds into the sections they belong to in a commit before the code, then the roles and counter table in `sim` data, the level numbers with protocol version 5 and the match file in `protocol`, and the levels' rules in `ai`. Packages 63 and 64 follow.
- Sim: no. The AI's plans are inputs; the battle result for the same inputs does not change.
- Numbers: none (package questions are numbered by the package).
- Tried and ruled out: nothing yet.
- Waiting on treemom: the readings section 19 marks "our reading".
- Last verified: `python3 context/check.py`, 2026-12-21.

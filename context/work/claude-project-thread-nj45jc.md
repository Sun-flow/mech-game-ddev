# Package 62: the AI's three levels (roles, counter table, level numbers, the rules)

- Branch: `claude/project-thread-nj45jc`. PR: [pull request 172](https://github.com/Sun-flow/mech-game-ddev/pull/172), which held the spec of section 19 alone; treemom said "build it" in the project thread on 2026-12-21 before merging it, and this session can push to this branch only, so the package's commits follow the spec's on the same pull request.
- State: claimed. Section 19 is written and closed out (log entry `2026-12-21-1200-ai-builder-stage-1-spec.md`).
- Next action: package 62 of `SPECS.md` 19.9: move the rules it builds into the sections they belong to in a commit before the code, then the roles and counter table in `sim` data, the level numbers with protocol version 5 and the match file in `protocol`, and the levels' rules in `ai`. Then packages 63 and 64.
- Sim: no. The AI's plans are inputs; the battle result for the same inputs does not change.
- Numbers: none (A191 and Q413 to Q425 are written; package questions are numbered by the package).
- Tried and ruled out: nothing yet.
- Waiting on treemom: the readings listed in pull request 172.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-21.

# Spec the reinforcement cards (SPECS.md section 20)

- Branch: `claude/project-thread-0aemc7`. PR: not opened yet.
- State: section 20 written, second reading by Opus at high effort applied (25 findings); treemom approved the design proposal on 2026-12-21 and asked for a spec and package definitions.
- Next action: record treemom's answers to Q439 to Q451 when they come, then close out.
- Sim: no (spec only; the packages it defines change the simulation)
- Numbers: A202 to A209, Q439 to Q451. Outside `check.py`'s count: brief B0.21, section 20 with rules R20.x, acceptance criteria AC119 onward and packages 65 onward (section 18 of pull request 173 holds B0.19, B0.20, AC106 to AC118 and packages 54 to 61; section 19 holds packages 62 to 64).
- Tried and ruled out: a "Phase 11" in `context/todo.md`: the file is at its limit of 900 words, which only treemom changes; the build plan is in `SPECS.md` 20.14 and `deliverables/prototype.md` until she says where it goes.
- Waiting on treemom: Q439 to Q451.
- Last verified: `python3 context/check.py`, all checks passed on `main` at `5a8ddbf3`, 2026-12-21.

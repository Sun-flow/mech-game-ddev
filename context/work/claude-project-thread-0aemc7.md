# Spec the reinforcement cards (SPECS.md section 20)

- Branch: `claude/project-thread-0aemc7`. PR: not opened yet.
- State: claimed; treemom approved the design proposal on 2026-12-21 and asked for a spec and package definitions.
- Next action: write `SPECS.md` section 20 from the proposal (rules, card tables, screens, protocol, acceptance criteria, build plan), spec only, no code.
- Sim: no (spec only; the packages it defines change the simulation)
- Numbers: A202 to A209, Q439 to Q458. Outside `check.py`'s count: brief B0.21, section 20 with rules R20.x, acceptance criteria AC119 onward and packages 65 onward (section 18 of pull request 173 holds B0.19, B0.20, AC106 to AC118 and packages 54 to 61; section 19 holds packages 62 to 64).
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing yet; the questions the spec raises go to one page.
- Last verified: `python3 context/check.py`, all checks passed on `main` at `5a8ddbf3`, 2026-12-21.

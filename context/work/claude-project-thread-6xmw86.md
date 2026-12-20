# Consolidate the simulation's rule code (Q397)

- Branch: `claude/project-thread-6xmw86`. PR: not opened yet.
- State: claimed. A second consolidation pass over `crates/sim` only, behaviour-preserving, as treemom approved in Q397 ([decision note](../decisions/2026-12-20-refactor-pass-findings.md)).
- Next action: survey the rule code again, since packages 46 to 53 changed it, then one clean-up per commit, each with the golden digests compared.
- Sim: no
- Numbers: none
- Tried and ruled out: nothing yet
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-20

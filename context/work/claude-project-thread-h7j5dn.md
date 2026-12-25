# Battles last more ticks

- Branch: `claude/project-thread-h7j5dn`. PR: not opened yet.
- State: measured only. treemom wants battles to take more ticks in the simulation (a larger board, slower movement, slower shots), not slower playback, which was the first reading and is set aside.
  Results are kept with the project's files as `balance/battle-length-2026-12-25/summary.md`: slowing movement, shots and attack pace by one factor keeps the matchups; a gap between the zones or slower movement alone favours ranged kinds.
- Next action: her choice of lever and factor; then the decision note, `SPECS.md` section 12 first, the data tables, the tests.
- Sim: yes
- Numbers: A253, Q477
- Tried and ruled out: a 0.5x battle speed (not what she asked for). A bigger arena alone: the zones meet at the middle line, so it adds no travel.
- Waiting on treemom: which change, and whether it ships in 0.7.0 or after
- Last verified: `python3 context/check.py` passed, 2026-12-25

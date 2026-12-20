# The small fixes of the refactor pass (Q390 to Q392, Q394 to Q396)

- Branch: `claude/project-thread-56qx1i`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/157 (this work is its second part).
- State: claimed; nothing built yet.
- Next action: the spec commit, then one code commit per fix: one rule for a match file's name (Q390), a failed settings save removes its temporary file (Q391), one "connection closed" line (Q392), two whole-number operations on `Fx` (Q394), the sandbox uses the AI's placement search (Q395), the settings table loses `step` (Q396).
- Sim: no
- Numbers: A178 (and A176, A177 and Q399, written by this branch's first part)
- Tried and ruled out: nothing yet
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-20

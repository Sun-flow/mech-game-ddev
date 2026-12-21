# Players can change their display name in the lobby

- Branch: `claude/project-thread-wfft4m`. PR: not opened yet.
- State: claimed.
- Next action: change `SPECS.md` (7.2, 7.3, 10.3, 10.9: a `SetName` message, protocol version 5, a name field in the player's own seat), then build it in `protocol`, `session` and `ui`.
- Sim: no
- Numbers: A190
- Tried and ruled out: nothing yet
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-21

# Fewer conflicts from patch notes and the memory bank files

- Branch: `claude/project-thread-fhiot7`. PR: not opened yet.
- State: claimed; replayed the merges since 2026-12-12: `context/status.md` and `PATCH_NOTES.md` conflict most (GitHub ignores `merge=union`).
- Next action: patch-note rows in one file per branch under `patch-notes/`, gathered by `release.py prepare`; status.md re-dated only at release; checks and rules.
- Sim: no
- Numbers: none
- Tried and ruled out: rows in the log entry (log entries are near their word limit, and cannot be edited after merge).
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed (2026-12-19).

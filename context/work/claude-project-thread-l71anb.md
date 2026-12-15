# Derive the golden digests instead of committing them

- Branch: `claude/project-thread-l71anb`. PR: not opened yet.
- State: claimed; treemom approved GD3, GD7 and GD8 of the golden-digest page (2026-12-15).
- Next action: decision note and `SPECS.md` 13.8 and 16.9, then CI, `golden_digests.py`, the leaver tests and `check.py`.
- Numbers: A144
- Sim: no
- Tried and ruled out: smaller digests that hash only the kinds on the field (changes the digest online clients compare, and arena or rule changes still move every line).
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-15.

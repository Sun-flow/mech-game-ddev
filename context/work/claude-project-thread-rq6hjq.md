# Crate settings gains the setting "Arrow keys move packs" (Q148)

- Branch: `claude/project-thread-rq6hjq`. PR: pull request 55.
- State: claimed. The spec change for Q148 earlier on this branch adds the key `arrows_move_packs` to the example settings file of section 12.11; the test in crate `settings` that compares the default file with that block fails until the crate writes the key.
- Next action: tests first (`crates/settings/tests/`), then the field in `ControlSettings` and the line in the file reader and writer; then close with a log entry.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing new.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-11 UTC.

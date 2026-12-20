# Decisions waiting for a release

New rows of the decisions table, [SPECS-decisions.md](../SPECS-decisions.md), one file per branch.
They are part of the spec from the moment they merge: a number cited in `SPECS.md` has its row there or here.
`python3 context/release.py prepare` moves every row here to the end of that table and deletes the files, in the release pull request.

Branches never add a row to `SPECS-decisions.md` itself: two branches adding rows at the end of one table conflict on GitHub, which ignores `merge=union`, while files of their own never conflict ([decision note](../context/decisions/2026-12-20-rows-gathered-at-release.md)).

- **Name:** the same as the branch's log entry, `YYYY-MM-DD-HHMM-<slug>.md`.
- **Numbers** are claimed in the work file's `Numbers:` line first, as before (`context/setup.md`, "Parallel branches").
- **Rows** have the table's four columns, one row per line.
- **A correction** to a row still here edits the file that holds it; a row already gathered is edited in `SPECS-decisions.md`.
- `python3 context/spec_index.py` reads both places.
- `check.py` check 20 fails on a misnamed file, a row of another kind, a number written twice and a branch that adds a row to `SPECS-decisions.md` instead.

## Format

    # <what the work did, as in its log entry>

    | # | Decision | Source | Specified in |
    | --- | --- | --- | --- |
    | <A number> | <the decision> | <Q, L or D numbers> | <spec sections> |

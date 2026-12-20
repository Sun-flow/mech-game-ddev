# Patch notes waiting for a release

One file per merged piece of work that players will notice.
`python3 context/release.py prepare` gathers every file here into the new version's section of [PATCH_NOTES.md](../PATCH_NOTES.md), ordered New, Changed, Fixed, Removed, and deletes them in the release pull request.
`python3 context/release.py pending` prints what the next release will list.

Branches never edit `PATCH_NOTES.md` itself: two branches adding rows at the end of one table conflict on GitHub, which ignores `merge=union`, while files of their own never conflict.

- **Name:** the same as the branch's log entry, `YYYY-MM-DD-HHMM-<slug>.md`.
- **Added** in the branch's closing commit, with the log entry; its Player-facing line names this file.
- **Rows** follow the rules at the top of `PATCH_NOTES.md`: Type, Area and Change, one change per row, in players' words.
- **Known issues** a player may meet go in a second table headed `| Area | Issue | Workaround |`; "this version" becomes the version number at release.
- **A correction** to a row not yet released edits the file that holds it; once released, it is a new row in a new file.
- `check.py` check 18 fails on a misnamed file, a bad Type or Area, and a branch that adds rows to `PATCH_NOTES.md` instead.

## Format

    # <what the work did, as in its log entry>

    | Type | Area | Change |
    | --- | --- | --- |
    | Changed | Balance | Chaff HP 100 to 110. |

    | Area | Issue | Workaround |
    | --- | --- | --- |
    | Units | <an issue in this version> | <a way around it, or "None."> |

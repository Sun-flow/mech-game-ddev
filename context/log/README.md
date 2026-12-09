# Log

One entry per merged piece of work. Entries replace the old changelog and handoff notes.

- **Name:** `YYYY-MM-DD-HHMM-<slug>.md`, the UTC time the entry was written, slug in lower-case letters, digits and hyphens.
- **Added** in the branch's closing commit, which also deletes the work file.
- **Never edited once merged.** A correction is a new entry.
- Nothing keeps a list of entries, so parallel branches never conflict. `ls context/log` is the index.

## Format

    # <what this work did>

    - Date and who: <UTC date>, <who did the work>
    - PR and branch: <link>, `<branch>`
    - Input: <what was asked, and by which message or decision>
    - Changed: <files and what changed in them>
    - Verified: <each command and its result; what was not run>
    - Open: <what is left, questions raised>

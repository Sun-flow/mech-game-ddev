# Answered questions waiting for a release

New rows of [questions-answered.md](../questions-answered.md), one file per branch that records answers.
A question answered here is answered: check 5 reads both places.
`python3 context/release.py prepare` moves every row here to the end of that table and deletes the files, in the release pull request.

Branches never add a row to `questions-answered.md` itself: two branches adding rows at the end of one table conflict on GitHub, which ignores `merge=union`, while files of their own never conflict ([decision note](../decisions/2026-12-20-rows-gathered-at-release.md)).

- **Name:** the same as the branch's log entry, `YYYY-MM-DD-HHMM-<slug>.md`.
- **Rows** have the table's four columns, one row per line, under the question's own number.
- The row leaves its file of [open-questions/](../open-questions/README.md) in the same pull request.
- `check.py` check 20 fails on a misnamed file, a row that is not a question, a number written twice and a branch that adds a row to `questions-answered.md` instead.

## Format

    # <what the work did, as in its log entry>

    | # | Question | Answer | Decision note |
    | --- | --- | --- | --- |
    | <number> | <the question> | <the answer in short> | <link to the note in `../decisions/`> |

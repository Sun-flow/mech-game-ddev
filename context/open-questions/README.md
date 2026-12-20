# Open questions, one file per package

The questions that wait on treemom, each with a proposed default.
What a question is and how one is answered is in [../open-questions.md](../open-questions.md); treemom chose this layout on 2026-12-20 ([decision note](../decisions/2026-12-20-open-questions-per-package.md)).
Two branches never add rows to the same file, so adding questions never conflicts, and a removed row cannot come back.

- **A package's questions** are numbered by the package: `P`, the package number, a dot and a number from 1, as in `P52.1` and `P52.2`.
  They go in the file named for the package, `P<package>.md`.
  The package number is the claim, so the work file's `Numbers:` line does not list them.
  A branch that builds several packages gives each question its own package's number and file.
- **Work that is not a package** keeps `Q` numbers, claimed in its work file's `Numbers:` line ([../setup.md](../setup.md), "Parallel branches").
  Its questions go in a file of its own, named for the branch's subject in lower-case words with hyphens, never in another branch's file.
- **Rows written before this rule (up to Q411) keep their `Q` numbers,** in a package's file too; nothing that cites them changes.
- **Answered:** the row leaves its file and joins the branch's file of [../questions-answered/](../questions-answered/README.md) under the same number, in the pull request that records the answer.
  A file is deleted with its last row.
- **Citing:** a question's number written anywhere in `context/` or the spec needs its row here or among the answered ones (check 5).
  A package question inside a code span is an example and is not checked.
  The dot tells a package question from a definition-of-done item of the process group, which never has one.
- `check.py` check 19 fails on a misnamed file or one in a sub-folder, a row in the wrong file, a new `Q` row in a package's file, a number with a leading zero, a row in two files or both open and answered, and a row in `open-questions.md` itself or in this file; check 15 fails on a number two open branches claim or write.

## Format

    # <the package or the work, and what the questions are about>

    | # | Question | Proposed default |
    | --- | --- | --- |
    | <number> | <the question> | <the default, and what holds until treemom answers> |

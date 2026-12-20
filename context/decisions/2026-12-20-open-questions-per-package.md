---
title: Open questions numbered by package, one file per package
topic: decision
sources:
  - treemom, message in the project thread, 2026-12-20 (the proposal quoted below)
  - treemom, decision card "Keep open questions in one file, or one small file per package?", 2026-12-20, option "Package numbers, a file per package"
updated: 2026-12-20
status: stable
---

# Open questions numbered by package, one file per package

## Summary

`context/open-questions.md` kept conflicting between parallel pull requests.
treemom proposed numbers that carry the package:

```text
a deeper numbering system relating to packages for open questions ... something like P52.1, P52.2, P54.1...P54.16
```

Asked "Keep open questions in one file, or one small file per package?", she chose "Package numbers, a file per package".
Open questions now live in `context/open-questions/`, one file per package or branch, and a package's questions are numbered by its package, so two pull requests never write the same line and no removed row can return.

## What was found

| Cause | What happened |
| --- | --- |
| Two branches wrote the same question number | Check 15 failed only when both had claimed the number in their work files; a number written without a claim only warned |
| Every branch added its rows at the end of one table | Two pull requests changed the same lines, so the second conflicted on GitHub after the first merged |

`merge=union` was ruled out for the file: it keeps both sides' lines, so a row that one branch removed when its question was answered comes back, and GitHub's own merge ignores the setting.

## What changes

| Where | Change |
| --- | --- |
| `context/open-questions/` | New: one file per package, named `P<package>.md`, or per branch that is not a package, named for its subject; a heading and one table of three columns |
| Numbers | A package's questions are `P<package>.<n>`, and the package number is the claim; other work keeps `Q` numbers, claimed in its work file as before |
| Rows written before this | They keep their `Q` numbers, here and wherever they are cited; the rows open on 2026-12-20 moved to the folder unchanged |
| `context/open-questions.md` | Holds no rows: it says what a question is and how one is answered, and points to the folder |
| Answering | The row leaves its file and joins [questions-answered.md](../questions-answered.md), as before; a file is deleted with its last row |
| `context/check.py` | Checks 4 and 5 tell a package question from a definition-of-done item of the process group by its dot; check 15 also fails on a number two branches write; check 19 is new, for the folder |
| [brief.md](../brief.md) | Approved departure 5 from B10.4, which names one Open table and the numbers Q1, Q2 and so on |

## Open questions

none

## Related

- [2026-12-13-merge-conflicts.md](2026-12-13-merge-conflicts.md), the first rules on parallel branches
- [2026-12-19-patch-notes-at-release.md](2026-12-19-patch-notes-at-release.md), the same remedy for the patch notes
- [../setup.md](../setup.md), "Parallel branches"

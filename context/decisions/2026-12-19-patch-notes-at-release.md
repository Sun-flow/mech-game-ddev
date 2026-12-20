---
title: Patch notes gathered at release, and fewer shared lines in the memory files
topic: decision
sources:
  - treemom, message in the project thread, 2026-12-19 11:58 UTC
updated: 2026-12-19
status: stable
---

# Patch notes gathered at release, and fewer shared lines in the memory files

## Summary

treemom asked for fewer conflicts from the patch notes and the memory files: "patch notes and memory bank files seem to be generating conflicts regularly, let's find ways to avoid that, such as consolidating reports from PRs into patch notes during build release instead of each thread editing patch notes directly."
Each branch now writes its patch-note rows in a file of its own in `patch-notes/`, and `context/release.py prepare` gathers them into `PATCH_NOTES.md`.
Branches stop re-dating `status.md` items and rewriting the one line under "Open" in `open-questions.md`.
The rules are in [setup.md](../setup.md), "Parallel branches"; check 18 enforces the patch-notes part.

## What was found

Every merge of `main` into a branch from 2026-12-12 to 2026-12-19 was replayed with `git merge-tree --write-tree --name-only`, as GitHub merges, without `merge=union`: 31 of 46 conflicted.

| File | Merges with a conflict | Why |
| --- | --- | --- |
| code in `crates/` | 43 file conflicts | packages sharing files; not in this change |
| `context/status.md` | 16 | the test gate row and the open-questions line re-dated by nearly every branch; 30 of the last 45 pull requests changed the file |
| `SPECS.md` | 10 | spec text two branches change; already ruled on 2026-12-13 |
| `PATCH_NOTES.md` | 5 | rows added at the end of the Unreleased table; union merges them in a checkout, but GitHub's merge does not use `merge=union`, so each open pull request shows a conflict after the next merge |
| `SPECS-decisions.md`, `context/questions-answered.md` | 3 and 2 | union files: the same as `PATCH_NOTES.md` on GitHub |
| `context/open-questions.md` | 2 | the "treemom answered ..." line under Open, rewritten by every answer |

## What changes

| File | Change |
| --- | --- |
| `patch-notes/README.md` | New: one file per merged piece of work, named like its log entry, with the rows and any known issues |
| `PATCH_NOTES.md` | The rule at the top: rows wait in `patch-notes/`; the Unreleased rows already written stay and join the next release |
| `context/release.py` | `prepare` gathers `patch-notes/` and any Unreleased rows, in type order, and deletes the files; `pending` prints what the next release will list |
| `context/check.py` | Check 18: names and rows of `patch-notes/`, and a branch adding rows to Unreleased fails; it prints how many questions are open |
| `context/status.md` | An item is edited only when what it says changes; the release re-dates; the open-questions line points to `check.py` |
| `context/open-questions.md` | The Open section holds only open rows |
| `context/setup.md`, `AGENTS.md`, `DEVELOPING.md`, `context/log/README.md`, `context/balance/README.md`, `context/releases/README.md` | Where patch-note rows go |

## Open questions

none

## Related

- [2026-12-13-merge-conflicts.md](2026-12-13-merge-conflicts.md), the first rules on parallel branches
- [../../patch-notes/README.md](../../patch-notes/README.md)

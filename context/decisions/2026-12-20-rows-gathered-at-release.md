---
title: Decision rows and answered questions gathered at release
topic: decision
sources:
  - treemom, message in the project thread, 2026-12-20 (quoted below)
  - a replay of every merge of 2026-12-17 to 2026-12-20, by `git merge-tree`
updated: 2026-12-20
status: stable
---

# Decision rows and answered questions gathered at release

## Summary

After the patch notes and the open questions each got one file per branch, treemom asked for the rest:

```text
look for any other areas of the code base that could create conflicts similar to the patch notes or change log or status file, then implement git control methods that solve friction.
```

Two files were left that every branch adds rows to at the end: `SPECS-decisions.md` and `context/questions-answered.md`.
They get the patch notes' remedy: a branch writes its rows in a file of its own, and the release moves them into the table.
`check.py` also says, before a push, which files a merge would conflict in.
The choice of remedy is the session's, made on her ask; she reviews it in the pull request.

## What was found

61 merges were replayed, and 20 conflicted.

| Kind | Files | Remedy |
| --- | --- | --- |
| Every branch adds rows at the end of one table | `SPECS-decisions.md` (changed by 18 branches since 2026-12-12), `context/questions-answered.md` (11); `merge=union` joins them locally, GitHub's merge does not | One file per branch, gathered at release |
| The same, already settled | `PATCH_NOTES.md`, `context/open-questions.md`, the test count of `context/status.md` | None needed |
| Two packages change the same rule or layout | `SPECS.md` (the battle state's fields, the tech table, R8 rules), `crates/sim/src/state/digest.rs`, `crates/sim/src/data/techs.rs`, `crates/protocol/tests/budget.rs` | No file layout removes these: both changes are real and a person joins them. Check 21 names them before the push; "Spec text two open packages both change merges first, alone" still holds |
| A sweep against a package | `crates/settings/src/file.rs`, files of `crates/ui` | "Sweeps run between waves" still holds; check 21 names them |

## What changes

| Where | Change |
| --- | --- |
| `SPECS-decisions/` | New: a branch's new decision rows, in a file named like its log entry; part of the spec from the merge |
| `context/questions-answered/` | New: a branch's answered rows, in a file named like its log entry |
| `context/release.py prepare` | Moves the rows of both folders to the end of their tables and deletes the files |
| `context/check.py` | Check 20 is new, for the two folders; checks 5, 15 and 19 and `spec_index.py` read rows in both places; check 21 is new and warns of a merge with `main` or another open branch that would conflict, naming the files |
| A row already gathered | Still edited where it is; `merge=union` stays for that and for `context/brief.md` |

## Open questions

none

## Related

- [2026-12-19-patch-notes-at-release.md](2026-12-19-patch-notes-at-release.md), the remedy this follows
- [2026-12-20-open-questions-per-package.md](2026-12-20-open-questions-per-package.md)
- [../setup.md](../setup.md), "Parallel branches"

---
title: treemom's choices on fewer merge conflicts between parallel branches
topic: decision
sources:
  - treemom, message in the project thread, 2026-12-13 03:10 UTC ("we are getting conflicts after basically every merge")
  - treemom, decision page "Fewer merge conflicts between parallel PRs", 2026-12-13 05:35 to 05:43 UTC, rows mc1 to mc9
updated: 2026-12-13
status: stable
---

# treemom's choices on fewer merge conflicts between parallel branches

## Summary

Nearly every merge to `main` left the next open pull request with conflicts. A replay of every merge since PR 96 found 17 with conflicts: 8 only in notes and spec text, where two branches added a row at the same end of a table or rewrote the same cell, and 9 in code, 5 of them from the cleanup pass touching every crate while packages were open. treemom chose every proposal as made except the memory bank prompt: its own project writes the next version, so this project sends it a feedback report only. The rules are in [setup.md](../setup.md), "Parallel branches".

## What was found

Counted with `git merge-tree --write-tree --name-only` on the two parents of each merge on `main` from 2026-12-12 to 2026-12-13 03:00 UTC.

| File | Merges with a conflict | Why |
| --- | --- | --- |
| `SPECS.md` | 6 | rows added at the end of section 3's table; the index by source was one line every decision edited; two packages added readings to the same one-line bullets of section 16 |
| `context/status.md` | 5 | every branch rewrote the test gate row's count |
| `PATCH_NOTES.md` | 3 | rows added at the end of the Unreleased table |
| `context/brief.md`, `context/deliverables/prototype.md` | 2 each | entries added at the same place |
| code in `crates/session/src/match_flow/`, `crates/protocol/src/hash.rs`, `match_file.rs`, `crates/ui/src/screens/build/` | 9 in all | the cleanup pass across every crate (5), and packages 37 to 41 sharing files with no ownership table |

Entries kept one per file (`log/`, `work/`, `decisions/`, `playtests/`) never conflicted.

## Her choices

| Row | Question | Her choice | As proposed |
| --- | --- | --- | --- |
| mc1 | The test gate row in `status.md` | "No count in status.md": the row says the gate passes; each branch's log entry records its counts | yes |
| mc2 | Files that only gain rows | "Union merge for append-only files" | yes |
| mc3 | Section 3's table and its index | "Generate the index, union the table" | yes |
| mc4 | Numbers for decisions and questions | "Claim ranges in the work file", with a note, below | yes |
| mc5 | Spec text two open packages both change | "Spec change merges first, alone" | yes |
| mc6 | Sweeping code changes | "Sweeps between waves, plus an ownership table" | yes |
| mc7 | Warning on open branches that change the same files | "Add the overlap warning" | yes |
| mc8 | The memory bank prompt | "Feedback report only", with a note, below | no |
| mc9 | Long lines | "One sentence and one re-export per line" | yes |

Her note on mc4: "what sort of overhead check would this add? my goal is to reduce instances of checking online for confirmation. If it requires a check that will take notable time regularly, i would rather devise a naming system that would avoid conflicts easier." The check reads only what the session's `git fetch` already brought, with no network of its own, and adds well under a second to `check.py`.

Her note on mc8: "I believe the memory bank prompt is building 5.5 on its own already, and we shouldn't try to change that repo here ourselves. we can submit feedback to the repo in the form of a PR (but not changes to the prompt), and then that project will integrate the feedback".

## What changes

- `SPECS.md` section 3's table moves to `SPECS-decisions.md` beside it, still part of the spec; the hand-kept index by source is replaced by `context/spec_index.py`, which prints it. The generated index matched all 348 entries of the hand-kept one and found 27 it had missed (Q260 to Q286).
- `.gitattributes` marks `PATCH_NOTES.md`, `SPECS-decisions.md`, `context/questions-answered.md` and `context/brief.md` `merge=union`; `check.py` check 14 fails on what a bad union leaves (a row number twice, a repeated row or heading).
- Work files gain a `Numbers:` line; `check.py` check 15 fails on a number two open branches both claim, or one already used on `main`, and warns on a row the branch adds outside its claim.
- `check.py` warns when another open branch with a work file changes a file this branch changes (check 16).
- The test gate row of `status.md` holds no count.
- One sentence per line (mc9) applies to new text from now on; reflowing `SPECS.md`, `context/` and the session crate's re-export lists is its own pull request, run when no other branch is open (mc6).
- A feedback report goes to the memory bank prompt's repository, in `feedback/` only.

## Open questions

none

## Related

[setup.md](../setup.md), [work/README.md](../work/README.md), [status.md](../status.md).

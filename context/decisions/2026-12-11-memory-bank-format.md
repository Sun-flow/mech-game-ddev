---
title: treemom's choices on the memory bank format
topic: decision
sources:
  - treemom, message in the project chat, 2026-12-11 12:38 UTC (brief B0.3)
  - treemom, decision page "Memory bank format for the game repo", 2026-12-11 12:54 to 13:00 UTC, rows M1 to M13
  - treemom, two messages in the project thread, 2026-12-11 13:04 UTC
updated: 2026-12-11
status: stable
---

# treemom's choices on the memory bank format

## Summary

`context/` stays the project's one memory and takes on the memory bank's missing parts: a status file, a notes file, a word limit per file, and records for playtests, balance changes and releases. treemom chose every row of the page as proposed except two: she approves each balance change herself, and the root agent files follow a wording that keeps the principles of both systems, which she then approved. It is approved departure 3 in [brief.md](../brief.md).

## Her choices

| Row | Question | Her choice | As proposed |
| --- | --- | --- | --- |
| M1 | Where does the memory bank live? | "Keep context/ as the one memory" | yes |
| M2 | What does every session read first? | "Four files, the rest by task" | yes |
| M3 | Change the root agent files, a departure from the brief? | Her own answer, below | no |
| M4 | `CLAUDE.md`: a copy of `AGENTS.md`, or a one-line pointer? | "One-line pointer" | yes |
| M5 | Playtest findings: one coded entry per session | "As built" | yes |
| M6 | Balance changes: one entry per change | "As built" | yes |
| M7 | Who approves a balance change? | "You approve each one" | no (proposed: by merging) |
| M8 | Release records | "As built" | yes |
| M9 | Two new fields on every log entry | "Both fields" | yes |
| M10 | Word limits per file, enforced by `check.py` | "As built" | yes |
| M11 | Split `open-questions.md`? | "Move Answered to its own file" | yes |
| M12 | A script that regenerates the golden digests | "Add the script" | yes |
| M13 | Send the report to the memory bank prompt repository | "Merge the report; draft v5.5 later" | yes |

On M3 treemom wrote: "we should come up with a solution that respects the principles of both systems, the existing and the new. also, there is no rule about no reference games, only no developer and user personal information."

The wording then put to her: spec before code stays the first rule, as a standing rule (a change to what the game does changes `SPECS.md` first, in the same pull request); the brief's other three rules keep their order; "the code wins over a note on what exists" and "no personal information of developers or players" are added. Asked whether the rule against committing reference-game material should go from the rule book as well, she wrote: "leave that rule, but understand that its not about having no reference material, rather not uploading assets that belong to mechabellum or other IP. point being, leave it from the Agents file is fine." and "otherwise, i like this solution".

## What it changes

| What | Change |
| --- | --- |
| [brief.md](../brief.md) | B0.3 added; approved departure 3 (the root agent files and the reading list depart from B10.4) |
| Root `AGENTS.md`, `CLAUDE.md` | Six rules and four imports; `CLAUDE.md` is a pointer |
| HR8 and rule 7 of [setup.md](../setup.md) | Stay. Their meaning, in her words, is in [notes.md](../notes.md): reference material is welcome, assets that belong to someone else are never committed |
| [balance/README.md](../balance/README.md) | Each balance change needs her choice in a decision note (M7) |
| Later pull requests | M11: the Answered table of `open-questions.md` moves to its own file. M12: a script regenerates the golden digests |

## Open questions

none

## Related

- [README.md](../README.md), the index and its limits
- [setup.md](../setup.md), "Keeping this folder small"
- [playtests/](../playtests/README.md), [balance/](../balance/README.md), [releases/](../releases/README.md), [log/](../log/README.md)

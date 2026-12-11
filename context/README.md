# Project context

**Mech Game Dev** is the skeleton of a Mechabellum-like auto-battler RTS in Rust: players plan in turns, then armies fight automatically, in online matches of 2 to 8 players (2 in the first milestone) that must end with the same, confirmable result on every client. This repository held a working 2-player prototype from April 2026, which is being overhauled into a new implementation: first a brief and rule book (this folder), then design decisions made with treemom, then `SPECS.md`, then the build in `crates/`. The prototype's code was removed from the tree on 2026-12-11 and stays in git history at the baseline commit. This folder is the project's memory: a new session knows only what is written here and in git.

## Start here

Read these in order before doing anything.

1. [brief.md](brief.md): what treemom asked for. The brief is law.
2. [definition-of-done.md](definition-of-done.md): every requirement as a checkable item.
3. [todo.md](todo.md): the plan; the first unticked box is the next action.
4. [setup.md](setup.md): the session routine, the rules that are easy to break, which source wins.
5. [open-questions.md](open-questions.md) and [decisions/](decisions/README.md): what is unclear, and what treemom has decided.
6. [legacy.md](legacy.md): what the old repository contains and what it learned.
7. [design/README.md](design/README.md): the design index, one row per system with the options, recommendation and treemom's decision. A recommendation is not a decision.
8. The deliverable checklist in hand: [deliverables/specs.md](deliverables/specs.md) until `SPECS.md` merges.

Then run `python3 context/check.py`.

## Index

| File or folder | What it holds |
| --- | --- |
| `README.md` | This file: what the project is, the reading list, the index |
| `brief.md` | Transcription of every brief source, numbered B0 to B10 |
| `legacy.md` | Audit of the repository at the baseline: rows L1 onward with proposed fates and treemom's decisions, and the Lessons list |
| `legacy-coverage.md` | The tests that cover each legacy row decided keep or change, made before the old code was removed (P16) |
| `definition-of-done.md` | Numbered, checkable requirements with source and check |
| `open-questions.md` | Open questions with proposed defaults; answered questions |
| `decisions/` | One note per decision or batch of answers from treemom |
| `reference-balance.md` | Reference note: the reasoning of the old `balance/` documents (roles, tech tree, matchup arithmetic, open questions), in our own words; the numbers are in `SPECS.md` section 12 |
| `reference-mechabellum.md` | Reference note on Mechabellum: what its install folder and public sources show, in our own words |
| `design/` | The design index (`design/README.md`), one design note per system, the balance parity note, `design/wireframes/` with a text wireframe per core screen, and `design/mockups/` with a mockup image per screen of `SPECS.md` section 10 |
| `domain.md` | Entities, relationships and data consistency rules |
| `deliverables/` | One checklist per deliverable (`specs.md`, `mockups.md`, `prototype.md`) and the final review script (`final-review.md`) |
| `todo.md` | The plan as phases with checkboxes; "Later" at the bottom |
| `setup.md` | Session routine, repository facts, rules, which source wins, where things go, tools, gotchas |
| `work/` | One work file per branch in flight; rules in its README |
| `log/` | One entry per merged piece of work; rules in its README |
| `_templates/` | `context-note.md`, the template for reference, design and decision notes |
| `check.py` | The rule-book check: read-only, exits 1 on any failure |
| `test_check.py` | Test for the commit-order check in `check.py` |

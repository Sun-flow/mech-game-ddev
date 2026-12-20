# Project context

**Mech Game Dev** is a Mechabellum-like auto-battler RTS in Rust: players plan in turns, then armies fight automatically, in online matches of 2 to 8 players (2 in the first milestone) that must end with the same, confirmable result on every client.
It replaced a 2-player prototype from April 2026, whose code stays in git history at the baseline commit.
The work went from a brief and rule book (this folder), through design decisions made with treemom, to `SPECS.md` and the build in `crates/`; the first milestone is built and goes to playtesters next.
This folder is the project's memory: a new session knows only what is written here and in git.

## Start here

Every session reads four files in full, which the root `AGENTS.md` imports: this file, [status.md](status.md) (what works, the current release, known problems), [notes.md](notes.md) (preferences, gotchas, hazards) and [todo.md](todo.md) (the plan; the first unticked box is the next action).
Then read [setup.md](setup.md), the session routine, the rules that are easy to break and which source wins, and run `python3 context/check.py`.

Open the rest when the task touches it:

| The task | Read |
| --- | --- |
| Anything that changes what the game does | `SPECS.md`, the sections involved; [definition-of-done.md](definition-of-done.md) for the items they cover |
| A point that is unclear, or one treemom has ruled on | [open-questions/](open-questions/README.md), [questions-answered.md](questions-answered.md) and [decisions/](decisions/README.md) |
| What treemom asked for in the first place | [brief.md](brief.md). The brief is law. |
| Why a system is built the way it is | [design/README.md](design/README.md), the design index, then the system's note |
| A game number | [balance/](balance/README.md), then [reference-balance.md](reference-balance.md) for the first reasoning |
| What testers reported | [playtests/](playtests/README.md) |
| Building a zip for players | [releases/](releases/README.md) and [deliverables/final-review.md](deliverables/final-review.md) |
| What the old prototype did and learned | [legacy.md](legacy.md) |

## Index

The first four rows are read by every session (the root `AGENTS.md` imports them); the others are opened when the task needs them.
A limit is the most words a file, or each entry of a folder, may hold.
`check.py` fails a file every session reads that is over its limit and warns on any other; only treemom changes a limit ([setup.md](setup.md), "Keeping this folder small").

| File or folder | What it holds | Limit |
| --- | --- | --- |
| `README.md` | This file: what the project is, the reading list, the index | 1,500 words: the reading list and this index, with room for eight more rows |
| `status.md` | The state of `main`: what works with the command that shows it, the current release, known problems, how many questions are open | 750 words: eight rows per table today, room for a playtest's worth of known problems |
| `notes.md` | Preferences, gotchas, conventions, where the code misleads, hazards | 1,400 words: about 25 items today, room for ten more before a clean-up |
| `todo.md` | The plan as phases with checkboxes; "Later" at the bottom | 900 words: six phases and the Later list, room for one more milestone |
| `setup.md` | Session routine, repository facts, rules, which source wins, where things go, tools, how the folder is kept small | 2,600 words: the routine, 13 rules and the package table, room for a few rules |
| `brief.md` | Transcription of every brief source, numbered B0 to B10 | no limit: a transcription that only gains dated messages |
| `definition-of-done.md` | Numbered, checkable requirements with source and check | 8,500 words: about 300 items today, room for the next milestone's |
| `open-questions.md` | What an open question is and how one is answered; it holds no rows | 1,500 words: none open today, room for about fifteen with their defaults |
| `open-questions/` | The open questions, each with a proposed default: one file per package or branch; its README has the numbering | 800 words per entry; README 400 words: a file is one table, room for about twenty rows |
| `questions-answered.md` | Every answered question with its answer in short and its decision note | no limit: a record that only gains rows |
| `questions-answered/` | Answered rows waiting for a release, one file per branch; the release moves them into `questions-answered.md` | 400 words per entry; README 250 words: a file is one table of a branch's answers |
| `decisions/` | One note per decision or batch of answers from treemom | 5,200 words per entry; README 200 words: the largest batch of answers so far is just under 5,000 |
| `playtests/` | One entry per playtest session or batch of feedback: coded, anonymized findings | 600 words per entry; README 1,000 words: an entry is mostly table rows, about 20 findings |
| `balance/` | One entry per change to a game number: old, new, reason, evidence, effects; the steps such a change follows | 300 words per entry; README 1,000 words: an entry is two tables, the reasoning is in its decision note |
| `releases/` | One record per build given to players: commit, zips and checksums, checks run, known problems | 300 words per entry; README 700 words: a record is tables only |
| `legacy.md` | Audit of the repository at the baseline: rows L1 onward with proposed fates and treemom's decisions, and the Lessons list | no limit: a record of the old repository, closed since its code was removed |
| `legacy-coverage.md` | The tests that cover each legacy row decided keep or change, made before the old code was removed (P16) | no limit: a record, closed since the old code was removed |
| `reference-balance.md` | Reference note: the reasoning of the old `balance/` documents (roles, tech tree, matchup arithmetic, open questions), in our own words; the numbers are in `SPECS.md` section 12 | 2,600 words: one note, room for a section |
| `reference-mechabellum.md` | Reference note on Mechabellum: what its install folder and public sources show, in our own words | 1,400 words: one note, room for a section |
| `design/` | The design index (`design/README.md`), one design note per system, the balance parity note, `design/wireframes/` with a text wireframe per core screen, and `design/mockups/` with a mockup image per screen of `SPECS.md` section 10 | no limit: notes decided at Gate 2 and kept as the record of each choice |
| `domain.md` | Entities, relationships and data consistency rules | 1,400 words: 15 entities, room for five more |
| `deliverables/` | One checklist per deliverable (`specs.md`, `mockups.md`, `prototype.md`) and the final review script (`final-review.md`) | 2,000 words per entry: the final review with its results is the largest |
| `work/` | One work file per branch in flight; rules in its README | 300 words per entry; README 200 words: a claim and a handover |
| `log/` | One entry per merged piece of work; rules in its README | 1,000 words per entry; README 500 words: the largest entry so far is 935 |
| `_templates/` | `context-note.md`, the template for reference, design and decision notes | no limit: a template |
| `check.py` | The rule-book check: read-only, exits 1 on any failure, prints warnings on size and old dates | no limit: a script |
| `spec_index.py` | Prints the index by source of the spec's decisions table (`SPECS-decisions.md` and `SPECS-decisions/`): each question, legacy row and design row with its decisions | no limit: a script |
| `golden_digests.py` | Compares this branch's golden digests with its base's, as CI does; the digests are not committed (A144) | no limit: a script |
| `release.py` | Makes the release pull request (`prepare`) and pushes its tag (`tag`); the Release workflow uses its `check`, `notes` and `smoke` (`DEVELOPING.md`, "Making a release") | no limit: a script |
| `clean_builds.py` | Lists the build output (`target/debug`, `target/release` and the like) in the checkout and every worktree, or deletes it with `--delete` | no limit: a script |
| `test_check.py` | Tests for the pure functions of `check.py` | no limit: a script |
| `test_release.py` | Tests for the pure edits of `release.py` | no limit: a script |
| `test_spec_index.py` | Tests for the pure functions of `spec_index.py` | no limit: a script |
| `test_golden_digests.py` | Tests for the comparison of `golden_digests.py` | no limit: a script |

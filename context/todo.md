# To-do

The plan, top to bottom.
The first unticked box is the next action.
Tick a box in the commit that finishes it.
Phases and gates are from brief B10.

## Phase 0 to 2: orient, brief, rule book

- [x] Fetch, read the repository and every input; record the baseline in `setup.md`
- [x] `brief.md`: transcription of every brief source
- [x] `legacy.md`: audit of the repository at the baseline, with Lessons
- [x] Rule book: `README.md`, `definition-of-done.md`, `open-questions.md`, `decisions/`, `domain.md`, `deliverables/`, `todo.md`, `setup.md`, `work/`, `log/`, `_templates/`, `check.py` and its test
- [x] Root `AGENTS.md` and `CLAUDE.md`; retire the old `.claude/` files named in B3.4
- [x] **Gate 1:** open the rule-book pull request; list every open question and legacy row for treemom
- [x] treemom merges the Gate 1 pull request
- [x] Record treemom's answers in `decisions/`, move questions to Answered, update the definition of done first where a requirement changed

## Phase 3: design, with treemom

- [x] `context/design/README.md`: index with one row per system and feature area
- [x] Reference note on Mechabellum (camera, lobby, settings, match flow), from a remote session on treemom's machine and public sources, in our own words (match flow and logging found; camera, lobby and settings are not visible in the files or public sources: Q25)
- [x] Diff the baseline code's numbers against `balance/` and list mismatches (Q3)
- [x] Spikes: collision and neighbour queries at 1000s of units; pathfinding at 1000s of units; fixed-point against float (speed and cross-platform determinism); netcode under latency
- [x] Design notes: simulation structure and number representation; pathfinding; physics and collision; netcode model and networking transport; hosting and joining; rendering; windowing and input; UI; camera; settings and display modes; serialization; logging; dev tools and test environment; audio; build and packaging; arena and player layout for up to 8
- [x] Wireframes of each core screen in `context/design/wireframes/`
- [x] First-milestone column of the index filled in; proposals from `legacy.md` for B7.6
- [x] **Gate 2:** open the design pull request; summarize each system and every undecided legacy row for treemom
- [x] Discuss with treemom; revise notes; record every choice in `decisions/` and in each note's Decision section
- [x] Turn every legacy row decided as keep or change into a definition-of-done item
- [x] treemom merges the Gate 2 pull request

## Phase 4: SPECS.md

- [x] Write `SPECS.md` to the outline in `deliverables/specs.md`, from recorded decisions only
- [x] Cross-check data against `domain.md`; recompute derived numbers by hand
- [x] Cold-read test until the question list is empty
- [x] Commit `SPECS.md` alone, in its own pull request
- [x] **Gate 3:** treemom merges it; `check.py` passes on a fresh fetch
- [x] Follow-up pull request: tick boxes, log entry

## Phase 4b: visual proposals

- [x] Mockup image per core screen under `design/` (`deliverables/mockups.md`); made while the first two build packages (the interfaces) are built, and reviewed by treemom before any screen package starts (her choice, 2026-12-10)

## Phase 5: build the first milestone

- [x] Shared foundation (`deliverables/prototype.md` section 1)
- [x] Feature areas (section 2), replacing the old code in `src/`
- [ ] Cross-cutting passes (section 3)
- [x] Replays show the damage chart and match statistics (Q223)

## Phase 6: final review and handoff

- [ ] Run `deliverables/final-review.md` on Windows and Linux; fix and re-run failures
- [ ] Close out: tick boxes, log entry, report to treemom with pull request links

## Phase 7: for playtesters

- [x] Package 36: the feedback form and file (`SPECS.md` 10.14 and 13.10, `deliverables/prototype.md` section 3b); then the root `README.md` section "Report a problem or give feedback" points to it
- [x] The Units guide and the shop's stat block (playtest finding F1; `SPECS.md` 10.15)

## Phase 8: larger battles (second milestone)

- [x] `SPECS.md` section 16: free-for-all of four and round robin of eight; treemom answers Q242 to Q251
- [x] Build packages 37 to 44 (`SPECS.md` 16.11)

## Phase 9: playtest 2

- [x] `SPECS.md` section 17; treemom answers Q338 to Q360
- [x] Build packages 45 to 53 (`SPECS.md` 17.13)

## Later

Beyond the first milestone.
Nothing here is started until treemom opens the next milestone.

- Team modes
- Destructible cover
- Artillery that fires over cover: range without line of sight (treemom, 2026-12-10)
- Player commands during battle
- More customization than team colour
- Audio
- The game loads the palettes at start from files in its data folder, so colours change without a rebuild (treemom, 2026-12-11)
- A strike-out animation for kinds as they are banned on the Draft/ban screen, before they leave the pool for the match (treemom, 2026-12-11; Q218)
- Other languages; screen-reader support
- The game uploads feedback reports itself, to a server we run (treemom's note on Q226, 2026-12-11)
- A tech redesign pass: rule changes for the techs that add little in `mech-harness balance techs`, judged with their units' interactions in mind, not by the numbers alone (treemom, Q270, 2026-12-12)
- Measure tech prices again with playtest 2's armies before changing them from 200 + 200 (treemom, Q269, 2026-12-12)
- Reconnecting after a dropped connection; a font for names and chat in other scripts; a list for the exclusive-mode resolution (Q304)
- Replaying a match file made by another version (treemom, Q314, 2026-12-13)
- Old backlog items listed at the end of `legacy.md`

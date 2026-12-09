# To-do

The plan, top to bottom. The first unticked box is the next action. Tick a box in the commit that finishes it. Phases and gates are from brief B10.

## Phase 0 to 2: orient, brief, rule book

- [x] Fetch, read the repository and every input; record the baseline in `setup.md`
- [x] `brief.md`: transcription of every brief source
- [x] `legacy.md`: audit of the repository at the baseline, with Lessons
- [x] Rule book: `README.md`, `definition-of-done.md`, `open-questions.md`, `decisions/`, `domain.md`, `deliverables/`, `todo.md`, `setup.md`, `work/`, `log/`, `_templates/`, `check.py` and its test
- [x] Root `AGENTS.md` and `CLAUDE.md`; retire the old `.claude/` files named in B3.4
- [x] **Gate 1:** open the rule-book pull request; list every open question and legacy row for Mae
- [ ] Mae merges the Gate 1 pull request
- [ ] Record Mae's answers in `decisions/`, move questions to Answered, update the definition of done first where a requirement changed

## Phase 3: design, with Mae

- [x] `context/design/README.md`: index with one row per system and feature area
- [x] Reference note on Mechabellum (camera, lobby, settings, match flow), from a remote session on Mae's machine and public sources, in our own words (match flow and logging found; camera, lobby and settings are not visible in the files or public sources: Q25)
- [x] Diff the baseline code's numbers against `balance/` and list mismatches (Q3)
- [x] Spikes: collision and neighbour queries at 1000s of units; pathfinding at 1000s of units; fixed-point against float (speed and cross-platform determinism); netcode under latency
- [x] Design notes: simulation structure and number representation; pathfinding; physics and collision; netcode model and networking transport; hosting and joining; rendering; windowing and input; UI; camera; settings and display modes; serialization; logging; dev tools and test environment; audio; build and packaging; arena and player layout for up to 8
- [x] Wireframes of each core screen in `context/design/wireframes/`
- [x] First-milestone column of the index filled in; proposals from `legacy.md` for B7.6
- [x] **Gate 2:** open the design pull request; summarize each system and every undecided legacy row for Mae
- [ ] Discuss with Mae; revise notes; record every choice in `decisions/` and in each note's Decision section
- [ ] Turn every legacy row decided as keep or change into a definition-of-done item
- [ ] Mae merges the Gate 2 pull request

## Phase 4: SPECS.md

- [ ] Write `SPECS.md` to the outline in `deliverables/specs.md`, from recorded decisions only
- [ ] Cross-check data against `domain.md`; recompute derived numbers by hand
- [ ] Cold-read test until the question list is empty
- [ ] Commit `SPECS.md` alone, in its own pull request
- [ ] **Gate 3:** Mae merges it; `check.py` passes on a fresh fetch
- [ ] Follow-up pull request: tick boxes, log entry

## Phase 4b: visual proposals

- [ ] Mockup image per core screen under `design/` (`deliverables/mockups.md`)

## Phase 5: build the first milestone

- [ ] Shared foundation (`deliverables/prototype.md` section 1)
- [ ] Feature areas (section 2), replacing the old code in `src/`
- [ ] Cross-cutting passes (section 3)

## Phase 6: final review and handoff

- [ ] Run `deliverables/final-review.md` on Windows and Linux; fix and re-run failures
- [ ] Close out: tick boxes, log entry, report to Mae with pull request links

## Later

Beyond the first milestone. Nothing here is started until Mae opens the next milestone.

- Matches of 3 to 8 players; team modes
- Chat between players
- Destructible cover; the smart counter-picking AI
- Player commands during battle
- Key rebinding; more customization than team colour
- Audio
- Other languages; screen-reader support
- Old backlog items listed at the end of `legacy.md`

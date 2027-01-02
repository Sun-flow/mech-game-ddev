# Definition of done

Every expectation in [the brief](brief.md) as a numbered, checkable item.
A piece of work is done when every item it touches passes its check.
Requirements change here first, then in `SPECS.md`, then in checklists (see "Which source wins" in [setup.md](setup.md)).

**Source column:** a brief section (`B4.1`), `derived` (follows from a brief rule without being stated), `legacy <ID>` (a row of [legacy.md](legacy.md) decided as keep or change), or `decision <file>`.

**Prefixes.** `P` process, `S` spec content, `TC` technical constraints, `HR` hard rules, `UN` units and combat, `CA` camera, `NE` hosting, joining and state sync, `ST` settings and display, `LG` logging, `DV` dev tools and test environment, `VZ` visual proposals, `CQ` code quality and testing, `W` accessibility, `UI` screens and interface.
`SPECS.md` keeps `A` for its decisions and assumptions and `AC` for acceptance criteria; `B`, `L` and `Q` belong to the brief, the legacy audit and the open questions.
A package's open question is written `P`, the package number, a dot and a number (`P52.1`); a `P` item here never has the dot, and `check.py` tells the two apart by it.
None of those is used here.
The brief itself mentions other projects' IDs (W1-W9, A1-A5, V10); they are not this file's.

**M1** marks items the first milestone must pass.
Items without it apply to planning, or wait.

treemom decided the legacy rows on 2026-12-09 ([decision note](decisions/2026-12-09-legacy-fates.md)).
Each row decided as keep or change is an item of its own below, with the source `legacy <ID>`, or is named in the Source column of the item that already covers it (B10.5).
The decision note maps every row to its item.

## P. Process

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| P1 | Nothing is committed to `main` directly. Every change arrives by a pull request that treemom merges; no pull request is merged by its author. | B10.1 rule 2 | `git log --first-parent main`: every commit after the baseline is a merge or squash of a pull request; `check.py` check 7 |
| P2 | No file matching `src/**`, `**/*.rs`, `Cargo.toml`, `Cargo.lock`, `build.rs` is created, changed or deleted, outside `spikes/`, until `SPECS.md` has been committed alone and is on `main`. | B10.1 rule 3 | `python3 context/check.py` check 1 |
| P3 | `SPECS.md` is committed alone, in its own pull request holding only that commit. | B10.6 | `git show --stat` of the commit lists one file |
| P4 | Each branch has a work file from its first commit; each merged pull request closes it with a log entry. No work file is on `main`. | B10.4 | `check.py` check 6; `ls context/log` |
| P5 | Every unclear point is recorded as an open question with a proposed default; none is guessed silently. | B10.1 rule 6 | [open-questions/](open-questions/README.md); `check.py` checks 5 and 19 |
| P6 | No design choice, and no fate of anything in the repository at the baseline, is settled without treemom's own choice, recorded in `decisions/`. | B10.1 rule 7, B10.5 | Every row of the design index and of `legacy.md` has a decision before `SPECS.md` exists; `check.py` check 8 |
| P7 | Departures from the brief are approved by treemom and listed at the top of `brief.md`. | B10.1 rule 1 | Read the top of `brief.md` |
| P8 | `python3 context/check.py` passes before every push. | B10.4 | Run it |
| P9 | Design choices rest on current evidence: versions, maintenance, licences and limits cited with a link and the date checked; any choice that turns on a number is measured with a spike. | B10.5, B5.3 | Each design note has an Evidence section with dated links and, where needed, a quoted spike result |
| P10 | Nothing outside `spikes/` depends on a spike, and no spike code is copied into the build. | B10.5 | `check.py` check 9; review |
| P11 | The build follows `SPECS.md`. If the build must differ, `SPECS.md` changes first, in a commit of its own. | B10.7 | Pull request history |
| P12 | Each build pull request names the spec sections and definition-of-done IDs it covers and how they were verified. | B10.7 | Read the pull request |
| P13 | The first build stops at the first milestone. Later work stays under "Later" in `todo.md`. | B7, B10.7 | `todo.md`; diff against the milestone list in `SPECS.md` |
| P14 | Reports to treemom lead with the outcome or the question, name each open question with its default, back each "done" with the command and its result, and say what was not run. | B10.9 | Read the report |
| P15 | Shared branches are never force-pushed. | B8 agent rules | Branch history on GitHub |
| P16 | Each legacy row decided as keep or change is covered by a test written from the spec before the old code that implemented it is removed. | B10.7 | Pull request that removes old code lists the tests |
| P17 | The root `README.md` is rewritten when the rewrite lands. | legacy L47 | Read it after the last build pull request |
| P18 | The `condense-repo` skill stays in the repository. | legacy L49; B3.4 | `ls .claude/skills` |

## S. Spec content

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| S1 | `SPECS.md` follows the 15-section outline in the brief. | B10.6 | Compare headings with [deliverables/specs.md](deliverables/specs.md) |
| S2 | Every decision, answered question, legacy decision and accepted default is in `SPECS.md`, numbered A1, A2 ... with its source. | B10.6 | Each row of the Answered table, of `legacy.md` and of the design index maps to an A-number |
| S3 | Acceptance criteria are numbered and verifiable: at least one per interactive behaviour, per hard rule, per performance budget and per evaluation point in the brief. | B10.6 | Walk the list against sections 4, 9 and 10 of the spec and against B4 and B7 |
| S4 | Every spec and criterion is marked as first milestone or later. | B10.6 | Read the marks |
| S5 | The out-of-scope list includes every legacy row decided as drop. | B10.6 | Compare with `legacy.md` |
| S6 | Every definition-of-done item maps to a section of `SPECS.md`. | B10.6 | Mapping table in the spec or in the spec checklist |
| S7 | The data tables satisfy every rule in [domain.md](domain.md); every derived number was checked by hand. | B10.6 | Recompute a sample; the log entry records the cross-check |
| S8 | A fresh agent given only `SPECS.md` lists no question it would need answered to build from it. | B10.6 | Cold-read result in the log entry |
| S9 | `SPECS.md` is written only from recorded decisions. | B10.1 rule 7 | Each A-number cites a question, legacy row or design note that has a decision |
| S10 | Section 2 gives exact toolchain and crate versions, target platforms and banned tools, each citing its design decision. | B10.6; legacy L28, L39, L40 | Read section 2 |
| S11 | The numbers in `balance/` live in the `SPECS.md` data tables, the reasoning is kept as a reference note in `context/`, and the `balance/` folder is removed when the rewrite lands. | legacy L45 | Compare the tables; the reference note exists; the folder is gone after the build |
| S12 | `SPECS.md` has a build plan for the first milestone: the work packages, what each needs before it can start, which can be built at the same time, and the effort tier each needs, so that the right agent can be given to each. | decision 2026-12-09-build-plan.md | Read the plan in section 15; every crate of section 5 is covered and no package needs a later one |

## TC. Technical constraints

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| TC1 | The game is written in Rust. | B5.1 | `Cargo.toml`; no other language in the shipped game |
| TC2 | Every system named in B5.2 has a design note with two or three options and a recommendation, or an index row saying why the brief already fixes it. The old stack appears as one option. | B5.2, B3.1 | `context/design/README.md` |
| TC3 | Choices that depend on speed or determinism (pathfinding and collision for 1000s of units, fixed-point or float maths, netcode under latency) are backed by a spike. | B5.3 | `spikes/*/README.md`, quoted in the notes |
| TC4 | M1: a match supports 2 players. The architecture and netcode reach 8 players without a rewrite: no type, message or layout assumes exactly 2. | B5.4; legacy L11 | Spec sections 5 and 7 say how; code review for two-player assumptions; a simulation test with 8 players' armies |
| TC5 | M1: visuals are simple; no feature depends on advanced rendering. | B5.5 | Play it; the renderer design note |
| TC6 | M1: the game builds and runs as a desktop application on Windows and on Linux. | B5.6 | Build and launch on each; final review |
| TC7 | M1: the game meets its performance budgets on the reference "average hardware" defined in the spec. | B5.7, B4.2 | Benchmarks named in spec section 9, run on the reference machine or a stated equivalent |
| TC8 | M1: the simulation is a separate module from rendering, input, networking and I/O, and runs headless. | B8, B10.6 | A headless test or binary runs a full battle; dependency direction in spec section 5 |
| TC9 | M1: every player has a player ID fixed for the match; every message carries its sender's ID and state is looked up by ID, never by "me or them" or by position in a list. | legacy L33 | Code review; the simulation test with 8 players' armies |
| TC10 | M1: the owning client assigns its units' IDs and they travel with the build; the numbering scheme cannot collide at 1000s of units and 8 players. | legacy L34 | Spec section on IDs; a test at the largest supported counts |

## HR. Hard rules

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| HR1 | M1: for the same match inputs, every client reaches the same winner of every round and of the match. | B4.1; legacy L37 | Two-client test with recorded inputs; determinism harness across runs and across Windows and Linux |
| HR2 | M1: clients agree "for the same reasons": the final simulation state behind the result is identical, not only the winner. | B4.1; legacy L32 | State hashes at the end of every round match on all clients |
| HR3 | M1: agreement is confirmable: each client can show, and the logs record, that all clients held the same result, and a mismatch is surfaced, never silently resolved in one client's favour. | B4.1; legacy L31; decision 2026-12-10-mockup-review.md | The log and the debug overlay show the confirmation; an injected mismatch is reported on every client |
| HR4 | M1: pathfinding and all physics (movement, collision, targeting queries, projectiles) are designed and measured for 1000s of simultaneous entities; no per-tick step grows with the square of the entity count. | B4.2; legacy L35, L36 | Spike and benchmark results; review of the per-tick algorithms |
| HR5 | No personal information of the developer, playtesters or users is in the repository or its history: no real names (the reviewer is referred to only as treemom, the handle she chose), no email addresses, account names, machine names, IP addresses or home paths. | B4.3; decision 2026-12-09-reviewer-name.md | Search the diff before each push; final review search |
| HR6 | Feedback and information gained from playtesters or users is anonymized before it is written anywhere in the repository. | B4.3 | Read any feedback note |
| HR7 | M1: the game writes no personal information into logs or network messages beyond the display name a player typed, and that name is not written to log files. | derived from B4.3 | Read a log from a two-client match |
| HR8 | No Mechabellum file, asset or extracted data is committed; reference notes are in our own words and cite the file they came from. | B2.3 | Review `context/` reference notes; search for binary or data files |
| HR9 | M1: the state digest is specified field by field, gives the same value on every supported platform and Rust version, and covers everything that affects the outcome, but for the distance fields, which follow from positions the digest held when they were rebuilt. | legacy L32, L60; treemom, decision card, 2026-12-27 | Spec digest table; golden digests match on Windows and Linux |
| HR10 | M1: every random number that affects the outcome comes from a seeded generator held in the simulation state and covered by the digest. | legacy L38, L60 | Search for other random sources; determinism harness |

## UN. Units and combat

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| UN1 | M1: all 13 unit kinds enabled at the baseline exist: Striker, Sentinel, Ranger, Scout, Bruiser, Artillery, Chaff, Sniper, Skirmisher, Dragoon, Berserker, Shield, Interceptor. | B3.2, B7.1; legacy L2 | Data table in the spec; each can be bought and fielded |
| UN2 | M1: each of the 13 kinds functions in battle: it moves, picks targets, attacks and can be destroyed, and its defining behaviour (as specified) works. | B7.1; legacy L4 | One test per kind written from the spec; play a battle with every kind |
| UN3 | M1: every other section of the original game that treemom decides joins the first milestone is present and works as specified. | B7.6 | The decision note lists them; each has acceptance criteria |
| UN4 | M1: a match moves through the phases of legacy row L1 (lobby, draft/ban when enabled, build, battle, round result, game over) as an explicit state machine; the spec gives each phase its timer and the actions allowed in it. | legacy L1 | State table in the spec; a scripted match walks every transition |
| UN5 | M1: units are obtained only as packs; the 13 packs of legacy row L3 exist with the baseline's sizes, costs and tiers, held in the data tables. | legacy L3 | Data table in the spec; buy each pack |
| UN6 | M1: the 31 techs of legacy row L5 exist, stat techs and behavioural techs alike, bought per unit kind in the build phase at the baseline's costs. Chaff cannot buy the armour tech; the Sentinel Barrier tech gives a working barrier of radius 40 with 1,500 HP. | legacy L5; decision 2026-12-09-design-choices-and-answers.md | Data table in the spec; one test per tech written from the spec |
| UN7 | M1: the economy and scoring of legacy row L6 work as at the baseline (life points, gold per round, packs per round, damage to the round loser, round end and timeout), with the numbers held in the data tables. When both players reach 0 life points in the same round, the match is a draw and no winner is recorded. | legacy L6; decision 2026-12-09-rule-questions.md | A hand-computed match in the spec; test |
| UN8 | M1: the build phase of legacy row L7 works as at the baseline: within the timer (online only; against the AI the build phase has no timer) a player buys packs, which drop into their deploy zone, and moves, rotates and sells them, with an undo that retraces every edit of the build phase, packs from earlier rounds that cannot be moved, rotated or sold (but as R20.23 and R20.24 allow since the cards) but whose kinds can still be teched, and the overlap and deploy-zone checks. | legacy L7; decision 2026-12-11-package-26-build-screen.md; decision 2026-12-11-playtest-rule-changes.md | Walkthrough; a test of each action and check |
| UN9 | M1: the battle rules of legacy row L8 are specified and rebuilt in the new simulation: same rules, sized for 1000s of units and kept apart from rendering and I/O. | legacy L8 | Worked examples in the spec; tests written from them |
| UN10 | M1: draft/ban works as in legacy row L9: a host option; each player bans up to 2 unit kinds before round 1; banned kinds are hidden from the shop for both players. | legacy L9 | Play a match with it on and with it off |
| UN11 | M1: terrain walls exist as a host option and block movement, line of sight and projectiles; a unit attacks only a target that is in range and in its line of sight, with shots and in melee alike; an Interceptor shoots down only a rocket that is in its range and in its line of sight; no unit is ever inside the blocked cells around a wall, whether by a push, by its own step, or when it appears; the layouts are data. The host picks, in the lobby: no walls, a layout chosen at random for the match, or one of the five layouts by name. One layout serves the whole match, and a pack cannot be placed on a wall or in the blocked cells around it. Destructible cover is not in the first milestone. | legacy L10; decisions 2026-12-09-rule-questions.md, 2026-12-09-line-of-sight-to-attack.md, 2026-12-10-before-the-spec-merges.md | Play each layout; pathfinding and line-of-sight tests |
| UN12 | M1: a player can play alone against an AI opponent from the main menu, at a difficulty level chosen for each AI seat (A191; until 2026-12-21: with both builders of legacy row L12, the random one and the counter-picking one). The AI plays by a player's rules: the same pack limit per round, unspent gold carried over, and plans that pass the same checks. | legacy L12; decision 2026-12-09-design-choices-and-answers.md; decision 2026-12-09-rule-questions.md | Play a full match against it |
| UN13 | M1: surrender from the escape menu ends the match for both players, and a rematch can be requested from the game-over screen. | legacy L14 | Do both in a two-client match |
| UN14 | M1: each player picks a team colour in the lobby, from a colour-blind-friendly palette; units and projectiles are tinted with it, and each team also carries a pattern, so that teams never differ by colour alone (W4). The pattern turns with the unit, and no two patterns differ only by the direction of their lines. Every shape keeps a rim in its team colour, so each unit kind stays recognisable by shape and size. There is no separate team marker. | legacy L15 (treemom's note, 2026-12-09); decision 2026-12-09-design-choices-and-answers.md; decision 2026-12-10-mockup-review.md | Pick each colour; palette check under simulated colour-vision deficiencies |
| UN15 | M1: damage dealt, damage soaked and kills are recorded per unit and per pack, per round and in total, and shown to the player. | legacy L16 | Compare the panel with a hand-counted battle |
| UN16 | M1: packs are selected with a desktop-style drag box, as well as one at a time, with a keyboard equivalent (W1). | decision 2026-12-09-design-choices-and-answers.md | Walkthrough with mouse and with keyboard |
| UN17 | M1: six battle rules follow the tech descriptions where the baseline code differed: Death Throes damages the dying Berserker's enemies; Expendable triggers on any Chaff death, shot or melee; the unit a shell hits takes the shell's damage once; a shot is tested against a unit once, for Pierce and for Evasion alike; Entrench stacks survive small movements and are lost only when the unit moves well away from where it settled; with Dual Weapon an Interceptor that shoots down a rocket may also attack a unit in the same tick, one cooldown covering both. | decisions 2026-12-09-rule-questions.md, 2026-12-09-dual-weapon.md | One worked example per rule in the spec; a test written from each |
| UN18 | M1: every client checks every revealed plan against the rules (gold, the pack limit, the deploy zone, overlap, walls, bans). A player whose plan fails the check forfeits the match; every client says why and logs the failing action. | decision 2026-12-09-rule-questions.md | Test with a plan that breaks each rule |
| UN19 | M1: a battle can be watched at 1x, 2x or 4x. Each player picks a speed, and the battle runs at the lowest speed any player in the match has picked, online and against the AI; the speed changes pacing only, never the result. | decision 2026-12-09-rule-questions.md | Two clients: both pick 2x, then one goes back to 1x; digests still match |
| UN20 | M1: the battle follows treemom's rulings of 2026-12-10 on cases the baseline left open: two units that kill each other in the same tick both land their blow; a shot with a splash radius that ends its flight without hitting a unit bursts there; the attack cooldown carries its fraction of a tick; a unit with no enemy in its search range walks towards the nearest enemy by walking distance; Scavenge needs only the kill, whether or not the Chaff that made it is still alive; the camera starts on the player's own half and Home shows the whole field; the battle speed is changed during a battle only. | decision 2026-12-10-before-the-spec-merges.md | A test written from each rule in the spec; a walkthrough for the camera and the speed control |
| UN21 | Playtest: a fourteenth kind, the Echo, exists with its pack and techs: a ranged kind whose slow shot bursts over an area. | brief B0.13; decision 2026-12-18-playtest-2.md | `SPECS.md` 17.4; a test per rule; the counter checks of `mech-harness balance` |
| UN22 | Playtest: a pack earns experience from kills and assists, and at its threshold can buy a level for its pack cost; a level adds the kind's base HP, damage and armour again; thresholds and experience given grow with level. | brief B0.13; decision 2026-12-18-playtest-2.md | `SPECS.md` 17.5; a worked example by hand against a test |
| UN23 | Playtest: the techs that add a number can be bought up to three times, the later levels at half effect. | brief B0.13; decision 2026-12-18-playtest-2.md | `SPECS.md` R8.1, 12.3 (from 17.6); the data table against the spec |
| UN24 | Playtest: the Sniper's shot lands at once on its target; a Ranger's shot passes through units at 70% damage per further unit; Poison and Burn exist as techs. | brief B0.13; decision 2026-12-18-playtest-2.md | `SPECS.md` 17.2, 17.3, 17.8; a test per rule |
| UN25 | Playtest: the numbers of treemom's answers of 2026-12-18 are in the data tables (Chaff, Sentinel, Bruiser, Berserker, Striker, Ranger, the Splash tech, starting gold). | brief B0.13; decision 2026-12-18-playtest-2.md | The data tables against `SPECS.md` section 12; the balance entry's before and after tables |
| UN26 | Playtest: a fifteenth kind lays ground effects and deals no damage itself: ground that burns or freezes any unit standing in it; it fires at a random enemy in range. | brief B0.13; decision 2026-12-18-playtest-2.md | `SPECS.md` 17.9; a test per rule |
| UN27 | The AI's levels differ in what they read and do: Easy reads nothing of its opponent and places at random with its packs turned wide; Medium and Hard read the opponent they are about to fight as a person saw it, every player's board in a free-for-all (A250), place in rows by role and range, flank, buy packs by a counter table, and choose levels and techs by their worth for their price, Medium among its best five and Hard among its best three (A252); the harness reports each level's win rate against the others. | brief B0.18; decisions 2026-12-21-ai-builder-stage-1.md and 2026-12-25-ai-levels-readings.md | `SPECS.md` section 8.12; a test per rule; `mech-harness ladder` |
| UN28 | Playtest 3: an Echo pack is one unit, with a faster attack and stats sized for one unit. | brief B0.19; decisions 2026-12-21-playtest-3.md, 2026-12-22-package-55-echo-and-chaff-bay.md | `SPECS.md` 18.2; the data tables against the spec; the counter checks of `mech-harness balance` |
| UN29 | Playtest 3: a Sentinel tech makes a Sentinel burst into Chaff when it dies, 5 of them and more the higher its maximum HP. | brief B0.20; decision 2026-12-21-playtest-3.md | `SPECS.md` 18.3; a test per rule |
| UN30 | Playtest 3: a tech level, and a pack's level, bought in this build phase can be sold again in it for what it cost, the prices of the other purchases worked out again. | brief B0.19; decision 2026-12-21-playtest-3.md | `SPECS.md` R8.25 and 10.5; the tests of `session`'s `draft/plan/sell_tests.rs`, the worked example among them, and of `ui`'s `build/tests/sell_tests.rs` |
| UN31 | Reinforcement cards: from round 2 each player is offered four cards drawn at random, the same four for every player, and takes one for its cost or skips for 50 gold; a match setting turns them off. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 4.4 and 8.9 (R20.1 to R20.8), 20.1 to 20.3; AC119 to AC121 |
| UN32 | A pack records the gold truly paid for it, and refunding or selling it returns exactly that; a refund undoes a purchase of this build phase without a limit, and selling is a power with a set number of uses a round. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 8.9 (R20.9), 20.2; AC122 |
| UN33 | The card set: 72 cards in seven categories, each with a cost and a first round, as data that a test compares with the spec. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 12.17; AC124 |
| UN34 | Cards for drops, prices, gold, experience, techs, packs per round, moving and recalling packs, and beacons do what their rules say. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 20.5, 20.6, 20.8; a test per card |
| UN35 | Cards that change units in battle (kind upgrades, army-wide cards, variants and their statuses) do what their rules say, on every platform alike and within the budgets. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 8.5 and 8.6 (R20.26 to R20.30), 20.7, 20.9; AC123, AC125, AC128 |
| UN36 | The AI takes cards, and its plans with them pass validation. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 8.12, 20.11; AC127 |
| UN37 | Seven new techs: the Berserker's Final Stand, Undying and Retribution, the Scout's Elusive, the Bruiser's Toxic Skin and Bulk Up, and Regeneration for four kinds, each doing what its rule says on every platform alike. | brief B0.22; decision 2026-12-22-new-techs-and-summoner.md | `SPECS.md` 21.1 to 21.6; AC129 to AC137 |
| UN38 | The Summoner, a sixteenth kind of tier 3 that does not attack and summons 4 Thralls at the start of a battle and every 7 seconds after (A239); its stat techs and its level apply to its Thralls. | brief B0.22; decision 2026-12-22-new-techs-and-summoner.md | `SPECS.md` 21.7, 21.8, 21.12; AC139, AC140, AC144 |
| UN39 | The Summoner's techs Necromancy, Acidic Retort, Healing Spawns and Soul Link do what their rules say. | brief B0.22; decision 2026-12-22-new-techs-and-summoner.md | `SPECS.md` 21.9 to 21.11; AC141 to AC144 |
| UN40 | The AI buys, places and counters the Summoner, and the harness measures it and the new techs. | brief B0.22; decision 2026-12-22-new-techs-and-summoner.md | `SPECS.md` 21.6, 21.12; AC138, AC145, AC146 |

## UI. Screens and interface

Each screen of the old game that treemom decided to bring over, redesigned.
Layout and controls are specified from the wireframes in `design/wireframes/` once treemom decides the screens row of the design index.

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| UI1 | M1: the main menu and lobby cover what legacy row L17 covers (play online, play against the AI, settings, name entry, hosting or joining, the host's match settings, colour pick, ready), with the streamlined menu flow treemom approved (Q39): Host match, Join match and Play against the AI on the main menu, hosting opens the lobby at once with the invite shown, joining is one field, and one lobby serves every way of playing. | legacy L17 (treemom's note, 2026-12-09); decision 2026-12-09-design-choices-and-answers.md; decision 2026-12-09-rule-questions.md | Walk the flow diagram in the spec |
| UI2 | M1: a draft/ban screen (legacy row L18). | legacy L18 | Walkthrough with draft/ban on |
| UI3 | M1: a build screen with the content of legacy row L19: shop, gold, timer (online only), army value, both players' life points, placement overlays. A pack that can still be moved is marked by an outline and a ground tint and a locked pack is not; an invalid placement is shown by the warning colour and a cross, without a sentence. | legacy L19; decision 2026-12-10-mockup-review.md; decision 2026-12-11-playtest-rule-changes.md | Walkthrough |
| UI4 | M1: a tech panel for the selected pack (legacy row L20): its stats, its techs and its combat statistics. | legacy L20 | Walkthrough |
| UI5 | M1: a battle screen and HUD (legacy row L21): units with health, shields, projectiles and splash, the round timer and life points. | legacy L21 | Watch a battle |
| UI6 | M1: round result and game over screens (legacy row L22), centred on the screen. They say in plain words when a round did not count or the match could not be completed; outside the debug tools they show nothing about verification itself, which is in the log and, with the debug tools on, on screen (HR3). | legacy L22; decision 2026-12-10-mockup-review.md; decision 2026-12-11-controls-and-packages-23-24-27.md | Finish a round and a match on two clients |
| UI7 | M1: an escape menu (legacy row L23) with resume, settings and surrender; it blocks other input while open. | legacy L23 | Open it in every phase |
| UI8 | M1: every unit kind is drawn as its own flat shape (legacy row L27), and no two kinds share a shape: no two are the same shape turned: Shield is a trapezoid, Interceptor a three-armed shape, Ranger a narrow diamond, Skirmisher a chevron, Scout a ring and Chaff a small dot; the other seven keep the baseline's shapes. | legacy L27; decision 2026-12-09-rule-questions.md; decision 2026-12-10-mockup-review.md | Field all 13 kinds |
| UI9 | M1: how each unit kind looks is defined in one small table read by the renderer, so a flat shape can later be replaced by a model without changes outside the renderer. | decision 2026-12-09-design-choices-and-answers.md | Change one kind's look in the table only |
| UI10 | M1: the round result shows the damage dealt in the round as a ranked bar chart, one bar per unit kind and owner, each bar divided by pack. | decision 2026-12-10-mockup-review.md | Compare the chart with a hand-counted battle |
| UI11 | M1: the game over screen shows post-match statistics: army value by round, the share of each player's spending that went into techs by round, and damage by unit kind and round. | decision 2026-12-10-mockup-review.md | Compare the charts with the ledger of a scripted match |
| UI12 | Playtest: a Units guide, opened and closed by one icon on the main menu and in a match, gives each kind's stats, its range against the other kinds and how it is played; resting the pointer on a shop item shows that pack's stats and a one-line summary beside it. | brief B0.6 | Walkthrough; the interface tests of `SPECS.md` R11.8 |
| UI13 | Playtest: a selected or hovered unit shows its attack range, techs included, as a dashed circle around it, and any minimum range as a red outlined, see-through area, on the Build screen and in battle. | brief B0.7; decision 2026-12-12-range-circles.md | Select and hover packs with and without a range tech; hover a unit in battle |
| UI14 | Playtest: the main menu's Replays button opens a list of the saved and recent match files, with the players' names, from which a match is watched in the game and the player returns to the list. A match file's name says who played, the mode, the date and the game's version, and a file the player renames, or sorts into a folder among the saved ones, stays in the list. | cleanup proposal CL-13; decisions 2026-12-13-replays-screen.md, 2026-12-23-replay-file-names.md | Save a match, open Replays, watch it, leave it; AC148 |
| UI15 | Playtest: the host sets the match settings of `SPECS.md` section 4.4 in the lobby, the build timer with longer choices and No limit among them; every client and every replay uses them; a host's last settings per mode are remembered. | brief B0.12; decision 2026-12-15-host-match-settings.md | `SPECS.md` AC83 and AC84 |
| UI16 | Playtest: the selected-pack panel is a small box in the lower right corner with icons for stat names, the pack's level and experience, its damage and kills, and its techs as a row of tiles; for an opponent's pack it shows that opponent's techs. The level has a row of diamonds beside it; DPS stands next to damage and attacks per second; while Level up is hovered or focused each stat a level would raise shows its gain as "+N" in green, and after levelling only the new totals show; every stat block (the box, the shop's, the Units guide) has a projectile speed row, which reads "instant" for the Sniper. | brief B0.13; decisions 2026-12-18-playtest-2.md and 2026-12-20-playtest-2-readings.md | Walkthrough against `SPECS.md` 10.5, 17.10 and the approved picture; screen tests of the stats, the gains and the diamonds |
| UI17 | Playtest: on the Build screen each unit faces the enemy it will aim at first, and a selected pack draws an arrowed line to each enemy pack its units aim at. | brief B0.13; decision 2026-12-18-playtest-2.md | Walkthrough; a test compares the preview with the battle's first targets |
| UI18 | Playtest: the Health bars setting offers Never, Impaired and Always; with Impaired a unit shows its health bar when it has lost HP or carries poison or burn, and the marks of poison and burn sit on the bar. A settings file that holds the earlier "when damaged" choice reads as Impaired. | decision 2026-12-20-playtest-2-readings.md | Tests of the renderer's rule, of the Settings screen's choices and of the settings file; walkthrough |
| UI19 | Playtest: a pack's level shows on the field: on the Build screen as diamonds in the label above the pack, with an upward arrow in the label of an own pack that can level, once for the pack; in battle as an outline round each of its units, silver at level 2, gold at level 3 and ruby from level 4, at least 2 pixels wide; a unit is never drawn under 3 pixels in radius. | brief B0.14 to B0.16; decision 2026-12-21-level-marks-on-units.md | Tests of the label's marks and of the renderer's outlines; walkthrough |
| UI20 | Playtest: a player changes their display name in the lobby, in a field in their own seat; every player of the lobby sees the new name, nobody's ready changes, and the settings file keeps it. | brief B0.17; decision 2026-12-21-name-in-lobby.md | Session tests of the host's and a joiner's change; screen tests of the field; walkthrough against `SPECS.md` 10.3 |
| UI21 | Playtest 3: after Lock in the Build screen shows everything it showed while planning, hover information included; only editing and spending are barred. | brief B0.19; decision 2026-12-21-playtest-3.md | `SPECS.md` 10.5, "Locked in" (from 18.1); walkthrough; a screen test |
| UI22 | Playtest 3: on the Build screen each pack shows its owner's techs for its kind on a line above its level marks, for every player; no label shows the round a pack was bought; pack names show by a setting. | brief B0.19; decision 2026-12-21-playtest-3.md | `SPECS.md` 18.5; walkthrough; a screen test |
| UI23 | Playtest 3: each stat of the info box explains itself when the pointer rests on it, armour with an example. | brief B0.19; decision 2026-12-21-playtest-3.md | `SPECS.md` 18.6; walkthrough |
| UI24 | Playtest 3: a timer's last 15 seconds show a large warning in the middle of the screen, which a setting turns off. | brief B0.19; decision 2026-12-21-playtest-3.md | `SPECS.md` 10.1, "The timer alert" (from 18.7); a screen test |
| UI25 | Playtest 3: the match statistics show each player's spending by round, split into units, techs and levels; the round and match charts can show damage soaked and kills. | brief B0.19; decision 2026-12-21-playtest-3.md | `SPECS.md` 18.8; compare the charts with a hand-counted match |
| UI26 | Playtest 3: a tutorial, a guided match against the AI, teaches the camera's controls, buying and using every deployment, selecting, grabbing, placing and turning packs, reading a pack and its range circles, locking in, techs and levels. | brief B0.19, B0.23; decisions 2026-12-21-playtest-3.md, 2026-12-22-tutorial-deselects.md, 2027-01-02-tutorial-range-circles.md | `SPECS.md` 10.17; a person new to the game plays it |
| UI27 | Reinforcement cards: the Build screen shows the offer as an overlay, lets the player take a card, make its choice and skip, by keyboard or mouse, and shows what was chosen after Lock in. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 20.10; AC126; treemom reviews the mockups |
| UI28 | Every player's held cards can be read on the Build, Battle and Round result screens, the statistics count card spending, and the Units guide lists the cards. | brief B0.21; decision 2026-12-21-reinforcement-cards.md | `SPECS.md` 20.10; AC126 |
| UI29 | The states the new techs give (intangible, reviving, haste, shrouded, bulked up) each have a mark that does not rely on colour and a line on the unit card, and the Units guide lists the techs. | brief B0.22; decision 2026-12-22-new-techs-and-summoner.md | `SPECS.md` 21.6; AC138 |
| UI30 | The Summoner can be bought, banned and read on every screen that shows kinds, the Draft/ban screen shows sixteen cards, and a Thrall and an acid ground have their own looks. | brief B0.22; decision 2026-12-22-new-techs-and-summoner.md | `SPECS.md` 21.12; AC145; treemom reviews the mockup |
| UI31 | Match uploads: the main menu asks once, in a prompt when the game first opens, whether to share matches, with focus on "No thanks"; no screen says whether a match was sent; the Network page of Settings has the setting. | brief B0.24 | `SPECS.md` 22.1, 22.6; AC150 |
| UI32 | The sandbox's first version: from the main menu every player can build both armies of a duel without prices, with every reinforcement card and levels up to 9, in a field view and in army lists with a switch between them, fight, pause, step and change the speed, compare tries, and find the boards saved. Nothing in it counts or is sent, and a battle cannot be changed while it runs. | brief B0.25; decision 2027-01-02-sandbox-first-version.md | `SPECS.md` 23.1 to 23.3, 23.5, 23.6; AC156 to AC161, AC165 to AC171 |
| UI33 | The sandbox's charts are at hand on the setup, in the battle and on the result: total value split into units, levels, techs and cards, the share of it still alive for each side, and the damage share so far with its total, each also by unit type. | brief B0.25; decision 2027-01-02-sandbox-first-version.md | `SPECS.md` 23.4, 23.6; AC162 to AC164, AC169 |

## CA. Camera

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| CA1 | M1: the camera pans by mouse (the point of ground that was grabbed stays under the cursor) and by keyboard, smoothly, at any zoom level and rotation. | B7.2; legacy L25; decision 2026-12-09-design-choices-and-answers.md | Manual walkthrough; camera maths unit tests |
| CA2 | M1: the camera zooms smoothly between its limits about its focus point: the point on the ground at the centre of the view, which is also the point the camera rotates around, stays fixed while zooming. | B7.2; legacy L25 (treemom's note, 2026-12-09) | Manual walkthrough; unit test of the zoom maths |
| CA3 | M1: camera motion is independent of the simulation rate and holds the frame budget with the full M1 entity count on screen. | B7.2, B4.2 | Frame-time capture during the benchmark battle |
| CA4 | M1: camera controls never affect simulation state. | derived from B4.1 | Determinism test with and without camera input |
| CA5 | M1: the camera is modelled as an orbit about a focus point on the ground: zoom and rotation are about that point, and top-down is its starting angle, so that tilt can be added later as a setting without a redesign. | decision 2026-12-09-design-choices-and-answers.md | Camera maths unit tests; spec section on the camera |

## NE. Hosting, joining and state sync

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| NE1 | M1: one player can host a match and a second can join it over the internet, from the main menu, in the few steps the spec lists, without editing files or configuring a router. | B7.3; legacy L29 | Two machines on different networks; count the steps |
| NE2 | M1: hosting and joining failures (wrong code, host gone, timeout, version mismatch) show a clear message and return to a usable screen. | B7.3 | Trigger each case |
| NE3 | M1: both clients stay in sync through a full match under the latency and loss the spec names; state sync needs no action from the player. | B7, B1; legacy L31 | Scripted two-client match under simulated latency and loss; hash log |
| NE4 | M1: a disconnect has a defined, logged outcome on the remaining client. Each player has a waiting allowance of 60 seconds for the whole match, used up only while the match is waiting on that player; a player whose allowance runs out forfeits. | derived from B7.3, B7.5; legacy L55; decision 2026-12-09-rule-questions.md | Kill one client mid-battle and mid-build |
| NE5 | M1: network messages carry a protocol version; clients with different versions refuse to pair with a clear message. | derived from B7.3; legacy L30 | Test with a bumped version |
| NE6 | M1: the networking layer supports more than two simultaneous connections in one match, up to 8, connected as a star through the host; the lobby, the protocol and an automated test handle 8 players, although only the two-player board ships. | legacy L11 (treemom's note, 2026-12-09); decision 2026-12-09-design-choices-and-answers.md | Automated test with 8 simulated clients |
| NE7 | M1: players in a match can send each other text chat, as in legacy row L13. Messages go only to the players in that match, are limited to 200 characters and are never written to log files; a player can mute another player. | legacy L13 (treemom's note, 2026-12-09); decision 2026-12-09-design-choices-and-answers.md | Send messages both ways in a two-client match |

## ST. Settings and display

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| ST1 | M1: the settings menu is reachable from the main menu and from inside a match, and shows the same client settings in both places. | B7.4 | Open it from both |
| ST2 | M1: display modes: at least windowed, borderless fullscreen and exclusive fullscreen (or the set treemom decides), switchable without restarting. | B7.4 | Switch through each on Windows and Linux |
| ST3 | M1: settings are grouped (for example display, controls, interface, accessibility, audio if any), each with a visible current value and a way back to defaults. | B7.4; legacy L24 | Walk the menu |
| ST4 | M1: settings persist between runs. | derived from B7.4; legacy L24 | Change, quit, relaunch |
| ST5 | M1: changing a client setting never changes simulation state or the match outcome. | derived from B4.1 | Determinism test with different settings on each client |
| ST6 | M1: every control is a named action in one input table, the table is shown in settings, and the player can rebind keys. | legacy L42 (treemom's note, 2026-12-09) | Rebind a key, relaunch, use it |

## LG. Logging

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| LG1 | M1: battles, matches and connections each write structured log events, in the format the spec defines, in release builds as well as debug builds. | B7.5; legacy L41 | Read the logs of a release-build match |
| LG2 | M1: every event carries the identifiers needed to trace it: match, round, simulation tick and player ID where they apply. One match can be followed end to end across both clients' logs. | B7.5 | Join two clients' logs by match ID and tick |
| LG3 | M1: a state mismatch produces enough logged detail to find the first differing tick and entity. | B7.5, B4.1 | Inject a mismatch in the harness; read the report |
| LG4 | M1: log level and location are configurable; two clients on one machine write separate files. | derived from B7.5, legacy lesson 21 | Run two clients |
| LG5 | A player can report a problem or give feedback (balance, feel, interface, ideas, ratings) from inside the game: a form saves one feedback file holding the player's answers as codes and the files of the data folder the player chose; the game itself sends nothing unless the player presses Send (LG7), and the player can instead send the file by hand, with the game showing it in the file manager, or on a new issue of the repository that the game opens in the browser, filled in with the codes. | B0.4, B0.5; decision 2026-12-11-feedback-submission.md | Open the form from each place it is offered, save, and run `mech-harness feedback` on the file |
| LG6 | A feedback file holds no personal information except the text the player typed: no display name, relay address, log folder or path, and network addresses only in a diagnostics log the player ticked though it was marked as holding them. | B0.4, B4.3; decision 2026-12-11-feedback-submission.md | Read a feedback file saved with every box ticked and with network diagnostics on |
| LG7 | Playtest 3: the feedback form has three types, the default about the player's experience, with one for balance and one for problems; the game uploads a feedback file to its own service when the player presses Send, and only then; the GitHub button opens the browser on Windows. | brief B0.19; decision 2026-12-21-playtest-3.md | `SPECS.md` 10.14, 13.10 and 18.9; a test against a local server; send one from a release build |
| LG8 | Match uploads: with the player's consent, asked once and off until given, the game sends each finished match's file, with the display names of its players who agreed and no other person's, to its own service, and never otherwise; a failed upload never holds up play; the service stores the file and an index row and keeps no address or header of the request. | brief B0.18, B0.24 | `SPECS.md` 22; AC149 to AC155; a test against a local server; play a match on a release build and fetch it |

## DV. Dev tools and test environment

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| DV1 | M1: a headless determinism harness runs a battle from recorded inputs and compares state hashes across runs. | B1, B10.6; legacy L44 | the tests; harness command in the spec |
| DV2 | M1: a two-client test runs without a real network, with simulated latency, loss and reordering. | B1, B8 testing | the tests |
| DV3 | M1: a benchmark reproduces each performance budget with one command. | B4.2, B10.6 | Run it |
| DV4 | M1: a match can be replayed from its log or a recorded input file to reproduce a reported battle. | derived from B7.5 | Replay a saved match; hashes match the original |
| DV5 | M1: the debug tools named in the spec exist and are off by default in release builds. | B1, B10.6 | Walk the list |
| DV6 | One documented command type-checks during development (`cargo check`) and one runs the full gate (the test command). | B8, B9 | `setup.md`; run both |

## VZ. Visual proposals

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| VZ1 | A rough wireframe of each core screen is in `context/design/wireframes/`, showing contents, states and where each control leads. | B10.5 | Open each |
| VZ2 | A static mockup image of each core screen proposed in `SPECS.md` is committed under `design/`. | B6.2 | One image per screen section of the spec |
| VZ3 | Each mockup follows the W rules that can be judged from a still image (contrast, not colour alone). | B8 | Contrast check of the mockup palette |
| VZ4 | Where the build diverges from a mockup, the divergence is recorded and put to treemom, with a picture of each side where that is cheap; what she chooses is adopted through a spec change, and the rest is rejected in writing. | B10.7; decision 2026-12-11-package-26-build-screen.md | Notes in the build pull request |
| VZ5 | M1: the palettes and the look rules are in two source files, `look/palette.toml` and `look/rules.md`; the colour tables of `render` and `ui` agree with the palette file. | decision 2026-12-11-look-files.md | Tests in `render` and `ui` compare their tables with the palette file |

## CQ. Code quality and testing

Reused from past builds (B8), translated to Rust.
They apply to every new or rewritten file; the old code is exempt until it is replaced (B9).

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| CQ1 | `cargo fmt --check && cargo clippy --all-targets -- -D warnings` and the tests (`SPECS.md` 13.8) pass on every new or rewritten file before a task is called done. GitHub's checks run the whole of it on the pull request; the branch itself runs the format check, the lints and the tests of what it touched. | B9; B3.4; treemom, project thread, 2026-12-26 | The pull request's checks pass on Windows and Ubuntu; the log entry says what was run locally |
| CQ2 | Tests are written from the spec before the code and seen failing for the expected reason first. | B8 testing (AgentHub-Dashboard and TrackFlow-Company-Overhaul `docs/testing/GUIDELINES.md`) | Commit order; pull request notes the failing run |
| CQ3 | Expected values in tests come from the spec or a hand calculation, never from running the code. | B8 testing | Review test constants against the spec tables |
| CQ4 | No existing test is weakened, skipped or deleted to get a green run. A test that looks wrong is reported to treemom. | B8 testing | Diff of test files |
| CQ5 | Unit tests use no real clock, network or randomness; any randomness is seeded. | B8 testing | Review; tests pass offline and repeatedly |
| CQ6 | Each change states its risk tier, and test reports give the exact command, the test count and what was not run. | B8 testing | Read the pull request |
| CQ7 | Names are descriptive. Each function has one responsibility. Repeated logic has its own function. | B8 code quality (TrackFlow-Company-Overhaul `docs/milestones/milestone-2/guidelines.md`) | Code review |
| CQ8 | No global mutable state. Values are immutable unless declared `mut`. Simulation functions work only on their inputs. | B8 code quality, Rust translation | Search for `static mut`, thread-locals and interior mutability in the simulation crate |
| CQ9 | Empty, missing and out-of-range cases are handled: no `unwrap` or indexing that can panic on player or network input. | B8 code quality | Review; fuzz or property tests on message decoding |
| CQ10 | Comments explain only complex logic. | B8 code quality | Code review |
| CQ11 | Search, pathing and collision methods are researched and measured before being adopted. | B8 code quality; B5.3 | Spike READMEs |
| CQ12 | Every number the game uses (stats, costs, timers, limits) comes from one data source. | B8 spec discipline (tailwind-dashboard `.agents/rules/core-rules.md`) | Search for duplicated literals |
| CQ13 | Diffs are small and focused; shared code is reused, not copied. | B8 spec discipline | Review |
| CQ14 | Each feature area owns a marked region of the code; shared code is generic; ideas ruled out for good are recorded in `notes.md`. | B8 structure for parallel work (AgentHub-Dashboard `context/setup.md`); B10.7 | `setup.md` lists the regions; `notes.md` lists the ideas ruled out; review |
| CQ15 | Code, tests and git history beat notes; no fact is invented; other ideas are parked under "Later". | B8 agent rules (TrackFlow-Company-Overhaul `AGENTS.md`) | Review of notes against the repository |
| CQ16 | A rule, a screen or a tool asks for the stat of a unit it uses, through the getter of that stat; every stat of a unit at once is read only where all are used. | treemom, project thread, 2026-12-27 ([decision](decisions/2026-12-27-ask-for-the-stat-you-need.md)) | `BattleState::stats_of` is compiled only for the tests of `crates/sim`; a use elsewhere does not build |
| CQ17 | Each piece of data the game works out has one place that makes it; every other place reads it there, and a function takes the piece it uses, not the whole it came from. | treemom, project thread, 2026-12-29 ([decision](decisions/2026-12-29-one-source-everything-else-reads.md)) | Review: a pull request that works a value out names where no other place already does; two copies kept for a reason are compared by a test |

## W. Accessibility

Carried over from the web rule sets named in B8 (the fullest is AgentHub-Dashboard `context/definition-of-done.md` W1 to W9 and its decision note of 2026-11-20), translated to a native game UI as B8 directs.
Web-only rules (ARIA attributes, landmarks, skip links, form errors announced through `aria-live`) are not carried over: there is no browser accessibility tree.
Screen-reader support is recorded as an open question (Q16).

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| W1 | M1: every menu and control can be reached and used by keyboard alone, in the visual order: lobby, hosting and joining, settings, shop, buying and moving packs (moving them by keyboard once the accessibility setting for it, off by default, is on), techs, the escape menu, result screens. | B8; AgentHub-Dashboard W1; decision 2026-12-11-package-26-build-screen.md | Keyboard walkthrough of every screen, no mouse |
| W2 | M1: while the keyboard is in use, the focused control always shows a visible focus indicator with at least 3:1 contrast against its background (A155). | B8; AgentHub-Dashboard W2, W5 | Keyboard walkthrough; contrast check |
| W3 | M1: text meets WCAG AA contrast, 4.5:1 (3:1 for large text), on every screen and for every team colour it sits on. | B8; AgentHub-Dashboard W5 | Automated palette check (W8) plus spot checks |
| W4 | M1: no information is shown by colour alone: teams, health, alerts and selection each also differ by shape, pattern, icon, position or text. | B8; AgentHub-Dashboard W4 | View in greyscale; walkthrough |
| W5 | M1: a reduced-motion setting removes non-essential motion (screen shake, flashes, animated transitions, camera easing). | B8; AgentHub-Dashboard W6 | Toggle it; walkthrough |
| W6 | M1: Escape closes the open menu or dialog and returns focus to where it came from. An open menu blocks game and camera input. | AgentHub-Dashboard W8; legacy lesson 17 | Keyboard walkthrough |
| W7 | M1: every control has a visible text label or a tooltip naming it; the key bindings are listed in the settings menu. | AgentHub-Dashboard W3, translated | Walkthrough |
| W8 | M1: an automated check runs with the tests: every colour pair the UI uses passes W3 and W2, and every screen's controls are reachable in its focus order. | B8 ("an automated check"); AgentHub-Dashboard W9, translated | `cargo test` |
| W9 | M1: a manual walkthrough of every screen against W1 to W7 is recorded in the final review. | B8 ("a manual walkthrough of every screen") | [deliverables/final-review.md](deliverables/final-review.md) |
| W10 | M1: the interface scale is adjustable, and the layout holds at every supported scale and display mode. | derived from B7.4; legacy L26 | Walk the settings at minimum and maximum scale |

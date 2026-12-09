# Definition of done

Every expectation in [the brief](brief.md) as a numbered, checkable item. A piece of work is done when every item it touches passes its check. Requirements change here first, then in `SPECS.md`, then in checklists (see "Which source wins" in [setup.md](setup.md)).

**Source column:** a brief section (`B4.1`), `derived` (follows from a brief rule without being stated), `legacy <ID>` (a row of [legacy.md](legacy.md) decided as keep or change), or `decision <file>`.

**Prefixes.** `P` process, `S` spec content, `TC` technical constraints, `HR` hard rules, `UN` units and combat, `CA` camera, `NE` hosting, joining and state sync, `ST` settings and display, `LG` logging, `DV` dev tools and test environment, `VZ` visual proposals, `CQ` code quality and testing, `W` accessibility. `SPECS.md` keeps `A` for its decisions and assumptions and `AC` for acceptance criteria; `B`, `L` and `Q` belong to the brief, the legacy audit and the open questions. None of those is used here. The brief itself mentions other projects' IDs (W1-W9, A1-A5, V10); they are not this file's.

**M1** marks items the first milestone must pass. Items without it apply to planning, or wait.

Legacy rows that treemom decides as keep or change at Gate 2 are added to the feature groups below at that point (B10.5). Until then the feature groups hold only what the brief itself states.

## P. Process

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| P1 | Nothing is committed to `main` directly. Every change arrives by a pull request that treemom merges; no pull request is merged by its author. | B10.1 rule 2 | `git log --first-parent main`: every commit after the baseline is a merge or squash of a pull request; `check.py` check 7 |
| P2 | No file matching `src/**`, `**/*.rs`, `Cargo.toml`, `Cargo.lock`, `build.rs` is created, changed or deleted, outside `spikes/`, until `SPECS.md` has been committed alone and is on `main`. | B10.1 rule 3 | `python3 context/check.py` check 1 |
| P3 | `SPECS.md` is committed alone, in its own pull request holding only that commit. | B10.6 | `git show --stat` of the commit lists one file |
| P4 | Each branch has a work file from its first commit; each merged pull request closes it with a log entry. No work file is on `main`. | B10.4 | `check.py` check 6; `ls context/log` |
| P5 | Every unclear point is recorded as an open question with a proposed default; none is guessed silently. | B10.1 rule 6 | [open-questions.md](open-questions.md); `check.py` check 5 |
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
| S10 | Section 2 gives exact toolchain and crate versions, target platforms and banned tools, each citing its design decision. | B10.6 | Read section 2 |

## TC. Technical constraints

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| TC1 | The game is written in Rust. | B5.1 | `Cargo.toml`; no other language in the shipped game |
| TC2 | Every system named in B5.2 has a design note with two or three options and a recommendation, or an index row saying why the brief already fixes it. The old stack appears as one option. | B5.2, B3.1 | `context/design/README.md` |
| TC3 | Choices that depend on speed or determinism (pathfinding and collision for 1000s of units, fixed-point or float maths, netcode under latency) are backed by a spike. | B5.3 | `spikes/*/README.md`, quoted in the notes |
| TC4 | M1: a match supports 2 players. The architecture and netcode reach 8 players without a rewrite: no type, message or layout assumes exactly 2. | B5.4 | Spec sections 5 and 7 say how; code review for two-player assumptions; a simulation test with 8 players' armies |
| TC5 | M1: visuals are simple; no feature depends on advanced rendering. | B5.5 | Play it; the renderer design note |
| TC6 | M1: the game builds and runs as a desktop application on Windows and on Linux. | B5.6 | Build and launch on each; final review |
| TC7 | M1: the game meets its performance budgets on the reference "average hardware" defined in the spec. | B5.7, B4.2 | Benchmarks named in spec section 9, run on the reference machine or a stated equivalent |
| TC8 | M1: the simulation is a separate module from rendering, input, networking and I/O, and runs headless. | B8, B10.6 | A headless test or binary runs a full battle; dependency direction in spec section 5 |

## HR. Hard rules

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| HR1 | M1: for the same match inputs, every client reaches the same winner of every round and of the match. | B4.1 | Two-client test with recorded inputs; determinism harness across runs and across Windows and Linux |
| HR2 | M1: clients agree "for the same reasons": the final simulation state behind the result is identical, not only the winner. | B4.1 | State hashes at the end of every round match on all clients |
| HR3 | M1: agreement is confirmable: each client can show, and the logs record, that all clients held the same result, and a mismatch is surfaced, never silently resolved in one client's favour. | B4.1 | Result screen and log show the confirmation; an injected mismatch is reported on every client |
| HR4 | M1: pathfinding and all physics (movement, collision, targeting queries, projectiles) are designed and measured for 1000s of simultaneous entities; no per-tick step grows with the square of the entity count. | B4.2 | Spike and benchmark results; review of the per-tick algorithms |
| HR5 | No personal information of the developer, playtesters or users is in the repository or its history: no real names (the reviewer is referred to only as treemom, the handle she chose), no email addresses, account names, machine names, IP addresses or home paths. | B4.3; decision 2026-12-09-reviewer-name.md | Search the diff before each push; final review search |
| HR6 | Feedback and information gained from playtesters or users is anonymized before it is written anywhere in the repository. | B4.3 | Read any feedback note |
| HR7 | M1: the game writes no personal information into logs or network messages beyond the display name a player typed, and that name is not written to log files. | derived from B4.3 | Read a log from a two-client match |
| HR8 | No Mechabellum file, asset or extracted data is committed; reference notes are in our own words and cite the file they came from. | B2.3 | Review `context/` reference notes; search for binary or data files |

## UN. Units and combat

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| UN1 | M1: all 13 unit kinds enabled at the baseline exist: Striker, Sentinel, Ranger, Scout, Bruiser, Artillery, Chaff, Sniper, Skirmisher, Dragoon, Berserker, Shield, Interceptor. | B3.2, B7.1 | Data table in the spec; each can be bought and fielded |
| UN2 | M1: each of the 13 kinds functions in battle: it moves, picks targets, attacks and can be destroyed, and its defining behaviour (as specified) works. | B7.1 | One test per kind written from the spec; play a battle with every kind |
| UN3 | M1: every other section of the original game that treemom decides joins the first milestone is present and works as specified. | B7.6 | The decision note lists them; each has acceptance criteria |

## CA. Camera

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| CA1 | M1: the camera pans by mouse and by keyboard, smoothly, at any zoom level and rotation. | B7.2 | Manual walkthrough; camera maths unit tests |
| CA2 | M1: the camera zooms smoothly between its limits, and the point under the cursor stays under the cursor while zooming (or as the camera design note decides). | B7.2 | Manual walkthrough; unit test of the zoom maths |
| CA3 | M1: camera motion is independent of the simulation rate and holds the frame budget with the full M1 entity count on screen. | B7.2, B4.2 | Frame-time capture during the benchmark battle |
| CA4 | M1: camera controls never affect simulation state. | derived from B4.1 | Determinism test with and without camera input |

## NE. Hosting, joining and state sync

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| NE1 | M1: one player can host a match and a second can join it over the internet, from the main menu, in the few steps the spec lists, without editing files or configuring a router. | B7.3 | Two machines on different networks; count the steps |
| NE2 | M1: hosting and joining failures (wrong code, host gone, timeout, version mismatch) show a clear message and return to a usable screen. | B7.3 | Trigger each case |
| NE3 | M1: both clients stay in sync through a full match under the latency and loss the spec names; state sync needs no action from the player. | B7, B1 | Scripted two-client match under simulated latency and loss; hash log |
| NE4 | M1: a disconnect has a defined, logged outcome on the remaining client. | derived from B7.3, B7.5 | Kill one client mid-battle and mid-build |
| NE5 | M1: network messages carry a protocol version; clients with different versions refuse to pair with a clear message. | derived from B7.3 | Test with a bumped version |

## ST. Settings and display

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| ST1 | M1: the settings menu is reachable from the main menu and from inside a match, and shows the same client settings in both places. | B7.4 | Open it from both |
| ST2 | M1: display modes: at least windowed, borderless fullscreen and exclusive fullscreen (or the set treemom decides), switchable without restarting. | B7.4 | Switch through each on Windows and Linux |
| ST3 | M1: settings are grouped (for example display, controls, interface, accessibility, audio if any), each with a visible current value and a way back to defaults. | B7.4 | Walk the menu |
| ST4 | M1: settings persist between runs. | derived from B7.4 | Change, quit, relaunch |
| ST5 | M1: changing a client setting never changes simulation state or the match outcome. | derived from B4.1 | Determinism test with different settings on each client |

## LG. Logging

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| LG1 | M1: battles, matches and connections each write structured log events, in the format the spec defines, in release builds as well as debug builds. | B7.5 | Read the logs of a release-build match |
| LG2 | M1: every event carries the identifiers needed to trace it: match, round, simulation tick and player ID where they apply. One match can be followed end to end across both clients' logs. | B7.5 | Join two clients' logs by match ID and tick |
| LG3 | M1: a state mismatch produces enough logged detail to find the first differing tick and entity. | B7.5, B4.1 | Inject a mismatch in the harness; read the report |
| LG4 | M1: log level and location are configurable; two clients on one machine write separate files. | derived from B7.5, legacy lesson 21 | Run two clients |

## DV. Dev tools and test environment

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| DV1 | M1: a headless determinism harness runs a battle from recorded inputs and compares state hashes across runs. | B1, B10.6 | `cargo test`; harness command in the spec |
| DV2 | M1: a two-client test runs without a real network, with simulated latency, loss and reordering. | B1, B8 testing | `cargo test` |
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
| VZ4 | Where the build diverges from a mockup, the divergence is recorded and either adopted through a spec change or rejected in writing. | B10.7 | Notes in the build pull request |

## CQ. Code quality and testing

Reused from past builds (B8), translated to Rust. They apply to every new or rewritten file; the old code is exempt until it is replaced (B9).

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| CQ1 | `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` passes on every new or rewritten file before a task is called done. | B9; B3.4 | Run it; the pull request quotes the result |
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
| CQ14 | Each feature area owns a marked region of the code; shared code is generic; ideas ruled out for good are recorded in `setup.md`. | B8 structure for parallel work (AgentHub-Dashboard `context/setup.md`); B10.7 | `setup.md` lists the regions; review |
| CQ15 | Code, tests and git history beat notes; no fact is invented; other ideas are parked under "Later". | B8 agent rules (TrackFlow-Company-Overhaul `AGENTS.md`) | Review of notes against the repository |

## W. Accessibility

Carried over from the web rule sets named in B8 (the fullest is AgentHub-Dashboard `context/definition-of-done.md` W1 to W9 and its decision note of 2026-11-20), translated to a native game UI as B8 directs. Web-only rules (ARIA attributes, landmarks, skip links, form errors announced through `aria-live`) are not carried over: there is no browser accessibility tree. Screen-reader support is recorded as an open question (Q16).

| ID | Requirement | Source | How a reviewer checks it |
| --- | --- | --- | --- |
| W1 | M1: every menu and control can be reached and used by keyboard alone, in the visual order: lobby, hosting and joining, settings, shop, placing and moving packs, techs, the escape menu, result screens. | B8; AgentHub-Dashboard W1 | Keyboard walkthrough of every screen, no mouse |
| W2 | M1: the focused control always shows a visible focus indicator with at least 3:1 contrast against its background. | B8; AgentHub-Dashboard W2, W5 | Keyboard walkthrough; contrast check |
| W3 | M1: text meets WCAG AA contrast, 4.5:1 (3:1 for large text), on every screen and for every team colour it sits on. | B8; AgentHub-Dashboard W5 | Automated palette check (W8) plus spot checks |
| W4 | M1: no information is shown by colour alone: teams, health, alerts and selection each also differ by shape, pattern, icon, position or text. | B8; AgentHub-Dashboard W4 | View in greyscale; walkthrough |
| W5 | M1: a reduced-motion setting removes non-essential motion (screen shake, flashes, animated transitions, camera easing). | B8; AgentHub-Dashboard W6 | Toggle it; walkthrough |
| W6 | M1: Escape closes the open menu or dialog and returns focus to where it came from. An open menu blocks game and camera input. | AgentHub-Dashboard W8; legacy lesson 17 | Keyboard walkthrough |
| W7 | M1: every control has a visible text label or a tooltip naming it; the key bindings are listed in the settings menu. | AgentHub-Dashboard W3, translated | Walkthrough |
| W8 | M1: an automated check runs in `cargo test`: every colour pair the UI uses passes W3 and W2, and every screen's controls are reachable in its focus order. | B8 ("an automated check"); AgentHub-Dashboard W9, translated | `cargo test` |
| W9 | M1: a manual walkthrough of every screen against W1 to W7 is recorded in the final review. | B8 ("a manual walkthrough of every screen") | [deliverables/final-review.md](deliverables/final-review.md) |
| W10 | M1: the interface scale is adjustable, and the layout holds at every supported scale and display mode. | derived from B7.4; legacy L26 as proposed | Walk the settings at minimum and maximum scale |

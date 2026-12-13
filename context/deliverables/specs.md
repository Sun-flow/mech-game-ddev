# Deliverable 1: SPECS.md

The checklist for brief B6.1.
Tick a box in the commit that finishes it.
IDs refer to [the definition of done](../definition-of-done.md).

## Before writing (design gate)

- [x] Every system in B5.2 has a design note or a "fixed by the brief" row in the design index (TC2), with dated evidence (P9) and spikes where a number decides (TC3, P10, CQ11)
- [x] A wireframe exists for each core screen (VZ1)
- [x] Every open question is answered or its default accepted by treemom (P5): Q1 to Q53 were answered before the spec merged; later questions are in `open-questions.md`
- [x] Every row of the design index and of `legacy.md` has treemom's decision, recorded in `decisions/` (P6); every keep or change row is a definition-of-done item
- [x] Any departure from the brief is approved and listed at the top of `brief.md` (P7)
- [x] The Gate 2 pull request is merged

## Required outline (S1)

1. Product description: what the game is, who plays it, and what this deliverable is for.
2. Tech stack and constraints, exact: toolchain and crate versions, target platforms, banned tools, each choice citing its design decision (S10).
3. Decisions and assumptions: every answered question, legacy decision, design choice and accepted default, numbered A1, A2 ... with its source (S2, S9).
4. Core loop and match flow: every phase as a state machine, with entry and exit conditions, timers, and what each player can do in it.
5. Architecture: the modules, what each owns and may depend on, and the data flow of one frame.
   The simulation is separate from rendering, input, networking and I/O.
6. Simulation and determinism: tick rate, number representation, ordering rules, randomness, entity IDs, what is hashed, how clients confirm the same outcome, and what happens on a mismatch.
7. Networking: topology, every message with its fields, hosting and joining, state sync, latency handling, disconnects, and how the design reaches 8 players.
8. Entities and combat, with numbered specs: units, stats, targeting, movement, pathfinding, collision, projectiles, techs and economy.
9. Performance budgets: entity counts, tick and frame time, memory and bandwidth on the target hardware, and how each is measured.
10. Screens and interface, one section per screen from the wireframes: contents, states and navigation; camera and input controls; settings and display modes.
11. Accessibility rules, from the W group.
12. Data: the complete unit, tech and economy tables written out, plus derived values, satisfying every rule in `domain.md`.
13. Dev tools, logging and test environment: log events and their format, how a battle or match is traced end to end, the determinism harness, and debug tools.
14. Acceptance criteria: a numbered list of verifiable conditions, at least one per interactive behaviour, per hard rule and per performance budget (S3).
15. Milestones and out of scope (S4, S5), with the build plan: packages, dependencies, what runs in parallel, effort tiers (S12).

## After writing

- [x] Every definition-of-done item maps to a section (S6)
- [x] Section 15 has the build plan (S12)
- [x] Every spec and criterion is marked first milestone or later (S4); the out-of-scope list has every legacy row decided as drop (S5)
- [x] Data cross-checked against `domain.md`, every derived number recomputed by hand (S7)
- [x] Cold-read test: a fresh agent given only `SPECS.md` lists no questions (S8); result recorded in the log entry
- [x] `SPECS.md` committed alone, in its own pull request holding only that commit (P3); treemom asked not to squash it with anything else
- [x] Gate 3: treemom merges it; `python3 context/check.py` passes on a fresh fetch

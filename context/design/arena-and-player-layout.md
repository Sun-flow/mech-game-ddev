---
title: Design note: arena and player layout for up to 8 players
topic: design
sources:
  - Brief B5.4, B4.2; definition of done TC4, HR4; open question Q9; legacy.md rows L11, L33 and Lessons 1 to 3, 16
  - spikes/pathfinding, 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: arena and player layout for up to 8 players

## Summary

The first milestone is a duel, but nothing may assume exactly two players. This note is about what "up to 8" looks like on the battlefield, because that shapes the arena data, the result rules and the cost of pathfinding. The recommendation is to make the layout data: a table that, for each mode, gives the arena size, each player slot's deploy zone and starting camera angle, and which team each slot is on. The first milestone ships one row of that table (the duel on today's arena). For the first larger mode I propose two sides with up to four players each, which keeps pathfinding at two fields; a free-for-all remains possible because every system works on team IDs.

## What it must do

- Support 2 players now and reach 8 without a rewrite: no type, message or layout assumes exactly two (TC4). Replaces the single arena split down the middle with "host left, guest right" (L11).
- Keep per-tick cost within budget as teams and arena grow (HR4).
- Keep "which player am I" out of game logic (Lessons 1 to 3): a slot's side is data, and only the camera's starting angle depends on it (Lesson 16).

## Constraints

- Pathfinding cost grows with the number of teams and the number of grid cells ([pathfinding.md](pathfinding.md)).
- Fixed-point coordinates cover about plus or minus 32,767 units ([number-representation.md](number-representation.md)); every arena considered is far inside that.
- Which larger modes ship is treemom's choice at a later milestone (Q9); this note must not close any of them off.

## Options

### A. Layout as data, with "two sides" as the first larger mode (recommended)

- **How it works.** A mode is a row of data: arena width and height, a list of slots (deploy-zone rectangle, team ID, starting camera angle), and the obstacle layouts allowed. The duel row is today's 1,680 by 960 arena with two half-arena zones. A "two sides" mode widens the arena and splits each side's zone into lanes, one per player, for 2v2 up to 4v4. Round results and life points are worked out per team.
- **Costs.** In the first milestone, only the discipline of reading the layout from data. Two teams means two distance fields however many players there are: 0.33 ms per tick at 5,000 units in the old arena, 1.28 ms in an arena four times the area.
- **Risks.** Team modes need rules the old game does not have (shared or separate life points, who places where); those are specified when the mode is scheduled.
- **Rules out.** Nothing: a free-for-all row can be added later.

### B. Free-for-all on one arena

- **How it works.** Up to eight teams of one, with deploy zones around the edge of a larger arena and everyone fighting everyone.
- **Costs.** One distance field per team: 5.1 ms per tick for eight teams in the larger arena as measured, inside a 33 ms tick but the largest single cost in the simulation.
- **Risks.** Readability on screen and fairness of positions (a player between two neighbours is attacked from both sides) are design problems of their own.
- **Rules out.** Nothing technically.

### C. A lobby of up to eight, fought as separate duels

- **How it works.** Eight players share a match, but each round pairs them off into separate two-player battles, a format I know from other auto-battlers (general knowledge, not researched for this note); life points decide who is eliminated.
- **Costs.** Each battle is exactly the first-milestone duel, so the simulation needs nothing new. The match flow, pairing rules and confirmation (who checks which battle) are new.
- **Risks.** Every client must either simulate every pairing to confirm it or trust the two players involved, which touches hard rule B4.1.
- **Rules out.** Nothing technically.

## Evidence

Spike [pathfinding](../../spikes/pathfinding/README.md), 2026-12-09, 5,000 units, refresh every 10 ticks at 60 ticks per second:

| Arena | Cells | One flood, ms | Per tick, 2 teams, ms | Per tick, 8 teams, ms |
| --- | --- | --- | --- | --- |
| 1,680 by 960 (today's) | 16,128 | 1.65 | 0.33 | 1.32 |
| 3,360 by 1,920 (four times the area) | 64,512 | 6.38 | 1.28 | 5.10 |

- The larger arena size is the spike's guess at an eight-player arena, not a design.
- The old code already looks players up by ID and never by position (L33), which is what lets the same code serve any number of slots.
- The netcode's traffic at eight players is 168 bytes per second per client ([netcode-latency spike](../../spikes/netcode-latency/README.md)), so player count does not strain the network.
- How Mechabellum lays out its larger modes was not researched for this note; nothing here is taken from it.
- Not measured: separation and targeting in an eight-team battle (the neighbour-queries spike used two armies).

## Recommendation

Option A: layout as data now, the duel as the only row in the first milestone, and "two sides" proposed as the first larger mode when treemom opens that milestone. The trade-off treemom is choosing between is settling only the data shape now and the modes later (A) against committing the design to free-for-all or paired duels today (B, C).

## Decision

treemom, 2026-12-09: option A, layout as data; the duel is the only layout in the first milestone, and two teams facing each other is the first larger mode proposed for later.

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q9 (free-for-all, teams or both).
- Q5 (unit counts for the eight-player design target).

## Related

- [pathfinding.md](pathfinding.md), [simulation-structure.md](simulation-structure.md), [netcode-model.md](netcode-model.md), [camera.md](camera.md)

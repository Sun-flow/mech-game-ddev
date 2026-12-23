---
title: treemom's answers to the Summoner's open points (packages 76 and 77)
topic: decision
sources:
  - treemom, the page "Summoner: ten open points", 2026-12-23 08:08 to 08:14 UTC
  - treemom, project thread, 2026-12-23 08:22 and 08:24 UTC
updated: 2026-12-23
status: stable
---

# The Summoner's open points

## Summary

Of ten points, all built with a default, treemom approved seven, changed two and asked about one.

## Details

Approved as built: P76.2, P76.4, P76.9, P77.3, P77.4, P77.5 and P77.6.

Changed:

- P76.7, whether Soul Link adds HP to a raised Berserker while it revives: "Yes, straight away", where the default was "not until it is up".
- P76.5, what happens when a Summoner has called 65,535 Thralls: "surely we have a method for solving number overflow easily and simply".

Asked, on P77.2, the order of a dying unit's effects: "why does order matter? every effect should begin the tick after death, regardless, so it shouldnt matter right? effects trigger in the first tick and resolve in the second tick, right?"
The place of Toxic Swarm, which the question was about, changes nothing: its pool is first seen in the tick after the death.
But explosions, heals, new Chaff and copies act in the tick of the death itself (R8.10).
So P77.2 is closed as built, and whether those effects should wait for the next tick too became P77.8.
Once the steps of a tick were laid out, treemom answered: "it seems to me like things should be occuring on the same tick, then, in the case of death effects at least."
That is how it is built.

Closed with nothing to choose: P76.1 and P76.8 (package 77's techs took the kept numbers), P76.6 (package 78 built the screens) and P76.3 (package 79 writes the AI's rows; its default holds until then).

## Decision

- A240: a reviving copy's HP is at every moment that of Undying's rise (R21.6) at its maximum HP of that moment, so it changes in the tick the count of spawns does.
  It gets up with the same HP as before this change.
- A241: `summoned` only picks one of the 20 places round the Summoner, so it counts from 0 to 19 and starts over, and cannot overflow.

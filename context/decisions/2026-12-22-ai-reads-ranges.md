---
title: treemom asks the AI to consider each kind's true range (A215)
topic: decision
sources:
  - treemom's message in the project thread, 2026-12-22 07:52 UTC
updated: 2026-12-22
status: stable
---

# The AI reads each kind's range

## Summary

After the ranges of A214, the AI's placement still read a fixed table: a row depth per role and a list of long-range kinds that held the Echo.
treemom asked for the AI to read the real ranges.
Recorded as A215: a ranged kind's row depth follows its range, and long-range means a range of 250 or more.
How the range becomes a depth is our reading, in Q455.

## Details

Her words, after she was told that the Echo at 200 was under the Seeder's 220 while the AI still counted it as long-range: "update the AI to consider the true range of the units (echo, seeder, dragoon, etc)".

What the AI read before (R19.10, section 12.15 of `SPECS.md`): Medium and Hard placed every kind of the role Line (Striker, Ranger, Skirmisher, Interceptor, Echo, Seeder) at depth 260 and the Artillery and the Sniper at 400, and the Dragoon and the Scout at the Front row's 110; a list named the Ranger, the Artillery, the Sniper, the Interceptor and the Echo as long-range for R19.15.

## Decision

- **A215.** Medium and Hard place a kind that is not melee at a depth that follows its range of section 12.1, and the long-range kinds of R19.15 are worked out from the same range.
- Our reading of it, which holds until she answers Q455: the depth is the range plus 10, so a kind stands as far behind the Front row's 110 as its range passes 100; long-range is a range of 250 or more, which takes the Echo off the list and changes nothing else.
  Melee kinds keep their roles' depths, and the roles, the fast kinds, the counter table and Easy are unchanged.

## Open questions

Q455.

## Related

- [The ranges of A214](2026-12-22-ranges-dragoon-echo-artillery.md).
- [The AI's levels, stage 1](2026-12-21-ai-builder-stage-1.md).

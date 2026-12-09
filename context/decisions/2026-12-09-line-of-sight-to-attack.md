---
title: treemom's correction: an attack needs range and line of sight
topic: decision
sources:
  - treemom, message in the work thread while reviewing the spec's pull request, 2026-12-09 17:13 UTC
  - baseline code, `src/combat.rs` (an attack checks range only; a wall stops the projectile)
updated: 2026-12-09
status: stable
---

# treemom's correction: an attack needs range and line of sight

## Summary

The spec draft listed, among the readings for treemom to confirm, that an attack needs range but not line of sight, as at the baseline, where a unit in range fires at a target behind a wall and the wall stops the shot. Reviewing the spec's pull request on 2026-12-09 she corrected it: "an attack needs both range AND line of sight." This is Q43. A unit that is in range of a target it cannot see does not attack; it moves until it can.

## Details

Her message, in full: "an attack needs both range AND line of sight."

How the spec applies it, as the spec author's reading of that sentence:

- It holds for every attack on a unit, with a shot or in melee.
- Line of sight is the test the spec already has: the straight line between the two units' centres does not touch a wall, the wall being grown by the same small margin used for projectiles.
- A unit without line of sight to its target keeps its attack ready and follows its team's path field round the wall, which the movement rule already said.
- A wall still stops a shot whose target moved behind it after the shot was fired.
- Shooting down a rocket is not an attack on a unit and still needs range only. This stays listed in the spec's readings for her to confirm.

### What this changes

- **Open questions:** Q43 is in Answered; nothing is open.
- **Definition of done, changed first:** UN11 now says that a unit attacks only a target that is in range and in its line of sight.
- **Checklists:** the "before writing" box in `deliverables/specs.md` now says Q1 to Q43. No new item.
- **The spec:** the attack rule gains the line-of-sight condition, the decision list gains an entry for it, the reading is removed from the list of readings, and the wall acceptance criterion names it.

## Open questions

none

## Related

- [open-questions.md](../open-questions.md), Q43
- [definition-of-done.md](../definition-of-done.md), UN11

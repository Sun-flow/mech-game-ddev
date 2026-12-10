---
title: treemom's answers before the spec merges: nine readings and two build choices
topic: decision
sources:
  - treemom, answers on the decision page "Before the spec merges", 2026-12-09 23:52 to 2026-12-10 00:15 UTC
  - treemom, message in the work thread, 2026-12-10 00:15 UTC ("alright, should be answered")
  - treemom, message in the work thread, 2026-12-10 00:26 UTC, on Q50
updated: 2026-12-10
status: stable
---

# treemom's answers before the spec merges: nine readings and two build choices

## Summary

The spec draft listed nine readings of decided rules for treemom to confirm, and two choices about the start of the build were open. She answered all eleven on a decision page. Five readings stand as the spec had them. Four change: a shot with splash bursts where its flight ends; an Interceptor needs line of sight to shoot down a rocket; no unit is ever inside the blocked cells around a wall; Scavenge needs only the kill. The mockups are made alongside the first build packages, and a package that fails twice comes to her.

## Details

Each row offered the reading in the spec draft as the proposal, one or two alternatives, and room for her own answer. Her choices, with the option names as shown on the page:

| Question | Row | Her choice | Against the proposal |
| --- | --- | --- | --- |
| Q45 | Two units kill each other in the same tick | "Both blows land" | as proposed |
| Q46 | A shot that hits nothing | "Shells and rockets explode where they end" | differs |
| Q47 | Attack timing keeps fractions of a tick | "Carry the fraction" | as proposed |
| Q48 | A unit with no enemy in its search range | "Towards the nearest enemy by walking distance" | as proposed |
| Q49 | Shooting down a rocket | "Range and line of sight" | differs |
| Q50 | A unit pushed into the blocked edge of a wall | "It can never be pushed in" | differs |
| Q51 | Scavenge when the killing Chaff also dies | "The kill is enough" | differs |
| Q52 | Where the camera starts | "Your own half, and Home shows the whole field" | as proposed |
| Q53 | When battle speed can be changed | "During a battle only" | as proposed |
| (build) | When to make the screen mockups | "Alongside the first packages" | as proposed |
| (build) | A package whose agent fails its own tests | "Ask me every time" | differs |

Her notes:

- On Q47: "how important is it that we are only ticking at a rate of 30/s, instead of 60/s?" A question, answered in the work thread; the tick rate stays as decided unless she says otherwise.
- On Q49: "later on, we should add artillery to fly over cover (ie, need range but not LOS)". Added to the Later lists of `todo.md` and the spec.

How the spec applies the four changes, as the spec author's reading:

- **Q46.** The burst happens at the point where the shot's travel runs out, which is a tenth further than the point it was aimed at. Every enemy within the splash radius of that point takes the shot's damage, with armour and Slow Shells as for a hit, and no Evasion roll. A shot stopped by a wall or absorbed by a barrier does not burst. In the first milestone's data the only shot with a splash radius is the Artillery's shell.
- **Q49.** The line-of-sight test is the one used for attacks: the segment from the Interceptor's centre to the rocket's position must not touch a wall.
- **Q50.** The first reading covered pushes only and let a unit step into the blocked cells by itself. Told so, treemom wrote: "there should be no reason that a unit can enter a wall, whether it's by push or by choice. is there a reason we would want that?" There is none; the draft allowed it only because that rule was shorter. So no unit is ever inside the blocked cells, the strip 10 to 20 wide around a wall that pathfinding avoids (a unit never could enter the wall itself). What follows from it: a step or a push that would carry a unit in stops at the edge of the blocked cells; a unit whose straight way to its target crosses them walks around; a pack cannot be placed in them, and the Build screen says "Too close to a wall"; a unit that appears during a battle is moved out; and the benchmark scenario is mirrored so that none of its units starts there.
- **Q51.** Chaff fight in melee, so the Chaff that made the kill can only have died in the same tick.

The two build choices:

- **Mockups.** They are made while the first two build packages (the interfaces) are built, and she reviews them before any screen package starts.
- **A failing package.** After two failed attempts at its own tests a package stops and she decides what happens next. The proposed rule, moving it up a tier by itself, was not taken.

### What this changes

- **Open questions:** Q45 to Q53 are in Answered; nothing is open.
- **Definition of done, changed first:** UN11 gains the two wall rulings (line of sight to shoot down a rocket; no unit inside the blocked cells, and no pack placed in them). New UN20 holds the other seven rulings.
- **Checklists:** `deliverables/prototype.md` and `deliverables/final-review.md` name UN20; `deliverables/specs.md` says Q1 to Q53.
- **`todo.md`:** the mockup box says when they are made and reviewed; Later gains artillery that fires over cover.
- **`setup.md`:** the rule for a failing package is her choice.
- **The spec:** the rules for projectiles, interception, movement and kill effects change; the decision list replaces the readings entry with what she confirmed and adds one entry per change.

## Open questions

none

## Related

- [open-questions.md](../open-questions.md), Q45 to Q53
- [definition-of-done.md](../definition-of-done.md), UN11 and UN20
- [setup.md](../setup.md), "Code conventions for parallel work"
- [2026-12-09-line-of-sight-to-attack.md](2026-12-09-line-of-sight-to-attack.md), the ruling Q49 extends

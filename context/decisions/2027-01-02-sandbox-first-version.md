---
title: The sandbox for players, what its first version holds
topic: decision
sources:
  - treemom, project thread, 2027-01-01 09:44 to 2027-01-02 00:14 UTC (brief B0.25)
updated: 2027-01-02
status: stable
---

# The sandbox for players: what its first version holds

## Summary

treemom asked for drawings of a sandbox mode and a researched summary of features, and answered both.
The sandbox is open to everyone from the main menu, both views drawn for its setup are wanted, army value and charts are on every screen, and changing a battle while it runs waits for the second version.
`SPECS.md` section 23 specifies the first version on those answers; everything in it that is not one of them is a proposal with its question in `context/open-questions/`.
Building waits for treemom's review of the section.

## Details

**Who can open it, and when a battle can be changed.** Two choices were put to treemom: whether changing a battle while it runs belongs to the first version or the second, and who can open the sandbox.
The whole answer was:

> second version, main menu.

So changes during a battle are the second version's (A280), and the sandbox opens from the main menu for every player (A277).

**How a board is set up.** The drawings showed a setup like the Build screen and one with two army lists, and asked which to take.
treemom wrote:

> both the build screen method and the army list methods seem cool and useful. how difficult would it be to implement both and allow players to swap between them?

So both are wanted, if they can be built (A278).
treemom was told that it is a moderate addition, as both edit one board, and that the field comes first; that both are built, and in the first version, is a default (P84.2), not their word.

**Charts.** treemom wrote:

> army value and charts should be available throughout, showing things like total team value, split of value by techs / units / cards, damage share until this point in the round / game broken down by various constraints (like unit type), currently alive value per side (broken down by player (color coded) and possibly broken down by unit type)

So a Charts panel is on the setup, the battle and the result (A279).
"Game" has no meaning for a single battle: the damage of a whole match comes with the later version that plays one.

**What did not come from treemom.** The rules for prices in the total value, the limits, saving, tries and the like are readings; P82.1 to P87.1 list the ones that could reasonably go another way.

## Open questions

P82.1 to P82.5, P83.1, P83.2, P84.1, P84.2, P85.1, P86.1 to P86.4 and P87.1, each written into section 23 on its default.

## Related

- [2026-12-27-tests-start-from-a-situation.md](2026-12-27-tests-start-from-a-situation.md): where treemom first put a sandbox for players on the list (Q481).
- [../design/mockups/README.md](../design/mockups/README.md), "The sandbox's screens".

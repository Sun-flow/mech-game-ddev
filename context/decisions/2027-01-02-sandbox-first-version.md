---
title: The sandbox for players, what its first version holds
topic: decision
sources:
  - treemom, project thread, 2027-01-01 09:44 to 2027-01-02 00:14 UTC (brief B0.25)
  - treemom, decision page with the section's 15 open points and the start of building, 2027-01-02 12:51 to 13:28 UTC
updated: 2027-01-02
status: stable
---

# The sandbox for players: what its first version holds

## Summary

treemom asked for drawings of a sandbox mode and a researched summary of features, and answered both.
The sandbox is open to everyone from the main menu, both views drawn for its setup are wanted, army value and charts are on every screen, and changing a battle while it runs waits for the second version.
`SPECS.md` section 23 specifies the first version on those answers; treemom then answered its 15 open points, twelve as proposed and three otherwise, and building starts once the section is merged.

## Details

**Who can open it, and when a battle can be changed.** Two choices were put to treemom: whether changing a battle while it runs belongs to the first version or the second, and who can open the sandbox.
The whole answer was:

> second version, main menu.

So changes during a battle are the second version's (A280), and the sandbox opens from the main menu for every player (A277).

**How a board is set up.** The drawings showed a setup like the Build screen and one with two army lists, and asked which to take.
treemom wrote:

> both the build screen method and the army list methods seem cool and useful. how difficult would it be to implement both and allow players to swap between them?

So both are wanted, if they can be built (A278).
treemom was told that it is a moderate addition, as both edit one board, and that the field comes first; that both are in the first version was then a proposal, which treemom took (P84.2, A285).

**Charts.** treemom wrote:

> army value and charts should be available throughout, showing things like total team value, split of value by techs / units / cards, damage share until this point in the round / game broken down by various constraints (like unit type), currently alive value per side (broken down by player (color coded) and possibly broken down by unit type)

So a Charts panel is on the setup, the battle and the result (A279).
"Game" has no meaning for a single battle: the damage of a whole match comes with the later version that plays one.

**The open points.** treemom answered all of them on a page with options, and chose otherwise than proposed in three:

- **Levels (P82.2):** "1 to 9", "Room for extreme tests", not 1 to 5 (A287).
- **Cards (P82.3):** "All 72", "Every card can be added, and the ones about gold and buying do nothing in the sandbox", not the 34 that act by being held (A282).
  Beacons and Cross-Training are about neither, so they work; that is our reading of the option.
- **Value still alive (P86.2):** "A share of the total value", which "starts at the total value and falls as units die, levels and techs included, but no longer matches the life points lost" (A283).

The other twelve are as proposed (A285), four of them with a note:

- On the same board giving the same battle (P82.4): "seeding should already be handling this, no? so refighting is about whether seed changes or not, as same seed should always play out the same. even interceptor accuracy should be engaging as a seeded experience."
  It is so: all chance in a battle is drawn from its seed (R6.23).
  The section now says "seed" where it said "chance number".
- On replacing the debug tools' sandbox (P85.1): "is there any loss of functionality here? if so, is it worth keeping and giving to the player?"
  Three things would go: typing in a seed, 16x speed and a battle with one army alone.
  We proposed to keep the seed, on the setup screen, and to leave the other two out (P85.2).
  treemom answered in the project thread: "typing in a seed is good. let's also include a button to randomize the seed (using a tiny refresh icon)" (A288), and said nothing of the other two.
- On the damage shares (P86.3): "also include a number of the total damage dealt (for that chart), to give perspective on the percentages" (A284).
- On arranging the packs (P87.1): Mechabellum shows common deployments in the first round; see what can be found on it, and "we can develop a way to utilize our match data in the future to develop recommendations for deployments (or auto deploy rules)".
  What was found is in [reference-mechabellum.md](../reference-mechabellum.md); the idea stands in section 23.9 and under Later in the plan.

Building starts "Once the spec is merged" (A286).

**What did not come from treemom.** The details of these rules are readings; P82.6 and P86.5 list the ones that could reasonably go another way.

## Open questions

P82.6 and P86.5, each written into section 23 on its default.

## Related

- [2026-12-27-tests-start-from-a-situation.md](2026-12-27-tests-start-from-a-situation.md): where treemom first put a sandbox for players on the list (Q481).
- [../design/mockups/README.md](../design/mockups/README.md), "The sandbox's screens".

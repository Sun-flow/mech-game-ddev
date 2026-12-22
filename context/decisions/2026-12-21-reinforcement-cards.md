---
title: treemom's review of the reinforcement cards proposal (A202 to A211)
topic: decision
sources:
  - treemom, project thread, 2026-12-21 04:20 UTC (brief B0.21)
  - treemom's edits and comments on the design proposal "Reinforcement cards: design proposal", 2026-12-21 18:41 to 19:31 UTC
  - treemom, project thread, 2026-12-21 22:14 and 22:29 UTC
updated: 2026-12-22
status: stable
---

# The reinforcement cards

## Summary

treemom asked for a card system in the manner of Mechabellum's reinforcements: each round a player drafts one of four offered cards or skips for 50 gold.
A proposal of ten categories and 96 cards went to her as a document outside the repository.
She edited it, commented on it and approved it on 2026-12-21: "proposal is ready to approve for me. we should start with a spec for this and some package definitions".
`SPECS.md` section 20 is written from it.

## Details

What she approved as proposed:

- An offer of four cards at the start of every build phase from round 2, the same four for every player; one card taken for its cost, or a skip for 50 gold.
- The choice is part of the round plan: it can be changed until lock-in, and opponents see it when plans are revealed.
- Cost steps of free, 50, 100, 200 and 300 gold, opening at rounds 2, 2, 3, 5 and 7.
- A lobby setting that turns cards on or off, on by default.
- The first build holds the categories that reuse today's rules: unit drops, kind upgrades, economy, deployment, army-wide cards, variants, tech and veterancy.

What she changed, in her words:

| Subject | treemom |
| --- | --- |
| The draw | "this can be a setting: default to truly random offers (of valid tiered cards for the round), with other options including rulesets like the one you proposed. consider your proposal card-draft ruleset 1" |
| Kinds nobody owns | "i think certain variant cards could be offered for unowned units, opening up new play strategies (such as massively changing a units play style)" |
| Life points | "drop life points related category" |
| Wild Drop | "random for each player seeded on their id or something, it's cool for variance to happen here" |
| Veteran | "cost of this should scale with number of those units on that board, at a discount from buying them directly." |
| Economy cards | "for cards that generate more money / round, the initial investment should be higher [...] these cards shouldn't pay themselves off for 2-3 full rounds"; "cards could also carry debuffs for the unit type of relevance, such as the edit I made to mass produced where the cost is notably decreased but in exchange the unit is nerfed" |
| Bulk Order | "every third time a player purchases a tier 1 pack, a free copy of the last one arrives" |
| A larger deploy zone | "this does nothing" |
| Placing outside the zone | "similar issue, encroaching another players build zone will be problematic" |
| Beacons | "mobile beacon, draw a line with one angle allowed that governs the movement path of units contained within some area, either as a single-use card or a reusable power each round" |
| The Berserker's variant | "should have armor shred instead, 5 per hit" |
| The Chaff's variant | "leave toxic pool on the ground, poisoning units that walk thru it. pool lasts 10 seconds and affects allies." |
| The Ranger's variant | "should be able to trigger freeze" |
| The Echo's variant | "let this leave a poison pool for 3 seconds" |
| Gambits | "let's wait on these for a moment, economy for life is absurdly strong and dangerous to implement. keep them as proposals for later." |
| Ordnance | "all ordinance should have cooldowns based on value, with a minimum cooldown of 2 turns (never every other turn)" |
| Refunds | "undo/sell/refund should always refund based on the value truly paid for a unit. each pack should track its true cost, and only return that exactly when sold or undone." |

Numbers she set in the proposal's tables: Surplus Stock costs 100; Mass-Produced lowers a pack's cost by 100 with about 30% less damage and HP, by kind; Research Grant lowers a tech's cost by 75; Field Academy costs 200; Standardized Manufacturing costs 400; Recall refunds levels; Extra Deployment is repeatable; Field Repairs heals 2% a second.

## What it changes

- `SPECS.md` gains section 20, with decisions A202 to A210 and build packages 65 to 72.
- The definition of done gains UN31 to UN36, UI27 and UI28.
- Not specified: the gambits and the ordnance, which wait, and rulesets for the draw other than the random one.

## Answers of 2026-12-22 (A210)

treemom answered the page of Q439 to Q451 on 2026-12-22, and section 20 follows her answers.
As proposed: Q440, Q442, Q444, Q447, Q451.
Where she changed or added:

| # | treemom |
| --- | --- |
| Q439 | "if a card can only be taken once, and it is taken by one of the players but not the other, it should be unable to come up again regardless. in order for a card to show, all players need to meet the requirements for its choosing." |
| Q441 | "easy should randomly select, with a 30% chance to skip. decision methods for medium and hard can be proposed, and it's okay if those two difficulties are similar for now." |
| Q443 | As proposed, and: "selling a unit you bought before you took the mass produced card should refund the full gold you paid, not the current value of the unit. if a unit was gifted (freely given by the game, or given via a card [regardless of card cost]), it should come in believing it was purchased appropriately and be sellable for its normal cost." |
| Q445 | As proposed, with "radius 10". |
| Q446 | As proposed, with "route ends when units reach its end". |
| Q448 | Three quarters of a pack's cost for each pack. |
| Q450 | "as a rule of thumb, break even should occur after around 2.5 rounds, with gains occurring after that"; a low yield may break even during the second round, a high one in the third. |

Our readings of these, for her to confirm in the pull request: Medium and Hard take the costliest card they can use.
On 2026-12-22 she confirmed that a gifted pack can be sold, in the round it arrives too: "it is fine to sell the units that have been gifted".

## Taking back and selling (A211)

On 2026-12-22 treemom split what the game called selling:

> I wanted to rethink how sell worked, such that it was not just a mis-named targetted "undo this specific action this turn" button, and then it would be easier to limit the amount of units that can be sold per round. For now, I think a good answer would be making the "sell" a battlefield power that could be used 1-2 times per turn, allowing you to sell units placed in past rounds. When a unit dropped this turn needs to be undone, we should have a different UI method for players achieving that than triggering a "sell".

> sell can sell units placed this round, too, but it would consume the turn's sell (intended to allow players to sell drops, they just have to spend their sell on the drop). Recall can change into a card called "recycler", which allows a player 2 extra sells a turn. this should probably be in the 100-200 tier.

So: "Refund" (her choice of name; "Take back" was "clunky wording") undoes one purchase of this build phase, without a limit; "Sell" is a power with a set number of uses a round, on any pack of the player's; Recycler replaces Recall.
This renames the selling of section 18 (a tech, a level) and of R8.25 to refunding; package 69 builds the rule and package 71 the screens.

## Open questions

Q452, in [open-questions/reinforcement-cards.md](../open-questions/reinforcement-cards.md): whether a round has 1 or 2 sells and what Recycler costs.
Q449 she answered on 2026-12-22: "Standardized can go on round 5."
The name "Refund" is her choice of the same day.

## Related

- `SPECS.md` section 20
- [brief.md](../brief.md), B0.21

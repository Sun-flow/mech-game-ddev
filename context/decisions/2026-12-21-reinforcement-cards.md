---
title: treemom's review of the reinforcement cards proposal (A202 to A209)
topic: decision
sources:
  - treemom, project thread, 2026-12-21 04:20 UTC (brief B0.21)
  - treemom's edits and comments on the design proposal "Reinforcement cards: design proposal", 2026-12-21 18:41 to 19:31 UTC
  - treemom, project thread, 2026-12-21 22:14 and 22:29 UTC
updated: 2026-12-21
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

- `SPECS.md` gains section 20, with decisions A202 to A209 and build packages 65 to 72.
- The definition of done gains UN31 to UN36, UI27 and UI28.
- Not specified: the gambits and the ordnance, which wait, and rulesets for the draw other than the random one.

## Open questions

Q439 to Q451, in [open-questions/reinforcement-cards.md](../open-questions/reinforcement-cards.md): the points the proposal left open, each with the default section 20 holds.

## Related

- `SPECS.md` section 20
- [brief.md](../brief.md), B0.21

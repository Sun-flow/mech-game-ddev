---
title: treemom's answers on balance pass 1 (unit and tech numbers)
topic: decision
sources:
  - treemom, context message B0.9, project thread, 2026-12-12: the request for a balance pass
  - treemom, answers on an approval page, 2026-12-12 12:18 to 13:15 UTC: Q260 to Q274, with notes on Q260, Q266, Q267, Q269, Q270 and Q274
  - treemom, decision card, 2026-12-12 13:18 UTC: on the Scout row, "strikers" meant Scouts
updated: 2026-12-12
status: stable
---

# treemom's answers on balance pass 1 (unit and tech numbers)

## Summary

treemom asked for a balance pass measured by simulation (B0.9). About 6,000 headless battles of `mech-harness balance` (SPECS.md 13.5) gave fifteen questions; she took nine proposals as made, kept the Shield, Artillery and tech prices, and wrote her own answer for the Scout. Recorded as A131: six kinds and one tech change numbers, all in the simulation, so the golden digests change and the change ships only in a new game version.

## Details

| Q | Choice | treemom's words |
| --- | --- | --- |
| Q260 | Her own answer: Scouts keep six to a pack and lose damage until Chaff beat them | "could we reduce the damage of the strikers somewhat? also, making them lose to chaff seems good. we could also rearrange their identity a little bit." On the card: "Yes, Scouts". |
| Q261 | Striker 1.25 attacks/s | - |
| Q262 | Ranger 200 damage, 850 HP | - |
| Q263 | Dragoon 1,000 HP | - |
| Q264 | Skirmisher 90 HP, 30 damage | - |
| Q265 | Sniper 650 HP, 0.3 attacks/s | - |
| Q266 | Her own answer: no change | "shield is a unit that should be useful only in context of other units, so it's good that it loses it's 1v1s hard. This is intended and okay." |
| Q267 | Keep splash 45 | "artillery should lose to getting rushed, that's an intended impact. they are strong with frontline, and that makes sense. a late game carry dps" |
| Q268 | Death Throes 250 within 60 | - |
| Q269 | Keep 200 + 200; measure again after playtest 2 | "tech value is interesting because it multiplies by the number of copies of a unit you have. so it seems like not much effect on one single unit, but across 5 units, it's quite strong. teching should be about investing into units, and shouldn't be something that feels like an easy investment." |
| Q270 | A separate pass that proposes rule changes | "dont forget that some units have distinct styles that might only show up in interaction with other units, so it's okay if some techs seem less impactful numerically, because they are likely to offer hidden utility" |
| Q271 | A counter wins 65% or more and loses at least 15% to 20% of its value | - |
| Q272 | Accept: swarms are soak | - |
| Q273 | One balance pull request now, in the next release | - |
| Q274 | Approve the plan | "how complex is the +/- rating?" (answered in the thread) |

### Our readings, marked for her

- Scout damage 80 (Q260): with the other approved numbers, 80 is the highest damage at which six Scout packs lose to six Chaff packs (12% win), and it puts the Scout at average worth (+0.1 per 100 gold at 2,000 gold, +1.0 at 4,000). At 70 or 60 the Chaff matchup is the same and the Scout only gets weaker. One-kind Scout armies still beat one-kind Striker, Ranger and Dragoon armies of equal gold; only an HP cut to about 200 changed that, and it made the Scout the weakest kind (-2.2), so it was not taken. "Rearrange their identity" is left for the tech and rules pass.
- The Units guide's Scout text no longer says Scouts punish swarms.
- Counter bands in `crates/harness/suites/counters.json` follow Q271 and Q272: the swarm matchups keep their win band but drop the not-a-shutdown band, and the Shield matchups are kept as checks of the Shield in context.

### What changes

- `SPECS.md` 12.1 (Scout, Striker, Ranger, Sniper, Skirmisher, Dragoon), 12.3 and 12.4 (Death Throes), R8.10, the worked examples 6 and 11 of 8.13, 12.13, 10.15 (the Scout's text), and A131 in section 3.
- Q260 to Q274 move to [../questions-answered.md](../questions-answered.md).
- Later work: the tech redesign pass (Q270) and a measurement of tech prices after playtest 2 (Q269) are in [../todo.md](../todo.md), "Later".

## Open questions

none

## Related

- [../design/balance-testing.md](../design/balance-testing.md)
- [../balance/2026-12-12-balance-pass-1.md](../balance/2026-12-12-balance-pass-1.md)

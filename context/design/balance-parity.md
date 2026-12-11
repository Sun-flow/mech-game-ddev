---
title: Reference note: code numbers against the balance documents
topic: reference
sources:
  - src/unit.rs, src/pack.rs, src/tech.rs and src/combat.rs at the baseline commit recorded in setup.md (the old code, removed from the tree by package 34)
  - balance/units.md, balance/techs.md and balance/design-notes.md at the same commit (also removed by package 34; their reasoning is in context/reference-balance.md)
  - Compared by script (unit stats, pack sizes, tech lists) and by reading (tech effects) on 2026-12-09
updated: 2026-12-09
status: stable
---

# Reference note: code numbers against the balance documents

## Summary

Open question Q3 asks which numbers are "current": the code or the tables in `balance/`. This note is the comparison promised there. Unit statistics and pack sizes agree completely: the code holds the "Proposed" column of `balance/units.md` for all 13 kinds. The tech documents differ from the code in five places, two of which change what a player can do (Chaff cannot buy the armour tech in the code; the Sentinel Barrier tech appears to do nothing in the code). The rest are gaps and inconsistencies inside the documents. Under Q3's proposed default the code wins and these become notes for treemom; each one is hers to rule on.

## Details

### Units and packs: no mismatch

For every kind, HP, damage, attack speed, attack range, projectile speed, move speed, armour, splash radius, minimum range, shield radius, shield HP, pack size and cost in the code equal the "Proposed" values in `balance/units.md` and its full comparison table. The "Current" columns in that document describe an earlier state that no longer exists in the code.

Gaps in the document (values that exist only in the code):

| Value | Where it is in the code | In the document |
| --- | --- | --- |
| Unit size (radius) for Striker, Bruiser, Ranger, Dragoon, Berserker, Interceptor, Artillery, Shield | `src/unit.rs` `stats()`: 10 or 15 | Not listed |
| Projectile kind for units that fire bullets | `src/unit.rs` | Only "Laser" and "Rocket" are named |
| Berserker rage curve | `src/unit.rs`: attack speed times 1 + 1.5 x (1 - HP fraction), a straight line from 1x at full HP to 2.5x at zero | "up to 2.5x attack speed at low HP", no curve |
| Unit shapes | `src/unit.rs` | Not listed |

### Techs: where code and document differ

| # | Subject | Document says | Code does | Effect |
| --- | --- | --- | --- | --- |
| 1 | Armour tech for Chaff | "All 13 units"; the per-unit table lists it for Chaff (7 techs) | The tech's unit list has 12 kinds, without Chaff (6 techs for Chaff) | Chaff cannot buy +30 armour in the game |
| 2 | Sentinel Barrier | "Shield r=40, 1500 barrier HP" | Sets a barrier radius of 50 and no barrier HP; the barrier code only considers the Shield kind | By reading, the tech has no effect in battle. Not confirmed by running |
| 3 | Berserker Lifesteal | Kept, effect not quantified; missing from the registry table | Heals 30% of damage dealt, times (1 - HP fraction) | The number exists only in code |
| 4 | Chaff Overwhelm radius | "nearby", no radius | Counts allied Chaff within 50 | The number exists only in code |
| 5 | Bruiser Charge | "after closing 100+ distance from spawn" | Straight-line distance from the spawn point of at least 100, not distance travelled | Same in most battles; differs if a Bruiser walks around a wall |

### Inconsistencies inside the tech document

- The per-unit availability table leaves out techs that the document's own registry grants and the code implements: Hardened Frame for Striker, Ranger and Interceptor; Overdrive for Bruiser; High-Caliber for Interceptor. The code follows the registry.
- The registry's totals say 24 techs and "17 unit-specific"; the registry lists 30 and the code has 31 (the registry omits Lifesteal).
- The Range tech's rationale mentions +25 while its table and the code say +40.
- A balance note mentions a 90 HP Skirmisher; the table and the code say 70.

### Values that agree

Tech cost (200 plus 200 per tech already owned for that kind); Range +40; Armour +30; Splash +15; Hardened Frame +20% HP; Overdrive +20% speed; High-Caliber +15% damage; Rapid Fire +0.4; Frenzy +0.5; Stabilizer 150 to 75; Fortify +250 HP and +15 armour; Blast Radius +25; Expand Barrier +30; Fortress +1,500 barrier HP and immobile; Entrench +12% per second up to 4; Taunt range 120; Unstoppable below 50% HP; Death Throes 150 damage in radius 40; Expendable +15% for 3 seconds up to 3 stacks within 40; Scavenge 1, 2 or 3 Chaff by victim tier; Reflect 15%; Evasion 25%; Slow 50% for 2 seconds; Overwhelm +3 per stack up to 10.

### Not compared

`balance/design-notes.md` holds matchup arithmetic and open balance questions, not a second set of numbers; it was read but not checked line by line. Match rules (life points, gold, timers, ban count) appear only in the code and are covered by Q24.

## Open questions

- Q3: with the proposed default (the code wins), rows 1 and 2 above carry over as they behave today: no armour tech for Chaff, and a Sentinel Barrier tech that does nothing. treemom may prefer the document's intent for those two.
- Decided by treemom, 2026-12-09 ([decision note](../decisions/2026-12-09-design-choices-and-answers.md)): the code's numbers carry over; Chaff cannot buy the armour tech (as the code); the Sentinel Barrier tech works as the document says (radius 40, 1,500 HP).
- Q24.

## Related

- [legacy.md](../legacy.md) rows L2 to L5, L45 and Lesson 20
- [dev-tools-and-testing.md](dev-tools-and-testing.md): a test that compares the data tables with the spec replaces this hand comparison

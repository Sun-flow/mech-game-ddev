---
title: treemom's ruling on the Interceptor's Dual Weapon tech
topic: decision
sources:
  - treemom, option picked on a decision card, 2026-12-09 17:04 UTC
  - treemom, question in the work thread about the first two options, 2026-12-09 17:02 UTC
  - baseline code, `src/combat.rs` (interception resets the attack cooldown) and `src/tech.rs` (the tech's text)
updated: 2026-12-09
status: stable
---

# treemom's ruling on the Interceptor's Dual Weapon tech

## Summary

The cold-read test of the spec draft found that the Interceptor's Dual Weapon tech cannot do what its text says. Its text at the baseline is "Intercept + attack same frame", but shooting down a rocket resets the Interceptor's attack cooldown, and an attack needs the cooldown to have run out, so the tech has no effect in the old game. treemom was asked what it should do and picked "Intercept and attack together" on 2026-12-09. This is Q42.

## Details

The card's question: "Decide what the Interceptor's Dual Weapon tech does; the old code makes it do nothing". Its three options, with the text shown to her:

| Option | Text on the card | Picked |
| --- | --- | --- |
| Intercept and attack together | "An Interceptor that shoots down a rocket may also attack a unit in the same tick; one cooldown covers both. This is what the tech's own text says." | yes |
| Interception is free | "With the tech, shooting down a rocket never uses the cooldown, so a ready Interceptor can stop a rocket every tick and still attack. Much stronger against Artillery." | no |
| As the old code | "The tech stays in the shop but has no effect, because shooting down a rocket always uses up the attack." | no |

Before picking she asked for the difference between the first two. The answer given: the two differ only when an Interceptor has rockets in range and no unit to attack. With the first, shooting down a rocket still starts the reload, so an Interceptor stops about one rocket per reload and the tech adds an attack on a unit in the same tick. With the second, an Interceptor whose weapon is ready would stop one rocket every tick for as long as rockets arrive. She then picked the first.

### What this changes

- **Open questions:** Q42 is in Answered; nothing is open.
- **Definition of done, changed first:** UN17 now lists six battle rulings; the sixth is this one.
- **Checklists:** the "before writing" box in `deliverables/specs.md` now says Q1 to Q42. No new item, so the other checklists are unchanged.
- **The spec:** the draft was already written on this option (the attack rule, the tech table and a worked example), so only its decision list changes, from a reading to be confirmed to a recorded decision.

## Open questions

none

## Related

- [open-questions.md](../open-questions.md), Q42
- [definition-of-done.md](../definition-of-done.md), UN17
- [2026-12-09-rule-questions.md](2026-12-09-rule-questions.md), the five earlier battle rulings (Q29 to Q33)

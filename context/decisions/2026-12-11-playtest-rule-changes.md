---
title: treemom's rule changes from the first playtest: no build timer against the AI, and a hit always removes at least 1 HP
topic: decision
sources:
  - treemom, project chat, 2026-12-11 23:36 UTC: feedback from the first playtest (brief B0.6), bullets 5 and 6
  - treemom, project thread, 2026-12-12 00:24 UTC: why the armour change
updated: 2026-12-11
status: stable
---

# treemom's rule changes from the first playtest

## Summary

From the first playtest's feedback (brief B0.6) treemom asked for two rule changes. Against the AI the build phase has no time limit, so a new player can take their time with the units (A126). Armour still reduces a hit, but never below 1 HP removed (A127). The second changes battle results, so the golden digests change and the change ships only in a new game version. The other four points of B0.6 are interface work, recorded by their own pull requests.

## Her words

> remove build phase time limit vs AI opponents, giving the user time to explore more and familiarize themselves with units

> Armor should reduce damage as much as possible, but should never bring damage below 1. Ie, regardless of armor value, units hit should always take at least 1 damage. If armor:30 and dmg:20, unit should take 1 damage instead of 0.

Why, in her words (project thread, 2026-12-12 00:24 UTC):

> The point of the armor change was to ensure that units could not infinitely survive vs opponents they out-armor, and also to give players more clarity about whether their attacks are hitting or missing or not.

Every hit now removes HP, so it shows a damage number (section 10.6 shows none for a hit that removed nothing), and only a dodge (Evasion) or a barrier leaves a hit without one.

## How they are read

| # | Decision | Reading |
| --- | --- | --- |
| A126 | No build timer against the AI | The Build state of a match against the AI has no timer: it ends only when the player locks in, and the Build screen and escape menu show no build time. The ban phase keeps its 30 s, since treemom named the build phase only. Online matches keep the 60 s. |
| A127 | A hit removes at least 1 HP | R8.12: the amount is x minus the victim's armour, but at least 1 (should x itself be below 1, which no unit's data allows, at least x). A hit that ignores armour is unchanged. The 1 is a new rule constant in `SPECS.md` 12.4, "Least damage of a hit after armour". Barriers are unchanged: armour never applied to them. |

## What it changes

| What | Change |
| --- | --- |
| `SPECS.md` | A126 and A127 in section 3; 4.1, 4.2, 4.3, R8.28 and 10.5 for the timer; R8.8, R8.12, 8.13 example 1 and 12.4 for the damage |
| `crates/session` | The build phase's exchange runs no timer against the AI |
| `crates/sim` | `deal_damage` and the new constant; golden digests rewritten |
| `PATCH_NOTES.md` | Two rows in Unreleased |
| `balance/` | An entry for the new constant |
| Definition of done | UN8 and UI3: the build timer applies online only |

---
title: treemom's playtest note on range circles for selected and hovered units
topic: decision
sources:
  - treemom, project thread, 2026-12-12 00:47 UTC: more feedback from the first playtest (brief B0.7)
  - treemom, project chat, 2026-12-12 01:28 UTC: on the three readings of pull request 101
updated: 2026-12-12
status: stable
---

# Range circles for selected and hovered units

## Summary

From the first playtest treemom asked that a unit that is selected or under the pointer show its attack range as a dashed circle around it, techs included, so a player can see how it will act in battle (A128). It is interface only: no rule, number or battle result changes.

## Her words

> Selected units and hovered units should show their range in a dashed circle around them, so players can see how the unit will act during combat. This should include any increases to range that the unit has received, such as from techs.

## How it is read

| # | Point | Reading |
| --- | --- | --- |
| A128 | Which units | Build screen: every unit of every selected pack, and of the pack under the pointer on the field (packs are selected there, not units). Battle: the unit whose card shows, by hover or by `battle.inspect_next`; the battle has no selection. |
| A128 | Which range | The attack range, about the unit's centre, which is how R8.11 measures it. On the Build screen with the techs the selected-pack panel counts for that pack: an own pack counts this round's techs, another player's pack its techs of the last battle. In battle the owner's effective stats. |
| A128 | How it looks | Dashed, in the light marks colour, not the team's colour, so it is not taken for a barrier's ring. Where the circles of one pack overlap, only their outer edge is drawn, so a pack of twelve Skirmishers shows one outline, not twelve rings. These two readings she agreed to ("the rest i agree with"). |
| A128 | Minimum range | Our third reading, no minimum range, she changed: "add a red outline with semi-transparent fill for minimum range, making it clear they cant fire in that range". A kind with a minimum range above 0 (Artillery, Sniper) shows the ground within it filled in a new world colour, minimum range `#FF4D4D`, at a quarter of full opacity, with a solid outline in that colour; one outline per pack, as for the range. Our readings: the colour's value and the fill's opacity. |

## What it changes

| What | Change |
| --- | --- |
| `SPECS.md` | A128 in section 3; 5.1 (`render`), 10.5, 10.6, 12.12 (light marks, the new minimum range colour); UI13 in 15.5 |
| `look/palette.toml` | The minimum range colour |
| Definition of done | UI13 added |
| `crates/ui` | The Build screen reports the packs to ring with their range; the Battle screen reports the unit whose card shows |
| `crates/render` | Draws the circles |
| `PATCH_NOTES.md` | A row in Unreleased |

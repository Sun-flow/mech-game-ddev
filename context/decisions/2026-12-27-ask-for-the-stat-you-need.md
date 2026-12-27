---
title: Ask for the stat you need, not every stat of a unit
topic: decision
sources:
  - treemom, project thread, 2026-12-27 13:06 UTC
updated: 2026-12-27
status: stable
---

# Ask for the stat you need, not every stat of a unit

## Summary

A rule, a screen or a tool asks the battle for the one or two stats of a unit it uses, through a getter per stat.
No place is handed every stat of a unit unless it uses them all.
None did, so the reader of every stat at once is now only for the tests of `crates/sim` that compare whole rows, and the compiler refuses it anywhere else.

## Details

treemom's words, after a list of places that copied all twelve stats of a unit to read its range, its maximum HP or its barrier radius:

> we should make it easy to get each stat individually from a unit's object. this is a classic get function, can we implement something more specific and targeted for these areas across the board? set a rule not to pass full unit stats unless they are all truly necessary. otherwise, query the specific one(s) needed for the task.

What it changes:

- `BattleState` has one getter per stat of section 6.5's effective stats: `max_hp_of`, `damage_of`, `armour_stat_of`, `attack_range_of`, `min_range_of`, `attacks_per_second_of`, `projectile_speed_per_tick_of`, `move_speed_per_tick_of`, `radius_of`, `splash_radius_of`, `barrier_radius_of`, `barrier_hp_of`.
  The first three carry Soul Link's share (R21.19); the others it leaves.
  `armour_of` stays the armour that counts against a hit (R8.12).
- `BattleState::stats_of`, every stat at once, is compiled only for the tests of `crates/sim`.
  A place that comes to need every stat of a unit says so in its pull request and opens it up there.
- CQ16 in [definition-of-done.md](../definition-of-done.md).
- Creating a unit still takes its owner's whole row (`BattlePlayer::stats_at`): it uses the HP, the barrier HP and the radius, and the row is not copied per unit per tick.

No rule of the game changes, and no battle plays differently.

## Open questions

None.
The same idea for the match state handed to the AI and to the screens is being looked at next, on treemom's word of the same day; it is not decided here.

## Related

[2026-12-27-digest-without-distance-fields.md](2026-12-27-digest-without-distance-fields.md), from the same search; `SPECS.md` 6.5.

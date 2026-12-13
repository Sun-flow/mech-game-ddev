---
title: The reasoning of the old balance documents
topic: reference
sources:
  - balance/units.md, balance/techs.md and balance/design-notes.md at the baseline commit recorded in setup.md (read on 2026-12-11, before package 34 removed the folder)
  - SPECS.md section 12 (the numbers in force)
  - context/design/balance-parity.md (the documents' numbers against the old code)
updated: 2026-12-11
status: stable
---

# The reasoning of the old balance documents

## Summary

Until package 34, `balance/` held three documents from April 2026: the unit proposal, the tech proposal, and design notes with matchup checks and open questions.
Their numbers now live only in `SPECS.md` section 12, which wins wherever the documents say otherwise; [design/balance-parity.md](design/balance-parity.md) compares the documents with the old code.
This note keeps their reasoning, in our own words, as definition-of-done item S11 and `SPECS.md` A48 ask: why each kind has its role, how the tech tree is meant to work, what the matchup arithmetic was checking, and which questions the documents left open.
To read the originals, use `git show <baseline>:balance/units.md` with the baseline commit of [setup.md](setup.md).

## Details

### The tiers

The documents build the roster on a philosophy of three tiers, priced 100, 200 and 300 gold (a pack's tier is its cost divided by 100; section 12.2 has the costs).
A fourth tier of single giant units was named for the future and never built.

- **Tier 1, cheap bodies.** Many cheap units, or one fragile one, whose job is to soak the enemy's big hits and pad the army.
  A unit that dies to a single heavy shot wastes most of that shot ("overkill absorption").
  They are meant to be expendable.
- **Tier 2, generalists.** The backbone of an army.
  Each has one or two clear jobs and does them reliably.
  The rule for tier 2: no unit is dead weight in any matchup.
  Even the most specialised, the Interceptor, still fights as a ranged unit when there are no rockets to shoot down; it is only below its best.
- **Tier 3, specialists.** Expensive force multipliers that are allowed to be narrow: very strong where their niche matters, poor value where it does not, each with a named counter.

### The role of each kind

Tier 1:

- **Chaff:** a melee swarm.
  The best soak for heavy single shots; useless against armour, because its small hits are taken off by armour; melts to splash.
- **Skirmisher:** a ranged screen, a second wall of bodies behind the frontline with modest chip damage.
  Its range was cut so that it does not outrange tier 2 and must stand close to the frontline, which makes placement matter.
- **Scout:** the fast flanker, the fastest unit in the game, with hard-hitting but slow shots.
  It had been cut down because, before the proposal, it beat most tier 2 packs head to head for half the price.
- **Sniper:** moved from tier 3 to tier 1.
  As one fragile unit at tier 3 price it was the worst value in the game; at tier 1 it becomes something a player buys two or three of behind a frontline.
  Its raw pack totals are the weakest of tier 1 on purpose: its value is the very large single hit at extreme range, which threatens armoured targets.
  Its counters are fast melee that gets inside its minimum range, and splash.

Tier 2:

- **Striker:** the main ranged damage, the highest sustained ranged damage of tier 2, no armour, no splash.
  Its large hits also make it the best answer to armour after the Sniper.
- **Bruiser:** melee splash that clears swarms, sturdy enough to hold a line, but not a dedicated wall.
  It hits harder than the Sentinel; the Sentinel tanks harder.
- **Sentinel:** the wall the army forms around: the most HP and the most armour, little damage.
  Its armour was lowered from a value at which most small attackers did literally nothing, so that tier 2 units chip it down while tier 1 still barely scratches it; its HP was raised to keep its overall toughness.
- **Ranger:** long-range laser fire from behind the tanks; moderate damage that adds up over a long fight, especially when it stands still (Entrench).
- **Dragoon:** the armoured frontline that shoots back.
  It lost one unit from its pack because the old five-unit pack outclassed the Sentinel as a tank; its tiny splash was removed to keep it a mid-range fighter.
- **Berserker:** a melee unit that grows more dangerous as it is hurt: its attack speed rises as its HP falls, in a straight line up to its peak at zero HP.
  The peak was lowered from the earlier version because the earlier one was degenerate.
  With Lifesteal it sustains itself through aggression.
- **Interceptor:** shoots down rockets, otherwise a moderate ranged unit.
  It is the hard counter to Artillery and is meant to underperform when the enemy has no rockets.

Tier 3:

- **Artillery:** slow rockets with a large splash and a minimum range; devastating against clumps, helpless up close.
  The hard counter to tier 1 swarms.
  Countered by fast melee that closes the gap, and by Interceptors.
  Its numbers were shifted from damage per rocket towards splash, so that it is better at its job (swarms) and worse at single targets (the Sniper's job).
- **Shield:** a purely defensive multiplier whose barrier absorbs projectiles and protects what stands behind it.
  The hard counter to ranged armies.
  Countered by melee, which walks through the barrier, and by sustained fire that drains the barrier.
  Its value is the barrier, so its own HP and armour were lowered until the whole package was strong rather than oppressive.

### The tech tree

- **Price.** A kind's first tech costs 200 gold and each further tech for the same kind 200 more.
  The expectation was that a player buys one or two techs for a kind in a match, so having four to seven options per kind makes the choice matter more than the quantity.
- **Every kind has choices on two axes.** Each tech is either a stat change or a behaviour; balance rule: every kind gets at least one stat path and one behaviour path (legacy Lesson 19).
- **Universal and generic techs.** Armour, range and splash raise one stat for the kinds where that stat matters.
  Three generic techs were added to set up a three-way choice for many kinds: more HP (for the fragile kinds; it competes with armour, which is better against many small hits while more HP is better against a few large ones), more speed (for slow kinds that need to arrive or close in), and more damage (for the combat-oriented tier 2 kinds, not for tier 1, which is too cheap, nor tier 3, which is already extreme).
  Range was taken away from Artillery and Sniper, whose range was already extreme.
- **Competing techs for one kind.** Pairs were designed to pull in different directions: Chaff's Frenzy (faster attacks, better when spread out) against Overwhelm (damage from nearby Chaff, better when packed, now capped because uncapped density scaling was dangerous); Berserker's Lifesteal (sustain) against Unstoppable (speed and immunity to slow below half HP, for an enemy that kites).
- **Behaviour techs and their intent.** Expendable makes a dying swarm fight harder, but cannot keep up with splash.
  Scavenge rewards Chaff for finishing kills by spawning more Chaff (more for a higher-tier victim); it limits itself, since against armour Chaff rarely land the killing blow.
  Reflective Barrier punishes shooting into the barrier and ignores armour, so that heavily armoured attackers still feel it.
  Fortress Mode makes the Shield a huge immobile anchor whose value depends entirely on placement in the build phase.
  Entrench rewards ranged units for holding position behind the line.
  Taunt draws nearby enemies onto the Sentinel, but only within a short radius, so ranged attackers outside it are free.
  Death Throes makes killing Berserkers in melee costly, strongest in clustered fights where explosions chain.
  Charge gives the Bruiser one doubled opening blow after it has closed a distance.
  Flak Burst turns an intercepted rocket into a burst against its own sender, so that an opponent's investment in Artillery splash is turned against them.
  Stabilizer shortens the Sniper's minimum range, its main weakness.
- **Removed.** The Skirmisher's own speed tech was dropped as redundant with the generic speed tech.
- **No healing of others.** Self-healing such as Lifesteal is allowed; healing other units is banned, because a healer becomes a unit every army must take (legacy Lesson 19).

### What the matchup arithmetic checked

The design notes worked through fights by hand to check that the numbers give healthy interactions between tiers.
Each check estimates how long the slower side spends closing the range gap under fire, the damage taken meanwhile, then each side's time to kill the other with the remaining damage after armour.
The conclusions the numbers were tuned to give:

- Within tier 1, a melee swarm overwhelms fragile ranged bodies at close range; Scouts are the premium tier 1 and beat the swarm.
- One tier 1 pack loses narrowly to one tier 2 pack of double the price, but two tier 1 packs beat one tier 2 pack in raw totals: tier 2 is worth it for its specialisation inside an army, not for its numbers alone.
- Damage beats a pure tank (Strikers against Sentinels); armour beats moderate ranged fire (Dragoons against Rangers), so the Ranger needs support or its Pierce tech.
- A Sniper trades well against a slow tank for half its price but dies once reached; Snipers screened by Chaff trade efficiently but cannot win alone; Snipers against Strikers trade about one for one.
- Artillery dominates a swarm.
- Two mixed armies of equal cost with different plans come out close, each partly countering the other.

The tech economy was checked the same way: in a typical match a player spends roughly a quarter to a half of their gold on techs, about the third the AI aims for (section 8.12).

### Questions the documents left open, and where they were settled

The documents listed eight open questions.
All were settled by `SPECS.md`, which is what the game does:

1. **How Scavenge spawns:** spawned Chaff get the owner's Chaff stats and techs (so spawns can chain), last only for the battle, and need IDs that every client derives the same way.
   Settled in section 8.7 and R6.19.
2. **Overwhelm with Frenzy:** the documents judged the combined damage strong but bounded, and asked for it to be watched in testing.
   No rule changed it; it remains a thing to watch.
3. **How Entrench counts:** the documents proposed counting stacks from time spent standing still, with a small tolerance for jitter, and a visible cue.
   Settled as stacks gained while a unit stays within a short distance of its anchor (R8.6, section 8.4).
4. **Taunt and several Sentinels:** the nearest taunting Sentinel wins.
   Settled in R8.3 (section 8.3), with ties to the lower ID.
5. **Charge:** a one-time doubled blow after closing a distance from the start.
   Settled in R8.11 (section 8.5), measured in a straight line from the start position.
6. **Death Throes credit:** proposed to credit the dead Berserker.
   Settled that way in R8.10 (section 8.7).
7. **Reflection and armour:** reflected damage ignores armour.
   Settled in R8.9 (section 8.6).
8. **Fortress Mode:** speed 0 applied with the stat techs when the battle starts, so the Shield must be placed well in the build phase.
   Settled in R8.1 and section 8.4.

### Where the numbers are

Every number the documents held (stats, pack sizes and costs, tech effects and which kinds can buy them) is in `SPECS.md` section 12, which the data-table tests in `crates/sim/src/data/` hold to.
Where the documents and section 12 differ, section 12 wins.
The comparison of the documents with the old code, and the five places they disagreed (among them Chaff's armour tech and the Sentinel's barrier), is in [design/balance-parity.md](design/balance-parity.md); treemom's ruling on them is in the decision note it links.

## Open questions

none

## Related

- [legacy.md](legacy.md) (row L45 and Lesson 19), [legacy-coverage.md](legacy-coverage.md)
- [design/balance-parity.md](design/balance-parity.md)
- [definition-of-done.md](definition-of-done.md) (S11)

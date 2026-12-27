---
title: Testing and balancing units and techs
topic: process
sources:
  - SPECS.md 13.5 (`mech-harness balance`), 12.1 to 12.4 (the numbers)
  - context/reference-balance.md (the role of each kind, the intended counters)
  - treemom's request in the project thread, 2026-12-12: a balance pass with test scenarios, simulations, DPS averages, matchup tendencies, and counters that work without shutting the other side down completely (Artillery against Interceptor)
updated: 2026-12-23
status: draft
---

# Testing and balancing units and techs

## Summary

Every change to a unit kind, a pack or a tech is measured with `mech-harness balance` before it is proposed and again before it merges. Four suites answer four questions, and a fifth, a suite file, measures one tech with levelled packs (`crates/harness/suites/chaff-bay.json`, in the table below): is any kind far above or below the others for its gold (`mixes`), what beats what (`matrix`), does each designed counter work without becoming a shutdown (`crates/harness/suites/counters.json`), and is each tech worth its price (`techs`). A proposal is a set of numbers that lowers the spread of kind worth and keeps every counter band, shown to treemom with the before and after tables; she decides, and the change then follows the steps in [../balance/README.md](../balance/README.md).

## Details

### The suites and what each measures

| Suite | Command | Battles | Time (4 cores) | The question | The number to read |
| --- | --- | --- | --- | --- | --- |
| `mixes` | `cargo run --release -p harness -- balance mixes --seeds 1000` and again with `--seeds 500 --budget 4000` | 2,000 and 1,000 | 70 s and 50 s | Which kinds are worth more or less than average for their gold, in armies a player might field | "Worth per 100 gold (fit)": points of win % that 100 gold of the kind gives over the average kind; its spread across kinds |
| `matrix` | `... balance matrix --seeds 2` | 480 | 15 s | What each kind does alone against each other kind at equal gold | The win % grid, the verdict grid and the Mean column |
| counters | `... balance crates/harness/suites/counters.json` | 480 | 15 s | Does each designed counter win without a shutdown | The Pass column; the command exits 1 on any `false` |
| `techs` | `... balance techs` | about 3,600 | 2 min | What each tech adds to its kind's army, against what its price in packs adds | "Worth its price": `yes`, `part`, `none` |
| Chaff Bay | `... balance crates/harness/suites/chaff-bay.json` | 24 matchups, 4 seeds each | seconds | What Chaff Bay adds to Sentinel packs of level 1, 2 and 3, which `techs` does not field (`SPECS.md` 13.5) | The win % of each `chaff_bay` matchup beside its `base` one; it has no band, so it judges nothing |

Add `--csv FILE` to keep one line per battle. The output is the same, byte for byte, on every run, so a report can be compared with `diff` against the last one.

### Targets

| Measure | Target | Today (2026-12-12) |
| --- | --- | --- |
| Spread (standard deviation) of kind worth, `mixes` at 2,000 gold | 1.0 points or less | 1.67 (2.04 before balance pass 1) |
| The same at 4,000 gold | 1.0 points or less | 1.10 (1.52 before) |
| Any single kind's worth | between -2.0 and 2.0 | at 2,000 gold: Striker 2.9, Sentinel 2.3, Artillery -2.5 and Shield -2.4 (both below by choice: Q266, Q267) |
| Counter checks | every band met | 10 of 15 met |
| A designed counter | A wins at least 65%, and A loses at least 15% to 20% of its value on average (not a shutdown); a counter to a swarm (Chaff, Skirmishers) needs only the win, as swarms are soak (Q271, Q272) | see the counters report |
| A tech | adds more than 3 points of margin against at least one reference army; a tech that adds 3 or less everywhere is "dead" and is redesigned rather than tuned | 21 of 68 kind-tech pairs add 3 or less everywhere |
| A specialist (tier 3, the Sniper, the Interceptor) | may sit below average in `mixes` and `matrix` if its counter checks pass | |

Tier 3 kinds and narrow kinds are allowed to be poor value outside their niche (reference-balance, "Tier 3, specialists"); the spread target counts them, so a specialist far below average is still a finding to explain.

### How to read the results, and what they cannot show

- The packs stand in a fixed formation (SPECS.md 13.5): melee and armour in front, mid-range shooters and the Shield behind, long range at the back. A seed only moves each line along the front, so most matchups are won or lost the same way every time and the win % moves in jumps. Value lost and the margin are the steadier measures; read them before the win %.
- `mixes` armies are random, and so are their techs; a player who buys techs for their main kind gets more from them. The fitted worth of tech gold is therefore a floor.
- Placement skill is not measured: a Shield placed in front of the shooters it protects, a Sniper behind a screen, a flank. A JSON suite can move a kind to another line (`"lines"`), put a pack on the flank (`"flank": true`) or give it a level (`"level": N`) to test one placement or one levelled army (`SPECS.md` 13.5).
- One round with all gold spent at once; carried-over armies, buying order and the AI's choices are not measured. `mech-harness play` covers whole matches.
- Damage includes overkill on the last hit and splash on every unit hit; soaked includes barrier HP.

### Steps for a change to a number

1. Run the four suites on `main`, and `chaff-bay.json` when the change touches the Sentinel, the Chaff or Chaff Bay, and keep the reports (outside the repository; they are output of a command).
2. In a scratch worktree (`git worktree add`), change the numbers in `crates/sim/src/data/`, build the harness and run the suites again. Repeat until the spread falls and the counter bands hold. Never commit from the scratch worktree.
3. Put the proposal to treemom on a decision page: one row per kind or tech, each with the before and after worth, matrix mean and counter results.
4. With her answers, follow [../balance/README.md](../balance/README.md) on a branch of its own: decision note, `SPECS.md` first, data tables, tests, golden digests, patch notes, balance entry. Paste the after tables into the pull request.

### Measuring a card

`--card NAME[:KIND]` gives side A of every matchup a reinforcement card and `--card-b` side B, and a side of a suite file may list `cards` (`SPECS.md` 13.5).
Run a suite with and without the card and compare the win percentages and the margins: the card's gold is not in the tables, so set the difference against what its cost adds in packs, as `techs` does for a tech.

### What a card is worth in gold

Package 72's method, which turns a card's margin into gold so that it can stand beside its cost:

1. Draw random armies that the gold of round 3, 5 or 7 buys, with techs and levels; for a card of one kind, about 45% of the packs are that kind.
2. Fight each against the same random opponent four times: as it is, with 200 and with 600 gold more of packs, and with the card.
3. The card's worth is the gold of packs that would add the same margin, read between those points.

The target is the approved proposal's: 75 to 125 gold for a free card, 150 for one of 50, then two and a half times the cost (250, 500, 750), about two rounds after the card's first round.
Skipping gives 50 gold, so a free card worth less than 50 is worse than none.

Measured on `main` at `a7dd9b49` (2026-12-23), before Regeneration's change (A234) and without the Summoner, in gold with one standard error.
100 armies each in rounds 3 and 5 and 60 in round 7 for the army-wide cards, 40 armies per kind for the others.
A template's row is the mean of the kinds it is open to; a variant's worth is in packs of its own kind.

| Card | Round 3 | Round 5 | Round 7 |
| --- | --- | --- | --- |
| 400 gold of levels | 384 ± 29 | 429 ± 34 | 473 ± 68 |
| 400 gold of techs | 82 ± 18 | 125 ± 28 | 206 ± 47 |
| Forced March | 12 ± 13 | -1 ± 18 | 17 ± 30 |
| Opening Volley | 73 ± 14 | 165 ± 24 | 311 ± 54 |
| Deployment Shields | 69 ± 11 | 153 ± 22 | 265 ± 32 |
| Adrenaline | 119 ± 16 | 244 ± 27 | 457 ± 55 |
| Last Stand | 28 ± 7 | 67 ± 15 | 188 ± 25 |
| Hardened Army | 65 ± 11 | 134 ± 22 | 237 ± 30 |
| Munitions | 55 ± 9 | 142 ± 21 | 281 ± 40 |
| Field Repairs | 7 ± 1 | 27 ± 5 | 72 ± 8 |
| Attrition Doctrine | 0 ± 0 | 2 ± 1 | 4 ± 2 |
| Combined Arms | 137 ± 15 | 328 ± 28 | 492 ± 54 |
| Spearhead | 140 ± 15 | 269 ± 30 | 435 ± 49 |
| Reinforced | 30 ± 3 | 60 ± 5 | |
| Swift | 4 ± 4 | 8 ± 6 | |
| Sharpened | 38 ± 4 | 76 ± 6 | |
| Extended | 18 ± 5 | 39 ± 9 | |
| Rapid | 49 ± 4 | 104 ± 8 | |
| Improved | 95 ± 6 | 195 ± 10 | |
| Plated | 101 ± 10 | 162 ± 16 | |
| Mass-Produced | -221 ± 10 | -447 ± 18 | |
| Corrosive Darts, as first built | 364 ± 57 | 599 ± 74 | |
| Corrosive Darts at 20% a hit (A249) | | 341 ± 42 | 505 ± 95 |
| Tracer Rounds | 61 ± 22 | 135 ± 32 | |
| Scorch Flak | 27 ± 10 | 32 ± 6 | |
| Rending Blades | 66 ± 23 | 174 ± 31 | |
| Toxic Swarm | 3 ± 8 | 3 ± 11 | |
| Flame Lance | 48 ± 21 | 53 ± 16 | |
| Concussive Blows | 15 ± 14 | 8 ± 15 | |
| Frost Bolts | 56 ± 19 | 83 ± 26 | |
| Shock Hammer | 11 ± 6 | 20 ± 13 | |
| Cryo Rounds | -2 ± 8 | 11 ± 8 | |
| Hunter's Mark | 7 ± 5 | 33 ± 19 | |
| Toxic Canisters | 99 ± 10 | 389 ± 64 | |
| Static Barrier | 1 ± 2 | 42 ± 26 | |
| Incendiary Shells | 1 ± 7 | 4 ± 16 | |
| Toxic Pulse | 31 ± 6 | 97 ± 28 | |

What the table does not hold:

- **Whole matches of Hard against itself** (60 each, one side takes the card, the other skips) only say whether a card beats the skip.
  100 gold more in round 3 already wins 79%, and cards of the same cost in round 3 win or lose alike, because the AI then buys the same packs; compare cards of one cost only.
  By that measure Elite stands out (won 60 of 60), and Bulk Order (10%), War Chest (0%), War College (33%) and Heavy Drop (30%) did worse than the skip.
- **Match length.** Of the AI's matches 62% reach round 6, 30% round 7 and 15% round 8, and a battle of round 5 lasts about 16 seconds: economy cards have about three rounds to pay, and a card that starts at 30 seconds does not act.
- **Not measurable with the harness:** Redeploy, Recycler, Mobile Command, the two beacons, Drilled Crews, Mastery and Cross-Training.
- **The Summoner:** no card needs a rule or a number of its own for it.

The cards that miss, with the numbers tried for them, are in [the answered rows](../questions-answered/2026-12-25-1115-card-balance-pass.md).

**After the balance pass (A254, A255).** treemom's numbers, measured on 2026-12-25 in round 5 with the same method, 100 armies for the army-wide cards and 24 for each kind, the Summoner among the kinds.
The column Before is the table above.

| Card | Before | After |
| --- | --- | --- |
| Reinforced | 60 | 90 ± 9 |
| Sharpened | 76 | 137 ± 11 |
| Rapid | 104 | 189 ± 14 |
| Extended | 39 | 140 ± 23 |
| Swift | 8 | 82 ± 24 |
| Mass-Produced | -447 | -405 ± 24 |
| Forced March | -1 | 16 ± 21 |
| Deployment Shields | 153 | 123 ± 20 |
| Last Stand | 67 | 137 ± 22 |
| Hardened Army | 134 | 172 ± 24 |
| Munitions | 142 | 219 ± 26 |
| Field Repairs | 27 | 51 ± 10 |
| Attrition Doctrine | 2 | 10 ± 6 |
| Hunter's Mark | 33 | 104 ± 48 |
| Cryo Rounds | 11 | 168 ± 52 |
| Frost Bolts | 83 | 176 ± 36 |
| Concussive Blows | 8 | 105 ± 38 |
| Shock Hammer | 20 | 119 ± 42 |
| Static Barrier | 42 | 50 ± 33 |
| Incendiary Shells | 4 | 34 ± 49 |
| Flame Lance | 53 | 63 ± 32 |
| Scorch Flak | 32 | 48 ± 14 |

Army-wide cards read lower with these armies than above, which hold the Summoner and Regeneration: before the pass, on `main`, Adrenaline was 196, Opening Volley 129, Deployment Shields 88, Hardened Army 91 and Munitions 124.
So an army-wide card's After is to be read against those.
The Skirmisher's Incendiary Rounds, which shares the burn, went from 4 to 6 points in `mech-harness balance techs` (`SPECS.md` 12.19); no other tech moved.
The three burn rows are at 30 a second (A256); at the 60 of A255 they were 92, 104 and 126 here.
At the pace of A253, measured on the two branches together: at 60 a second Flame Lance 301, Scorch Flak 228 and Incendiary Shells 142; at 30 a second 240, 129 and 74; Frost Bolts 3 ± 43, Hunter's Mark 24 ± 17, Attrition Doctrine 27 ± 12, Field Repairs 111 ± 23 (files: `balance/cards-2026-12-25/longer-pace/`).

**At the longer pace (A263).** On `main` of 2026-12-27, with the battles of A253, the burn of A256 and the Chaff of A257, in round 5, 100 armies for the army-wide cards and 24 for each kind; `SPECS.md` 12.18 is filled from this table.

| Card | Worth | Card | Worth |
| --- | --- | --- | --- |
| Hardened Army | 228 ± 32 | Improved | 226 |
| Spearhead | 227 ± 33 | Rapid | 207 |
| Munitions | 219 ± 36 | Plated | 167 |
| Adrenaline | 158 ± 27 | Extended | 149 |
| Deployment Shields | 151 ± 25 | Sharpened | 145 |
| Last Stand | 142 ± 28 | Reinforced | 107 |
| Opening Volley | 132 ± 31 | Swift | 68 |
| Field Repairs | 117 ± 20 | Mass-Produced | -475 |
| Attrition Doctrine | 34 ± 15 | Toxic Canisters | 389 ± 58 |
| Forced March | 2 ± 23 | Flame Lance | 216 ± 50 |
| Combined Arms | 293 ± 37 | Toxic Pulse | 144 ± 47 |
| Rending Blades | 135 ± 66 | Tracer Rounds | 127 ± 58 |
| Corrosive Darts | 116 ± 60 | Scorch Flak | 112 ± 25 |
| Cryo Rounds | 92 ± 35 | Incendiary Shells | 74 ± 40 |
| Shock Hammer | 62 ± 36 | Toxic Swarm | 44 ± 62 |
| Hunter's Mark | 33 ± 18 | Static Barrier | 30 ± 16 |
| Concussive Blows | 22 ± 40 | Frost Bolts | 21 ± 38 |

The kind upgrades are the mean over the sixteen kinds' runs.
Worth less than their cost in round 5 at this pace: Attrition Doctrine, Field Repairs, Corrosive Darts and Toxic Pulse (200 each); Toxic Swarm and Incendiary Shells (100 each); Frost Bolts and Static Barrier (50 each); Mass-Produced, by treemom's choice. Spearhead and Combined Arms (300 each) open in round 7, where armies are larger than these.
Free and worth less than the skip's 50: Forced March, Hunter's Mark and Concussive Blows.
Worth more than twice their cost: Toxic Canisters, Flame Lance, Improved, Rapid, Tracer Rounds and Scorch Flak.
Files: `balance/cards-2026-12-27/`.

The AI's worth of each card (`SPECS.md` 12.18) was filled from this table, so a change to a card changes both.
To judge a rule for the AI's choice, let Hard with the new rule play Hard with the old one from both sides on at least 60 seeds: differences under 5 points need 100 seeds or more.

### Steps for a new kind or tech

1. Write its role in one sentence and name what it should beat and what should beat it, as reference-balance does for the 13 kinds.
2. Add one counter matchup to `counters.json` for each: the counter on side A, two packs of Sentinels in front where the kind needs a line, equal gold, and the band (`a_win_min` 65, `a_lost_min` 15 or 20). Add one matchup with the new kind as the counter.
3. For a tech, check that `techs` puts it in at least one reference army where its effect can fire (a tech against rockets needs the `siege` reference; one against swarms needs `swarm`); add a reference if none does.
4. Measure with the four suites as for a number change, and propose its first numbers from the results.

### Watch list from the pass of 2026-12-12

- The Scout's six bodies per 100 gold beat every other kind alone (matrix mean 100); cuts to its HP or damage flip its matchup with Chaff before they touch its matchups with tier 2.
- Chaff and Skirmishers are shut down by any armoured line: their opponents lose 7% to 13% of their value.
- Fast melee no longer beats Artillery when the Artillery has a line in front (berserker against artillery: 54%, and lower with any Artillery splash increase).
- A Shield army of equal gold loses to more shooters even with the barrier placed in front of them: the barrier soaks about what Sentinels of the same gold soak, and deals no damage.
- Techs that add 3 points or less against every reference: Taunt Aura, Cleave, Unstoppable, Death Throes, Frenzy, Expendable, Overdrive (every kind that has it), Dual Weapon, Flak Burst (it bursts where the rocket was shot down, near the Interceptors, rarely near enemies), Fortress Mode, Expand Barrier, and Armour, Hardened Frame or Range for the Ranger, Artillery, Sniper and Skirmisher. Charge, the Sniper's Stabilizer and Armour Pierce add a little against one reference only.
- The Berserker wins every one-kind matchup once the Scout is cut (matrix mean 100).

## Open questions

The proposals of 2026-12-12 are on a decision page for treemom; their question numbers are listed in [../open-questions.md](../open-questions.md) once they are recorded.

## Related

- [../balance/README.md](../balance/README.md): how an approved number change is made
- [../reference-balance.md](../reference-balance.md): the role of each kind and the intended counters
- [balance-parity.md](balance-parity.md)

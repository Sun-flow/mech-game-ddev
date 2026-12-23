---
title: Testing and balancing units and techs
topic: process
sources:
  - SPECS.md 13.5 (`mech-harness balance`), 12.1 to 12.4 (the numbers)
  - context/reference-balance.md (the role of each kind, the intended counters)
  - treemom's request in the project thread, 2026-12-12: a balance pass with test scenarios, simulations, DPS averages, matchup tendencies, and counters that work without shutting the other side down completely (Artillery against Interceptor)
updated: 2026-12-12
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

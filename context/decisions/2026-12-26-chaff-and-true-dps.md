---
title: The Chaff at the longer pace, the benchmark's length and the true DPS (Q478 to Q480)
topic: decision
sources:
  - treemom's answers on the decision page "Longer battles: three things to confirm", 2026-12-26
  - treemom, project thread, 2026-12-26 (four messages on the Chaff's numbers)
  - Measurements kept with the project's files as `balance/chaff-2026-12-26/summary.md`
updated: 2026-12-26
status: stable
---

# The Chaff at the longer pace, the benchmark's length and the true DPS (Q478 to Q480)

## Summary

treemom answered the three questions the longer battles of A253 left open.
The Chaff's damage becomes 45 and its move speed 100 (A257), for version 0.7.0; the Summoner stays as it is for now.
DPS and a level's gain in DPS show the true value (A258).
The benchmark runs become 60 seconds after version 0.7.0, not in it.

## Details

**Q479, the six newly missed counter checks.**
Her answer on the page: "let's fix chaff numbers, leave summoner alone for now and see how it looks. chaff can gain movement speed, which I think will help it a lot."
She asked there how many units a Summoner summons to start, and wrote: "since we lengthened the game, taking power out of the start for summoner is a good method."
She was told: 4 Thralls in a battle's first tick, then 4 every 7 seconds (R21.14).
That is an idea for the balance pass, not a decision: no number of the Summoner changes here.

On the Chaff, in the project thread the same day, in this order:
"chaff speed shouldn't increase by an insane amount. if more than 30% speed increase is required, let's add damage too rather than continuing to buff speed."
"let's take them to 100".
"bring damage to 60, speed to 100, and text numbers again."

The numbers were tested again as she asked, with the card balance pass's A256 merged in:

| Move speed / damage | Counter checks met, of 25 | Scouts against Chaff, Scouts' win % | Chaff against Skirmishers, win % | Snipers against Sentinels, win % | Chaff's worth per 100 gold in `balance mixes` | Kinds the Chaff beats alone, of 15 |
| --- | --- | --- | --- | --- | --- | --- |
| 75 / 30 | 18 | 75 | 54 | 41 | -3.3 | 8 |
| 100 / 30 | 21 | 16 | 100 | 66 | -2.8 | 10 |
| 100 / 45 | 21 | 0 | 100 | 66 | -1.7 | 13 |
| 100 / 50 | 21 | 0 | 100 | 66 | -0.3 | 13 |
| 100 / 60 | 21 | 0 | 100 | 66 | +0.5 | 13 |

With that table before her she chose: "let's try out 45 damage on chaff, with 100 speed. ship it for 0.7.0".

Speed alone brings back the three checks with Chaff in them; the damage is what brings the Chaff's worth in mixed armies to the middle.
From 45 damage up the Chaff alone, at equal gold, also beats the Dragoon, the Berserker and the Echo, and loses only to the Sentinel and the Bruiser; she was told so with the table.
The four checks still missed are the Summoner's three (`striker-v-summoner`, `echo-v-summoner`, `summoner-v-sniper`) and `dragoon-v-ranger`; they stay known misses until the balance pass.

Ours, hers to change: the AI's counter table (section 12.16, ten numbers) and tech worths (section 12.19) were filled again from the same runs.

**Q478, the benchmark's length.**
She chose "60 seconds after 0.7.0": version 0.7.0 ships on the runs of 900 ticks of `SPECS.md` 9.3, and afterwards the runs become 1,800 ticks with the work that makes battles of many Summoners cheaper to compute.
It is in `context/todo.md` under "Later".

**Q480, a level's gain in DPS.**
She chose "Shown numbers add up" and wrote: "add the true value, not the simplified value".
Our reading, hers to change: both are met by writing DPS with up to three decimals, as attacks per second is written since A253, and by taking the gain before rounding.
A Striker's pack at level 1 then shows "131.25" and "+131.25", and "262.5" at level 2; the only base value with three decimals is the Ranger's 69.375.

## Open questions

None.

## Related

- [The longer battles and larger boards](2026-12-25-longer-battles-and-larger-boards.md)
- [Balance entry](../balance/2026-12-26-chaff-damage-and-speed.md)

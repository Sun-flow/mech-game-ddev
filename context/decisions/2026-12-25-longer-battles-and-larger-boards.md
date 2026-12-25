---
title: treemom's choice for longer battles, all actions take twice as long, and larger boards
topic: decision
sources:
  - treemom, project chat, 2026-12-25 07:43 UTC ("matches end very quickly ...")
  - treemom, project thread, 2026-12-25 07:52 UTC ("my goal is to increase the amount of ticks a round takes ...")
  - treemom, project thread, 2026-12-25 09:06 UTC ("anything measured in seconds should gain here ...")
  - treemom, project thread, 2026-12-25 09:08 UTC ("i dont want to implement a gap in the board ...")
  - treemom, decision card "Choose how battles get longer in the simulation", 2026-12-25 09:09 UTC
  - treemom, decision card "Should 0.7.0 wait for the longer battles and bigger boards?", 2026-12-25 09:09 UTC
updated: 2026-12-25
status: stable
---

# Longer battles and larger boards

## Summary

treemom found that "due to battle speed, matches end very quickly", and wants a battle to last more ticks of the simulation, so that speeding it up on screen is a player's choice.
She chose "All actions take 2x as long": every kind's move speed, projectile speed and attacks per second are half of what they were, and the longest battle is twice as long (A253).
Everything measured in ticks or seconds stays as it is and so gains, on purpose.
The boards of the duel, the free-for-all and the round robin grow by about 40% in both directions, with no gap between the deploy zones, and version 0.7.0 waits for this change.

## Details

- **What she asked for.** First, in the project chat: "due to battle speed, matches end very quickly. could we lower the default speed of the game, making it so that boosting time is more useful to players?"
  That was first read as playback speed, a 0.5x button, which is not what she meant and was set aside.
  Her correction: the battle speed is only "a representation of simulation speed", and "my goal is to increase the amount of ticks a round takes, by increasing the length of time that actions take. for instance, expanding the base board to include significantly more points (so that units have to travel farther), reducing movement speed across the board (so units take longer to move between engagements) and reducing shot speed (so that the battle plays out more slowly from the code perspective, and players can speed it up at will visually)."
- **What was measured before she chose.** Forty matches of Hard against Hard, the matrix and the counter suite of `mech-harness balance`, for each lever alone and together; the results are kept with the project's files as `balance/battle-length-2026-12-25/summary.md`.
  A battle of median length lasted 22 s.
  A larger board alone adds no travel, because the two deploy zones meet at the middle line.
  A gap between the zones or slower movement alone favours ranged kinds; slower attacks alone favour melee and armour.
  Movement, shots and attack pace slowed by one factor leave the matchups nearly as they are.
- **Her choice of factor.** On the card she chose "All actions take 2x as long" over 1.5x, over a gap between the zones and over her three levers without attack pace.
  Built as: the attacks per second, the projectile speed and the move speed of every row of section 12.1 are halved exactly, and so are the three numbers techs add as amounts and not as ratios: Rapid Fire's and Frenzy's attacks per second and the projectile speed Ranged Spawns gives a Thrall.
  The longest battle a lobby starts at goes from 90 s to 3 min, and a host's choices from 90 s, 2 min and 3 min to 3 min, 4 min and 6 min.
  Ours, and hers to change: halving the tech amounts, and doubling all three choices of the longest battle.
- **Effects in seconds.** Asked whether the Summoner's 7 s, poison, burn, freeze, Regeneration and the timers of cards should stretch too, she wrote: "anything measured in seconds should gain here, that's intended. this will allow us better balance and let matches become more interesting."
  So nothing measured in ticks changes: the Summoner still summons every 210 ticks, and summons twice as many groups in a battle of twice the length.
  Measured at half pace with the Summoner at 7 s: a battle of median length lasts about 43 s; alone, a Summoner pack then beats Rangers, Snipers, Dragoons, Interceptors and Echoes it lost to; the counter suite's `echo-v-summoner` and `scout-loses-to-chaff` fail.
  These are consequences of her choice, to be looked at in the balance passes that follow.
- **The boards.** "i dont want to implement a gap in the board. even if it wont help with time, i'd like to expand the default size of the board by about 40% in both dimensions. Propagate this updated board size to all boards in ffa, round-robin, and duel".
  Built as 25/18 of the old size, about 39%: the duel arena and each board of the round robin 2,000 x 3,500 (from 1,440 x 2,520), the free-for-all 4,000 x 4,000 (from 2,880 x 2,880), deploy zones scaled exactly, and each wall's centre and half extents scaled and set to the nearest 5.
  Ours: 25/18 in place of 7/5, which keeps every arena's size a multiple of the distance field's cell of 10; setting the walls to the nearest 5; `test-8`, which only tests use, keeps its size.
- **What followed from it, all ours.** Attack rates are shown with up to three decimals, as 0.625 needs them.
  The distance field is filled by passes down and up the grid, which gives the values of R8.2 at less cost on the larger arenas.
  The AI's counter table and its tech worths are filled again from the measurements at the new pace.
  The benchmark runs stay 900 ticks, and the benchmark scenarios' golden runs go from 300 ticks to 600.
- **The release.** On the card "Should 0.7.0 wait for the longer battles and bigger boards?" she chose "Wait for longer battles".

## Open questions

Q478 to Q480, in `context/open-questions/longer-battles.md`: the benchmark runs' length, the counter checks newly missed, and how a level's gain in DPS is rounded.

## Related

- The balance entry of 2026-12-25 in `context/balance/`, added with the data tables.
- [bigger arenas, A140](../log/2026-12-14-1447-bigger-arenas-and-zoom.md)
- [balance testing](../design/balance-testing.md)

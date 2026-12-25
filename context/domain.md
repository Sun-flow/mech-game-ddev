# Domain

The entities of the game, how they relate, and the consistency rules that any example, test fixture or hard-coded data must satisfy.
It describes the game as it stands at the baseline plus what the brief fixes; the design phase may change entities, and this file changes with the decisions.
Numbers live in the `SPECS.md` data tables once it exists; until then the baseline code is the reference (Q3).

## Entities

| Entity | What it is | Belongs to / refers to |
| --- | --- | --- |
| Match | One game between 2 to 8 players (2 in the first milestone), played as rounds until a winner is decided. | Has players, match settings, rounds |
| Match settings | Choices the host makes before the match (for example terrain, draft/ban). The same for every player. | Match |
| Client settings | Choices a player makes for their own machine (display mode, interface scale, key bindings, reduced motion). Never affect the simulation. | One player's installation |
| Player | A participant with a canonical player ID, a team ID, a display name, a colour, life points (LP), gold, purchased techs, placed packs and a deploy zone. | Match |
| Team | One or more players who win or lose together. In a 1v1 each player is their own team. | Match |
| Round | One planning phase followed by one battle and a result. Numbered from 1. | Match |
| Phase | A state of the match flow (lobby, draft/ban, build, waiting, battle, round result, game over). | Match |
| Unit kind | One of the 17 kinds, 16 with a pack and the spawned Thrall, with its base stats and shape. | Data table |
| Pack | The purchasable form of a unit kind: a grid of rows x columns units for a gold cost. One pack per kind that can be bought. | Unit kind |
| Placed pack | A pack a player has bought and positioned in their deploy zone, with its rotation, the round it was placed, and the IDs of its units. Locked once its round's battle starts, but for the moves and sells of `SPECS.md` R20.23 and R20.24. | Player, pack |
| Unit | One simulated entity in a battle, with an ID, a kind, an owner, stats after techs, and state (position, HP, target, cooldowns, timers). | Placed pack (or spawned in battle), player |
| Tech | An upgrade a player buys for one unit kind. Either changes stats at spawn or changes behaviour in combat. | Unit kind, player |
| Projectile | A shot in flight, with an owner, damage, position and velocity. | Unit that fired it |
| Obstacle | Terrain in the arena: a wall, or destructible cover owned by a player. | Arena, round |
| Arena | The battlefield, with its size, deploy zones and obstacles. | Match |
| Deploy zone | The part of the arena where one player may place packs. | Player, arena |
| Simulation state | Everything that determines the outcome of a battle: units, projectiles, obstacles, the random generator, the tick counter. | Battle |
| State digest | A hash of the simulation state at a tick, compared between clients. | Simulation state |
| Result | The outcome of a round or match: winner, the LP change for each player, and the digest that backs it. | Round or match |
| Log event | One structured record of something that happened, carrying match, round, tick and player ID where they apply. | Match |

## Consistency rules

Any data, example or fixture must satisfy all of these.

1. **Player IDs are canonical.** Every reference to a player is by player ID.
   No data is keyed by "local", "opponent", "host", "guest" or list position.
   A match has 2 to 8 distinct player IDs.
2. **Unit IDs are unique within a match** and are assigned by the owning player's client.
   A unit's owner never changes.
3. **Sixteen unit kinds have a pack**, named Striker, Sentinel, Ranger, Scout, Bruiser, Artillery, Chaff, Sniper, Skirmisher, Dragoon, Berserker, Shield, Interceptor, Echo, Seeder, Summoner (Q1; the Echo from `SPECS.md` 17.4, the Seeder from 17.9, the Summoner from 21.7).
   Each has exactly one pack.
   **One kind, the Thrall, is spawned:** it has no pack and exists only in a battle, summoned by a Summoner (`SPECS.md` R21.13).
   A unit of any kind can also appear in a battle as a copy made by Necromancy (R21.16).
4. **Pack size = rows x columns**, at least 1.
   A placed pack lists exactly that many unit IDs.
5. **Tier = pack cost / 100** and is 1, 2 or 3.
   Pack cost is a multiple of 100.
6. **Value of one unit = pack cost / pack size, rounded down** to a whole number of gold.
7. **A tech lists the unit kinds it applies to;** a player can own a tech only for a kind on that list, and at most once per kind, or up to three times for a tech with levels (`SPECS.md` R8.1).
8. **Tech cost for a kind = 200 + 200 x (techs and tech levels already owned for that kind).**
9. **A unit's stats = its kind's base stats with its owner's techs for that kind applied,** in purchase order, and then its owner's held reinforcement cards, in the order taken (R20.19).
   Nothing else changes stats at spawn.
   A Thrall's are its row with its owner's techs and cards for the Summoner (`SPECS.md` R21.13), and Soul Link changes a spawn's maximum HP, armour and damage in battle (R21.19).
10. **Melee means projectile "none", with projectile speed 0.** An instant shot (the Sniper's) also has speed 0 and is ranged.
    So has the Summoner's "summon", which is ranged and attacks nothing (R21.12).
    A kind with a minimum range has minimum range < attack range.
11. **HP is between 0 and max HP.** A unit with 0 HP is not alive.
    The exception is a reviving unit (`SPECS.md` R21.6): a Berserker that has fallen under Undying is alive with 0 HP while its HP rises again.
    A dead unit never acts.
12. **Gold never goes negative.** Gold at the start of round n = unspent gold + the match's gold per round x n (200 x n to start; `SPECS.md` 4.4).
13. **LP starts at the match's starting life points (3,000 to start) and only falls.** A player with LP at or below 0 is out; the match ends when one team remains.
    When every remaining team reaches 0 in the same round, the match is a draw: no winner is recorded (Q35).
14. **Round damage:** the losing side loses LP equal to the summed unit value (rule 6) of the winner's surviving units.
15. **Every placed pack lies wholly inside its owner's deploy zone** and overlaps no other pack of that player.
16. **A banned kind is absent from every player's purchases** in that match.
17. **For the same inputs, every client's simulation state and result are identical** at every tick.
    Anything that is not part of the inputs or the simulation state (camera, settings, frame rate, wall-clock time) must not change it.
18. **No example uses a real person's name or details.** Use "Player 1", "Player 2" or obviously invented names.

Rules 5, 6, 8 and 12 to 14 state the baseline values; if treemom changes a number, the rule's form stays and the number follows the data table.

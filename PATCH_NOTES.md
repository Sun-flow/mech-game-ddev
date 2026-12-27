# Patch notes

What changed for players in each version of Mech Game Dev, newest first. How to install and play is in [README.md](README.md).

How these notes are kept:

- One section per release, headed `## VERSION (YYYY-MM-DD)`. VERSION is the game's version, the one shown on the main menu, and the date is the day the release was built.
- Changes wait in [patch-notes/](patch-notes/README.md), one file per merged piece of work. When a release is built, `context/release.py prepare` gathers them into a new section with its version and date. The **Unreleased** rows below, written before 2026-12-19, join that section too; no new row goes there.
- One row per change a player can see or feel, in players' words. Type is one of **New**, **Changed**, **Fixed** or **Removed**. Area is one of **Match**, **Units**, **Techs**, **Balance**, **Online**, **Controls**, **Camera**, **Screens**, **Settings**, **Performance**, **Install**, **Audio**.
- **Balance** rows give the old and the new value, for example "Sniper damage 300 to 280".
- **Known issues** lists what a player may run into in that version, with a way around it where there is one. An issue that is fixed later gets a **Fixed** row in that later version.
- Changes nobody can see while playing (code, tests, tools for developers) are left out.

## 0.7.0 (2026-12-27)

Playtest 3, AI levels, reinforcement cards, new techs, the Summoner, and longer battles on bigger boards. Every player in a match needs 0.7.0.

| Type | Area | Change |
| --- | --- | --- |
| New | Match | Each AI seat has a difficulty: Easy, Medium or Hard. The host picks it on the seat in the lobby, and a free-for-all or round robin can mix them. A new AI seat starts at the difficulty you last chose. |
| New | Screens | On the Build screen a row of small tiles above a pack's name shows the techs its owner has for that kind of unit, one tile per tech, for your packs and your opponents'. A tech at level 2 or 3 has two or three short bars under its tile. |
| New | Settings | "Pack names" on the Interface page, on to start with. Turn it off and the Build screen writes a pack's name only while you point at the pack, select it or move it; levels and techs still show. |
| New | Screens | Resting the pointer on a stat in a pack's info box shows a card that says what the stat means, with an example for armour. |
| New | Screens | In the Units guide each stat line shows the same card, and a new list "What the stats mean" at the end of every kind explains all twelve stats. |
| New | Techs | Right click a tech you bought this round to sell it again: the gold comes back, and your other techs for that kind are priced again. The tile shows a small dot while it can be sold, and its card says how much gold you get. |
| New | Units | Right click Level up on a pack you levelled this round to take the level back for what it cost. |
| New | Controls | With the keyboard on a tech tile or on Level up, the Sell key (Z) sells that purchase instead of the selected packs. |
| New | Screens | A timer's last 15 seconds show a large "Time is running out" countdown in the middle of the screen for 3 seconds, which then shrinks into the upper right corner. The setting "Timer alert" (Interface) turns it off. It also shows on the Draft/ban screen. |
| New | Screens | Game over shows "Spending": for each player a bar per round of everything spent so far, split into units, techs and levels. It replaces "Tech share". |
| New | Screens | The Round result shows under each player what they spent in the round on units, techs and levels. |
| New | Screens | The damage charts on the Round result and on Game over can show damage dealt, damage soaked or kills: choose "Dealt", "Soaked" or "Kills" above the chart. |
| New | Techs | Chaff Bay, a tech for the Sentinel: when a Sentinel dies, 5 Chaff appear where it stood and fight for its owner. A Sentinel with more maximum HP leaves more: 10 at level 2, 15 at level 3. |
| New | Screens | The Feedback screen has three forms: "Your experience", which it opens on, "Balance and units" and "Report a problem". Each keeps its own answers while the screen is open. |
| New | Screens | "Your experience" asks for six ratings, what you enjoyed, what frustrated or confused you, anything specific, and what you would like added or changed. |
| New | Screens | "Balance and units" lets you tick the units that felt too strong and too weak, and say why and what you would change. |
| New | Screens | Send uploads your feedback to the game's developers and keeps a copy on your disk. Nothing is sent until you press Send. "Save only" saves the file as before, and you can still send it yourself. |
| New | Screens | A tutorial: a real match against the Easy AI in which a panel walks you through fourteen steps: the camera, buying a round's packs, selecting, grabbing, placing and turning them, then techs and levels. Three of the steps are checklists that tick off each control as you try it, in any order. It has a button of its own on the main menu, which also offers it at the first start until you play it or press "Not now". You can skip any step, or leave at any time. |
| New | Controls | On the Build screen a right click on the field deselects, on a pack too. A drag with the right button still moves the camera. |
| New | Controls | While you are grabbing packs, a right click puts them back where they were, as Escape does. |
| New | Controls | A middle click turns the packs you are grabbing or dragging, as R does. |
| New | Techs | Final Stand, a tech for the Berserker: the first time it falls to 30% of its HP, nothing can target or damage it for 2 seconds and shots pass through it. It keeps fighting. |
| New | Techs | Undying, a tech for the Berserker: the first time it would die it freezes for 2 seconds instead, out of reach, while its HP rises to 30%. It then fights on, at double move speed for 6 seconds. |
| New | Techs | Retribution, a tech for the Berserker: when an enemy within its reach strikes it, it has a 30% chance to strike back at once. |
| New | Techs | Toxic Skin, a tech for the Bruiser: each enemy that strikes it, from any distance, has a 50% chance to gain a stack of poison. |
| New | Techs | Bulk Up, a tech for the Bruiser: the first time it falls to half its HP, for 10 seconds it takes 30% less damage, heals 20 HP a second and deals 30 more damage. |
| New | Match | Reinforcement cards: from round 2 on, every build phase offers four cards, the same four to every player. Take one and pay its cost, or skip them all for 50 gold. |
| New | Techs | Elusive, a tech for the Scout: each attack adds 2% to its chance to dodge a shot or a melee blow aimed at it. The seventh attack shrouds it: it dodges the next one for certain, and the count starts again. |
| New | Techs | Regeneration, a tech for the Bruiser, the Sentinel, the Dragoon and the Seeder: it heals 4% of its maximum HP a second, the Sentinel 2%, all the time. |
| New | Units | Fifteen variant cards, one for each unit, change how your units of that kind fight for the rest of the match: they shred armour, mark a target to take more damage, chill until it freezes, set it burning, slow it, or leave toxic or burning ground behind. |
| New | Units | Toxic ground gives whatever stands on it a stack of poison each second, your own units included. |
| New | Match | Cards that drop packs: they arrive in your deploy zone at once, some already at level 2 or 3, and you place them like packs you bought. |
| New | Match | Cards for your economy: cheaper packs, techs and levels, extra gold each round or after a battle, and Bulk Order, which gives a free copy of every third tier 1 pack you buy. |
| New | Match | Cards that give packs experience or levels, and cards that give or raise a tech. |
| New | Match | Eight cards change the units of one kind for the rest of the match, those you already own included: Reinforced, Swift, Sharpened, Extended, Rapid, Improved, Plated and Mass-Produced. |
| New | Match | Eleven cards change your whole army: Forced March, Hardened Army, Munitions, Combined Arms and Spearhead raise its stats; Opening Volley, Deployment Shields, Adrenaline, Last Stand, Field Repairs and Attrition Doctrine act during a battle. |
| New | Match | Reinforcement cards that change how you deploy: more packs per round, moving packs from earlier rounds, two more sells per round, and beacons that lead the units around them along a path you draw. |
| New | Units | Once a round you can sell any one of your packs, also one from an earlier round, for the gold you paid for it and its levels. |
| New | Screens | The Build screen shows the round's four reinforcement cards over the top of the field, with Skip beside them. Click a card to take it and again to put it back; once you have chosen and buy something, the panel folds to a small tab. |
| New | Controls | C folds and opens the reinforcement cards. The key can be changed in Settings. |
| New | Screens | Packs that a card drops show on the Build screen as soon as you take the card, with an arrow before their name, and you move, turn and sell them like packs you bought. |
| New | Controls | A Sell button at the lower left of the field shows what each of your packs is worth; click one to sell it. X sells the selected pack. A pack's info box has Sell too, and Refund for one bought this round. |
| New | Controls | Drag a pack you bought this round back onto the shop to refund it. |
| New | Screens | With a beacon card you draw the path on the field: click the start, the bend and the end. A band shows the way your units will go, and stays faintly visible in the battle. |
| New | Screens | Every player's cards show beside their name. Point at one to read it. |
| New | Screens | The Round result and Game over screens show what was spent on reinforcements and the gold they gave. |
| New | Screens | The Units guide has a page with every reinforcement card, its cost and the first round it is offered in. |
| New | Match | The host can turn the reinforcement cards off, under More settings. |
| New | Techs | The new techs show on the field: a dashed outline while nothing can hit a unit, a health bar that fills while it comes back, two arrows behind a hastened Berserker, a dotted ring round a shrouded Scout and a second outline on a bulked up Bruiser. |
| New | Techs | The unit card names the new states: Intangible, Reviving, Elusive with its count, Shrouded, Bulked up, Haste and Regenerating. |
| New | Match | The AI takes reinforcement cards too. Easy picks one at random and skips three times in ten; Medium and Hard take the card that is worth the most for its cost, skip when nothing beats the 50 gold, and buy more of the units their cards strengthen. It keeps at least 200 gold for its army, and it never takes the cards that move or sell packs or draw a beacon. |
| New | Techs | Necromancy, a tech for the Summoner: each unit that dies within its range, friend or foe, gives it soul essence. At 15, the next unit to die there rises again on its side. A risen unit rises only once. |
| New | Techs | Acidic Retort, a tech for the Summoner: a Thrall or a risen unit that dies explodes for 100 damage within 60 and leaves acid for 6 seconds. Any unit on the acid has half its armour and takes 20% more damage. |
| New | Techs | Healing Spawns, a tech for the Summoner: a Thrall or a risen unit that dies heals allies within 60 by its maximum HP. |
| New | Units | The Summoner, a tier 3 unit for 300 gold. It never attacks: it summons 4 Thralls, melee fighters with 400 HP and 120 damage each, at the start of a battle and every 7 seconds after. Its Thralls share its level, stat techs and stat cards. |
| New | Techs | Ranged Spawns, a tech for the Summoner: its Thralls shoot from 140 away. |
| New | Techs | Soul Link, a tech for the Summoner: each summoned unit has 5% more HP, armour and damage for every other one of yours alive. |
| New | Match | You can rename a match file as you like: it stays in the Replays list as long as its name ends in `.mgm`, and a file you gave your own name is never deleted by the game. |
| New | Match | You can sort saved matches into folders of your own inside `matches/kept`: the Replays list shows them under the folder's name. |
| New | Match | The AI buys, places and levels the Summoner, and knows which units beat it. |
| Changed | Match | The AI at Medium and Hard places its packs wide, in rows by role and as one group facing your army, sends fast units down a flank against unguarded long-range packs, and buys units that counter the army you fielded last round. |
| Changed | Match | The AI at Easy turns its packs wide instead of leaving them as deep columns. |
| Changed | Online | Every player in a match needs this version. |
| Changed | Screens | A pack's label on the Build screen no longer shows the round the pack was bought ("R1", "R2"). |
| Changed | Screens | After Lock in the Build screen keeps everything it showed: you can still point at shop items and packs, select packs and read their info box, techs and range circles. The controls that buy, move or sell are faded, and trying one says "Locked in". |
| Changed | Screens | The timer's warning in the top bar starts at 0:15. |
| Changed | Screens | The info box no longer says in which round a pack was bought. |
| Changed | Units | An Echo pack is one Echo instead of two, and the pack is named "Echo". It still costs 200 gold. |
| Changed | Balance | Echo HP 700 to 1,800. |
| Changed | Balance | Echo damage 160 to 280. |
| Changed | Balance | Echo attacks per second 0.6 to 0.5: 1.0 before every unit's speeds were halved. |
| Changed | Balance | Echo splash radius 15 to 25. |
| Changed | Screens | "Report a problem" holds only the four kinds of problem and no ratings. After a crash, the offer to send feedback opens on it. |
| Changed | Balance | Dragoon range 150 to 120. |
| Changed | Balance | Echo range 280 to 200. |
| Changed | Balance | Artillery range 450 to 400. Its minimum range stays 150. |
| Changed | Controls | Several packs turned together now turn as one block around the middle of the group, and keep their places next to one another. Before, each turned on its own spot, so packs side by side could not turn. A turn with no room now says so. |
| Changed | Match | The AI at Medium and Hard stands each ranged unit as far back as its range lets it: Dragoons just behind the front, then Strikers and Skirmishers, the Echo, the Seeder, Interceptors, Rangers, Artillery and Snipers at the back. Before, most ranged units shared one row. |
| Changed | Match | The AI no longer treats the Echo as a long-range unit to flank; it flanks unguarded units with a range of 250 or more. |
| Changed | Match | The AI at Medium and Hard leaves more space between its layers: each ranged unit stands a quarter further behind the front than before. |
| Changed | Match | The AI at Medium and Hard no longer stands a layer on one line: each pack stands up to 30 deeper than its layer's line, by chance. |
| Changed | Match | The AI at Medium and Hard stands a unit that can buy the Range tech as far back as its range with the tech, before it has bought it. |
| Changed | Units | Giving back a pack, tech or level you bought this round is now called Refund, and has no limit. |
| Changed | Screens | Clicking Mode or Terrain walls opens a list of all their values. |
| Changed | Screens | The Draft/ban screen has larger cards, in rows centred on the screen. |
| Changed | Techs | A tech's text says what it does for the unit you are looking at, and no longer lists other units: Splash did. |
| Changed | Techs | Death Throes: a Berserker killed by another Berserker's explosion now explodes too. It hurts enemies only, so a chain needs both sides to have the tech. |
| Changed | Match | A recorded match's file is named by who played, the mode, the date and the game's version, for example `rikuriku-Zob_duel_2026-12-21_v0.7.0.mgm`; a second match of the same players that day gets its start time too. |
| Changed | Screens | On Linux, "Send on GitHub" tries more ways to open your browser before it says it could not. |
| Changed | Match | Field Research: each tech you buy uses one card, so a second card waits for your next tech. |
| Changed | Match | Heavy Drop's free tech is one that would cost you 400 or less, as Prototype's is. |
| Changed | Match | Consolation Fund is not offered in a free-for-all, where it never paid. |
| Changed | Match | Clearer card texts: toxic and burning ground from cards hits your own units too, Elite says what its packs cost, and burn cards say how much they burn. |
| Changed | Screens | Send compresses your feedback file first, so several times more logs fit before it is too large to send. The copy saved on your computer stays as it was. |
| Changed | Match | In a free-for-all the AI at Medium and Hard looks at every player's army when it places its own, not only at the player opposite. |
| Changed | Match | The AI at Easy no longer stops buying units early in a round: it uses the packs it may buy while it has the gold. |
| Changed | Match | The AI at Medium and Hard chooses its level-ups and techs by what they are worth for their price, with some chance in the choice: Medium among its five best options, Hard among its three best. It buys at most two techs a round, and keeps its gold when nothing is worth it. |
| Changed | Balance | Every unit attacks, moves and fires its shots at half the speed it had, so a battle lasts about twice as long: attacks per second, projectile speed and move speed of every unit are halved, for example the Striker's 1.25 attacks per second to 0.625 and its move speed 140 to 70. Speed a battle up with the speed buttons when you want it faster. |
| Changed | Balance | Everything counted in seconds stays as it was and so counts for more in a battle: poison, burn, slow and freeze times, Regeneration, Entrench, and the Summoner, which still summons a group every 7 seconds. |
| Changed | Balance | Rapid Fire adds 0.2 attacks per second, from 0.4, and 0.1 for each later level, from 0.2; Frenzy adds 0.25, from 0.5, and 0.125 for each later level, from 0.25; a Thrall's shot with Ranged Spawns flies at 175, from 350. |
| Changed | Match | Every arena is about 40% longer and wider: the duel's and the round robin's boards are 2,000 x 3,500, from 1,440 x 2,520, and the free-for-all's is 4,000 x 4,000, from 2,880 x 2,880. Deploy zones and walls grew with them. |
| Changed | Match | The longest battle is 3 minutes to start, from 90 seconds, and a host can choose 3, 4 or 6 minutes, from 90 seconds, 2 or 3 minutes. A longest battle of 90 seconds or 2 minutes remembered from an earlier version becomes 3 minutes. |
| Changed | Screens | Attack rates are shown with up to three decimals, for example 0.625. |
| Changed | Balance | Chaff are faster and hit harder, so that they keep their place in the longer battles: move speed 100, from 75, and damage 45, from 30. |
| Changed | Screens | DPS shows its exact value with up to three decimals, for example 131.25 for Strikers, and the gain a level adds is the exact gain, "+131.25", where it could read "+131.2" before. |
| Changed | Balance | A burning unit takes 30 damage a second, up from 20. The Skirmisher's Incendiary Rounds sets units burning. |
| Fixed | Controls | The keys that step through packs and toggle the grid work while you wait after Lock in. |
| Fixed | Screens | On Windows, "Send on GitHub" opens the issue page in your browser. It opened a File Explorer window. |
| Fixed | Controls | Packs dragged with the left button no longer stay stuck to the cursor when another mouse button is let go during the drag. |
| Fixed | Screens | In a lobby you host, an AI seat's level control no longer lies over READY: it has a line of its own under the seat. |
| Fixed | Screens | A new match shows the shop from its top again. Before, it kept the place the last match had scrolled it to. |
| Removed | Settings | The lobby's "AI builder" setting (Random, Counter-picking). The difficulty on each AI seat replaces it. |

### Known issues

The known issues of 0.6.1 still apply. Also:

| Area | Issue | Workaround |
| --- | --- | --- |
| Online | A 0.6.1 player and a 0.7.0 player cannot play each other. | Both download 0.7.0. |
| Screens | Replays saved by 0.6.1 are listed but cannot be watched. | None. |
| Match | Easy is much weaker than Medium: it won no match of 20 against it. | None. |
| Balance | Four matchups do not go as intended yet: Dragoons lose to Rangers, the Summoner beats the Echo and holds even against Strikers, and it loses nothing against Snipers. | None. |
| Screens | Send needs a direct internet connection: behind a proxy it reads "Could not send it". | Press "Send on GitHub" or "Send it myself" on that message. |
| Screens | A feedback file is compressed before it is sent, so about 25 MB of ticked logs fit; one still over 8 MB compressed is saved but not sent. | Untick a log and press Send again, or send the file yourself. |
| Screens | In a small window with the interface scale above about 110%, the Round result can cover the buttons of the tutorial's panel. | Press Continue, or reach the buttons with Tab. |

## 0.6.1 (2026-12-21)

A small update after playtest 3: a pack's level and its level-up arrow show on the field, levelled units have a coloured outline in battle, and you can change your name in the lobby. This version cannot join a match with 0.6.0. Every player in a match needs 0.6.1.

| Type | Area | Change |
| --- | --- | --- |
| New | Screens | On the Build screen the label above a pack shows its level as a row of diamonds, two at level 2 up to five at level 5, and as "Lv 6" from level 6, for your packs and your opponents'. |
| New | Screens | On the Build screen a green upward arrow at the end of a pack's label says the pack has the experience to level up. |
| New | Screens | In battle a unit of level 2 or more has a coloured outline: silver at level 2, gold at level 3 and ruby red from level 4. |
| New | Screens | You can change your display name in the lobby: your own seat holds it in a text field. Type a new name and press Enter, or click elsewhere, and everyone in the lobby sees it; Escape puts the old name back. The game keeps the new name for next time. Every player in a match needs this version. |
| Changed | Screens | A unit is never drawn smaller than 3 pixels in radius, so a far zoom still shows every unit. |

### Known issues

The known issues of 0.6.0 still apply. Also:

| Area | Issue | Workaround |
| --- | --- | --- |
| Online | A 0.6.0 player and a 0.6.1 player cannot play each other. | Both download 0.6.1. |
| Screens | Replays saved by 0.6.0 are listed but cannot be watched. | None. |

## 0.6.0 (2026-12-21)

Playtest 2: unit levels and experience, three-level techs, two new units (the Echo and the Seeder), poison, burning and ground effects, a smaller info box, and a balance pass. Every player in a match needs 0.6.0.

| Type | Area | Change |
| --- | --- | --- |
| New | Screens | On the Build screen your units face the enemy they will aim at first, and a selected pack, yours or an opponent's, draws dashed arrows to the packs it will aim at; a thicker arrow means more of its units. |
| New | Units | The Sniper's shot is instant: it lands the moment the Sniper fires, with nothing in flight, shown as a thin line in the Sniper's colour. A barrier in the way still stops it, an evading Scout can still dodge it, and it never hits the units between the Sniper and its target. |
| New | Units | A Ranger's shot passes through the first unit it hits and goes on to the next one, which takes 70% of its damage. |
| New | Techs | Eleven techs can be bought up to three times for a unit kind: Range, Armour, Splash, Hardened Frame, Overdrive, High-Caliber, Rapid Fire, Frenzy, Expand Barrier, Blast Radius and Fortify. The second and the third purchase each add half of what the first did: Range gives +40, then +20 and +20; Hardened Frame gives 20% more HP, then 10% and 10%. Each purchase costs 200 more than the one before for that kind, as any tech does. Every other tech is still bought once. |
| New | Units | A new unit, the Echo: tier 2, a pack of 2 for 200 gold. Its slow pulse bursts over a small area when it hits, which clears Chaff and Skirmishers from behind a front line; it fires only three shots every five seconds, so sturdy or fast units beat it. Interceptors do not shoot its pulse down. |
| New | Techs | The Echo can buy Range, Armour, Hardened Frame, High-Caliber, Slow Shells and a new tech, Aftershock: one second after its shot bursts, a second blast in the same area deals half the shot's damage. |
| New | Match | Every player starts with 100 extra gold, so round 1 has 300. The host can set Starting gold to 0, 100 or 200 under More settings in the lobby. |
| New | Units | Packs earn experience from kills and assists. A pack with enough experience can be levelled for its cost: level 2 doubles its units' HP, damage and armour, level 3 triples them. The AI levels its packs too. |
| New | Techs | Toxin, a Ranger tech: each unit its shot hits has a 50% chance to gain a stack of poison. A stack takes 2% of the unit's maximum HP a second, whatever its armour; up to 5 stacks add up, and they last 4 seconds from the newest. A unit that dies of it counts as the Ranger's kill. |
| New | Techs | Incendiary Rounds, a Skirmisher tech: each hit has a 30% chance to set the unit burning, which takes 20 HP a second for 3 seconds, whatever its armour. A new burn starts the 3 seconds again; burns do not add up. |
| New | Screens | A poisoned unit shows a small triangle pointing down at the left end of its health bar, and a burning unit a small chevron pointing up at the right end. |
| New | Screens | The info box: select a pack on the Build screen and a box in the lower right corner of the field shows its kind and unit count, the round it was bought, its level with an experience bar, its stats as small icons with numbers (hover an icon for its name), its damage and kills last round and in the match, and one tile for each of its kind's techs. It replaces the panel that sat at the bottom of the field. |
| New | Screens | Level up is a button in the info box: it shows the price and is faded until the pack has enough experience and you have the gold. |
| New | Screens | Select an opponent's pack to see its level, its stats with its techs counted, its damage and kills, and the techs its owner has bought for that kind. |
| New | Screens | In a battle, a unit's card shows its level and a line with its whole pack's damage and kills, this round and in the match, for your units and your opponents'. |
| New | Screens | The info box shows DPS next to damage and attacks per second. |
| New | Screens | Hovering Level up shows what the level would add to each stat, as "+N" in green. |
| New | Screens | A row of diamonds beside "Lv N" shows a pack's level, up to level 5. |
| New | Units | Every stat block (info box, shop, Units guide) shows projectile speed; the Sniper's reads "instant". DPS is in the shop's stat block and the Units guide too. |
| New | Units | The Seeder, a tier 2 pack of 2 for 200 gold, drawn as a semicircle. It deals no damage: every 4 seconds it launches a canister at a random enemy in its range of 220, and where the canister lands the ground slows every unit standing on it to half speed for 2 seconds, your own units too. It has 900 HP and fights from the middle of your army. |
| New | Techs | Incendiary Canisters, a Seeder tech: its ground burns, and a unit standing on it loses 40 HP a second, whatever its armour. It burns your own units as well, and those give no experience and count as no kill. |
| New | Techs | Cryo Canisters, a Seeder tech: a unit that has stood on its ground for 1.5 seconds is frozen for 0.75 seconds: it does not move or attack. |
| New | Techs | Twin Launch, a Seeder tech: each launch fires a second canister at a second enemy in range. |
| New | Techs | Wide Canisters, a Seeder tech with three levels: the ground's radius goes from 40 to 50, 55 and 60. |
| New | Techs | Lingering Ground, a Seeder tech with three levels: the ground lasts 4, 5 and 6 seconds. |
| New | Screens | A canister in flight and the ground it lays are drawn on the field, and a frozen unit shows a ring. In a battle, a unit's card names its statuses: Poison with its stacks, Burning, Frozen. |
| New | Screens | An Interceptor's card in battle shows its chance to shoot down the next rocket, as "Interception 60%". |
| Changed | Controls | The yellow focus ring, and the brighter outline of the focused button, show only once you use the keyboard (Tab, or the arrow keys or Enter on a menu); a mouse click hides them again. With "Arrow keys move packs" on they always show. |
| Changed | Settings | The interface scale goes up to 150% (it was 200%); a larger saved value becomes 150%. |
| Changed | Balance | Chaff HP 100 to 110. |
| Changed | Balance | Sentinel damage 100 to 85, and splash radius 20 to 12. |
| Changed | Balance | Bruiser splash radius 25 to 15. |
| Changed | Balance | Berserker damage 200 to 135, attacks per second 1.0 to 1.5, and splash radius 12 to 0: it hits one unit, faster. |
| Changed | Balance | Striker damage 220 to 210, range 200 to 160, and move speed 120 to 140. |
| Changed | Balance | Ranger damage 200 to 185. |
| Changed | Balance | Scout HP 350 to 340. |
| Changed | Balance | Artillery HP 800 to 850. |
| Changed | Balance | Dragoon HP 1,000 to 900. |
| Changed | Balance | Shield barrier HP 2,500 to 3,500. |
| Changed | Balance | The Splash tech: Sentinel and Bruiser splash radius +15 to +10; Berserker splash radius +15 to "becomes 12"; Artillery stays +15. |
| Changed | Balance | Overwhelm counts at most 10 to at most 6 other Chaff nearby, so it adds at most +18 damage instead of +30. |
| Changed | Units | Melee splash is weaker: the units around the one a Sentinel, Bruiser or Berserker hits take 70% of the blow, while the unit it aims at still takes all of it. Artillery shells still splash at full damage. |
| Changed | Techs | The AI opponent buys tech levels too. |
| Changed | Techs | Pierce lets a Ranger's shot pass through two more units, four in all; it loses 30% of its damage each time it passes through one. |
| Changed | Online | The online protocol changed: every player needs this version to play together. |
| Changed | Techs | The AI opponent can buy Toxin and Incendiary Rounds. |
| Changed | Screens | Techs are bought from the info box's tiles: hover or focus a tile for a card with what its next level does and its cost, and click it to buy. A tile shows I, II or III for the levels you own. |
| Changed | Screens | The shop's stat block shows a kind's stats as the same icons, three to a row. |
| Changed | Settings | Health bars choices are now Never, Impaired and Always. Impaired (it was "When damaged") also shows the bar of a poisoned or burning unit at full health. A saved "When damaged" choice becomes Impaired. |
| Changed | Screens | The stats in the info box and the shop's stat block are in a new order: damage, attacks per second and DPS first. |
| Changed | Screens | The Draft/ban screen, the shop and the Units guide list 15 kinds. The Seeder's damage and DPS show as a dash. With Health bars set to Impaired, a frozen unit shows its bar. |
| Changed | Units | The AI opponent can buy Seeders and their techs. |
| Changed | Match | In a match of three or more players, a player who disconnects during a battle is out at once, and the round still counts for everyone else. The round did not count for anybody. |
| Changed | Match | In a match of three or more players, a round in which a player's plan breaks the rules is fought without that player and counts. The round was skipped. |
| Changed | Screens | On the Result screen a player who lost no life points in the round reads "-0" where it read "no change". A round that does not count still reads "no change". |
| Changed | Screens | The Mute button of a muted player has a bright outline, like the Units icon while the guide is open. |
| Changed | Screens | On the Draft/ban screen the Seeder's damage shows as a dash, as it does in the shop and the Units guide. |
| Changed | Settings | The number settings (frame-rate cap, interface scale, camera speeds and easing) are sliders: drag for any value, or use Left and Right to change it by 1. |
| Changed | Units | Interceptors no longer shoot down every rocket. Each rocket an Interceptor shoots down lowers its chance for the next by 20 points, from 100% to no less than 20%, until the battle ends. A rocket it misses flies on and lands, and no Interceptor shoots at it again. |
| Changed | Screens | The Units guide's text for the Interceptor says that its interception fades. |
| Fixed | Controls | Pressing Apply in Settings moves the keyboard focus to Back, and Save match file keeps it, instead of losing it. |
| Fixed | Screens | Pack names on the Build field no longer draw over each other: a crowded label moves up, or hides when there is no room. |
| Fixed | Screens | A chat line sent during Build appears over the field, not over the shop. |
| Fixed | Screens | The ban cards and the Game over panels keep a margin from the window's left edge. |
| Fixed | Screens | At large interface scales the lobby's colour names wrap onto two rows and the "More settings" line wraps, instead of running into each other or off the edge. |
| Fixed | Settings | The Controls page explains Space on its own line: it presses buttons in menus and dialogs, and recentres the camera in a match. A screen mode with no known refresh rate no longer shows "0 Hz". |
| Fixed | Match | In a round robin, battles last as long as the lobby's "Longest battle" setting says (90 s, 2 min or 3 min). They always stopped at 90 seconds. |
| Fixed | Screens | The very first frame at start is drawn in the game's own look and at your interface scale. It flickered in a plain look for one frame. |
| Fixed | Settings | On Linux, changing the display mode (Borderless, Fullscreen, F11) no longer causes a graphics error and a lost frame as the window changes size. |
| Fixed | Screens | A saved match file whose name has capital letters in its 8-digit ID now shows on the Replays screen. |
| Fixed | Settings | A settings save that fails no longer leaves a `settings.toml.tmp` file behind. |
| Fixed | Techs | Death Throes' card gives the numbers the game uses: enemy units within 60 take 250 damage. It said within 40 and 150. |

### Known issues

The known issues of 0.5.0 still apply. Also:

| Area | Issue | Workaround |
| --- | --- | --- |
| Online | A 0.5.0 player and a 0.6.0 player cannot play each other. | Both download 0.6.0. |
| Screens | Replays saved by 0.5.0 are listed but cannot be watched. | None. |

## 0.5.0 (2026-12-16)

The fourth playtest build: larger arenas, a wider zoom and more match settings for the host. Every player in a match needs 0.5.0.

| Type | Area | Change |
| --- | --- | --- |
| New | Screens | The host chooses more in the lobby: the build timer (30 s, 60 s, 90 s, 2 min, 3 min or No limit; against the AI it starts at No limit) beside Mode, Terrain walls and Draft/ban, and under "More settings" a 60 s timer for the last player still building, starting life points (1,500, 3,000, 5,000 or any number up to 10,000), points to win a free-for-all, bans per player, gold per round, packs per round and the longest battle. The heading of "More settings" lists any that differ from the usual. Every player in a match needs 0.5.0. |
| New | Settings | A new lobby starts with the settings you last started a match with in that mode; online and against the AI are remembered apart. |
| Changed | Balance | Ranger armour 10 to 0: only frontline and tanky units have armour now. |
| Changed | Match | Every arena is 1.5 times as large: duel and round robin boards are 1,440 x 2,520, the free-for-all field 2,880 x 2,880, and deploy zones and walls grow with them. Units, their ranges and speeds are unchanged, so armies start further apart. Every player in a match needs 0.5.0. |
| Changed | Camera | The camera zooms twice as far in (down to a tenth of the whole arena's height) and much further out (up to 3 times the whole arena), so you can pick the distance that suits you. |
| Changed | Match | With the build timer at No limit, the ban phase has no timer either. |

### Known issues

The known issues of 0.4.0 still apply. Also:

| Area | Issue | Workaround |
| --- | --- | --- |
| Online | A 0.4.0 player and a 0.5.0 player cannot play each other. | Both download 0.5.0. |
| Screens | Replays saved by 0.4.0 are listed but cannot be watched. | None. |

## 0.4.0 (2026-12-14)

The third playtest build: matches for 4 and 8 players. Every player in a match needs 0.4.0.

| Type | Area | Change |
| --- | --- | --- |
| New | Match | The lobby has a Mode setting: Duel (2 players), Free-for-all (4 players) or Round robin (8 players). The host can fill empty seats with "Add AI" and take them out with "Remove"; against the AI all three modes can be played offline. |
| New | Screens | In a free-for-all or round robin, a Standings list at the upper left of the Build, Battle and Result screens shows every player's points or LP, highest first, marks who has locked in, and folds with a click; it starts folded while you build. A free-for-all's top bar shows everyone's points "of 3,000". |
| New | Screens | In a round robin the Build screen says which board you fight on and against whom, and your field shows your opponent's earlier packs where they will stand. |
| New | Controls | In a round robin's battle, tabs in the top bar show every board; click one, or press Page Down and Page Up, to watch another board. |
| New | Screens | The Result screen of a free-for-all lists each player's points before, gained and after. A round robin's lists every board's result beside the damage chart of the board you are watching. |
| New | Screens | Game over in larger matches starts with the placings: who finished where, and how and when each player went out. In a round robin the Rounds panel lists every board's winner. |
| New | Screens | Replays on the main menu lists the matches you saved and the 20 most recent ones, with the players' names, the mode and the result. Watch plays one in the game and brings you back to the list; Save keeps a recent one for good. Replays of larger matches show the points or every board with its tabs, and the placings at Game over. |
| New | Screens | The ban timer and the build timer turn red, with a warning sign, for their last 10 seconds. |
| New | Controls | Resting the pointer on a battle speed button shows the keys that make the battle faster and slower. |
| New | Install | If the game cannot open its window or its graphics, a message box now says so and where the log is. Before, nothing appeared. |
| Changed | Screens | After you lock in, a free-for-all or round robin names who is still building ("Waiting for Beta and Delta"). The line no longer covers your gold or army value. |
| Changed | Camera | In a free-for-all the Build screen starts on your side of the field and each battle on the whole field, so you can watch the armies meet in the middle. |
| Changed | Screens | When a free-for-all round runs out of time, the Result screen says "Time ran out" and that survivors still give points, not "draw". |
| Changed | Match | The round result stays up for 10 seconds instead of 4; Continue still moves on sooner. |
| Changed | Screens | Packs you buy drop with a little space around them, so their name labels no longer pile on top of each other. |
| Changed | Screens | The lobby's Ready button always looks like a button and shows a tick while you are ready. |
| Changed | Screens | The AI you play against in a duel now has a name, as the AIs of larger matches do, so the lobby, the match screens and Replays name it instead of "AI opponent" or "Player 2". |
| Changed | Screens | Attack speed is written the same way on every screen, with a decimal, as "1.0". |
| Fixed | Online | Pressing Host match or Connect no longer freezes the window while the connection is set up. |
| Fixed | Online | A player who surrenders just after locking in no longer makes a round of a larger match fail with "Results differ". |

### Known issues

The known issues of 0.3.0 still apply, except that matches are no longer for 2 players only. Also:

| Area | Issue | Workaround |
| --- | --- | --- |
| Online | A 0.3.0 player and a 0.4.0 player cannot play each other. | Both download 0.4.0. |
| Screens | Replays saved by 0.3.0 are listed but cannot be watched. | None. |
| Online | Larger matches have been played on one PC, not yet across four. | Report anything odd with Send feedback (F8). |

## 0.3.0 (2026-12-12)

The second playtest build, still for 2 players. Battle numbers changed, so 0.3.0 cannot play against 0.2.0: both players need 0.3.0.

| Type | Area | Change |
| --- | --- | --- |
| New | Camera | Holding the right mouse button drags the camera, as the middle button does. |
| New | Controls | Packs can be grabbed: click a pack that is already selected (or double-click one), or select packs with a drag box, and they jump to the mouse, a group keeping its shape, and follow it without holding the button; the next click puts them down. A click where they can't go, or Escape, puts them back. |
| New | Match | Click a unit during a battle to keep its card (HP, damage dealt and soaked, kills) beside it; click elsewhere or press Escape to close it. |
| Fixed | Controls | Scrolling the pack panel on the Build screen no longer zooms the camera too: the wheel scrolls whatever is under the cursor and zooms only over the open field. |
| New | Screens | Select a pack, or rest the pointer on one, and a dashed circle shows how far each of its units can shoot, with your range techs counted; for Artillery and Snipers a red area shows the ground too close to fire at. In battle the unit whose card shows has them too. |
| Changed | Match | Against the AI the build phase has no time limit: take as long as you like to look at the units, then press Lock in. Online matches keep their 60 s. |
| Changed | Balance | Armour can no longer stop a hit completely: every hit removes at least 1 HP. For example a Chaff hitting a Sentinel, 0 to 1. |
| New | Screens | Send feedback, on the main menu, the escape menu and Game over, or F8 anywhere: a form for a problem or for your thoughts on balance, feel and the interface, with optional ratings. It saves one file with the logs you choose; then send it on a new GitHub issue that the game fills in, or yourself. The game uploads nothing. |
| New | Screens | After the game crashes or is closed by the system, the next start offers to send a report with that run's logs. |
| New | Units | A Units guide: the book icon at the top right of the main menu, in the escape menu and on the Build screen opens it, and the same icon or Escape closes it. It shows each unit's stats, how its range compares with every other unit's, how to play it and its techs. |
| New | Units | In the Build shop, resting the pointer on a pack shows a short stat block beside it with a one-line summary of the unit, counting the techs you own. |
| Changed | Balance | Scout damage 100 to 80: Scouts still catch lone ranged units but now lose to Chaff. |
| Changed | Balance | Striker attacks per second 1.5 to 1.25. |
| Changed | Balance | Ranger HP 750 to 850 and damage 170 to 200. |
| Changed | Balance | Sniper HP 500 to 650 and attacks per second 0.25 to 0.3. |
| Changed | Balance | Skirmisher HP 70 to 90 and damage 25 to 30. |
| Changed | Balance | Dragoon HP 1,100 to 1,000. |
| Changed | Techs | Death Throes (Berserker): the explosion deals 250 instead of 150, to enemies within 60 instead of 40. |

### Known issues

| Area | Issue | Workaround |
| --- | --- | --- |
| Install | The Windows build is not signed. Windows may show "Windows protected your PC". | Choose More info, then Run anyway. |
| Install | A Windows PC with Smart App Control switched on refuses to run the game. | None yet; a signed build is needed. |
| Install | The Linux build needs glibc 2.39 or newer (for example Ubuntu 24.04 or later). | Use a current distribution, or build from source (DEVELOPING.md). |
| Online | Windows Firewall may ask about the game the first time you host or join. | Choose Allow access. |
| Online | A 0.2.0 player and a 0.3.0 player cannot play each other. | Both download 0.3.0. |
| Online | Matches are for 2 players. | A 4-player free-for-all and an 8-player round robin come in the next build. |
| Online | A player who loses their connection cannot rejoin the match. | None yet. |
| Audio | No sound. | None yet. |

## 0.2.0 (2026-12-11)

The first playtest build. The game was rebuilt from the ground up. Carried over from the April 2026 prototype: the 13 unit kinds, the 31 techs, gold and life points, the build phase, draft/ban, terrain walls, the AI opponent with its Random and Counter-picking builders, chat, surrender and rematch, team colours with patterns, pack statistics and key rebinding.

| Type | Area | Change |
| --- | --- | --- |
| Changed | Online | Hosting and joining use an invite code: the host presses Copy and sends it in any chat app; the other player opens Join match, where the code is already filled in from the clipboard, and presses Connect. No router setup, and no outside lobby server. |
| Changed | Online | Both computers run every battle and check that they got the same result; neither computer's result overrides the other's. A round where they differ is not counted and is played again; if it differs twice, the match ends with no winner. |
| New | Online | Both players must run the same version; a player on another version is told which version each player has. |
| New | Match | Battle speed: 1x, 2x or 4x. The slower of the two players' choices is used. |
| New | Match | Save match file on the Game over screen keeps a match that can be replayed. |
| New | Screens | Units flash when hit. Damage numbers above units and a Health bars choice (always, when damaged, never) are in Settings > Interface, with Reduced motion. |
| Changed | Camera | Smoother camera: zoom eases in and out (off with Reduced motion), and a middle-button drag keeps the grabbed ground under the cursor. Space recentres; End resets the rotation. |
| Changed | Settings | A full settings menu, where there was only an interface scale: display mode (windowed, borderless, exclusive full screen), monitor, vertical sync, frame-rate cap, interface scale from 75% to 200%. Opens from the main menu, the lobby, the escape menu and Game over. Settings and your display name are saved between starts. |
| New | Controls | Every screen can be played with the keyboard alone. |
| New | Screens | Settings > Logging > Open data folder opens the folder with logs, saved matches and reports to send with a bug report. |
| Changed | Performance | Battles are built for armies of thousands of units. |

### Known issues

| Area | Issue | Workaround |
| --- | --- | --- |
| Install | The Windows build is not signed. Windows may show "Windows protected your PC". | Choose More info, then Run anyway. |
| Install | A Windows PC with Smart App Control switched on refuses to run the game. | None yet; a signed build is needed. |
| Install | The Linux build needs glibc 2.39 or newer (for example Ubuntu 24.04 or later). | Use a current distribution, or build from source (DEVELOPING.md). |
| Online | Windows Firewall may ask about the game the first time you host or join. | Choose Allow access. |
| Online | Matches are for 2 players. | Larger matches are planned. |
| Online | A player who loses their connection cannot rejoin the match. | None yet. |
| Audio | No sound. | None yet. |

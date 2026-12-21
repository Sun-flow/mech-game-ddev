# Patch notes

What changed for players in each version of Mech Game Dev, newest first. How to install and play is in [README.md](README.md).

How these notes are kept:

- One section per release, headed `## VERSION (YYYY-MM-DD)`. VERSION is the game's version, the one shown on the main menu, and the date is the day the release was built.
- Changes wait in [patch-notes/](patch-notes/README.md), one file per merged piece of work. When a release is built, `context/release.py prepare` gathers them into a new section with its version and date. The **Unreleased** rows below, written before 2026-12-19, join that section too; no new row goes there.
- One row per change a player can see or feel, in players' words. Type is one of **New**, **Changed**, **Fixed** or **Removed**. Area is one of **Match**, **Units**, **Techs**, **Balance**, **Online**, **Controls**, **Camera**, **Screens**, **Settings**, **Performance**, **Install**, **Audio**.
- **Balance** rows give the old and the new value, for example "Sniper damage 300 to 280".
- **Known issues** lists what a player may run into in that version, with a way around it where there is one. An issue that is fixed later gets a **Fixed** row in that later version.
- Changes nobody can see while playing (code, tests, tools for developers) are left out.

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

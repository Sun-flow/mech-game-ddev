# The brief

**The brief is law.** Where any other document, design, habit or idea disagrees with the brief, the brief wins. Only treemom can approve a departure from it.

**Approved departures:**

1. 2026-12-09, treemom (B0.2): three commits to the old prototype's `src/`, made on 2026-04-29 and never pushed, are published to GitHub after the kickoff began (PR 2). Rule B10.1.3 would otherwise forbid any change to `src/` before `SPECS.md`. They are treated as part of the baseline; see [the decision note](decisions/2026-12-09-local-prototype-commits.md).
2. 2026-12-09, treemom (answer to Q19): the repository refers to the reviewer as treemom everywhere. The brief sources named the reviewer by first name; this transcription puts the handle wherever that name stood and changes nothing else. See [the decision note](decisions/2026-12-09-reviewer-name.md).
3. 2026-12-11, treemom (B0.3 and her answers on the memory bank format): the root agent files depart from B10.4. `AGENTS.md` imports four files (`context/README.md`, `status.md`, `notes.md`, `todo.md`) instead of two and carries six rules instead of four: spec before code stays as a standing rule now that `SPECS.md` is merged, and two rules are added (the code wins over a note on what exists; no personal information). `CLAUDE.md` is the one line `@AGENTS.md`. The reading list of `context/README.md` (B10.4) becomes those four files and a table of what to open for which task. See [the decision note](decisions/2026-12-11-memory-bank-format.md).
4. 2026-12-11, treemom (row M11 of the same answers, "Move Answered to its own file"): B10.4 puts the Open table and the Answered table in `open-questions.md`. The Answered table lives in `context/questions-answered.md`, and check 5 reads both files. See [the same decision note](decisions/2026-12-11-memory-bank-format.md).
5. 2026-12-20, treemom (her proposal in the project thread and her choice "Package numbers, a file per package"): B10.4 puts every open question in one Open table of `open-questions.md`, numbered Q1, Q2 and so on. Open questions live in `context/open-questions/`, one file per package or branch; a package's questions are numbered by its package, and check 5 reads that folder and `context/questions-answered.md`. See [the decision note](decisions/2026-12-20-open-questions-per-package.md).

[How to read this file: it is a faithful transcription of every brief source, in the client's wording. My own notes are in square brackets. The source for B0 to B10 is treemom's kickoff message in the project thread, 2026-12-09 UTC. The same prompt, before its fields were filled in, lives in Sun-flow/spec-kickoff-prompt; where the two differ, treemom's message is authoritative. Reference games are not part of the brief (B2.2).]

## B0. treemom's context messages

> Hi Claude. I was working on a project with you a while ago, but you have grown a lot in the time since we last worked on it. I'd like you to do some overhaul passes on the games and system, with the goal of designing a spec for the game. Included is the prompt for doing so, and we can remote connect for any game files that need to be read or tests that need to be run.

[Sent with a link to Sun-flow/spec-kickoff-prompt and the filled-in prompt transcribed below. Later context messages from treemom are added here, dated, as B0.1, B0.2 and so on.]

B0.1 (2026-12-09 UTC, project thread):

> also, you should look at the local commits for the game. there might be new files for context.

B0.2 (2026-12-09 UTC, project thread, about the three local commits found under B0.1):

> feel free to push those commits to mech-game-dev, as well.

B0.3 (2026-12-11 UTC, project chat, when the first milestone was built):

> now, I think we should write a readme for the game. Let's assume it will be immediately available to playtesters. We will need a readme that describes how to install and launch the game, and a place to start storing patch notes (player facing changes). Query The Memory Bank Improvement project, for a memory bank setup script that we can use to initialize some of the documentation in this repo. As you are implementing the memory bank, consider what changes or improvements should be made to its format to support our existing documentation structure, and the unique needs of this code base as a game-development repo.

[The readme and the patch notes are one piece of work; the memory bank is another. The memory bank format is fitted onto `context/`, which stays the one memory.]

B0.4 (2026-12-11 UTC, project chat, with 0.2.0 going to playtesters):

> write a spec for adding a "feedback submission" feature

[Read as: a way inside the game for playtesters to report a problem or give feedback, carrying the game's own logs, match files and mismatch reports. Where a report goes and what it may carry are treemom's choices, asked as Q226 to Q231.]

B0.5 (2026-12-11 UTC, project thread, after her answers to Q226 to Q231):

> build an option to save and send file by hand, rather than just offering GitHub issue. we should include feedback fields as well in both cases, not just crash reports and bugs and such. also on balance, feel, ui, issue, etc.

[Read as: the saved file gets a "send it myself" choice beside the GitHub issue, and the form takes feedback (balance, feel, interface, general) and ratings as well as problem reports, whichever way it is sent. Written into `SPECS.md` first; package 36 builds it.]

B0.6 (2026-12-11 UTC, project chat, feedback from the first playtest):

> Some feedback from our first playtest already:
>
> * a way to see the stats of a unit before purchasing. we should make an overlay menu that describes the unit's stats, ranges, and general playstyle, that can be opened by the player from the main menu or from the game menu. it should be like a brief wiki or unit encyclopedia, that can be opened by pressing an icon and then minimized again by pressing the same button. Also, when hovering over a unit in the shop, we can have a brief stat block with a one-line description of the unit appear beside the mouse, to give context to the purchaser about the unit.
> * holding right click on the map should have the same functionality as holding middle click
> * the original build had a difference between "selected" and "grabbed" units, and we seem to have lost the "grabbed" functionality. Behavior: If a unit that is already selected is clicked (or an unselected unit is double clicked, triggering selection first and then a second click for grab), or if any units are selected with the group selection tool, they should immediately become "grabbed", which is like dragging except you dont have to hold the mouse button. When you have a unit grabbed, it should follow the mouse (like when being dragged), and it should be placed when the player clicks.
> * unit bar on the right of battle window often requires scroll, but scrolling still also triggers zoom. we should develop context-sensitive controls wherever they are relevant.
> * remove build phase time limit vs AI opponents, giving the user time to explore more and familiarize themselves with units
> * Armor should reduce damage as much as possible, but should never bring damage below 1. Ie, regardless of armor value, units hit should always take at least 1 damage. If armor:30 and dmg:20, unit should take 1 damage instead of 0.

[Read as six findings, recorded in `playtests/2026-12-11-first-playtest.md`. Each becomes its own piece of work: the Units guide and the shop's stat block (Q232 to Q235); the controls (right drag, grabbing, scrolling a panel without zooming); the rules (no build timer against the AI, armour never below 1 damage). Each changes `SPECS.md` first.]

B0.7 (2026-12-12 UTC, project thread, more feedback from the first playtest):

> Selected units and hovered units should show their range in a dashed circle around them, so players can see how the unit will act during combat. This should include any increases to range that the unit has received, such as from techs.

[Read as: on the Build screen, the units of selected packs and of the pack under the pointer; in battle, the unit whose card shows. Recorded as A128.]

B0.8 (2026-12-12 UTC, project thread, opening the second milestone):

> i think id like to begin on a spec for larger battles. we could start with a 4 player build, free for all. or an eight player build, fighting in round robin style one board at a time. let's build a spec for both.

[Read as: the second milestone is larger battles, in two modes: four players on one arena, each against all; and eight players paired off each round into duels, each on a board of its own, so that over the rounds everyone meets everyone. "One board at a time" is read as each player fighting on one board per round, the boards fought at the same time; the other reading, the duels fought one after another on one board, is asked as Q242. Written as `SPECS.md` section 16 on proposed defaults, with Q242 to Q251.]

B0.9 (2026-12-12 UTC, project thread):

> I'd also like to run a balance pass over the units and their techs proposing changes, improvements, testing numbers to see DPS averages and matchup tendencies, etc. certain units are designed to counter others, and should fill that role well without shutting others down completely (artillery vs interceptor, for example). build some test scenarios for different unit compositions, then run simulations, to get performance metrics for various units in general situations. help devise plans for testing and balancing units as we add and change them

[Led to `mech-harness balance` (SPECS.md 13.5), context/design/balance-testing.md, and Q260 to Q274, recorded as A131.]

B0.10 (2026-12-14 UTC, project thread, after playing 0.4.0):

> increase max zoom and max board size

[Read as: the camera zooms further, out and in (A139); and the arenas grow, which changes the simulation, so treemom chooses by how much.]

B0.11 (2026-12-14 UTC, project thread, on the bigger-arena pull request):

> let wider zoom be quite wide, perhaps 3x arena size. players can determine what distance works for them. no need to cap it low.

[Read as: the camera's farthest view is 3 x the arena fit (A139, changed from 1.5 x).]

B0.12 (2026-12-15 UTC, project thread):

> i'd like to make build phase timers an adjustable option for the host, with extra time settings and also a "no time limit" setting. similar settings that seem prudent to let the host change, we should also make available. offer me any proposals for battle settings the host should have access to in setup.

[Led to Q326 to Q337, recorded as A142: the host match settings of SPECS.md section 4.4.]

B0.13 (2026-12-16 UTC, project thread, after the second playtest; a tester's name is left out):

> * sniper hitscan (lazer-type projectile that hits its target instantly without travel time)
> * unit info box smaller, use icons for stat names. Techs should be condensed, so that the info bar only takes up the lower corner of the screen.
> * unit's indicate their intended target pre-battle via their orientation (towards intended target) and a focus line drawn from the selected pack towards any packs the selected pack's units intend to target.
> * berkserker rework (higher atkspeed, less splash)
> * chaff need break points with berserkers/bruisers/other aoe, such that units either intentionally one-shot or intentionally don't. Chaff is extremely weak overall right now, and could use a notable HP buff. The HP tech should allow it to overcome some breakpoints, (ie, 110dmg hits would kill a 100hp unit in one hit, but not a 120 hp unit)
> * 300 starting gold default
> * ranger/striker are overlapping niche, need to differentiate
> * techs could have trees/tiers, allowing them to be purchased again for repeated (diminished?) effect
> * show opponent's techs when selecting a unit on their board
> * per-pack damage persistent damage/kills stats that grow throughout the lifetime of the unit. (dmg this/last round, total dmg lifetime, kills this/last round, total kills lifetime). These stats are for a single match, so that opponents can see how threatening different units are.
> * [a sweeping laser like one in another game, a tester's idea]
> * units with domain/utility effects (poison/fire/slow/freeze etc)
> * units should be able to "level up" after gaining experience from killing other units. each pack should have an XP threshold that, when it reaches it, allows an upgrade for it to be purchased (repeat the cost of deploying the unit). By leveling up a unit, hp and damage should double, while all other values remain the same. Units that have armor should gain their base armor value again, as well. In order for this system to work, each pack needs an overall XP measure, and needs to give XP based on it's tier and the number of units in its pack. If I kill 1 skirmisher, i should get 1/12 of the worth of the skirmisher pack's XP value. For now, come up with provisional numbers based on tier, and we can assess units in particular later. As a unit levels up, the amount of XP needed to level and the XP given out should increase as well (level 2 units need 4x xp to level, but give 2x exp to opponents). Xp to level = base xp threshold * (lvl^2). Xp given on kill = base xp given * lvl.
> * Melee units being the only reliable splash units in the game is problematic, and should be assessed.
>   * Reduce the AOE on melees across the board
>   * Design a new unit, echo, that shoots a single AOE projectile infrequently (slow atkspeed). The dmg for this shot should have a breakpoint with chaff such that it kills chaff in 1/2 shots, but struggles to kill beefier units quickly.
>   * Bruiser AOE tech should be reduced

[Led to Q338 to Q359, recorded as A145 to A154: the third milestone, SPECS.md section 17.]

B0.14 (2026-12-21 UTC, project thread, after 0.6.0):

> unit levels need to be visible in some way, perhaps placing the diamonds over the unit itself in the ui? and an upwards arrow over units that indicates it can level

[Recorded as A188: `SPECS.md` sections 10.5, 10.6 and 12.9.]

B0.15 (2026-12-21 UTC, project thread, on the pull request for B0.14, which drew diamonds over each unit in battle):

> can we do a color border perhaps to indicate level? anything above level 4 should just be a danger red. I think the stars are good during build phase, for the sake of the player, but dont need to clutter the view in battle. outline/highlight units that have taken levels with silver, gold, and then ruby red as they rise in levels.
>
> as for the level up icons, each unit doesnt need to show the icon -- just the pack. same with stars in the build phase, only the pack needs to show the stars indicator and the level up indicator, and they should be able to exist beside each other when they need to.

[Recorded in A188.]

B0.16 (2026-12-21 UTC, project thread, on the outlines of B0.15):

> these outlines are still quite hard to see, unfortunately.... What other ideas do you have for differentiating levels visually during battle, without cluttering the view with tiny UI elements on a per-unit basis?

> let's try a thicker outline, and consider re-implementing a minimum unit size.

[Recorded in A189.]
B0.17 (2026-12-21 UTC, project thread):

> allow players to change display name in lobby

[Recorded in A190.]

B0.19 (2026-12-21 UTC, project chat, after the third playtest; the testers' names are left out):

> - allow players to hover units on board and in shop after locking in. all UI in build phase should exist in waiting phase, the player should just be barred from editing anything or spending money.
> - unit level up markers aren't working, so we should check them. when a unit has enough exp to purchase an upgrade, show the "upgradeable" icon above it during build phase.
> - echoes 1 unit per pack, massively improve attack speed (66%), scale stats to be reasonable for 1 unit instead of 2
> - right click a tech bought during this build phase to sell it (and undo any tech cost increase associated)
> - submitting feedback files seems to have issues with the "through GitHub" button, which only opens the file explorer but no webpage or submission area. can we use the same sort of server we're using for match files coming from post-game submission for people to submit feedback?
> - feedback form is very bug-focused, id like to make different form types. the default form type should be about experience, enjoyment, player feel, any specific feedback about game/UI/balance/bugs, and what features they would like to see added / changes in the game
> - unit "can level" indicator isn't showing up when unit reaches max XP [URGENT: this should be patched in to current build, ahead of all other changes, and re-released with a minor bump]. stars also aren't showing up to indicate level in build phase (for self or opponent)
> - about time for a simple tutorial in the next major build, i think
> - hovering over a stat in a card should show text indicating what the stat is (damage, attack speed, HP, armor [with explanation]
> - hard to tell who has techs units and opponents have, show the tech symbol above the packs during build phase for purchased techs (on both sides)
> - 2 layers, one for level info one for tech info. techs above level stars, level up icon on same line as level stars.
> - post round stats and post match stats could be improved. economy share could be split into a graph of how much of spent money share is taken by units, techs, levels, (in the future, reinforcement cards) etc.
> - make a toggle able setting (default on) to have the "time is running out" warning more obvious in the middle of the screen, for the last 15 seconds
> - remove placed round indicator from UI (R1, R2, R3), it's useless for the player. also, add a toggleable menu setting (default on) to disable unit names over units during build phase, so that players can just see the rest of the UI elements easier.

[Led to Q426 to Q438: the fourth milestone, SPECS.md section 18. The second and seventh items, the level marks that do not show, are fixed ahead of it by the branch of A188 and released as 0.6.1; section 18 takes only the two layers of the eleventh item from them.]

B0.20 (2026-12-21 UTC, project chat):

> give sentinels a tech that makes them explode into crawlers when they die

[Added to the fourth milestone: Q427, SPECS.md section 18.3.]

B0.18 (2026-12-21 UTC, project thread):

> The AI builder is pretty terrible, so I'd like to spend some time improving it. Ultimately, I'd like it to have a few important features:
>
> * scalable difficulty / intelligence (can start with levels like easy, medium, hard)
> * ability to learn from existing player boards and their success -- use strong boards from real games to inform understandings of unit strength
> * as such, im curious about methods for online games to live-report game statistics at the end of their matches, to a database we can use to sample them for dummy boards the AI player can learn from
> * Open to training of a local model on positioning methods, for it to be able to play in the host's machine (no credit cost for player or dev)
> * ability to submit games to a database that can be drawn from for positioning insights and drafts of strong boards -- can also inform testing layouts
> * I noticed currently that the AI builder loves turning its units vertically. can you explain why? It seems very consistent, yet there is a lot of strength in horizontal units too. The AI builder should have some sense of placement, and not just create a wide line of units slipped between one another.
> * Early implementations could rely on build zone heuristics or other decision making trees, rather than any agent underlying actions.

[Led to a plan in stages, to which she said "yes, great plan", and to Q413 to Q425, recorded as A191: the difficulty levels, SPECS.md section 19.]
B0.21 (2026-12-21 UTC, project thread):

> mechabellum-style reinforcement card system, offering players the ability to draft 1 of 4 randomly offered options for an overall "buff" card, which can take the shape of stat buffs for units, economy upgrades like cheaper units of certain types, extra deployments per round, global buffs for the army, and variant cards that offer improvements to unit's base abilities (like applying burn, poison, chill/freeze, etc). brainstorm multiple categories of reinforcement options, and propose a set of cards for each category. some will be easy to fill out and others will be harder. Each card can have an associated cost to it based on its strength and impact, and stronger cards can be offered later in the game. some cards should be free, and players should be given the option to "skip" all cards (taking none) for +50 gold.

Later the same day, after reviewing the design proposal:

> undo/sell/refund should always refund based on the value truly paid for a unit. each pack should track its true cost, and only return that exactly when sold or undone.

> proposal is ready to approve for me. we should start with a spec for this and some package definitions, right? as it's a big system joining the fray and it will also need UI elements.

[Led to SPECS.md section 20 and Q439 to Q451. Her changes to the proposal are in the decision note of 2026-12-21 on the reinforcement cards.]

B0.23 (2026-12-22 UTC, project thread, on the tutorial of pull request 184):

> in the tutorial, start with the pack unselected after it's bought (when the next tool tip comes up, automatically de-select the unit)

Told that the selection was also cleared at step 4, because dragging a pack selects it:

> seems like it would be okay for dragging to work as a click here too, right?

[Answers P61.11; SPECS.md section 10.17.]

Shown the twelve steps as a list, later the same day ("2:" is step 2 of that list, "Buy a pack of Strikers"):

> 2: have the player buy chaff, as it will allow them to use all their deploys turn 1. it is important the player understands that deployments are a valuable resource, and they should strive to spend them all each turn.
>
> One of the early milestones in the tutorial should be a controls checklist including:
>
> * pan camera with wasd
> * pan camera with right click
> * zoom camera with mouse wheel
> * rotate camera with keys
> * rehome camera with space
>
> another milestone should cover clicking/dragging units:
>
> * right click anywhere in the battle zone to deselect a selected unit
> * click once on any unit to select it
> * click again on a selected unit, or twice on an unselected unit, to grab it
>    * click while "grabbing" a unit to place it
>    * right click while "grabbing" a unit to return it to its most recent location (optional)
> * click and hold on a unit to drag and drop it (optional)
>
> advanced unit interaction:
>
> * a grabbed or dragged unit can be rotated 90 degrees by pressing r or middle click
> * units can be selected by clicking and dragging anywhere in the build zone to create a "selection box", which will grab any units contained inside of it
> * a selected unit will draw an aggression arrow to its intended target during build phase, indicating where its units will head at the start of the round.

And, a minute later:

> allow the checklists to be done in any order, just show the player the checklist and check things off when they're completed. when all required actions are completed, propose a next step button.

Told that three Chaff side by side could not be turned together, since each pack turned about its own centre, and that turning a group as one block would be a rule change:

> turn the group as a block

[Answers P61.18; SPECS.md rule R8.25, A230.]

[The words before it led to the fourteen steps of SPECS.md section 10.17 and to three mouse controls of section 10.5: a right click deselects, or puts grabbed packs back, and a middle click turns grabbed or dragged packs. Our readings are in the decision note of 2026-12-22 on the tutorial.]
B0.22 (2026-12-22 UTC, project thread):

> give techs:
>
> * berserker:
>    * final stand -- upon reaching 30%hp for the first time, become intangible (untargetable and does not block bullets) for 2 seconds
>    * undying -- after dying for the first time, become intangible and frozen (unable to move, take damage, attack, or be targetted) for 2 seconds while you rapidly regenerate to 30% hp, then return to life at 30% hp with a 2x movement speed buff for 6 seconds.
>    * retribution -- when struck in melee range (not attacked by melee, but within range of attacking the attacker), has a 30% chance to instantly counterattack the attacker (does not consume attack cooldown or change current targeting)
> * scout:
>    * elusive -- each attack gain a stack of *elusive*. *elusive* stacks grant 2% increased dodge chance. at 7 stacks, become *shrouded*. When shrouded, gain 100% chance to dodge the next hit recieved. cannot gain elusive while shrouded.
> * bruiser
>    * toxic skin -- when struck, apply a stack of poison to the attacker
>    * bulk up -- upon reaching 50% hp for the first time, gain 30% dmg resistance, 20hp/s, and 30 damage for 10 seconds.
> * regeneration -- regenerate (4%?) max hp/s
>    * bruiser, sentinel, dragoon, seeder
>
> new unit:
>
> * summoner (T3) -- creates some sort of spawned unit, with various playstyles deriving from techs. summoned unit should be a melee unit to start, with around 300 hp. summoned every 7 seconds (provisional number)
>    * necromancy -- whenever a unit (allied or enemy) dies within summoner's range, gain a stack of "soul essence". At 15 stacks, spawn a copy of the next unit to die in range.
>    * ranged spawns -- turn spawned units into ranged units, with range 140
>    * acidic retribution -- when spawns die, they explode dealing (100?) damage in range (60?), and leaving the effect *acid* on the ground, which shreds the armor of any unit by 50% and amplifies damage against units by 20%
>    * healing spawns -- when spawns die, they heal for their max hp in a radius of 60
>    * stat techs like damage, armor, and health apply to the spawns and the summoner (which does not have an attack projectile of its own)
>    * soul link -- for each spawned unit (spawned by any summoner), give other spawns +5% hp, armor, and damage

Asked whether these go into 0.7.0 with the cards or the release after:

> techs can probably go in now. summoner is likely to have to wait until next release, but we can start building it now.

After her answers were written into the spec:

> non-thrall copies still get the other summon effects like acidic retort and healing thralls. most effects should apply to all of summoners summons, whether they are specifically thralls or not.

[Led to SPECS.md section 21 and Q456 to Q471, recorded as A216 and A225; her answers of the same day as A227, and her word on copies as A228.]

B0.24 (2027-01-01 UTC, project chat, on a list of work that could start next, whose entry read "Match uploads: finished matches go to a database, so the AI can later learn from strong real boards. This needs a spec and a player consent setting."):

> let's do match uploads too in its own thread on fable high

[Led to SPECS.md section 22, the third stage of the plan of B0.18, and to the questions of `context/open-questions/P80.md`.]

B0.25 (2027-01-01 and 2027-01-02 UTC, project chat and project thread):

> mock up sandbox mode

> also draft a summary of UI features for sandbox mode that would be useful to players. research typical sandbox infrastructure, and include interface support for players to control elements of the game mid-match

On the drawings of two ways to set up a board:

> both the build screen method and the army list methods seem cool and useful. how difficult would it be to implement both and allow players to swap between them?

> army value and charts should be available throughout, showing things like total team value, split of value by techs / units / cards, damage share until this point in the round / game broken down by various constraints (like unit type), currently alive value per side (broken down by player (color coded) and possibly broken down by unit type)

Asked whether changes during a battle come in the first version or the second, and who can open the sandbox:

> second version, main menu.

Notes beside the answers to the section's open points (2027-01-02):

> seeding should already be handling this, no? so refighting is about whether seed changes or not, as same seed should always play out the same. even interceptor accuracy should be engaging as a seeded experience.

On replacing the debug tools' sandbox:

> is there any loss of functionality here? if so, is it worth keeping and giving to the player?

Told that typing in a seed was worth keeping:

> typing in a seed is good. let's also include a button to randomize the seed (using a tiny refresh icon)

On the damage shares:

> also include a number of the total damage dealt (for that chart), to give perspective on the percentages

On the button that arranges the packs:

> mechabellum.has a system that shows players "common deployment" patterns for their units in the first round of setup. see if you can find info on that in the game and we can develop a way to utilize our match data in the future to develop recommendations for deployments (or auto deploy rules)

[Led to SPECS.md section 23, the first version, and to the [decision note](decisions/2027-01-02-sandbox-first-version.md).]

## B1. The project

You are starting **Mech Game Dev**.

Repository: Sun-flow/mech-game-ddev, default branch main. The repo is public.

Your reviewer is **treemom**. Only they answer open questions, make design choices, approve exceptions, and merge pull requests.

**What we are building**

We are an indie team building the skeleton of a Mechabellum-like auto-battler RTS with turn-based planning and auto-fighting combats. Supports multiplayer, aesthetic customizations, seamless state-sync in-game, solid dev-suite tools and test-environment. Written in Rust. Our users are video game players, who would like to engage in competitive online strategy games.

## B2. Inputs (the brief)

1. treemom's own direction: the subject, hard rules, technical constraints and first milestone in this prompt, and whatever she says in the design discussion. This is the brief.
2. Reference games, starting with Mechabellum. They are references to learn from, not games to clone. Take an idea where it serves our own design, and say in the design note which game it came from. Reference material is not part of the brief and is never "law": keep what you learn in a reference note in `context/`, in your own words.
3. The Mechabellum game files are on treemom's Windows PC: C:\Program Files (x86)\Steam\steamapps\common\Mechabellum. A cloud session cannot reach this path. Read it through a remote session on treemom's machine (Remote Control or folder access, which treemom approves), and cite the file each note came from. Never commit the game's own files, assets or extracted data: they are someone else's copyrighted work and this repo is public.
4. The existing game in this repo, through the legacy audit (see the next block).

## B3. What is already in the repository, and the plan for it

A working 2-player prototype, at commit 9c2f526 on main:

- About 9,600 lines of Rust in `src/`: macroquad 0.4 for rendering, matchbox_socket (WebRTC) peer-to-peer networking, deterministic lockstep at 60 FPS with state hashing and rollback-and-replay recovery, serde + bincode, tokio, log + simplelog.
- The game: lobby, draft/ban, build, battle, round result and game over; 13 unit kinds, unit packs, techs, an economy and an AI opponent; camera pan, zoom and rotation; an escape menu with settings; 18 determinism tests in `src/determinism.rs`.
- Documents: `balance/` (unit and tech numbers, matchup notes), `docs/superpowers/` (past designs and plans), and an agent setup in `.claude/` (CLAUDE.md, GUIDELINES.md, PLANNING.md, TASKS.md, CHANGELOG.md, rules and three skills).

The plan: overhaul this into a new implementation, from the ground up wherever the design calls for it. The old code is a reference and the subject of the legacy audit, not a base to patch. It stays untouched until `SPECS.md` merges; then the rewrite replaces it.

Already decided by treemom:

- B3.1 The old stack is one option among others, not the default.
- B3.2 Every unit currently enabled must still exist and work in the first milestone, even if it changes.
- B3.3 Mine the old documents for the audit's Lessons list: the architecture principles in `.claude/GUIDELINES.md` (canonical player IDs, sender-embedded IDs, determinism constraints), the decisions and fixed desync bugs in `.claude/CHANGELOG.md` (for example the canonical sort by unit ID, and unit IDs sent with each build), the backlog in `.claude/TASKS.md` and the roadmap in `.claude/PLANNING.md`.
- B3.4 The agent setup in `.claude/` is superseded by `context/`. In the rule-book pull request: retire `TASKS.md`, `PLANNING.md`, `CHANGELOG.md`, `rules/session-hygiene.md` and the `handoff` and `update-docs` skills (work files and log entries replace them); keep the `condense-repo` skill for later cleanup passes; and replace `.claude/CLAUDE.md` with the root pointer files, moving into `context/setup.md` only these of its rules: verify with the test command before saying done; re-read a file before editing it and check the edit applied; and when renaming anything, search separately for calls, type-level uses, string literals, `use`/`mod` lines and re-exports. Drop its "phased execution" and "sub-agent swarming" rules, which conflict with this prompt's phases and gates.

[The B3.1 to B3.4 numbers are mine, added so other files can cite one decision.]

## B4. Hard rules from the client, grader or team, verbatim

- B4.1 Player outcomes should always be aligned -- the same winner should occur on all clients, for the same reasons, and be confirmable as aligned
- B4.2 There are likely to be 1000s of entities represented at once, so their pathing logic and all physics calculations must be written as efficiently and low-cost as possible
- B4.3 Do not expose personal information of the developer, playtesters, or users, to the public repository. Always anonymize any feedback or information gained.

[Numbers mine.]

## B5. Technical constraints

- B5.1 Language: Rust.
- B5.2 Everything else is open. For every system (rendering, windowing and input, UI, networking and the netcode model, simulation structure, pathfinding, physics and collision, audio, serialization, logging, dev tools and test environment, build and packaging) research the options and propose two or three with a recommendation, each as a design note for the design gate. The old stack is one option, not the default.
- B5.3 Where a choice depends on speed or determinism (pathfinding and collision for 1000s of units, fixed-point or float maths, netcode under latency), measure it with a spike before recommending.
- B5.4 2 to 8 players per match. The first milestone delivers 2, and the architecture and netcode must reach 8 without another rewrite.
- B5.5 Low reliance on graphical rendering: simple visuals; the simulation and the netcode carry the game.
- B5.6 Windows and Linux desktop application.
- B5.7 Runs on average hardware.

[Numbers mine.]

## B6. Deliverables, in order

1. SPECS.md describing the planned base implementation of the game, a full rewrite of the existing codebase
2. A visual proposal for each core screen of the game proposed in SPECS.md, as a static mockup image per screen, committed under `design/` (the rough wireframes come earlier, with the design notes)
3. An overhauled prototype of the mech game, built off of SPECS.md: the first milestone below, replacing the existing code in `src/`

## B7. First milestone (the first build stops here)

A 2-player online match with accurate state-sync, in which:

1. All units currently enabled still exist and function, even if they are changed.
2. Camera controls, panning and zoom all work fluidly. Inspiration can be taken from Mechabellum's camera control, which is extremely crisp and intuitive.
3. Match hosting and joining are functional and easy.
4. The settings menu is improved, fleshed out, well integrated, and supports multiple display modes.
5. Logging for battles, matches, servers and so on is traceable and useful for debugging.
6. Any other clearly defined section of the original game that is important to bring into the overhauled game. Propose these from the legacy audit; treemom decides which ones join.

Everything else, including matches of more than 2 players, waits for a later milestone.

## B8. Rules to reuse from past builds

Accessibility rule set shared by past builds (newest first; all public Sun-flow repos):

- Sun-flow/AgentHub-Dashboard: context/definition-of-done.md items W1-W9 and context/decisions/2026-11-20-accessibility-from-past-builds.md (the most complete merge of the others, Dec 2026)
- Sun-flow/TrackFlow-Company-Overhaul: uis/AGENTS.md "Accessibility"; docs/milestones/milestone-1/definition-of-done.md A1-A5 and V10 (adds form errors tied with aria-describedby and announced with aria-live)
- Sun-flow/tailwind-dashboard: .agents/rules/accessibility.md; resources/design-spec.md sections 3 and 10
- Sun-flow/html-tailwindcss-project: .agents/rules/accessibility.md

These were written for web UIs. Carry over the intent, translated to a native game UI: every menu and control usable by keyboard, text contrast of WCAG AA 4.5:1, information never shown by colour alone (unit teams, health, alerts), a reduced-motion option, and an automated check plus a manual walkthrough of every screen.

Programming guidelines from past builds (newest first):

- Testing: docs/testing/GUIDELINES.md and .claude/rules/testing.md in Sun-flow/AgentHub-Dashboard and Sun-flow/TrackFlow-Company-Overhaul (the same testing kit, from Sun-flow/claude-testing-toolkit). Risk tier per change; tests written from the spec before the code and seen failing first; expected values from the spec or a hand calculation, never from running the code; never weaken, skip or delete an existing test to get green; no real clock, network or randomness in unit tests; report the exact command, test count and what was not run.
- Code quality: Sun-flow/TrackFlow-Company-Overhaul docs/milestones/milestone-2/guidelines.md. Descriptive names; each function has a single responsibility and is pure (works only on its inputs, no global state); any repeated task gets its own function; handle empty, missing and null cases; immutable by default; comments only for complex logic; consistent formatting; research and test a search or pathing method before assuming it is optimal; one clear command to type-check and run the code during development.
- Agent rules: Sun-flow/TrackFlow-Company-Overhaul AGENTS.md "Code wins" and "Hard rules" (code, tests and git history beat notes; invent no facts; one milestone at a time, park other ideas in a future-work file; the reviewer merges; never force-push shared branches; commit nothing private to a public repo).
- Spec discipline: Sun-flow/tailwind-dashboard .agents/rules/core-rules.md (the spec is the standard; add no standards in other files; read before editing; small focused diffs; reuse shared components; every number from one data source; verify against the definition of done before saying done).
- Structure for parallel work: Sun-flow/AgentHub-Dashboard context/setup.md "Building index.html" (each feature area owns a marked region so branches do not conflict; shared code is generic; record ideas ruled out for good).

Translate the web- and TypeScript-specific parts to Rust: in Rust, "pure and immutable by default" means no global mutable state, values immutable unless declared mut, and simulation logic kept apart from rendering and I/O so it stays deterministic and testable. The commands are in the test command field.

## B9. Test command

    cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test

(cargo check for a fast type-check while working)

The existing code is exempt until it is overhauled. On main at 9c2f526, `cargo test` passes (18 tests), but `cargo fmt --check` and clippy fail on the old code (6 clippy errors). Do not fix old files only to make these pass; every new or rewritten file must pass all three.

## B10. The process: rules, phases and gates

Your job is to plan this project and then execute the plan, in the phases below, in order. Each phase depends on the one before it. Do as much as you can in this session, and stop at the three gates marked **GATE**.

### B10.1 Rules that apply from the first minute

1. **The brief is law.** Where any other document, design, habit or idea disagrees with the brief, the brief wins. Only treemom can approve a departure from it, and each approved departure is listed at the top of the brief file.
2. **Never commit to the default branch.** Every change, planning notes included, goes on a branch and reaches the default branch through a pull request that treemom merges. Never merge your own pull request.
3. **Spec before code.** No file matching src/**, **/*.rs, Cargo.toml, Cargo.lock, build.rs may be created, changed or deleted on any branch, even as a scratch file, until `SPECS.md` has been committed alone and that commit is on the default branch. Matching files that already exist when this kickoff starts may stay as they are until then. The one exception is the `spikes/` folder (Phase 3). Git history cannot be taken back.
4. **Fetch first.** A cloud clone can start far behind the remote. Run `git fetch origin --prune` before reading anything, and cut branches from the current `origin/<default branch>`.
5. **Write it down in the turn you learn it, and push.** The next session starts with no memory of this one and sees only what is on GitHub. Unpushed work is lost.
6. **Never guess silently.** When the brief is unclear, record the question with a proposed default that stays within the brief, then keep working on that default.
7. **Design before spec.** A default keeps the planning moving, but it never settles a design choice or the fate of anything already in the repository. Those are put to treemom as options with evidence, and `SPECS.md` is written only from the choices they make (Gate 2).

### B10.2 Phase 0: Orient

- Fetch, read the repository as it stands, and read every input listed under "Inputs" above.
- If the repository already has a `context/` folder or a `SPECS.md`, read it, work out which phase the project is in from what is merged, and continue from there instead of starting over.
- Note the baseline for `setup.md`: the default branch's commit as this kickoff begins, and the result of running the test command on it, if there is one. A failure that is already there is listed as known. Do not change old files only to make it pass.

### B10.3 Phase 1: Gather the brief

- Create `context/brief.md`: a complete, faithful transcription of every brief source, split into numbered sections (B0, B1, B2 ...). Keep the client's wording. Put your own notes in square brackets. Open the file with the line "The brief is law" and the list of approved departures (none yet).
- Put treemom's own context messages in the brief too, as their own section.
- Raw inputs (screenshots, PDFs, exports) may sit in `context/_raw/` while you transcribe them. Delete them in a later commit once they are fully synthesized; git history keeps them. Say in the log entry which commit still has them.
- **Legacy audit.** If the note above on what is already in the repository says anything other than "none", create `context/legacy.md`: an inventory of the repository at the baseline commit, written from reading the code and, where you can, running it (say which, per row). Give one row to every feature, screen, system, tool, data set and document, and one to every known bug or weak spot. Each row has an ID (L1, L2 ...), what it is and where it lives, how it behaves today, a proposed fate (**keep**, **change** or **drop**) with a one-line reason, and an empty Decision column for treemom. Add a "Lessons" list: what the old work learned the hard way (bugs fixed, approaches tried and ruled out, constraints discovered), each with its source (commit, file or document). Include any agent instruction files and planning documents already there, proposing for each whether its rules move into `context/setup.md` or are retired, so that only one set of rules is in force once the rule-book pull request merges. Nothing is carried over and nothing is dropped silently: only treemom's decision settles a row.

### B10.4 Phase 2: Build the rule book

Create these files in `context/`. Keep the folder lean: change an existing file before adding a new one, and add no file or routine that a short-lived session will not keep up.

- **`README.md`**: one paragraph on what the project is, a numbered "Start here" reading list (brief, definition of done, to-do, setup, open questions and decisions, the legacy audit and the design index once they exist, the deliverable checklist in hand), and an index table with one row per file or folder in `context/`.
- **`definition-of-done.md`**: every expectation in the brief as a numbered, checkable item, grouped by category with a letter prefix (for example P for process, S for spec content, T for technical constraints, then one group per feature area, and W for accessibility). Each row has an ID, the requirement, its source (the brief section, `derived` when it follows from a brief rule without being stated, `legacy <ID>`, or `decision <file>`), and how a reviewer checks it. Never reuse a prefix that `SPECS.md` will need for its own numbering.
- **Accessibility and other reusable rules:** read the sources listed under "Rules to reuse from past builds" above, keep the rules that fit this project, and add them to the definition of done as their own numbered group, citing where each came from.
- **`open-questions.md`**: an Open table (number Q1, Q2 ..., the question, a proposed default that stays within the brief, what it affects) and an Answered table. Ask about every gap, ambiguity, unstated format, and conflict between sources.
- **`decisions/`**: one note per decision or batch of answers from treemom, named `YYYY-MM-DD-<slug>.md`, in their words, saying what it changes. A note that replaces an earlier one marks the old note `superseded by <file>`.
- **`domain.md`**: the entities, their relationships, and the consistency rules any example or hardcoded data must satisfy.
- **`deliverables/`**: one checklist per deliverable listed above, each item referencing definition-of-done IDs. The `SPECS.md` checklist holds the required outline (Phase 4), and one more checklist holds a final review script that mirrors how the work will be evaluated.
- **`todo.md`**: the plan as phases with checkboxes, top to bottom. The first unticked box is always the next action. A box is ticked in the commit that finishes it. Work beyond the first milestone sits under a "Later" heading at the bottom, without checkboxes. No status block that every session rewrites.
- **`setup.md`**: the session routine (below), the repository facts, "Rules that are easy to break", "Which source wins" (on what to build: brief, then decisions, then definition of done, then `SPECS.md`, then checklists; on what exists: git and the files themselves; when two disagree, correct the lower one and never change the brief), "Where things go" (a table: each kind of fact and its one home), tools, and a dated "Gotchas and preferences" list.
- **`work/`** and **`log/`**, each with a README giving its rules and format:
    - A work file is named for its branch (every character other than a letter, digit, `.`, `_` or `-` becomes `-`). Its first line is `# <goal in plain words>`, then: branch and PR, State, Next action, Tried and ruled out, Waiting on treemom, Last verified (command, result, UTC date). About 300 words. Only its own branch edits it.
    - A log entry is named `YYYY-MM-DD-HHMM-<slug>.md` in UTC, with: date and who, PR and branch, Input, Changed, Verified, Open. Never edited once merged. Nothing keeps a list of entries, so parallel branches never conflict on a shared table.
- **`_templates/context-note.md`**: front matter (title, topic, sources, updated, status) and Summary, Details, Open questions, Related.
- **`check.py`**: a script needing only Python 3 and git that changes nothing and exits 1 on any failure. It checks: (1) no commit creates, changes or deletes a file matching src/**, **/*.rs, Cargo.toml, Cargo.lock, build.rs unless `SPECS.md` was first committed alone, earlier, counting only commits after the kickoff's baseline (the default branch's commit when this kickoff began, recorded in `setup.md`), and no uncommitted change in the working tree touches such a file before then; (2) every relative Markdown link in `context/` and every `@` import in the root agent files resolves; (3) every file in `context/` appears in the README index; (4) every definition-of-done ID mentioned anywhere is defined exactly once and is covered by some deliverable checklist; (5) every question number mentioned has a row in `open-questions.md`; (6) log and work file names follow their rules, and no work file survives on the default branch; (7) nothing is committed on a local default branch that is not on the remote; (8) once `SPECS.md` exists, every row of `legacy.md` and of the design index has a decision; (9) no file outside `spikes/` and `context/` mentions a path inside `spikes/`. It also lists every unmerged remote branch with the goal line of its work file, so a new session sees work in flight. Add a short test for the commit-order check.
- **Root `AGENTS.md` and `CLAUDE.md`**: short pointers, no project facts. They say "read these two files in full first", import `context/README.md` and `context/todo.md` (each `@context/...` line alone on its line, no backticks), and restate the rules that cannot wait: spec before code, never commit to the default branch, run `python3 context/check.py` at start and before every push, and claim and close work with work files and log entries.
- If the repository has CI, run `check.py` and the test command on every pull request.

**Session routine** (write it into `setup.md` and follow it yourself from now on):

1. Fetch, then work on a branch cut from the current remote default branch, or continue an unmerged branch that covers your task.
2. Read the "Start here" list.
3. Run `python3 context/check.py` and read all of it. If an unmerged branch covers the same work, read its work file and tell treemom before starting. Fix any failure you did not cause; if the failure is the spec-before-code rule, stop and tell treemom.
4. Claim: in your branch's first commit, add its work file and push.
5. While working, record each fact in its home in the turn you learn it, keep the work file current, and push unfinished work.
6. Before stopping, if unfinished: update the work file and push. If ready to merge: merge the remote default branch in, tick finished boxes in `todo.md`, and in one closing commit delete the work file and add a log entry. Run `check.py`, push, and open or update the pull request saying what it changes and what is left.

**GATE 1.** Open one pull request with `context/` and the root pointer files. In the pull request and in your reply to treemom, list every open question with its proposed default and ask them to answer or accept the defaults. If there is a legacy audit, list its rows with their proposed fates and ask for a decision on each; rows they leave open carry into Gate 2. While you wait, you may start Phase 3 on the proposed defaults, on a branch cut from this one. When answers come, record them in `decisions/`, move each question to Answered, and fold any changed requirement into the definition of done first.

### B10.5 Phase 3: Design, with treemom

`SPECS.md` records decisions. This phase is where they are made: treemom sees every real choice as options, with evidence, before anything is fixed.

- **`context/design/README.md`**: an index table with one row per system or feature area of the product (take the list from the definition of done, the technical constraints and `legacy.md`). Each row has the question to settle, the note that covers it, your recommendation, what the first milestone needs from it, and treemom's decision (empty until they give it). Where the brief or an earlier decision already fixes the answer, say so in the row, cite it, and write no note.
- **One design note for each row with a real choice**, `context/design/<system>.md`: what the system must do (definition-of-done IDs, and the legacy rows it replaces); the constraints on it; two or three options, each with how it works, what it costs, its risks, and what it rules out for other systems; the evidence; your recommendation and why; and a Decision section left empty. Where a choice in one note limits the choices in another, say so in both.
- **Evidence, not memory.** Check versions, maintenance, licences and known limits against current sources, and cite each with a link and the date you checked. Where a choice turns on a number (speed, memory, determinism, latency), measure it with a spike.
- **Spikes.** A spike is a throwaway experiment that answers one design question. It lives in `spikes/<slug>/` with a README giving the question, the method, the machine, the result and the date. Rule 3 does not apply inside `spikes/`. Nothing outside `spikes/` may depend on it, and nothing is copied from a spike into the build: what a spike proves reaches the product only through `SPECS.md`, and is built test-first like everything else. Quote each result in the design note that uses it.
- **Wireframes.** If the product has screens, add a rough wireframe of each core screen in `context/design/wireframes/`: boxes and labels only (SVG or a text sketch), showing what is on the screen, its states, and where each control leads. They are for discussing layout and flow, not appearance.
- **First milestone.** Say in the index what the first milestone needs from each system and what waits for later. If `legacy.md` holds something that should join the first milestone and is not named there, propose it.

**GATE 2.** Open one pull request with `context/design/` and any `spikes/`. In the pull request and in your reply to treemom, summarize each system: the options in a line each, your recommendation, and the trade-off they are choosing between. List every row of `legacy.md` that is still undecided. Then discuss it with them: expect questions and changes of direction, revise the notes, and write up any option they raise. This gate needs treemom's own choice on every row of the design index and of `legacy.md`. Your recommendations and proposed defaults do not pass it, and silence is not approval. Record each choice in `decisions/` in their words and in the note's Decision section, turn every legacy row decided as keep or change into a definition-of-done item, and do not start `SPECS.md` until this pull request is merged.

### B10.6 Phase 4: Write SPECS.md

Write `SPECS.md` at the repository root, from the decisions made so far and nothing else. If writing it turns up a choice nobody has made, go back to a design note and ask. Its quality bar: a coding agent given only this file could build the whole deliverable without asking a single question. Follow this outline, and map every definition-of-done item to a section of it:

1. Product description: what the game is, who plays it, and what this deliverable is for.
2. Tech stack and constraints, exact: toolchain and crate versions, target platforms, banned tools, each choice citing its design decision.
3. Decisions and assumptions: every answered question, legacy decision, design choice and accepted default, numbered (A1, A2 ...) with its source.
4. Core loop and match flow: every phase as a state machine, with its entry and exit conditions, timers, and what each player can do in it.
5. Architecture: the modules, what each owns and may depend on, and the data flow of one frame. The simulation is separate from rendering, input, networking and I/O.
6. Simulation and determinism: tick rate, number representation, ordering rules, randomness, entity IDs, what is hashed, how clients confirm the same outcome, and what happens on a mismatch.
7. Networking: topology, every message with its fields, hosting and joining, state sync, latency handling, disconnects, and how the design reaches 8 players.
8. Entities and combat, with numbered specs: units, stats, targeting, movement, pathfinding, collision, projectiles, techs and economy.
9. Performance budgets: entity counts, tick and frame time, memory and bandwidth on the target hardware, and how each is measured.
10. Screens and interface, one section per screen from the wireframes: contents, states and navigation; camera and input controls; settings and display modes.
11. Accessibility rules, from the reusable rules group in the definition of done.
12. Data: the complete unit, tech and economy tables written out, plus derived values, satisfying every rule in `domain.md`.
13. Dev tools, logging and test environment: log events and their format, how a battle or match is traced end to end, the determinism harness, and debug tools.
14. Acceptance criteria: a numbered list of verifiable conditions, at least one per interactive behavior, per hard rule and per performance budget.
15. Milestones and out of scope.

Whatever the outline, `SPECS.md` must contain: every decision and accepted default, numbered (A1, A2 ...) with its source (a question, a legacy row or a design note); numbered, verifiable acceptance criteria, at least one per interactive behavior and one per evaluation point in the brief; a mark on every spec and criterion saying whether it belongs to the first milestone; and an out-of-scope list that includes every legacy row decided as drop.

Then:

- Cross-check the data against `domain.md` and every derived number by hand.
- **Cold-read test:** give `SPECS.md` alone to a fresh agent and ask it to list every question it would need answered to build from it. Fix the spec until the list is empty. Record the result in your log entry.
- Commit `SPECS.md` **alone**: that commit touches no other file. Put it in its own pull request holding only that commit, so it stays alone however the pull request is merged (tell treemom not to squash it together with anything else). Ticking boxes and the log entry go in a separate, later pull request.

**GATE 3.** Stop and ask treemom to merge the `SPECS.md` pull request. Create, change or delete no file matching src/**, **/*.rs, Cargo.toml, Cargo.lock, build.rs until it is on the default branch and `check.py` passes on a fresh fetch.

### B10.7 Phase 5: Build, bound to the spec

- Build the first milestone and stop. Everything marked for later stays under "Later" in `todo.md` until treemom starts the next milestone.
- Cut every build branch from the default branch after the `SPECS.md` merge.
- Build in the order the deliverable checklist gives: shared foundation first, then feature areas, then cross-cutting passes (responsive, accessibility), then the final review.
- **The spec leads.** If the build needs something the spec does not say, or must differ from it, change `SPECS.md` first in a commit of its own, then build. Never let the build and the spec drift.
- Write tests from the spec and the acceptance criteria before the code, and watch them fail for the expected reason before making them pass. Expected values come from the spec or a hand calculation, never from running the code. Never weaken, skip or delete an existing test to get green; if a test looks wrong, stop and tell treemom.
- Give each feature area its own marked region in the code so parallel branches do not conflict, and record those conventions, plus any idea ruled out for good, in `setup.md`.
- Where the build replaces old code, cover each legacy row decided as keep or change with a test written from the spec before the old code is removed.
- Each pull request says which spec sections and definition-of-done IDs it covers and how you verified them.
- A design tool or mockup is guidance only. Record where it diverges from the definition of done, adopt what fits through a spec change, and reject the rest in writing.

### B10.8 Phase 6: Final review and handoff

- Run the final review checklist against every definition-of-done item in the first milestone, in every target environment named in the technical constraints.
- Fix what fails and re-run only the failing checks.
- Tick the remaining boxes, close your work file with a log entry, and tell treemom the work is ready for review, with the pull request links.

### B10.9 How to report to treemom

Lead with the outcome or the question. Name each open question with its proposed default. Back every "done" with the command you ran and its result, and say what you did not run.

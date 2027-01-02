# Mockups

One static mockup per screen of `SPECS.md` section 10 (definition of done VZ2, VZ3; brief B6.2; format from Q17): a PNG at 1,920 x 1,080 with its SVG source beside it. They show appearance only. A mockup is guidance: where the build or a mockup should differ from `SPECS.md`, the spec is changed first or the difference is rejected in writing (VZ4, section 15.4).

Made 2026-12-10, after `SPECS.md` merged; reviewed by treemom the same day and redrawn to her answers (below).

## The images

Every image shows the same match: Kestrel (seat 0, team entry 1, the local player) against Halcyon (seat 1, entry 2), round 3, wall layout "Two pillars", interface scale 100%.

| Image | Spec section | State shown |
| --- | --- | --- |
| [10-02-main-menu.png](10-02-main-menu.png) | 10.2 Main menu and the Join panel | Join panel open, invite filled in from the clipboard, focus on Connect |
| [10-03-lobby.png](10-03-lobby.png) | 10.3 Lobby | Host's view, online, both seats filled, the other player ready, Start disabled with its reason |
| [10-04-draft-ban.png](10-04-draft-ban.png) | 10.4 Draft/ban | Choosing: one kind banned, focus on a second card, its detail line |
| [10-05-build.png](10-05-build.png) | 10.5 Build | Planning: a locked pack selected, its panel with a changed stat, an owned tech and techs to buy; this round's pack marked as movable |
| [10-05-build-placing.png](10-05-build-placing.png) | 10.5 Build | Placing: an invalid ghost in the warning colour with a cross; two shop items disabled with their reason; nothing selected, so the pack panel is hidden |
| [10-06-battle.png](10-06-battle.png) | 10.6 Battle | Fighting, in sync, a unit hovered; Health bars "when damaged", Damage numbers on |
| [10-07-round-result.png](10-07-round-result.png) | 10.7 Round result | A verified round (nothing says so), the damage chart, countdown running, focus on Continue |
| [10-08-game-over.png](10-08-game-over.png) | 10.8 Game over | Decided on life points, the match statistics, a rematch requested |
| [10-09-settings.png](10-09-settings.png) | 10.9 Settings and display modes | Controls page, one binding changed and not applied, focus on its Change button |
| [10-10-escape-menu.png](10-10-escape-menu.png) | 10.10 Escape menu | Over the Build screen in an online match, focus on Resume |
| [10-11-chat.png](10-11-chat.png) | 10.11 Chat | Open over the Battle screen, focus in the input field (the closed state is in the Build and Battle images) |
| [12-look-sheet.png](12-look-sheet.png) | 12.6 and 12.9 | Reference sheet, not a screen: the 13 shapes, the 8 team entries turned and bold, the rim, the Build marks, the Mute button |

Each SVG also names its section in its `<title>` and `<desc>`.

## How they are made

- `mocklib.py`: the palette of sections 12.6 and 12.12, the shapes of 12.9, the widgets, the arena view of 10.12 for seat 0.
- `make_mockups.py`: one function per screen; writes the SVG files and `contrast.md`, and exits 1 if any text or palette pair fails its contrast rule.
- `render_png.js`: renders each SVG to its PNG with Playwright's Chromium.

Run `python3 context/design/mockups/make_mockups.py`, then `node context/design/mockups/render_png.js`. Change the scripts, never an SVG by hand.

Fonts: the game will use the interface library's built-in fonts (section 10.13). The PNGs were rendered with Inter and DejaVu Sans Mono as stand-ins, in one weight, at the sizes of 10.13 (16, 13 and 22 points, larger only for headlines and timers).

## The rules a still image can show (VZ3)

- **Contrast (R11.3).** [contrast.md](contrast.md) lists every text colour on the surface it is drawn on, per image, and the palette pairs of section 12.12. All pass. Text is never on a team colour. In the escape-menu image the dimmed screen behind the menu is not meant to be read and is not counted.
- **Focus (R11.2).** One control per image carries the 2-pixel ring in the focus colour, one pixel away from the control.
- **Not colour alone (R11.4).** Teams: swatch with pattern, and the name. Ready: a tick and READY. A taken team entry: a padlock and "taken". Banned: a cross and BANNED. A pack that can still be moved: an outline and a ground tint that a locked pack lacks. Selection: corner brackets. Invalid placement: a cross on the ghost as well as the warning colour. Muted: the button pressed in, with a slash. Chart lines: a marker shape and a dash pattern per player. A shop item that cannot be bought: a dashed frame and the reason. Owned tech: a tick and "Owned". Health: bar length, and notches in the outline below half. Barrier: a ring, with a second arc for its remaining HP. A changed setting: a dot and "changed". The chosen speed: a heavier frame and a tick. Walls: a hatch.

## treemom's review, 2026-12-10

She reviewed every image and finding ([decision note](../../decisions/2026-12-10-mockup-review.md), Q58 to Q70). The spec was changed first (decisions A86 to A97), then the images here were redrawn, so they show the screens as decided:

- Approved as drawn: main menu, lobby, draft/ban, battle, settings, escape menu, and chat with Mute as an icon button.
- Build: a pack that can still be moved has an outline and a ground tint in the success colour, and a locked pack has no mark; an invalid ghost is in the warning colour with a cross and no sentence; the pack panel is hidden when nothing is selected, and the arena view grows.
- Round result: centred, no "Verified" block, the round's damage as ranked bars divided by pack.
- Game over: no "Verified" line, and match statistics (army value, tech share, damage by unit kind and round).
- Look: the Ranger is a narrow diamond and the Interceptor a three-armed shape; every shape keeps a rim in its team colour; patterns turn with the unit and differ by what is drawn (solid, stripes, dots, one band, cross-hatch, half, quarters, rings); no team marker.

**Q62**, the shape of the board in a wide window, she answered later the same day: "Widen the board, keep units facing up" ([decision](../../decisions/2026-12-10-board-shape.md)). The duel arena is now 960 from back edge to back edge and 1,680 across (section 12.5), and the Build, Battle and Round result images are redrawn on it: Build at the camera's start (the zone fit of section 10.12), Battle and Round result with the whole field in view. The redrawn images have not been reviewed again.

Later again that day, after looking at screenshots of the pre-overhaul prototype with treemom, five things from its look were drawn in ([decision](../../decisions/2026-12-10-old-prototype-look.md), Q82): a tier stripe on each shop item, a name-and-round label on each pack of the Build screen, a line of control hints in the Build toolbar, bars one line high with the living-unit counts at the lower left of the battle, and the invite code drawn large in the monospace font and the accent colour (main menu and lobby). treemom reviewed the nine redrawn images on a second review page and approved every one ("all approved.", 2026-12-10 09:53 UTC). With the three she approved as drawn in the first review (draft/ban, settings, escape menu), all twelve images are approved and guide the screen packages.

Chat in the lobby: the lobby image docks the chat panel on the right, always open, where section 10.11 had closed chat lines at the lower left on every screen; treemom chose the image, and the spec was changed to match, keeping its 480-point panel width ([decision](../../decisions/2026-12-10-lobby-chat.md), Q111).

The lobby image also differs from the build in two ways treemom settled while reviewing package 25 ([decision](../../decisions/2026-12-10-package-25-readings.md)): focus starts on Ready, as the image shows, and the spec was changed to match (Q112); the invite code and Copy are stacked, the code above Copy, not on one row as drawn (Q114).

The two Build images no longer hold in several parts, which treemom settled while reviewing package 26 on two pages, the second with pictures ([decision](../../decisions/2026-12-11-package-26-build-screen.md), Q122 to Q152). The images are not redrawn. In `10-05-build-placing`, the whole state shown is gone: there is no placement ghost, and a pack clicked in the shop drops into the deploy zone, selected (Q147); and a shop item that cannot be bought is only faded, with no reason drawn until the player tries to buy it (Q129). In `10-05-build`, the pack panel is drawn docked, with the field narrowed beside it, where it now floats over the right edge of a field that keeps its size (Q146); the toolbar is drawn between the shop and the panel, where treemom chose the full width (Q145); and the panel's heading is the kind's name, "Striker", not "Strikers" (Q123). In both, the tier headings' "N gold each" is dropped, as each item shows its price (Q152), and the shop offers every kind that is not banned, not only those drawn (Q124). Looks where a mockup and the spec differ are now put to treemom as comparisons; neither wins by default (Q122, VZ4).

Reviewing package 27 ([decision](../../decisions/2026-12-11-controls-and-packages-23-24-27.md), Q194 to Q204), treemom chose the images over the spec in one place: `10-04-draft-ban` and `10-08-game-over` have no match top bar, and the spec now says so (Q194). Two things in the images no longer hold, and they are not redrawn: `10-08-game-over` shows focus on Rematch, where focus now starts on the first control (Q198), and its player chooser is drawn as a drop-down, where it is a row of buttons (Q197); `10-06-battle` shows the sync line ("in sync"), which a player now sees only with the debug tools on (Q203). The ban cards carry the kind's name, "Bruiser", not the plural drawn (Q195).

Reviewing package 28 ([decision](../../decisions/2026-12-11-package-28-battlefield.md), Q205 to Q212), treemom kept the images' look in three places, and the spec now says so: the ground outside the arena is darkened (Q207), walls carry the hatch and a light edge (Q208), and the selection is drawn in the focus colour (Q212). Two things in the images no longer hold, and they are not redrawn: the Build images draw every unit facing straight up the screen, where each faces the arena centre (Q205), and a hit flash is a lightened fill with its pattern, not the plain white drawn (Q206).

## What the mockups add that the spec does not give

- Headings and column labels: "Shop", "Players", "Match settings", "Team colour and pattern", "Chat", "Menu", "Rounds", "Statistics", "Techs for Striker", "Before / Change / After", "First key / Second key", "Damage this round", "Match statistics", and readable names for the actions of 12.10.
- A control outline colour, `#6B7686` (the wall colour; 3.4 : 1 on a panel), and a divider colour, `#3A424E` (decoration only).
- The selection brackets are drawn in the focus colour; walls carry a diagonal hatch; a ground grid is not shown.
- The speed control shows the chosen speed with a tick; the sentence beside it carries the three facts of R7.18.

## The second milestone's screens (package 42)

`SPECS.md` 16.8 changes the lobby, Build, Battle, Round result and Game over for more than two players, and adds the standings list and the board tabs. These images show those screens for the screen package (43). They are drawn as the first milestone's screens are now decided, not as its older images show them: the toolbar runs the full width (Q145), the shop has no price in its tier headings (Q152), the sync line is gone from the status row (Q203), and the Units icon closes the top bar (Q233).

Made 2026-12-12 and reviewed by treemom the same day on a page with five this-or-that looks, five images to approve and two open points ([decision](../../decisions/2026-12-12-larger-battles-mockups.md), Q275 to Q286). The spec was changed first (A130), then the images were redrawn to her answers; the second looks she did not choose were removed. Her note on the free-for-all's Game over, "this is a great postgame mockup", is why the round robin's Game over now has the same layout.

Free-for-all: Kestrel (slot 0, entry 1), Halcyon (2), Marlin (3) and the AI Anvil (4), round 5, wall layout 8 "Four pillars". Round robin: eight seats, entries 1 to 8, the AIs Anvil and Bastion, round 5, wall layout 2; Juniper went out in round 4, so Anvil fights a copy of Osprey on board 4.

| Image | Spec section | State shown |
| --- | --- | --- |
| [16-03-lobby-rr.png](16-03-lobby-rr.png) | 16.8, 10.3 | Host's view, Mode "Round robin (8 players)": eight seats in one column with the settings beside them, an empty seat with focus on Add AI, two AI seats with made-up names, "AI" and Remove |
| [16-05-build-ffa.png](16-05-build-ffa.png) | 16.8, 10.5 | The whole arena with every other player's packs of earlier rounds facing the centre; the standings open |
| [16-05-build-rr.png](16-05-build-rr.png) | 16.8, 10.5 | The player's own board in their planning frame, the opponent's packs turned (R16.6); "Board 2 against Halcyon" in the top bar; the standings with each player's board |
| [16-06-battle-ffa.png](16-06-battle-ffa.png) | 16.8, 10.6 | Four armies meeting in the middle, the camera zoomed in; every player's points in the top bar and the standings list |
| [16-06-battle-rr.png](16-06-battle-rr.png) | 16.8, 10.6 | On the player's own board; board tabs with the pair's swatches and names, the own board marked with a bar, the board in view pressed |
| [16-07-result-ffa.png](16-07-result-ffa.png) | 16.8, 10.7 | Time ran out with three armies left: points before, gained and after per player, the damage chart |
| [16-07-result-rr.png](16-07-result-rr.png) | 16.8, 10.7 | One block per board in a column, the own board first and outlined, a copy named "Copy of Osprey" with no LP; the damage chart of the board in view beside them |
| [16-08-game-over-ffa.png](16-08-game-over-ffa.png) | 16.8, 10.8 | "Marlin wins the match": the placings with points beside the best packs, the army value and tech share of four players below; a scroll bar |
| [16-08-game-over-ffa-lower.png](16-08-game-over-ffa-lower.png) | 16.8, 10.8 | The same scrolled down: the Rounds panel and the damage by unit kind, with the buttons still at the bottom |
| [16-08-game-over-rr.png](16-08-game-over-rr.png) | 16.8, 10.8 | "Osprey wins the match": the placings of eight (two share third place) beside the best packs, the charts below, each line ending in the round its player went out |
| [16-08-game-over-rr-lower.png](16-08-game-over-rr-lower.png) | 16.8, 10.8 | The same scrolled down: the Rounds panel with each board's winner per round, and the damage by unit kind with its row of player buttons wrapping |

Readings drawn where 16.8 says nothing, now in the spec and marked for treemom in A130: the board tabs stay in the top bar on the Result screen, so the damage chart can show another board; a round robin's Rounds panel lists every board's winner; the buttons stay while Game over scrolls. Also drawn and not in the spec: the standings mark the local player with "you", and the free-for-all's headline is "Time ran out" when several armies are left at the battle clock's end.

Made by `make_mockups_16.py`, which reuses `mocklib.py` and the pieces of `make_mockups.py`, so the first milestone's images are unchanged; its contrast check is written to [contrast-16.md](contrast-16.md), and every pair passes. Run `python3 context/design/mockups/make_mockups_16.py`, then `node context/design/mockups/render_png.js 16-` (the argument renders only the SVGs whose names start with it).

## The reinforcement cards' screens (package 71)

`SPECS.md` 20.10 adds the cards to the Build, Battle, Round result and Game over screens, the lobby and the Units guide.
Made and redrawn on 2026-12-22.

Unlike the images above, these are drawn over pictures of the game as built (`20-base/`, taken from version 0.6.1 with packages 54 to 60 merged), so only what the cards add is a drawing.
The pictures are of a duel of Kestrel against the AI Anvil and of a free-for-all against three AIs; no other name is in them.
Card names, costs, first rounds and texts are read from the tables of section 20.4 when the script runs.

| Image | Spec section | State shown |
| --- | --- | --- |
| [20-build-offer.png](20-build-offer.png) | 20.10, The offer | Round 3 opens, nothing chosen yet |
| [20-build-offer-kind.png](20-build-offer-kind.png) | 20.10, The offer | Line Drop clicked: the line that asks for a tier 2 kind |
| [20-build-offer-tech.png](20-build-offer-tech.png) | 20.10, The offer | Heavy Drop clicked: a kind chosen, a second line for its tech |
| [20-build-offer-pack.png](20-build-offer-pack.png) | 20.10, The offer | Battlefield Promotion clicked: the packs that can be chosen, ringed on the field |
| [20-build-drop.png](20-build-drop.png) | 20.10, Drops; Refund and Sell | The offer folded to its tab, a drop with its mark, Refund and Sell in the info box of a pack of this round |
| [20-build-sell-move.png](20-build-sell-move.png) | 20.10, Refund and Sell; Moves; Held cards | A pack of an earlier round selected: Sell, stats after cards, the variant's tile; another pack moved, its old place dashed |
| [20-build-sell-mode.png](20-build-sell-mode.png) | 20.10, Refund and Sell | The Sell button over the field pressed: the gold each pack returns, the pointer on one |
| [20-build-beacon.png](20-build-beacon.png) | 20.10, Moves and beacons | A beacon being drawn: circle and bend set, the end under the pointer, the band as wide as the circle, chevrons across it pointing the way |
| [20-battle-beacon.png](20-battle-beacon.png) | 20.10, Moves and beacons | The same beacon in battle: its band fainter, with arrowheads, under everything else |
| [20-build-ffa.png](20-build-ffa.png) | 20.10, Held cards; 16.8 | Four players: the Reinforcements icon beside each name, one hovered, and the offer's tab beside the folded standings |
| [20-battle-held.png](20-battle-held.png) | 20.10, Held cards | A duel: the tiles beside each name, one hovered |
| [20-battle-ffa.png](20-battle-ffa.png) | 20.10, Held cards; 16.8 | Four players: the tiles in the standings list |
| [20-result.png](20-result.png) | 20.10, Statistics | "reinforcements N" in the Spent line, and the gold from them beside it |
| [20-game-over.png](20-game-over.png) | 20.10, Statistics | Reinforcements as the fourth part of the Spending chart, dotted; the gold from them beside each name |
| [20-lobby.png](20-lobby.png) | 20.10, Lobby | The setting, last under "More settings" |
| [20-lobby-list.png](20-lobby-list.png) | 10.3 | Terrain walls clicked: the list of its values |
| [20-guide-cards.png](20-guide-cards.png) | 20.10, Units guide | The Cards page: the categories at the left, the cards of one at the right |
| [20-look-sheet.png](20-look-sheet.png) | 20.10, 20.9 | Reference sheet, not a screen: a card of each category, a card's states, the held tiles, the battle marks and the unit card |
| [20-state-sheet.png](20-state-sheet.png) | 20.10 | Reference sheet, not a screen: the folded tab, the panel after Lock in, a card that cannot be paid, Refund and Sell in each case, a player with many cards |

Details that only the images show, approved with them:

- The panel's own texts: "Take one card, or skip.", "Line Drop is taken once you choose a kind.", "Choose below" and "Taken" on a card, "Locked in", and what a tech does at the right of the line that asks for one.
- A card about one kind whose name does not say so names the kind beside its category ("Variants · Rangers").
- A drop's label starts with an arrow onto a line, the icon of the category Unit drops.
- A moved pack has the outline of a pack of this round, and a dotted line joins it to its old place.
- While a beacon is drawn, the hint line says what the next click does.
- The variant's tile stands under the tech row with the category's icon, its name and the word "Card".
- The guide's list of categories counts the cards of each.

New since her review and not yet seen by treemom: `20-build-sell-mode.png`, `20-build-ffa.png`, `20-lobby-list.png`, `20-battle-beacon.png`, and the band and chevrons of `20-build-beacon.png`.
She reviewed the rest on 2026-12-22 ([decision note](../../decisions/2026-12-22-card-screens-review.md)); the images are redrawn to her answers.

Made by `make_mockups_20.py`, which reuses `mocklib.py`; its contrast check, of what is drawn over the pictures, is written to [contrast-20.md](contrast-20.md), and every pair passes.
Run `python3 context/design/mockups/make_mockups_20.py`, then `node context/design/mockups/render_png.js 20-`.
The PNGs were rendered with the interface library's own fonts (Ubuntu Light, Hack), installed from the `epaint_default_fonts` crate.

## The sandbox's screens (packages 82 to 88)

`SPECS.md` section 23 describes the sandbox.
Drawn on 2027-01-01 and 2027-01-02, before the section was written; treemom saw them and chose both setup views, the charts on every screen and the button on the main menu (A277 to A280, [decision](../../decisions/2027-01-02-sandbox-first-version.md)).
The fights in them are real runs of the simulation of 0.7.0, so the numbers belong together; the looks are drawings.
They are pictures of pages made outside the repository, so they have no SVG source here and no contrast table; the packages check contrast on the built screens (R11.3).

| Image | Spec section | State shown |
| --- | --- | --- |
| [23-boards.png](23-boards.png) | 23.6, Boards | Four saved boards |
| [23-setup-field.png](23-setup-field.png) | 23.6, Setup: Field | A pack of Rangers selected, its techs in the info box |
| [23-setup-lists.png](23-setup-lists.png) | 23.6, Setup: Army lists | The same board as two lists |
| [23-cards.png](23-cards.png) | 23.6, The cards panel | One army-wide card held |
| [23-battle.png](23-battle.png) | 23.6, Battle; The Charts panel | Paused at 0:05.0, the charts open |
| [23-result.png](23-result.png) | 23.6, Result | The fourth try beside the three before it |
| [23-charts.png](23-charts.png) | 23.6, The Charts panel | The total value of both armies on the setup |

Where they differ from section 23, the section holds:

- "Open a replay round", "Paste a board code", "Share", "Play as a match", "Play on as a match", "Repeat 20 times" and "Rewind this battle" belong to later versions (section 23.9); the boards have a Delete button that is not drawn.
- The cards panel has all seven categories, marks the cards that do nothing in the sandbox (R23.5) and leaves out the line of each card's first round.
- A pack's level goes up to 9 (R23.4), and the setup has a field for the seed with its refresh icon and, with a card for it, the button "Beacon"; none of this is drawn.
- The value still alive starts at the total value (R23.15): the two armies drawn start at 1,500 and 800, not at 894 and 760.
- The Charts panel has two pages, Value and Battle, where the drawing of the setup has three and that of the battle none.
  Its split by "Player" waits for more players on a side.
- The share of a damage row is of its own side's total, where the battle's drawing takes it of both sides' together, and each side's total stands beside them as a number.
- The Result has a Charts button, and the sentence that compares a try with the one before is left to the table.
- The info box is the Build screen's, with its stat icons, tech tiles and DPS.

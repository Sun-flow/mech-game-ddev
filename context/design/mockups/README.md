# Mockups

One static mockup per screen of `SPECS.md` section 10 (definition of done VZ2, VZ3; brief B6.2; format from Q17): a PNG at 1,920 x 1,080 with its SVG source beside it. They show appearance only. A mockup is guidance: where the build or a mockup should differ from `SPECS.md`, the spec is changed first or the difference is rejected in writing (VZ4, section 15.4).

Made 2026-12-10, after `SPECS.md` merged. Not yet reviewed by treemom; no screen package (11, 12, 25 to 28 of section 15.6) starts before she has.

## The images

Every image shows the same match: Kestrel (seat 0, team entry 1, the local player) against Halcyon (seat 1, entry 2), round 3, wall layout "Two pillars", interface scale 100%.

| Image | Spec section | State shown |
| --- | --- | --- |
| [10-02-main-menu.png](10-02-main-menu.png) | 10.2 Main menu and the Join panel | Join panel open, invite filled in from the clipboard, focus on Connect |
| [10-03-lobby.png](10-03-lobby.png) | 10.3 Lobby | Host's view, online, both seats filled, the other player ready, Start disabled with its reason |
| [10-04-draft-ban.png](10-04-draft-ban.png) | 10.4 Draft/ban | Choosing: one kind banned, focus on a second card, its detail line |
| [10-05-build.png](10-05-build.png) | 10.5 Build | Planning: a locked pack selected, its panel with a changed stat, an owned tech and techs to buy |
| [10-05-build-placing.png](10-05-build-placing.png) | 10.5 Build | Placing: a ghost on an invalid spot with its reason; two shop items disabled with their reason |
| [10-06-battle.png](10-06-battle.png) | 10.6 Battle | Fighting, in sync, a unit hovered; Health bars "when damaged", Damage numbers on |
| [10-07-round-result.png](10-07-round-result.png) | 10.7 Round result | Verified, countdown running, focus on Continue |
| [10-08-game-over.png](10-08-game-over.png) | 10.8 Game over | Decided on life points, every round verified, a rematch requested |
| [10-09-settings.png](10-09-settings.png) | 10.9 Settings and display modes | Controls page, one binding changed and not applied, focus on its Change button |
| [10-10-escape-menu.png](10-10-escape-menu.png) | 10.10 Escape menu | Over the Build screen in an online match, focus on Resume |
| [10-11-chat.png](10-11-chat.png) | 10.11 Chat | Open over the Battle screen, focus in the input field (the closed state is in the Build and Battle images) |
| [12-look-sheet.png](12-look-sheet.png) | 12.6 and 12.9 | Reference sheet, not a screen: the 13 shapes, the 8 team entries, and the findings below |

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
- **Not colour alone (R11.4).** Teams: swatch with pattern, and the name. Ready: a tick and READY. A taken team entry: a padlock and "taken". Banned: a cross and BANNED. Locked pack: a solid outline and a padlock; a pack of this round: a dashed outline. Selection: corner brackets. Invalid placement: a cross on the ghost and the reason in words. A shop item that cannot be bought: a dashed frame and the reason. Owned tech: a tick and "Owned". Health: bar length, and notches in the outline below half. Barrier: a ring, with a second arc for its remaining HP. Verified: a tick and the sentence. A changed setting: a dot and "changed". The chosen speed: a heavier frame and a tick. Walls: a hatch.

## Findings for treemom

Things drawing the screens brought up. Each is a question about the spec, not a change to it; the screen images follow the spec as written.

1. **Two pairs of kinds have the same shape (12.9).** Square (Sentinel) and diamond (Ranger) are one shape a turn of 45 degrees apart, and so are the plus (Sniper) and the X (Interceptor), while every shape turns with its facing. Sentinel and Ranger still differ by size; Sniper and Interceptor have the same radius. The look sheet shows the problem and one proposal: a narrow diamond for the Ranger, three arms for the Interceptor.
2. **The team marker of 12.6.** A marker of a readable size (8 pixels) fits a Sentinel, crowds a Striker and hides a Chaff. Proposal: do not adopt it.
3. **Patterns break up thin shapes (12.6).** With pattern lines a fifth of the radius wide, the plus, the X and the chevron in a striped team lose their outline, at any size. Proposal on the look sheet: an outline in the team colour inside the shape's edge.
4. **Does the pattern turn with the unit?** 12.6 does not say. The mockups keep it upright on the screen: if it turned, horizontal stripes on a unit facing sideways would read as the vertical-stripes team.
5. **The default view (10.12, 12.5).** With the player's own half at the bottom, the 1,680 x 960 arena stands upright in a wide window. The Build screen's start (the zone fit) shows the player's own half only, at about 1 pixel per arena unit; the whole field fits at about 0.5, where a Chaff is 5 pixels across. The Build image is zoomed out a little so the centre line and the nearest packs of the other player show; the Battle image is zoomed in on the centre line (1.5 pixels per unit).
6. **Which way a pack lies.** 12.2 gives a pack's width and height "when not rotated" but not against which direction. The mockups lay the width across the screen for the local player.
7. **The panel with nothing selected (10.5).** The spec does not say what the selected-pack panel shows then. The placing image shows "No pack selected" and one sentence.

## What the mockups add that the spec does not give

- Headings and column labels: "Shop", "Players", "Match settings", "Team colour and pattern", "Chat", "Menu", "Rounds", "Statistics", "Techs for Striker", "Before / Change / After", "First key / Second key", and readable names for the actions of 12.10.
- A control outline colour, `#6B7686` (the wall colour; 3.4 : 1 on a panel), and a divider colour, `#3A424E` (decoration only).
- The selection brackets are drawn in the focus colour; walls carry a diagonal hatch; a ground grid is not shown.
- The speed control shows the chosen speed with a tick; the sentence beside it carries the three facts of R7.18.

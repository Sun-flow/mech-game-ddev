---
title: treemom's review of the card screens
topic: decision
sources:
  - treemom, answers on an approval page with pictures, 2026-12-22 07:31 to 07:43 UTC: P71.1 to P71.6 and the images, five with her own words
updated: 2026-12-22
status: stable
---

# treemom's review of the card screens

## Summary

treemom reviewed the package 71 mockups of the screens of `SPECS.md` 20.10 (A223, A224). She approved the screens as drawn, with additions of her own to four of them. She kept the offer at the top of the field in every mode, chose category icons over letters for held cards, and wants a skip's gold to show only once Skip is clicked.

## Her choices

| Question | Proposed | Her choice |
| --- | --- | --- |
| P71.1 Place of the offer | The foot of the field, the top in a free-for-all | "Always at the top" |
| P71.2 Held cards' tiles | Two letters | "An icon of its category" |
| P71.3 A skip's 50 gold | Counted from the start of the round | "Only when you click Skip" |
| P71.4 More cards than fit | The newest eight and a count | as proposed |
| P71.5 Standings on Build | Stay folded | as proposed, with her note below |
| P71.6 A key for Sell | X | as proposed |
| Choices of a kind, a tech or a pack | Approve | as proposed |
| Drops, Refund and Sell | Approve | as proposed, with her note below |
| Selling and moving an older pack | Approve | as proposed |
| Drawing a beacon | Approve | as proposed, with her note below |
| Round result and Game over | Approve | her own answer, below |
| The lobby setting | Approve | as proposed, with her note below |
| The guide's Cards page | Approve | as proposed |
| Card looks, battle marks, button states | Approve | as proposed |

## Her notes, word for word

- On the standings: "I'd like to be able to hover over an icon for each player indicating "reinforcements" that, when hovered, will show a list of the reinforcements and their descriptions."
- On Refund and Sell: "sell should have a button on the battlefield window (HUD style) that, when clicked, allows you to select a unit to sell by clicking on it. When you click the sell button, unit values should show up above packs"
- On the Sell button, after seeing it drawn at the middle of the field's foot (project thread, 07:57 UTC): "put the sell button in the lower left of the battlefield hud, and give it a money icon of some sort"
- On the beacon: "show a transparent width indicator around the line the radius of the beacon, to show where units will actually travel"
- On the beacon, after seeing it redrawn (project thread, 07:59 UTC; answers P71.7): "beacon line should draw the line from the center of the pack, but hten draw an identical oriented and angled line (mathematically) for each unit to have as its individual path. does that make sense? they should all follow identical shape relative to their starting position, defined by the shape of the core line. the transparency is to indicate the shape of the path they would follow. also, give directional arrows to the overlay so its clear what direction the motion is. keep the glow active during battle, but reduce it and render it on the most bottom layer of the field so that it doesn't interfere with other information"
- On the beacon's direction, after seeing arrowheads on the line (project thread, 08:04 UTC): "the direction arrows in screenshot one look rough. instead, can we apply a directional chevron texture to the transparent layer, which points in the direction of the line drawing it? the corner can stay solid in the circle around it. the screenshot of the battle arrow looks good. i really like the color we are using in screenshot one, so keep that."
- On the end of the beacon's line, after it was drawn as a round handle (project thread, 08:21 UTC): "i liked how at the very end of the arrow, in the first screenshot, the inner line had an arrow at the end. you can return that one, it was cute"
- On the Round result and Game over: "call them "Reinforcements""
- On the lobby: "this is where rules could go later. lightly related, for any of these options that have 3+ options that are not linear / numerical in relationship, clicking on the setting bar should open up a dropdown with the available options (so you can see them all rather than having to scroll through them)"

## What it changes

- `SPECS.md` 10.3 (the lists of Mode and Terrain walls), R20.8 and 20.10.
- R20.25: the units that follow a beacon keep their places in the circle, so that the band shows where they walk. Written first as our default from her note on the beacon, then confirmed by her (P71.7).
- P71.1 to P71.7 are answered in [questions-answered/](../questions-answered/README.md).
- The images in `design/mockups/` are redrawn to her answers, and the ones of the looks she did not choose are removed.
- Readings, marked for her:
  - "From the center of the pack": the line starts at the circle's centre, which a click on a pack puts on that pack's centre. Every unit inside the circle still follows, of other packs too.
  - A unit's own path departs from the shared shape only where it would leave the arena or enter a wall.
  - Locking in without clicking anything is still a skip and still pays its 50 gold; only the Gold shown while planning waits for the click.
  - The value above a pack is the gold a sell returns. The info box keeps its Sell button.
  - The icon for each player is for matches of more than two, since a duel's top bar already shows every tile; it stands beside each name in the top bar. A round robin's top bar names only the player and the opponent, so the others' icons are in the standings list.
  - "Reinforcements" is the word of the statistics; the guide's page stays "Cards", as she approved it.
  - The offer's panel opens and folds with the key C, a default of ours.
  - The settings that open a list are Mode and Terrain walls. The others have two values or are steps of one quantity, an AI's level included.

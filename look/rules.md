# The look rules

The rules of the game's look that are not numbers, each in a few lines, with the section of `SPECS.md` that is the rule. The colours themselves are in [palette.toml](palette.toml).

This file adds no rule. `SPECS.md` is the law: where this file and the spec differ, the spec wins, and this file is corrected to match it. The game does not read this file.

## Teams

- **Colour and pattern, never colour alone.** Each of the eight team entries is a colour and a pattern, so two teams never differ by colour alone. In the interface a team is a swatch (colour and pattern, outlined in the text colour) next to the player's name in text. Sections 12.6 and 11 ("Not colour alone").
- **What tells the patterns apart.** The eight patterns differ by what is drawn, not by which way it points, because a pattern turns with its unit: nothing (solid), stripes, dots, one band, cross-hatch, an ink half, two ink quarters, two rings. Section 12.6.
- **Ink inside the shape.** A unit is its kind's shape filled with its team's colour; the pattern is drawn inside it in the ink colour and never beyond the shape. Pattern lines scale with the unit and are at least one pixel wide. Section 12.6.
- **The rim.** A rim in the team's colour runs just inside the shape's edge and the pattern is not drawn on it, so the outline of a thin shape stays whole. Section 12.6.
- **Bold patterns.** The Team patterns setting on "bold" doubles the width of the pattern's lines and changes nothing else. Sections 12.6 and 12.11.
- **No marker on top.** A unit carries no separate team marker; projectiles take their team's tint. Section 12.6.
- **No text on a team colour.** Text is never placed on a team colour. Sections 12.6 and 11 ("Text contrast").

## Contrast

- **Text.** Text has at least 4.5 : 1 against its background, 3 : 1 for text of 24 pixels or more; disabled controls are exempt, and are drawn whole at half opacity with no colour of their own. Sections 11 and 10.1.
- **Focus.** The focused control has a ring in the focus colour, at least 2 pixels wide, one pixel away from the control, with at least 3 : 1 on the surface the control sits on. Sections 11 and 12.12.
- **The checked pairs.** A test computes every pair listed at the end of section 12.12 by the WCAG formula: the text roles on each background, text on the accent fill, the control outline, the focus ring, each team colour on the arena ground and on each background, walls and the deploy-zone line on the ground. A new colour used for text or a control joins that list. Sections 11 ("Automated check") and 12.12.
- **Decoration.** Dividers are decoration and need no contrast. Section 12.12.

## States shown in the world and on screen

- **Not colour alone, for states too.** Every state carries a word, an icon or a mark of its own, besides any colour: health is a bar length and a change of the bar's outline below half; alerts have an icon and words; a banned kind has a cross and the word BANNED; a muted player's button is pressed in and slashed; a round that does not count has an icon and a sentence; chart lines differ by marker and dash. Sections 11 ("Not colour alone") and 10.1.
- **Movable against locked.** On the Build screen a pack that can still be moved has an outline in the success colour and a tint of it on the ground of its box; a locked pack has no mark at all, so the mark's presence, not its colour, tells them apart. Sections 10.5 and 11.
- **Selection.** The selection is corner brackets around the pack's box, in the focus ring colour: a shape, not a colour. Sections 10.5 and 12.12.
- **Invalid spot.** Packs dragged onto a spot where they cannot go turn the warning colour and carry a cross. Sections 10.5 and 11.
- **Hit flash.** A hit lightens a unit's fill for a moment and its pattern stays, in the ink colour, so the team still shows. Section 10.6.

## Motion

- **Reduced motion.** With the setting on: no camera easing, screen shake, flash, fading or animated transition; splash rings, death marks and hit flashes are not drawn; damage numbers neither move nor fade. Units, projectiles and health are still drawn, because they are the game. Sections 11 ("Reduced motion") and 10.6.

## The arena

- **Walls.** A wall is filled in the wall colour, crossed by diagonal lines in the ground colour and edged by a thin line in the light colour. Section 12.12.
- **Outside the arena.** Beyond the arena's edge the view is darker than the ground, with the arena's edge line along the boundary, on every screen that shows the arena. Section 12.12.
- **Where world colours live.** Every colour drawn in the world is in `render`'s tables; the three theme colours drawn in the world (success, warning, focus ring) are said once, in the theme, and handed to `render`. Section 12.12.
- **The world is never mirrored.** Each player sees their own half at the bottom by turning the camera. Section 12.5.

## Changing the look

- A colour changes in `SPECS.md`, in [palette.toml](palette.toml) and in the crate's table in one pull request; tests in `render` and `ui` fail when a table and the palette file differ. Loading the palettes when the game starts is later work. Section 12.12 ("The look files").

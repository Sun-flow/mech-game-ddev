# A pack's level shows on the field, and an arrow on packs that can level

- Date and who: 2026-12-21, a cloud session for treemom.
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/169, `claude/project-thread-liuey9`.
- Input: treemom, project thread, 2026-12-21 (brief B0.14): "unit levels need to be visible in some way, perhaps placing the diamonds over the unit itself in the ui? and an upwards arrow over units that indicates it can level".
  Shown the first build, she asked for a colour border in battle in place of the diamonds, silver, gold, then ruby red, and the diamonds and the arrow once for a pack (brief B0.15).
- Changed: `SPECS.md` sections 10.5, 10.6, 10.13, 12.9 and 12.12 (A188, A189, UI19), before the code.
  `crates/render`: `world/unit_look.rs`, the level outline of a unit of level 2 or more in battle: the unit's own shape under it, silver at level 2, gold at level 3, ruby from level 4, wider with each; three colours and two proportions in the look table.
  After treemom found that outline hard to see (brief B0.16, A189): it is twice as wide and at least 2 pixels, eight moved copies of the shape so its width is the same all round, and every outline is drawn under every unit; a unit is never drawn under 3 pixels in radius (`SPECS.md` 10.13).
  The first build's row of diamonds above each unit in battle (`world/level_marks.rs`) was removed again for the outline.
  `crates/ui`: the Build screen's pack labels carry the level as diamonds, or "Lv N" from level 6, and the level-up arrow of an own pack that can level (`build/field.rs`, `build/icons.rs`, `build.rs`, one text).
  `crates/sim`: `rules::after_levels`, a pack after the levels a draft buys, which the info box computed itself; no rule changes.
  The first build drew the marks over every unit of the Build screen too; seen in the game, they covered small units and the labels at the usual zoom, so the spec and the code were changed to the label, and the reason is in the decision note.
- Player-facing: `patch-notes/2026-12-21-0500-level-marks-on-units.md`: a pack's level in its label and as its units' outline in battle; the arrow on a pack that can level.
- Compatibility: none.
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, pass; `cargo test --locked --no-fail-fast`, 3,159 passed, 0 failed; `python3 context/golden_digests.py`, the 1,122 lines match the base's; `python3 context/check.py`, passed.
  Seen on a virtual screen (Linux, software graphics) in a match against the AI, on a scratch build with the experience threshold at 10 so packs levelled in two rounds, never committed: the labels at levels 2 to 5 with the arrow for both players, and the battle's outlines in the three colours at the usual zoom and zoomed in.
  Seen there too: gold beside an amber team colour read poorly, so the gold was made paler; on a thin shape (the Sniper's cross) the first outline showed mostly at the arms' ends.
  Seen with the thicker outline: the three colours at the usual zoom and zoomed in; with the least radius of 3 pixels a pack of Chaff at the usual zoom is one block in its team colour with the level colour round it, its units no longer apart; at 2 pixels they stay apart and the level colour takes most of the block.
  Not seen: a pack of level 6 or more; treemom's machine.
- Open: the readings of the decision note wait on treemom: the Build screen's marks in the label and not over every unit, which level takes which colour, the outline's widths, the least radius of 3 pixels, nothing at level 1, the arrow without the gold.

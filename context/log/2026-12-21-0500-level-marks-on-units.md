# A pack's level shows on the field, and an arrow on packs that can level

- Date and who: 2026-12-21, a cloud session for treemom.
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/169, `claude/project-thread-liuey9`.
- Input: treemom, project thread, 2026-12-21 (brief B0.14): "unit levels need to be visible in some way, perhaps placing the diamonds over the unit itself in the ui? and an upwards arrow over units that indicates it can level".
- Changed: `SPECS.md` sections 10.5, 10.6, 12.9 and 12.12 (A188, UI19), before the code.
  `crates/render`: `world/level_marks.rs`, the row of level diamonds above each unit of level 2 or more in battle, with seven proportions in the look table.
  `crates/ui`: the Build screen's pack labels carry the level as diamonds, or "Lv N" from level 6, and the level-up arrow of an own pack that can level (`build/field.rs`, `build/icons.rs`, `build.rs`, one text).
  `crates/sim`: `rules::after_levels`, a pack after the levels a draft buys, which the info box computed itself; no rule changes.
  The first build drew the marks over every unit of the Build screen too; seen in the game, they covered small units and the labels at the usual zoom, so the spec and the code were changed to the label, and the reason is in the decision note.
- Player-facing: `patch-notes/2026-12-21-0500-level-marks-on-units.md`: a pack's level in its label and above its units in battle; the arrow on a pack that can level.
- Compatibility: none.
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, pass; `cargo test --locked --no-fail-fast`, 3,160 passed, 0 failed; `python3 context/golden_digests.py`, the 1,122 lines match the base's; `python3 context/check.py`, passed.
  Seen on a virtual screen (Linux, software graphics) in a match against the AI, on a scratch build with the experience threshold at 10 so packs levelled in two rounds, never committed: the labels at levels 2 to 5 with the arrow for both players, and the battle's diamonds at the usual zoom and zoomed in.
  Not seen: a pack of level 6 or more; treemom's machine.
- Open: the readings of the decision note wait on treemom: the Build screen's marks in the label and not over every unit, the size of the battle's diamonds, nothing at level 1, the arrow without the gold.

# Package 71, first half: mockups of the reinforcement card screens, reviewed by treemom

- Date and who: 2026-12-22, Claude (Fable, then Opus; second readings by Opus)
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/185, `claude/project-thread-yy6zv2`
- Input: `SPECS.md` 20.14 package 71, mockups first; treemom started the cards' packages on 2026-12-22 for release 0.7.0.
- Changed: `context/design/mockups/`: 19 images (`20-*.png` with their SVG sources) of the screens of 20.10, drawn by `make_mockups_20.py` over pictures of the built game (`20-base/`), redrawn to her answers with the looks she did not choose removed; `contrast-20.md`; `render_png.js` also renders an SVG that shows a picture file; `README.md` gains a section. Her review (P71.1 to P71.7): decision note `decisions/2026-12-22-card-screens-review.md`, `SPECS.md` 10.3, R20.8, R20.25, 20.10 and 20.14, A223 and A224.
- Player-facing: none
- Compatibility: none
- Verified: `make_mockups_20.py` passes its contrast check; every image was rendered and most were looked at after the last change; `python3 context/check.py` passes. No Rust code changed, so no tests were run. The images are drawn at 1,920 x 1,080 only, not at 1,280 x 720 or 150% scale.
- Open: nothing waits on treemom. Package 69 builds the beacon by R20.25 as changed here. Five images are new since her review: the Sell button over the field (moved to the lower left at her word), the free-for-all's Reinforcements icon, the lobby's list, the beacon's band and chevrons, the beacon in battle. The screens are the second half of package 71, on a branch of their own, as packages 65 to 69 merge.

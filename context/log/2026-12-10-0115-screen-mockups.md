# Screen mockups made (Phase 4b)

- Date and who: 2026-12-10, Claude (the mockups thread), for treemom.
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/13, `claude/project-thread-kqpm8f`.
- Input: `context/deliverables/mockups.md` and `SPECS.md` section 15.4 "Mockups", started alongside build packages 1 and 2 as treemom chose on 2026-12-10 (the Phase 4b line of `todo.md`).
- Changed:
  - `context/design/mockups/`: twelve images, each a 1,920 x 1,080 PNG with its SVG source: the ten screens of sections 10.2 to 10.11, a second state of Build (placing), and a look sheet for sections 12.6 and 12.9. With them: the generator (`mocklib.py`, `make_mockups.py`), the renderer (`render_png.js`), the contrast report (`contrast.md`) and a `README.md` naming each image's section and state.
  - `context/README.md` and `context/design/wireframes/README.md`: point to the mockups.
  - `context/todo.md`: the Phase 4b box ticked. `context/deliverables/mockups.md`: the first three boxes ticked (VZ2, VZ3, section named); the fourth (VZ4) belongs to the build.
- Verified:
  - `python3 context/design/mockups/make_mockups.py`: "OK: 12 mockups written, every text and palette pair passes" (123 pairs in `contrast.md`).
  - `node context/design/mockups/render_png.js`: 12 PNGs, all 1,920 x 1,080.
  - `python3 context/check.py`: "OK: all checks passed". The first push of the images failed check 5b (SVG path data read as legacy row IDs) because the check's exit code was hidden behind a pipe; fixed in the next commit. Lesson: run the check without a pipe before pushing.
  - Not run: no script checks not-by-colour-alone; it was checked by eye against R11.4, and the README lists how each state is marked.
- Open:
  - treemom reviews each image before any screen package (11, 12, 25 to 28 of section 15.6) starts. The box in `todo.md` is ticked for the images being made; her review is tracked here and in the pull request.
  - Seven findings in `context/design/mockups/README.md` need her answer. The first three would change section 12.9 or 12.6 (two pairs of kinds share a shape; the team marker; patterns on thin shapes); the others ask what the spec means (pattern turning, default view, pack direction, the empty pack panel). None is decided; a recommendation is not a decision.
  - The PNGs use stand-in fonts, and show one state per screen (two for Build).

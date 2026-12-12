# Package 42: mockups of the larger battles screens, reviewed by treemom

- Date and who: 2026-12-12, Claude (Opus, high effort: the package's Standard tier)
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/105, `claude/project-thread-zaxn27`
- Input: `SPECS.md` 16.11 package 42, "Mockups of the changed screens, for treemom's review"; treemom started packages 37 to 44 on 2026-12-12.
- Changed: `context/design/mockups/`: 11 images (`16-*.png` with their SVG sources) of the screens of 16.8, drawn first with five second looks for treemom to choose between, then redrawn to her answers with the looks she did not choose removed; `make_mockups_16.py`, which draws them from `mocklib.py` and the pieces of `make_mockups.py`; `contrast-16.md`, its contrast check; `render_png.js` takes an optional name prefix; `README.md` gains the section "The second milestone's screens". Her review (Q275 to Q286, page answered 14:29 to 14:35 UTC): decision note `decisions/2026-12-12-larger-battles-mockups.md`, `SPECS.md` 16.4 (AI names) and 16.8 changed in a commit before the redraw, A130, the questions in `questions-answered.md`.
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/design/mockups/make_mockups_16.py` passes its contrast check (every text pair); every image was rendered and looked at; `python3 context/check.py` passes. The first milestone's images were not regenerated and are unchanged.
- Open: the redrawn images have not been reviewed again. Package 43 builds the screens from 16.8 as changed. A130 takes the next decision number; the balance pass, whose page is still unanswered, uses A131 onward.

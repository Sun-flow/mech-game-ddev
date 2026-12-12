# Package 42: mockups of the larger battles screens

- Date and who: 2026-12-12, Claude (Opus, high effort: the package's Standard tier)
- PR and branch: pull request from `claude/project-thread-zaxn27`
- Input: `SPECS.md` 16.11 package 42, "Mockups of the changed screens, for treemom's review"; treemom started packages 37 to 44 on 2026-12-12.
- Changed: `context/design/mockups/`: 14 images (`16-*.png` with their SVG sources) of the screens of 16.8, five of them a second look (suffix `-b`) where the look could reasonably go two ways; `make_mockups_16.py`, which draws them from `mocklib.py` and the pieces of `make_mockups.py`; `contrast-16.md`, its contrast check; `render_png.js` takes an optional name prefix; `README.md` gains the section "The second milestone's screens".
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/design/mockups/make_mockups_16.py` passes its contrast check (every text pair); every image was rendered and looked at; `python3 context/check.py` passes. The first milestone's images were not regenerated and are unchanged.
- Open: treemom's review on a decision page (five this-or-that looks, five images to approve, two readings 16.8 does not settle: AI seat names and what Game over leaves out). Her answers are recorded in a follow-up: a decision note, the questions in `questions-answered.md`, `SPECS.md` 16.8 changed first where she differs, then the images redrawn. Package 43 waits on that review.

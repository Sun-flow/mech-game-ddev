# Five things from the old prototype's look carried into the spec and the mockups (Q82)

- Date and who: 2026-12-10, Claude (the mockups thread), for treemom.
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/13, `claude/project-thread-kqpm8f` (added to the mockups pull request, which was still open).
- Input: treemom's request to look at the pre-overhaul prototype's interface, and her answer to the proposals, recorded in `context/decisions/2026-12-10-old-prototype-look.md`.
- Changed:
  - `origin/main` merged in; conflicts in `SPECS.md` sections 10.5 and 10.11 and in `context/open-questions.md` resolved by keeping both sides.
  - `context/open-questions.md`: Q82 answered.
  - `SPECS.md`, in a commit of its own: decision A99; sections 10.1 (bars one line high), 10.2 and 10.3 (the invite code's look), 10.5 (tier stripes, pack labels, the hint line), 10.6 (living-unit counts at the lower left) and 12.12 (the tier stripe colours).
  - `context/design/mockups/`: main menu, lobby, Build (both states), Battle, Round result and Chat redrawn; all twelve images regenerated.
- Verified:
  - The prototype was built at the baseline commit on treemom's machine (`cargo build --release --locked`, clean) and run; fifteen screenshots of its window were taken there. They are not committed.
  - `python3 context/design/mockups/make_mockups.py`: "OK: 12 mockups written, every text and palette pair passes", the tier stripe colour included. `node context/design/mockups/render_png.js`: 12 PNGs. Main menu, lobby, Build and Battle were looked at.
  - `python3 context/check.py`, run without a pipe: "OK: all checks passed", exit 0.
  - Not run: no code was changed or run in this repository. The spec edit had no second reader.
- Open:
  - treemom reviews the redrawn images once more.
  - Package 2's view types on main may need a follow-up for the pack label, the hint line and the place of the unit counts; the build decides.
  - A worktree `.legacy-worktree` with the built prototype is left in treemom's local clone, untracked; she decides whether to keep it.

# treemom's review of the mockups applied

- Date and who: 2026-12-10, Claude (the mockups thread), for treemom.
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/13, `claude/project-thread-kqpm8f` (added to the mockups pull request, which was still open).
- Input: treemom's answers to the 18 rows of the mockup review page, 2026-12-10, quoted in `context/decisions/2026-12-10-mockup-review.md`.
- Changed:
  - `context/decisions/2026-12-10-mockup-review.md`: her answers and notes, and how each was read. `context/open-questions.md`: Q58 to Q61 and Q63 to Q70 answered; Q62 (the shape of the board in a wide window) open.
  - `context/definition-of-done.md`: HR3, UI3, UI6, UI8 and UN14 changed; UI10 (round damage chart) and UI11 (post-match charts) added; `context/deliverables/prototype.md` and `context/deliverables/specs.md` follow.
  - `SPECS.md`, in commits of its own: decisions A86 to A97; sections 6.7, 7.5, 10.1, 10.5, 10.7, 10.8, 10.11, 11, 12.6, 12.9, 13.7, 14 and 15.5. No simulation rule and no log event changed.
  - `context/design/mockups/`: all twelve images regenerated. Redrawn: Build (both states), Round result, Game over, the look sheet, and the mute button in Lobby and Chat. The README's findings section is now the record of her review.
- Verified:
  - `python3 context/design/mockups/make_mockups.py`: "OK: 12 mockups written, every text and palette pair passes"; no failing row in `contrast.md`.
  - `node context/design/mockups/render_png.js`: 12 PNGs, all 1,920 x 1,080.
  - `python3 context/check.py`, run without a pipe: "OK: all checks passed", exit 0.
  - Not run: not-by-colour-alone was checked by eye only. The spec edits had no second reader.
- Open:
  - Q62: treemom wants either a wider board with units still facing up, or the field laid on its side. Asked; section 12.5 is untouched until she answers, and Build, Battle and Round result are redrawn after.
  - A reading for her to confirm: the "Verified" line leaves the Round result and Game over screens, and a warning still shows on screen when a round does not verify.
  - She asked for a look at the reference game's interface by playing it; that needs a session on her machine and is not done. Nothing from that game is committed.
  - Screen packages (11, 12, 25 to 28 of section 15.6) may start on everything except the arena's shape on screen.

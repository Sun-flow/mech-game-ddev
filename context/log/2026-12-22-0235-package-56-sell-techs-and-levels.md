# Package 56: selling a tech and taking back a level bought in this build phase

- Date and who: 2026-12-22, an agent session for treemom; the code written by an agent at medium effort and read by a second, lower-tier model
- PR and branch: [pull request 179](https://github.com/Sun-flow/mech-game-ddev/pull/179), `claude/project-thread-e1o7zq`
- Input: `SPECS.md` section 18.4 and the row of package 56 in section 18.13 (A195, Q428), after treemom's "begin implementation" in the project thread on 2026-12-22.
- Changed:
  - `SPECS.md`, in commits before the code: R18.4 and R18.5 moved into R8.25; the controls, the dot, the card's line and Level up's line into section 10.5; the right click and `build.sell` into sections 11 and 12.10; the readings of `context/open-questions/P56.md` beside them.
  - `session`: the draft edits `SellTech` and `TakeBackLevel`, each removing the last such entry of the plan; the refusal `NothingToSell`; `draft::gold_back`, what an edit would give back. Undo needed nothing new: the history keeps the plan before each edit.
  - `ui`, the Build screen: in the info box a right click on a tile or on Level up sells; `build.sell` does while the focus ring shows there; the dot, the card's line and Level up's line, which stands above the button; two texts in `build/texts.rs`.
  - Tests in files of their own: `session/src/draft/plan/sell_tests.rs` and `ui/src/screens/build/tests/sell_tests.rs`, which cover AC109.
  - `context/definition-of-done.md`: where UN30 is specified and tested.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0235-package-56-sell-techs-and-levels.md): right click sells a tech or takes back a level bought this round; the Sell key on a focused tile.
- Compatibility: none
- Verified: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace` 3,280 passed, 0 failed, 2 ignored, before the last fix, then the tests of `ui` again, 546 passed. `python3 context/check.py` passed. Seen on a virtual display against the AI: the dot, the card's line with its gold, a right click selling a tech and the gold returning, Level up's line, a right click taking a level back; the camera did not pan. Level up's line was seen under the button, covering stats; it was moved above, and a test holds its place, but that place was not seen on a screen again. Not run: Windows; the golden digests, as nothing in `sim` changed.
- Open:
  - The readings P56.1 to P56.5 wait for treemom: the dot after Lock in, selling from a faded control, the dot on every pack of the kind, the Sell key only while the focus ring shows, and a tech whose last pack was sold having no tile to sell it from.
  - Once locked in, a right click says nothing; package 54 owns what the locked screen says.
  - A left and a right click on the info box in one frame carry out only the later one; the box hands the screen one request a frame, as before this package.
  - The text count of `section_10_5_the_screens_texts` and the `mod` line in `build/tests.rs` will meet other packages' lines; the second to merge merges `main` first.

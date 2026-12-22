# Package 71: the panel that offers the reinforcement cards

- Date and who: 2026-12-22, an agent session for treemom; the code read by a second agent
- PR and branch: [pull request 194](https://github.com/Sun-flow/mech-game-ddev/pull/194), `claude/project-thread-yy6zv2`
- Input: `SPECS.md` section 20.10, "The offer", and the row of package 71 in 20.14, after treemom's review of the mockups (A223, A224) and package 65's merge.
- Changed:
  - `SPECS.md`, in commits before the code: the readings of the offer in 20.10 (P71.9), the held-back gold in R20.8 (P71.8), `build.cards` in 12.10.
  - `session`: the draft remembers a clicked Skip (`DraftShown` in `draft/shown.rs`, which every preview and price now reads), with Undo; the new edit `ClearCard`; `BuildView::skip_clicked`.
  - `settings`: the action `build.cards`, C by default.
  - `ui`: the panel, its waiting choices and its tab in `screens/build/offer.rs`; choosing a pack in `field.rs`; every card's name and text in `base/card_texts.rs`, for the other card screens too.
  - The branches of packages 74, 67, 68 and 69 (pull requests 190, 193, 196, 195) and 61 (184) are merged in, so that they reach `main` in that order without conflicts.
    A draft edit is now checked for the held-back gold of the skip and for the sells left, and a step of Undo keeps both.
    The tutorial's panel, which the offer covered, stands below it (P71.10).
- Player-facing: [patch notes](../../patch-notes/2026-12-22-1805-package-71-card-offer-panel.md): the panel, and its key.
- Compatibility: `settings` (the file gains the key `build.cards`; its version stays).
- Verified: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`: 3,845 passed, 0 failed, 2 ignored, with the other branches merged in.
  `python3 context/check.py` passed.
  Seen in the running game on a virtual screen at 1,280 x 720 and 1,920 x 1,080, against the AI: the offer, Skip and its gold, a card taken, the panel folding at a purchase, a card that asks for a kind and a tech, one that asks for a pack.
  Those looks were before the merge; the tutorial's panel below the offer was seen by a test only.
  Not run: Windows; the panel on screen in a match of more than two players, or at an interface scale other than 100% (tests cover both).
- Open:
  - P71.8 to P71.10 wait for treemom.
  - The drops and the economy cards have no effect until package 66, and the sells, moves and beacons of package 69 have no screen yet; until package 66 a card that asks accepts any kind, tech or pack; the panel lists what the plan's check accepts, so it needs no change then.
  - The other card screens of 20.10 follow packages 66 to 69.

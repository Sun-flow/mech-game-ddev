# Package 69: the deployment cards

- Date and who: 2026-12-22, an agent session for treemom; written and read a second time by agents of the same model at high effort, as treemom's stand-in for the usual pair
- PR and branch: [pull request 195](https://github.com/Sun-flow/mech-game-ddev/pull/195), `claude/project-thread-5q2w0y`
- Input: `SPECS.md` section 20.8 and the row of package 69 in section 20.14 (A202 to A211, A224), after treemom's "lets go ahead and start building those, with the goal of releasing them in 0.7.0" on 2026-12-22.
- Changed:
  - `SPECS.md`, in commits before the code: R20.20 and R20.23 to R20.25 moved into sections 6.5, 8.4, 8.9 and 8.14, the new numbers into 12.4, the scenario `beacon-1` into 13.8, and sentences elsewhere that still said earlier packs cannot be moved or sold.
  - `sim`: packs per round, moves and sells counted from the cards held (`rules/cards/deployment.rs`); the checks of a plan's `moves`, `sells` and `beacon`; the beacon in the match state and in the battle's header; followers' walk along the path (`movement/walk.rs`); the gold spent on units, techs and levels kept per round, as a sale changes what the packs alone would show.
  - `session`: the draft edits `Sell`, `DrawBeacon` and `RemoveBeacon`; the former sells of this round's purchases are now `Refund` and `RefundTech`; `sells_left` and `moves_left` in the Build view; the beacon turned with its player in a round robin.
  - `ui`: Game over names a best pack that was sold, from its damage rows.
  - The first commit of packages 67 and 68, the cards held in the battle state, is merged in, so that the three add their fields in one order.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-1805-package-69-deployment-cards.md): the deployment cards, selling one pack a round, and Refund.
- Compatibility: `sim`: each unit and each player's header gain fields, so every golden digest moves, and `beacon-1` is new.
  Not `protocol`: package 65 had put the plan's fields on the wire.
- Verified: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean; every test binary of the workspace: 3,600 passed, 0 failed; there are no doc tests.
  With the new fields left out of the digest, all 73 scenarios of `main` at `792c3bad` give the same bytes as before (AC119).
  `python3 context/check.py` passed.
  Not run: Windows; a match on a screen, as no screen changed.
- Open:
  - No screen offers a sale of an earlier pack, a move or a beacon yet: package 71 builds them, and no build goes to players before it.
  - For package 71: the Build screen's army value, its count of packs bought, the shop's limit and the field's packs still read the match's packs per round and the packs without the draft's `sells` and `moves` (`ui/src/screens/build.rs`, `ui/src/screens/build/toolbar.rs`, `render/src/world/planning.rs`); section 20.10 says what they should show.
  - For package 66: a drop sold is the pack clicked and leaves the plan's `drops`; the sell it spends comes out of the same count.
  - Q452 (sells per round, Recycler's price) keeps its default, and the readings P69.1 to P69.4 wait for treemom.

# Package 71: the other screens of the reinforcement cards

- Date and who: 2026-12-22, an agent session for treemom; the code read by a second agent
- PR and branch: [pull request 194](https://github.com/Sun-flow/mech-game-ddev/pull/194), `claude/project-thread-yy6zv2`, with the offer panel and packages 66 to 69 (pull requests 197, 193, 196, 195) merged in
- Input: `SPECS.md` section 20.10 and the row of package 71 in 20.14, after treemom's review of the mockups (A223, A224); the offer panel was the first part ([log](2026-12-22-1805-package-71-card-offer-panel.md)).
- Changed:
  - `SPECS.md`, in commits before the code: the readings P71.11 to P71.17 in 20.10, Refund and Sell in 10.5, the actions `build.refund` and `build.sell_pack` in 12.10.
  - `sim`: `player_after_plan`, the player as a whole plan leaves them; the match state counts the gold cards gave (`gold_from_cards`), which no battle reads.
  - `session`: the draft shows the sells spent on packs of the round (`DraftShown::own_sold`), so a preview answers as the draft does; the statistics hold what cards cost and gave.
  - `settings`: `build.sell` is now `build.refund`, and a file with the old name is read; the new `build.sell_pack` has X, unless an older file gives X to another action.
  - `render`: dropped and moved packs, the dashed place a moved pack left, the beacon's band on the Build screen and in battle.
  - `ui`: `build/sell.rs`, `build/beacon.rs`, `base/pieces/held.rs` (held cards), `base/controls/value_list.rs` (lists of values), `units/cards.rs` (the guide's page), and the spending charts.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-2125-package-71-card-screens.md): drops, selling, beacons, held cards, statistics, the guide's page and the lobby's lists.
- Compatibility: `settings` (a key renamed and a key added; the file's version stays).
- Verified: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`: 3,964 passed, 0 failed, 2 ignored.
  One change to where a sale's value stands came after it; the tests of `ui` passed again with it.
  `python3 context/check.py` passed.
  The second reading found nine points, all fixed; among them, a tech bought through Cross-Training had no tile, and a second sale could be refused in silence.
  Seen in the running game on a virtual screen at 1,920 x 1,080, against the AI: a drop placed and sold, the Sell button and its values, the beacon drawn and in battle, the held cards and their info, the info box of a variant, Game over's spending, both pages of the guide, the lobby's list and setting.
  Not run: Windows; these screens in a match of more than two players or at another interface scale on screen (tests cover both); `golden_digests.py`, which CI runs.
- Open:
  - P71.11 to P71.17 wait for treemom.
  - No step of the tutorial explains the cards (P71.10).
  - A player who is out still sees the shop and the Sell button on their Build screen, and what they click there does nothing.

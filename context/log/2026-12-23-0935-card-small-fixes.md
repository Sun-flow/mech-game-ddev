# Small fixes to the reinforcement cards

- Date and who: 2026-12-23, an agent session for treemom
- PR and branch: [pull request 209](https://github.com/Sun-flow/mech-game-ddev/pull/209), `claude/project-thread-pukv6j`
- Input: treemom, project thread, 2026-12-23, after a review of all the card work: "put the small card fixes into 0.7.0, and we can revisit the balance in the next build" ([decision note](../decisions/2026-12-23-card-small-fixes.md), A243).
- Changed:
  - `SPECS.md`, in commits before the code: R20.3 leaves Consolation Fund out of a free-for-all's pool; R20.16 has each tech of a plan use up one unused Field Research; R20.14 limits Heavy Drop's tech to one that would cost 400 or less; eight texts of 12.17 (rows 9, 18, 43, 52, 55, 61, 63, 64); section 21's sentence on what is built.
  - `sim`: `rules/cards/offer.rs` (the pool), `prices.rs` and `plan.rs` (one card a tech), `drops.rs` and `veterancy.rs` (`is_free_tech` for Heavy Drop and Prototype; the constant is now `FREE_TECH_MOST`), with tests.
  - `ui`: the eight texts in `base/card_texts.rs`.
- Player-facing: [patch notes](../../patch-notes/2026-12-23-0935-card-small-fixes.md): Field Research, Heavy Drop, Consolation Fund, clearer texts.
- Compatibility: none for a released build, as no release has the cards.
  Between unreleased builds, the offers of a free-for-all and the price of a plan's techs with Field Research differ, and Heavy Drop refuses a tech it took before.
- Verified: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` on the branch with `main` merged in: 4,038 passed, 0 failed, 2 ignored.
  `python3 context/golden_digests.py`: the 1,301 lines match the base's.
  `python3 context/check.py` passed.
  A second reading by Opus at high effort found no fault in behaviour; its four small points were applied.
  Not run: the game on a screen, so the longer card texts have not been seen in the offer panel; Windows.
- Open:
  - No test of `session`'s draft holds Field Research; that a refund prices the plan's techs again with one card a tech was checked by reading.
  - Heavy Drop leaves every player's pool once one player owns two techs of every tier 3 kind that is not banned (R20.3 with the new limit).
  - The review's balance points and new cards wait for the next build; package 72's measurements are in its own pull request.

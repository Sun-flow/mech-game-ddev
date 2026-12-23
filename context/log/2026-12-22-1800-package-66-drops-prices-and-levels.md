# Package 66: unit drops, prices, gold and Bulk Order, and experience, levels and techs from cards

- Date and who: 2026-12-22, an agent session for treemom; the code read by a second agent of the same model, as the usual writer's usage had run out (treemom, 2026-12-22)
- PR and branch: the pull request of `claude/project-thread-9ljkx2`
- Input: the row of package 66 in `SPECS.md` 20.14, sections 20.5 and 20.6, and treemom's answer to P65.6 on selling a dropped pack ([decision](../decisions/2026-12-22-selling-dropped-packs.md), A231)
- Changed:
  - `SPECS.md`, in commits before the code: R20.11 and R20.14 to R20.18 moved into section 8.9; `salvage` in 6.5; a drop's level on the wire in 7.2 and 9.3; R8.22 and R8.25 for drops; in 16.9 the re-run counts the earlier rounds in every mode.
  - `sim`: the drops and Bulk Order's copies (`rules/cards/drops.rs`), the prices (`prices.rs`), the gold at a round's start and after a battle (`economy.rs`), and the experience, levels and techs from cards (`veterancy.rs`, `kind_upgrades.rs`, `rules/experience.rs`); the numbers are in `data/card_economy.rs`.
    A drop is a pack of its own with its own level, and is worth its kind's normal cost times that level.
  - `protocol`: an entry of a plan's `drops` carries its level. Version 7 is in no released build, so it stays 7.
  - `session`: taking a card, buying and refunding place and remove the drops in the draft; the live match and the stepper give the gold after a battle; the re-run of a mismatch report runs the earlier rounds of a free-for-all and a round robin too.
  - `harness`: its own replay gives the same gold.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-1800-package-66-drops-prices-and-levels.md): what the drop, economy and veterancy cards do.
- Compatibility: `sim`, `protocol`, `match-file`
- Merged in, so that they reach `main` in order without conflicts: the branch of package 71 (pull request 194), which holds those of 61, 74, 67, 68 and 69 (184, 190, 193, 196, 195).
  What meeting them took: a drop is sold with the edit `Sell` for its kind's cost times its level and counts against the round's sells, whichever drop is clicked; `salvage` stands after the cards and the beacon in the battle state's header; the gold spent (R18.12) adds up the prices really paid; every edit of the draft settles its drops and is checked in one place (`outcome` in `draft/plan/edits.rs`); a refund with no room for Bulk Order's copy says so.
- Verified: `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test`, run in parts, with the other branches merged in: 3,906 passed, 0 failed, 2 ignored.
  `python3 context/golden_digests.py` before the merge: the digests differ, as `salvage` is in every one; each of the 79 result lines of the scenarios is the base's.
  `python3 context/check.py` passed. Not run: Windows; a match on a screen.
- Open:
  - The readings P66.1 to P66.4 wait for treemom.
  - A drop has no picture on the Build screen yet: it is in the plan and fights, but the player cannot see, move or sell it there. That is package 71's next part (20.10, "Drops").
  - A pack levelled this round can take Battlefield Promotion only with the experience for the level after it too, as the card acts before the levels of the plan (R20.10, R20.18).
  - A player who goes out during a battle gets that round's card gold in a replay and not in the live match. No rule and no digest reads the gold of a player who is out; found by reading.

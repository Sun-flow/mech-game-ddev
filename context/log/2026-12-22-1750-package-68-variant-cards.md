# Package 68: the variant cards in battle

- Date and who: 2026-12-22, an agent session for treemom; the diff read by a second agent
- PR and branch: [pull request 196](https://github.com/Sun-flow/mech-game-ddev/pull/196), `claude/project-thread-no2vuq`
- Input: `SPECS.md` section 20.9 and the row of package 68 in section 20.14 (A208, Q440, Q445), after treemom's "lets go ahead and start building those, with the goal of releasing them in 0.7.0" in the project thread on 2026-12-22.
- Changed:
  - `SPECS.md`, in commits before the code: R20.26, R20.27, R20.28 and R20.30 moved into section 8.5 and R20.29 into 8.6, with their parts of 6.5, 6.6, 8.4, 8.7, 12.4 and 13.8.
    Section 20.9 keeps the looks, for package 71.
  - The first two commits are package 67's, shared: the held cards in the battle state's header, and the unit fields of R20.21.
  - `sim`: the fifteen variants.
    `attack/variants.rs` holds what a hit gives, Shock Hammer's count, Static Barrier and the timers; `ground/cards.rs` the grounds of Toxic Swarm, Toxic Pulse and Incendiary Shells; `ground/standing.rs` the toxic effect and `slows`; `attack/damage.rs` the mark and the armour lost.
  - For package 71: `Unit::is_marked` and `is_chilled`, `BattleState::armour_of` (the armour that counts now), and `Ground::toxic` and `slows`.
  - The golden scenario `variants-1`: one pack of every kind and all fifteen cards on each side; a test sees each card at work in its run.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-1750-package-68-variant-cards.md): the variant cards, and toxic ground.
- Compatibility: `sim`.
- Verified: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` on Linux: 3,598 passed, 0 failed, 2 ignored.
  AC119: with the fields this work adds left out of the bytes, all 1,137 digest and result lines of the scenarios without cards equal `main`'s, so those battles are unchanged to the last field; the digests themselves differ, as the state has more fields.
  The second reader switched off one card at a time: two of the fifteen were not caught by the first golden scenario test, which now sees both; each clause the reader found unguarded has a test.
  `mech-bench` (`duel-2000`, `ffa-5000`, `field`, `ffa4-3000`; no cards held): budgets 1 to 4 and 10 to 12 hold; a `duel-2000` tick takes 1.6 ms on average and 6.5 ms at most.
  Measured by the second reader: 2,000 Shields with Static Barrier on both sides stay inside budgets 1 and 2.
  Not run: Windows; anything on a screen, as no screen changed.
- Open:
  - The readings P68.1 to P68.3 wait for treemom.
  - AC128 is not complete: it also needs Deployment Shields and Field Repairs (package 67).
  - The marks and grounds are not drawn as section 20.9 has them, and a card's ground looks like a slowing one, until package 71.

# Package 58: stat cards in the info box and the Units guide

- Date and who: 2026-12-22, an agent session for treemom; written by an agent at medium effort and read by a second, lower-tier model
- PR and branch: [pull request 177](https://github.com/Sun-flow/mech-game-ddev/pull/177), `claude/project-thread-pgt2ue`
- Input: `SPECS.md` section 18.6 (R18.9, A197) and package 58's row of section 18.13; treemom's "begin implementation" in the project thread on 2026-12-22.
- Changed:
  - `SPECS.md`, in commits before the code: R18.9 moved into section 10.5 (the card of a stat's cell, the table "What a stat means", the shop's stat block without cards) and section 10.15 (the card of a stat line, the group "What the stats mean"); a note of the move under 18.6.
  - `crates/ui/src/screens/build/texts.rs`: the twelve texts, each after its stat's name, and "Attacks per second".
  - `crates/ui/src/screens/build/info_box.rs`: a stat's cell shows its card while the pointer is on it; the icons lose their tooltips and keep their labels; the Units guide's stat lines show the same card.
  - `crates/ui/src/screens/units.rs`: the group "What the stats mean" after Techs, all twelve for every kind.
  - Tests: `build/tests_stat_cards.rs` (new, six tests), three new tests in `units/tests.rs`; four older guide tests now look for a stat's line above the group, since the group names every stat; the Build text table's count in `build/tests.rs` is 82.
  - `context/open-questions/P58.md`: two readings.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0225-package-58-stat-cards.md): a card for each stat in the info box and the Units guide, and the guide's list of what the stats mean.
- Compatibility: none
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test` 3,259 passed, 0 failed, 2 ignored before the second reading; after its fixes, which touched `ui` alone, `cargo test -p ui` 566 passed, 0 failed. `python3 context/check.py` passed. The guide's group and card and the info box's card were seen on a virtual display, the info box's before its card moved down. Not run: Windows; AC111 is a playtest check.
- Open:
  - P58.1 and P58.2 wait for treemom: where a card stands and that it opens at once; "Attacks per second" as the card's heading beside the short "Attacks/s" of the stat line.
  - A card also opens while a drag that began on the field passes over a stat, as a tile's card does.
  - `build/tests.rs` counts the Build text table, so every package that adds a Build text changes that one line; the second to merge merges `main` first.

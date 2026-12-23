# Package 67: the kind upgrade and army-wide cards in battle

- Date and who: 2026-12-22, an agent session for treemom; the code written at high effort by the model she named while the usual one is out, and read by a second agent of the same model
- PR and branch: [pull request 193](https://github.com/Sun-flow/mech-game-ddev/pull/193), `claude/project-thread-5ovgsp`
- Input: `SPECS.md` section 20.7 and the row of package 67 in section 20.14, after treemom's "lets go ahead and start building those, with the goal of releasing them in 0.7.0" in the project thread on 2026-12-22.
- Changed:
  - `SPECS.md`, in commits before the code: the cards held and three unit fields into 6.5; R20.19 with its table into 8.1; R20.21 into R8.11, R8.12, R8.14 and the attack rate, step 4's part of R20.22 into R8.11, the numbers into 12.4; Chaff Bay's count with cards in R8.10; worked example 25; `cards-1` in 13.8.
    `context/domain.md` rule 9 names the cards.
  - `sim`: `data/card_effects.rs` (what each card does to stats), `state/stats.rs` (`player_stats`, a kind's stats for a player after level, techs and cards), `state/create.rs` (the shield), `attack/` (the six rules), the golden scenario `cards-1`.
  - `session`: a test that a round robin's copy fights with the copied player's cards.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-1800-package-67-kind-and-army-cards.md): the eight kind cards that change stats and the eleven army-wide cards that act in battle.
- Compatibility: `sim`
- Verified: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace`: 3,592 passed, 0 failed, 2 ignored.
  `python3 context/golden_digests.py`'s comparison: the digests differ, as the state gained fields, and `cards-1` is new; the 79 result lines of the scenarios that existed are the same, tick, outcome and winner.
  `mech-bench duel-2000` on a cloud machine: 1.1 ms a tick on average, 4.5 ms the slowest, digest 0.34 ms, without cards.
  `python3 context/check.py` passed.
  Not run: Windows, which CI does; the benchmark with cards held (AC128, with package 68's ground); a match on a screen, as no screen changed.
- Open:
  - The readings P67.1 to P67.6 wait for treemom.
  - Drilled Crews, Elite, Veteran and Mass-Produced's price are package 66's.
  - For package 71: the info box and the shop still show stats without cards (`stats_at_level`; `player_stats` has them), and the text of Chaff Bay, "5, and more the higher its maximum HP", is not exact for a Mass-Produced Sentinel, which leaves 3.
  - For the Summoner (R21.13): its Thralls' row must take the cards of the Summoner too, in `player_stats`.

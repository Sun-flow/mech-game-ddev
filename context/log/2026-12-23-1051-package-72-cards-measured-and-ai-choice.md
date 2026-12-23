# Package 72: the reinforcement cards measured, Corrosive Darts by chance, and an AI that chooses by worth

- Date and who: 2026-12-23, an agent session for treemom
- PR and branch: [pull request 208](https://github.com/Sun-flow/mech-game-ddev/pull/208), `claude/project-thread-phlwir`
- Input: the row of package 72 in `SPECS.md` 20.14; then treemom's two decisions of the day: [card balance waits for the next build](../decisions/2026-12-23-card-balance-next-build.md), but [Corrosive Darts and the AI's card choice change now](../decisions/2026-12-23-corrosive-darts-and-ai-card-choice.md).
- Changed:
  - `SPECS.md`, in commits before the code: Corrosive Darts (R20.26, 6.4, 12.4, 12.17), the AI's choice (R19.17 step 4, R20.31, R20.32) and the new section 12.18, what a card is worth to the AI.
  - `sim`: Corrosive Darts' cost, first round and roll; `data/card_worth.rs`, compared with section 12.18 by `tests/card_worth.rs`.
  - `ai`: `cards.rs` takes the card with the most worth for its cost, or skips; `score.rs` adds 4 for each card held that strengthens a kind.
  - `ui`: Corrosive Darts' text.
  - `context/design/balance-testing.md`: how a card's worth in gold is measured, and the worth of every card that changes a battle by being held (all but Elite and Veteran).
  - `context/open-questions/P72.md`: the 18 other proposals, for the build after 0.7.0; the armies and scripts are kept with the project's files as `balance/cards-2026-12-23/`.
- Player-facing: the row of package 70's file in `patch-notes/`, which is not released yet, now says how Medium and Hard choose.
- Compatibility: `sim`: a battle in which a player holds Corrosive Darts differs.
  A match file with AI players from an unreleased build before this one no longer verifies, because `verify` makes the AI's plans again.
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean; `cargo test`, run in two parts: 4,057 passed, 0 failed, 2 ignored, after four harness tests and the documentation tests were run again: `golden_digests.py`, run at the same time, had replaced the harness they start with the base's.
  `python3 context/check.py` passed.
  `python3 context/golden_digests.py`: 52 lines differ, as `sim` declares.
  The new AI against the rule before, 120 duels each, from both sides: Hard won 88%, Medium 81%.
  Corrosive Darts at 20%: worth 341 gold in round 5 and 505 in round 7.
  Fable at medium effort wrote the code and Opus read it.
  Not run: the game on a screen, Windows.
  Then pull request 210 (packages 76 to 79) was merged into the branch, without a conflict, as it goes to `main` first: on the combined code `cargo test --workspace` gave 4,206 passed, 0 failed, 2 ignored, and the lints passed.
  The cards were measured without the Summoner.
- Open:
  - The 20% is ours and waits for treemom's word only if it plays wrong.
  - Medium and Hard now never take Rapid Deployment, Drill and Drilled Crews, whose worth does not pass the skip's 50 gold.
  - `SPECS.md` 12.18 has no row for the Summoner's own gain: a template or variant for it uses the same share as for any kind.

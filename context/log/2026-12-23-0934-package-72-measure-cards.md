# Package 72: the reinforcement cards measured

- Date and who: 2026-12-23, an agent session for treemom
- PR and branch: [pull request 208](https://github.com/Sun-flow/mech-game-ddev/pull/208), `claude/project-thread-phlwir`
- Input: the row of package 72 in `SPECS.md` 20.14, and [the decision](../decisions/2026-12-23-card-balance-next-build.md) that card numbers change after 0.7.0.
- Changed:
  - `context/design/balance-testing.md`: how a card's worth in gold is measured, and the worth of every card that changes a battle by being held (all but Elite and Veteran).
  - `context/open-questions/P72.md`: P72.1 to P72.20, the cards that miss their target, each with a proposed number, and the AI's choice of a card.
  - `context/decisions/`: the note above.
  - No code, no suite file and no number: the armies are random and were made by a script outside the repository, kept with the project's files as `balance/cards-2026-12-23/`.
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/check.py` passed.
  Measured with `mech-harness balance` on `main` at `a7dd9b49`, in a scratch worktree for changed numbers and forced cards, on Linux.
  `cargo test` was not run, as no code changed.
- Open:
  - P72.1 to P72.20 wait for the build after 0.7.0.
  - An AI that takes the card with the highest worth less its cost, and skips under 50 gold, won 78% of matches against today's rule at both levels (P72.20); it was a test version and is not built.
  - The proposed numbers were measured one card at a time; each goes through `context/balance/README.md` before it merges.

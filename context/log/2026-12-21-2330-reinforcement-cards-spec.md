# The spec of the reinforcement cards (SPECS.md section 20)

- Date and who: 2026-12-21 and 22, an agent session for treemom
- PR and branch: [pull request 175](https://github.com/Sun-flow/mech-game-ddev/pull/175), `claude/project-thread-0aemc7`
- Input: treemom's ask for a reinforcement card system (brief B0.21), her edits and comments on the design proposal, her approval of it, and her answers to Q439 to Q451 on a page ([decision note](../decisions/2026-12-21-reinforcement-cards.md)).
- Changed: `SPECS.md` gains section 20 (the offer of four cards from round 2 and the skip for 50 gold, the gold a pack records as paid, 72 cards in seven categories, their rules, the screens, the protocol and match file, the AI's choice, acceptance criteria AC119 to AC128, packages 65 to 72), in a commit after the brief entry and the requirements UN31 to UN36, UI27 and UI28. Decisions A202 to A211; A211 splits selling into taking back (this round's purchases, no limit) and a Sell power with a set number of uses a round, and turns Recall into Recycler.
- Player-facing: none. Nothing is built yet.
- Compatibility: none. The packages will carry `sim`, `protocol` and `match-file`.
- Verified: `python3 context/check.py`, all checks passed. A second reading by a lower-tier model found 25 points, all applied. No code changed, so the test gate was not run.
- Open: Q449 (the first round of Standardized Manufacturing) and Q452 (1 or 2 sells a round, Recycler's cost). One reading waits for treemom in the pull request: how Medium and Hard choose a card. Every number of section 20 is a first number, measured by package 72. `context/todo.md` has no box for packages 65 to 72: the file is at its word limit, which only treemom changes. Pull request 173 (section 18) changes the end of `SPECS.md` and the definition of done as well: the second to merge takes `main` first.

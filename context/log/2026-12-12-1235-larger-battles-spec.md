# The spec of the larger battles: a free-for-all of four and a round robin of eight

- Date and who: 2026-12-12, Claude (Opus 5.5), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/102, `claude/project-thread-x49a6e`
- Input: treemom's message opening the second milestone, brief B0.8; her answers to Q242 to Q251 ([decision note](../decisions/2026-12-12-larger-battles.md))
- Changed: `SPECS.md` new section 16 (layouts `ffa-4` and `rr-8`, wall layouts 7 and 8, points in the free-for-all, random pairing and fighting a copy in the round robin, every client running every board, AI seats online, protocol version 2 with `Digest.board`, the ban vote, placings, screen changes, events, budgets 11 to 13, golden scenarios, AC73 to AC81, packages 37 to 44); A129 and the index by source (Q236 to Q251 added) in section 3; the milestone marks at the top; 15.2. Context: `brief.md` B0.8, `open-questions.md` and `questions-answered.md` (Q242 to Q251), the decision note, `todo.md` Phase 8, `status.md`.
- Player-facing: none (spec only)
- Compatibility: none yet; building section 16 will carry `protocol` (version 2) and `sim` where the new layouts reach the battle code
- Verified: `python3 context/check.py` passed; CI passed on the PR's first head. Nothing compiled: no code changed. The pairing schedule of the first draft was checked by a short script (all 28 pairs in 7 rounds); the random pairing that replaced it was not simulated.
- Open: whether points also replace LP in the round robin (asked on a card; written on "free-for-all only"); numbers that are readings (arena and zone sizes, budgets 11 to 13, the host's 16 KiB/s); mockups (package 42) before the screens.

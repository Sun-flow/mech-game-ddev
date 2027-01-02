# Spec the first version of the sandbox

- Date and who: 2027-01-02, Claude (Opus 5.6); second reading by Sonnet
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/230, `claude/project-thread-p6iwkf`
- Input: treemom's messages of 2027-01-01 and 2027-01-02 on the sandbox's drawings and its summary of features (brief B0.25); the project's coordinating session asked for the spec as a pull request for treemom to review, which is no approval to build
- Changed:
  - `SPECS.md`: section 23, rules R23.1 to R23.22, AC156 to AC169, packages 82 to 87; no other section, as each package moves its rules when it is built
  - `SPECS-decisions/`: A277 to A280; `context/decisions/2027-01-02-sandbox-first-version.md`
  - `context/open-questions/P82.md` to `P87.md`: 15 points with defaults
  - `definition-of-done.md`: UI32, UI33; `deliverables/prototype.md`: their box; `brief.md`: B0.25
  - `design/mockups/`: seven drawings `23-*.png` and their part of the README, with where the section differs from them
  - `todo.md`: phase 11; phases 9 and 10 put together to stay under the limit
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/check.py` passes (2027-01-02). The second reading gave 18 points, all worked in. Not run: the Rust tests, as no code changed; the drawings were not compared with the built game.
- Open: treemom's review of section 23 and of P82.1 to P87.1; nothing is built before it. Pull request 229 also changes `SPECS.md`, `definition-of-done.md` and the end of section 22, so the second of the two to merge merges `main` first.

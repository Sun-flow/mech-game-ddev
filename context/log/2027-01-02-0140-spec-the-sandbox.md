# Spec the first version of the sandbox

- Date and who: 2027-01-02, Claude (Opus 5.6); second reading by Sonnet
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/230, `claude/project-thread-p6iwkf`
- Input: treemom's messages of 2027-01-01 and 2027-01-02 on the sandbox's drawings and its summary of features (brief B0.25); the project's coordinating session asked for the spec as a pull request for treemom to review, which is no approval to build; then treemom's answers of 2027-01-02 to its 15 open points and to when building starts
- Changed:
  - `SPECS.md`: section 23, rules R23.1 to R23.22, AC156 to AC171, packages 82 to 88; no other section, as each package moves its rules when it is built
  - `SPECS-decisions/`: A277 to A280 and A282 to A288; `context/decisions/2027-01-02-sandbox-first-version.md`
  - 15 points with defaults, all answered (`context/questions-answered/`), and three smaller ones the answers opened: P82.6, P86.5, and P85.2, answered too
  - `reference-mechabellum.md`: what public sources say on recommended formations
  - `definition-of-done.md`: UI32, UI33; `deliverables/prototype.md`: their box; `brief.md`: B0.25
  - `design/mockups/`: seven drawings `23-*.png` and their part of the README, with where the section differs from them
  - `todo.md`: phase 11; phases 9 and 10 put together to stay under the limit
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/check.py` passes (2027-01-02). The second reading gave 18 points, all worked in; the one of the changes after treemom's answers gave 9, all worked in. Not run: the Rust tests, as no code changed; the drawings were not compared with the built game.
- Open: P82.6 and P86.5. Once this is merged, building starts with package 82 (A286).

# Package 79: the AI, the harness and the measurement with the Summoner

- Date and who: 2026-12-23, Claude (Opus 5.6 at high effort for the measurement and the spec text, then Fable 5.2; the summoning in groups and the faster step 8 by a Fable subagent at medium effort; read a second time by Opus at high effort) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/210, `claude/project-thread-in1uun`, built on pull request 200's head 50645e8c; it merges after 200
- Input: `SPECS.md` section 21, package 79; treemom's numbers for the Thrall after the measurement ([note](../decisions/2026-12-23-summoner-numbers.md), A239).
- Changed:
  - `SPECS.md`, in commits before the code: the group of 4 and the first tick in R21.14 and R8.14, the Thrall's row in 12.1 and 12.13, the Summoner in the AI's category, row depth and counter table (R8.33, R19.10, 12.15, 12.16), four counter checks and the Summoner's line in 13.5, `summoners-200` in 9.3, 13.6 and 13.8, the texts of 10.5 and 10.15.
  - `sim`: groups of 4 from the first tick; step 8 creates a tick's Thralls in one pass (`Spawning`), with a linked maximum HP worked out once per kind and level; a unit farther than its reach from every enemy's rectangle makes no search in step 2 (`TeamBounds`); the Thrall's 400 HP and 120 damage; the row depth by range and the counter table with 16 kinds; the benchmark `summoners-200`; `summoners-1` has its Berserker and Sentinel packs at level 2 as well, so that a copy of level 2 is still seen.
  - `ai`: the Summoner is bought as any kind is.
  - `harness`: `summoners-200` listed last and golden for 300 ticks; four counter checks; `bench`: `mech-bench summoners-200`, run last.
  - `ui`: "Summons 4 Thralls every 7 s" and the guide's summary.
  - Tests of `sim`, `ai`, `ui`, `session` and `harness` recomputed for the new numbers and for Thralls in a battle's first tick; none weakened.
- Player-facing: `patch-notes/2026-12-23-0940-package-79-summoner-ai-and-measurement.md`: the AI uses the Summoner; the Summoner's row of packages 76 and 78, not yet released, now holds the new numbers.
- Compatibility: sim
- Verified (Linux, 2026-12-23): `cargo test --workspace --locked --no-fail-fast`: 4,177 passed, 2 failed, 2 ignored; the two failures were tests of one seeded match each (`cards --seed`, a replayed AI duel), whose match no longer held what they look for, and each passes with another seed.
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check` and `python3 context/check.py` pass.
  `mech-harness scenario` for all 95 scenarios prints the same lines before and after the faster target search.
  `mech-bench summoners-200` on a cloud machine: tick average 4.9 ms (limit 8), slowest 12.5 ms (limit 16; 16 to 25 ms before the faster target search), digest of the last state 1.2 ms (limit 2).
  `mech-harness balance`: `matrix --seeds 2`, `mixes` at 2,000 and 4,000 gold, `techs` and the counter suite (23 of 25 bands met; `dragoon-v-ranger` and `melee-v-shield` missed before too); the reports are kept with the project's files as `balance/summoner-2026-12-23/`.
  `python3 context/golden_digests.py`: OK against `main`: the digests changed, as the branch says they do; the six Summoner scenarios are new.
- Open:
  - P79.1 to P79.5 ([open questions](../open-questions/P79.md)), defaults built.
  - The Summoner is under par at treemom's numbers: -2.5 per 100 gold in `mixes` at 2,000 gold, and alone it beats only the Sentinel, the Shield and the Seeder, so Medium and Hard seldom buy it. The next balance pass looks at it with the Seeder.
  - `mech-bench summoners-200` was run on a cloud machine only; with the other budgets it needs a run on treemom's machine before 0.7.0.
  - Not seen in the running game: the Summoner's new texts, and a battle with groups of Thralls.

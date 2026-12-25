# treemom's answers on the AI levels' readings, and the three changes they made

- Date and who: 2026-12-25, Claude (Opus 5.6; read a second time by Opus at high effort in a session of its own) for treemom
- PR and branch: not opened when this was written (the pull request links this entry), `claude/project-thread-nj45jc`
- Input: treemom's answers on the page "AI levels: readings to confirm" and her message on techs of 2026-12-25 ([note](../decisions/2026-12-25-ai-levels-readings.md)); decisions A250, A251, A252.
- Changed:
  - `SPECS.md`, in commits before the code: R19.5, R19.8 (a pack's lane) and R19.15 for the free-for-all; R19.18 and R19.19 for Easy; R19.21 rewritten; the new section 12.19; "our reading" dropped where she confirmed; sections 16.2, 19 and R20.34 brought in line.
  - `sim` (data only): `data/tech_worth.rs`, the table of section 12.19, with `tests/tech_worth.rs` comparing the two.
  - `ai`: `opponent.rs` reads every player's positions in a free-for-all, each pack with its owner and lane, and judges exposure by them; `packs.rs` drops Easy's stop; `upgrades.rs` is the new R19.21.
  - Tests of `ai` recomputed for the new draws and rules; new ones for each sentence of R19.21, the lanes and the neighbours' packs.
  - `context/`: twelve questions of packages 62 to 64 answered; P62.1 and P62.4 stay open; UN27.
- Player-facing: `patch-notes/2026-12-25-0800-ai-levels-readings-answered.md`: the free-for-all view, Easy spends its packs, levels and techs by worth.
- Compatibility: none. A match file with AI players from an unreleased build before this one no longer verifies, because `verify` makes the AI's plans again; two builds of one version on either side of this change disagree on an AI seat's plan.
- Verified (Linux, 2026-12-25): `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass.
  `cargo test --workspace --no-fail-fast`: 4,214 passed, 0 failed, 2 ignored, before the second reading's fixes; after them `cargo test -p ai` (190 passed) and `cargo test -p session -p harness -p sim` (2,096 passed), 0 failed.
  `python3 context/golden_digests.py`: OK, the 1,430 lines match the base's. `python3 context/check.py` passes.
  `mech-harness balance techs` on `main` gave section 12.19's numbers.
  `mech-harness ladder --seeds 20`, 40 duels a pair, row's share won, before and after (the after run is from before the second reading's fix for Elite):

  | Pair | Before | After |
  | --- | --- | --- |
  | Easy v random | 62.5% | 70.0% |
  | Medium v random | 95.0% | 100.0% |
  | Medium v Easy | 97.5% | 97.5% |
  | Hard v Easy | 100.0% | 97.5% |
  | Hard v Medium | 72.5% | 80.0% |

  The reports are kept with the project's files as `balance/ai-ladder-2026-12-25/` and `balance/ai-tech-worth-2026-12-25/`.
- Open:
  - P62.4: whether flanks stay; P62.1 is not answered ([open questions](../open-questions/P62.md)).
  - Ours in A252, hers to change: the measure of worth, the two techs a round, the cut at half the price, packs before levels and techs.
  - Found by the second reading, not changed: R19.10 places a kind that can buy Range where it stands after its first level, which Medium and Hard now seldom buy for the Striker, the Echo, the Interceptor and the Seeder; and the card worths of section 12.18 that depend on tech and level spending (Research Grant, Field Research, Field Academy) were measured with the old rule.
  - Easy with much gold buys only frontline and ranged packs, since the shares of R19.18 scale with its gold; seen in the 15-round test matches.
  - Not seen in the running game: a free-for-all with AI seats after the change.
  - The game version is still 0.6.1: it must be raised before a build with this change reaches players.

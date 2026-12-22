# The AI reads each kind's range

- Date and who: 2026-12-22, Claude (Fable, medium effort) for treemom; the diff read a second time by Opus at high effort
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/186, `claude/project-thread-45bvit`, with the ranges of A214; package 55's pull request 182 merges first
- Input: treemom, project thread, 2026-12-22: "update the AI to consider the true range of the units (echo, seeder, dragoon, etc)" ([decision note](../decisions/2026-12-22-ai-reads-ranges.md), A215).
- Changed: `SPECS.md` R19.10, R19.14 and section 12.15: a kind that is not melee has a row depth of its range plus 10, and long-range is a range of 250 or more, so the Echo left the list; the row of A215 in `SPECS-decisions/`; `row_depth` and `is_long_range` in `crates/sim/src/data/roles.rs`, read by `crates/ai/src/field.rs`; the tests of `sim` and `ai` that pinned the rows; step 5a of `context/balance/README.md`; Q455 in [open-questions/ranges.md](../open-questions/ranges.md), and Q454 narrowed.
- Player-facing: `patch-notes/2026-12-22-0810-ai-reads-ranges.md`: two Changed, Match rows, where the AI stands ranged units and what it flanks.
- Compatibility: sim
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test --no-fail-fast` 3,426 passed, 0 failed, 2 ignored (Linux, 2026-12-22), and the `ai` tests again after the comment fixes; `mech-harness ladder --seeds 40` before and after, kept with the project's files as `balance/ranges-2026-12-22/ai-ladder/`: Medium beats Easy 97.5% then 98.8%, Hard beats Easy 97.5% both times, Hard beats Medium 57.5% then 61.3%, of 80 matches a pair.
  Not run: Windows (CI runs it), and a match against the AI on a screen.
- Open: Q455, the plus 10, the 250 and the base range are readings; rows now lie closer than a pack is deep, and the test layout of eight has no row for the Artillery or the Sniper.
  The plan an AI seat makes changed, so a match file of an older build fails `verify` on its AI plans; the 0.7.0 release raises the game version.

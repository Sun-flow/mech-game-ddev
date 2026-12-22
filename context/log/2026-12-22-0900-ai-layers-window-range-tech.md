# The AI's layers: more space, a 30-deep window, the Range tech counted

- Date and who: 2026-12-22, Claude (Fable, medium effort) for treemom; the diff read a second time by Opus at high effort
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/186, `claude/project-thread-45bvit`, with A214 and A215
- Input: treemom, project thread, 2026-12-22, two messages: more space between layers, a window of 30 from the range as the lower bound, and Medium and Hard counting the Range tech before they buy it ([decision note](../decisions/2026-12-22-ai-layers-window-range-tech.md), A226).
- Changed: `SPECS.md` R19.10, R19.14 and section 12.15: a kind that is not melee has the row depth 110 + (r - 100) x 5/4, r being the range the AI reads with the Range levels it owns, or the first level where the kind can buy Range and the AI owns none; every pack placed in its row draws one of 31 depths from the row depth on.
  The row of A226 in `SPECS-decisions/`; `row_depth` in `crates/sim/src/data/roles.rs`; `range_read`, `row_start` and `ROW_WINDOW` in `crates/ai/src/field.rs`, drawn in `packs.rs`; the tests of `sim` and `ai` that pinned the rows, worked again by hand with the drawn depths; UN27's wording; Q472 in [open-questions/ranges.md](../open-questions/ranges.md), and Q455 cut down to what is still open.
- Player-facing: `patch-notes/2026-12-22-0900-ai-layers-window-range-tech.md`: three Changed, Match rows.
- Compatibility: sim
- Verified: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; `cargo test --no-fail-fast` 3,428 passed, 0 failed, 2 ignored (Linux, 2026-12-22), and the `ai` tests and `ai_tables` again after the second reading's fixes; `mech-harness ladder --seeds 40`, kept with the project's files as `balance/ranges-2026-12-22/ai-ladder/after-a226.md`: Medium beats Easy 100% (98.8% before), Hard beats Easy 97.5% (the same), Hard beats Medium 61.3% (the same), of 80 matches a pair.
  Not run: Windows (CI runs it), and a match against the AI on a screen.
- Open: Q472: the 5/4, the window for melee packs too, and the first level of Range only are readings.
  Neighbouring layers mostly still stand side by side, because a pack is deeper than the gap between most rows; in the free-for-all a Sniper's band is 10 deep; no test of a whole plan covers an owned Range level or a depth brought back into the zone, which unit tests in `field.rs` cover.
  Every pack Medium and Hard place in a row takes one more value of the generator, so a match file of an older build fails `verify` on its AI plans; the 0.7.0 release raises the game version.

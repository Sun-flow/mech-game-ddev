# Regeneration at 2% a second on the Sentinel, and tech texts per kind

- Date and who: 2026-12-23, Claude for treemom: the rule in `sim` by Fable at medium effort, read by Opus 5.6, which did the rest
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/204, `claude/project-thread-9n1zhj`
- Input: treemom's answers to P75.6 and P75.7 on the decision page ([decision note](../decisions/2026-12-23-regeneration-and-techs-per-kind.md), A234).
- Changed: `SPECS.md`, before the code: R21.11, sections 10.5, 12.3 and 12.4, AC136 and a note in 21.5.
  `crates/sim`: `data/per_kind.rs`, a number with exceptions by kind; Regeneration's fraction is the first held that way.
  `crates/ui`: a tech's effect text is asked for with a kind; Splash and Regeneration have texts of their own for the kinds that differ, and a test checks that no tech's text names another kind.
  The [balance entry](../balance/2026-12-23-regeneration-on-the-sentinel.md).
- Player-facing: `patch-notes/2026-12-23-0745-regeneration-and-tech-texts-per-kind.md`: tech texts speak of their own unit; the Regeneration row of package 74, not yet released, gains the Sentinel's 2%.
- Compatibility: sim
- Verified, on Linux: `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` clean.
  Every workspace test: 4,029 passed, 1 failed, 2 ignored; the failure was the pinned count of the Build screen's texts, corrected from 266 to 270, and it passes.
  `python3 context/golden_digests.py`: 78 lines changed, as `Sim: yes` allows, all in `tech-regeneration`, `techs-sentinel` and `duel-2000`, whose Sentinels have the tech.
  `mech-harness balance`: Regeneration adds 24 points of margin to a Sentinel army, 53 before; the counter suite reads the same.
  Main was merged in after these runs.
  Not run: Windows (CI runs it), and the new texts on a real screen.
- Open: P75.1 to P75.5, readings of the marks; the Seeder as a whole, for the next balance pass.

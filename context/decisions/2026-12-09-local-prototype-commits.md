---
title: Publish the three unpushed prototype commits and treat them as baseline
topic: decision
sources:
  - treemom, project thread, 2026-12-09 UTC (brief B0.1 and B0.2)
  - treemom's local clone of this repository, read through approved folder access, 2026-12-09
updated: 2026-12-09
status: stable
---

# Publish the three unpushed prototype commits and treat them as baseline

## Summary

treemom's local clone held three commits to the old prototype that were never pushed. treemom asked for them to be looked at and then pushed. They are published as PR 2 and count as part of the baseline, which is an approved departure from the spec-before-code rule (listed at the top of [the brief](../brief.md)).

## Details

treemom's words:

> also, you should look at the local commits for the game. there might be new files for context.

> feel free to push those commits to mech-game-dev, as well.

What was found in the local clone (2026-12-09):

- Local `main` was three commits ahead of `origin/main` (`9c2f526`), all dated 2026-04-29, touching only `src/`: a battle-owned random generator (`src/rng.rs`), the generator's state carried in state corrections, and cached paths added to the state hash. With them `cargo test --locked` passes 24 tests (18 before).
- Untracked, local only: `outputs/` (game logs from two-client sessions on 2026-04-14 and 2026-04-16, and two condensation reports), `.superpowers/brainstorm/` (HTML layout mockups for the tech panel), and a local tool settings file (not read). Two old local branches were already merged into `main`.

What this changes:

- **PR 2** carries the three commits. GitHub declined the push of their original author address under the account's email privacy setting, so they were re-authored with the GitHub no-reply address; content is unchanged, hashes differ (local `df5235a`, `100d2d3`, `f9bb4ad` became `d609d74`, `bd06853`, `fe23773`).
- **Baseline:** `context/setup.md` lists `fe23773` as "also treated as baseline", which `check.py` honours. When PR 2 is merged, the baseline line becomes the resulting `main` commit.
- **Brief:** approved departure 1 at the top of `brief.md`; treemom's messages are B0.1 and B0.2.
- **Legacy audit:** rows L60 to L63 added; rows L38, L44 and L51 and the Lessons list updated.
- The untracked local files are not published. Whether anything from them should be is a legacy decision (L61, L62), proposed as drop.

## Open questions

None. treemom's choice of fate for L60 to L63 is part of the legacy decisions at Gate 1 and Gate 2.

## Related

- [legacy.md](../legacy.md), rows L60 to L63
- [setup.md](../setup.md), "Repository facts"

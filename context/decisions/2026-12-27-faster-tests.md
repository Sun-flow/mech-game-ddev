---
title: Faster tests with every check kept
topic: decision
sources:
  - treemom, project thread, 2026-12-26 21:23 UTC
  - treemom, project thread, 2026-12-27 04:35 UTC
updated: 2026-12-27
status: stable
---

# Faster tests with every check kept

## Summary

A survey of the agents' work for 0.7.0 found that running tests took about 45% of the time, and that most of a battle's cost was filling distance fields nobody read.
treemom chose five of its six proposals; the sixth, prebuilding in the cloud environment, is not built.

## Details

> tests are very important, and I'd like to avoid weakening them, but it'd be nice to allow changes without having to rerun the entire batter of battle tests and such, as well as change tests and recompile without having to wait 15 minutes.

> I like proposals 1-4 and 6, and I'm curious about 5. in the past, we moved build to come with github release, so I want to ensure we don't bring that time back into the local agent timeflow.

| Proposal | Answer | Where |
| --- | --- | --- |
| 1. Work out a distance field when a unit reads it | yes | A260 |
| 2. cargo-nextest as the test runner, locally and on GitHub | yes | A261 |
| 3. Long matches in tests played once and shared, or their replays side by side | yes | A262 |
| 4. Tests set up the situation they need instead of relying on a seed | yes | A262 |
| 5. Prebuild the test build in the cloud environment's setup script | not built: the environment keeps a script's result only when it takes under about five minutes, and the build takes longer, so each session would wait for it | none |
| 6. One package selection per session | yes | [setup.md](../setup.md), "Commands" |

## Open questions

None.

## Related

- [2026-12-26-github-runs-the-whole-suite.md](2026-12-26-github-runs-the-whole-suite.md): what a branch runs itself.

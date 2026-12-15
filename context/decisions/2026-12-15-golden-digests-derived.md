---
title: treemom's choice to derive the golden digests instead of committing them
topic: decision
sources:
  - treemom, message in the project thread, 2026-12-14 23:39 UTC ("it seems like the golden digests are causing merge conflicts now")
  - treemom, project thread, 2026-12-15 09:10 UTC ("Is there a way to make these files derived, instead of copied, so the information is only stored in one location?")
  - treemom, project thread, 2026-12-15 10:43 UTC ("ok, we can implement your proposal"), on the page "Golden digest conflicts between parallel PRs", rows gd1 to gd8
updated: 2026-12-15
status: stable
---

# treemom's choice to derive the golden digests instead of committing them

## Summary

PR 130 (bigger arenas) and PR 131 (Ranger armour) both rewrote `crates/sim/golden-digests.txt`, so whichever merged second had to rebuild it, and the two leaver match files of the harness tests too.
treemom chose to store neither: CI works the digests out for `main` and for the pull request and compares them, and the leaver tests play their matches themselves (A144).
A branch says when it claims its work whether it changes the simulation, and `check.py` warns when two open branches do.

## What was found

- Each player in the battle state carries the stats of every unit kind, and the digest hashes them (R6.27), so any change to a game number, an arena or a rule moves nearly every line: PR 131's Ranger armour moved 1,696 lines across all 64 scenarios, Berserker against Shield included.
- The conflict was real: digests merged line by line from two branches match neither, so rebuilding after merging `main` was the only correct fix.
- PR 130 claimed its branch at 12:51 UTC and PR 131 at 12:57 UTC on 2026-12-14; both rewrote the digests about eight hours later, and check 16 warns only on files both branches have changed, so it never warned.
- `context/balance/README.md` said a change to one unit moves only the scenarios that field it; that was wrong for the reason above.

## Her choices

| Row | Question | Her choice | As proposed |
| --- | --- | --- | --- |
| gd7 | Stop committing the digest file | "Derive them": CI saves `main`'s digests per system on each push to `main`; a pull request's run compares its own with them, and a difference passes only when the branch says it changes the simulation; a last job compares Windows with Linux | yes |
| gd8 | The leaver match files | "Play them in the test": the harness's tests play the two matches with the table of `session`'s tests; the stored files go | yes |
| gd3 | Warn when two open branches change the simulation | "Declare at claim, and watch the files": a `Sim:` line in the work file, and a warning on that line or on changed simulation files | yes |
| gd1, gd2, gd4, gd5, gd6 | Rebuilding and merging a committed file | not needed once nothing is committed | n/a |

Her question before choosing, "how often would we pay that CI cost?": each pull request run fetches `main`'s saved digests, a few seconds; only when they are gone does it build `main`'s harness, one to two minutes.
Her question "this might still run into conflicts that need to be resolved in the end, just delaying them to finding out in the CI?": no, with nothing stored a branch's run compares with whatever `main` is when it runs; two changes to the same lines of code still conflict in git as any code does, and two balance changes made apart are not measured together, which is what the early warning is for.

## What changes

- `SPECS.md` 13.8, 13.9, 5.1 and 16.9, and A144 in `SPECS-decisions.md`.
- `.github/workflows/ci.yml`, `context/golden_digests.py`, `crates/sim/golden-digests.txt` and `crates/harness/tests/fixtures/` removed, the harness's leaver tests.
- `context/check.py` check 17 and the `Sim:` line of [work/](../work/README.md); [setup.md](../setup.md), "Parallel branches"; [balance/](../balance/README.md) step 5; the golden digests hazard in [notes.md](../notes.md).

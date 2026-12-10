---
title: treemom's answers on the choices package 19 made where the spec was silent
topic: decision
sources:
  - treemom, answers on the decision page "Package 19: choices the spec left open", 2026-12-10 (read at 10:52 UTC)
  - pull request 40 (package 19, proof of the simulation), its description: the readings the page was made from
updated: 2026-12-10
status: stable
---

# treemom's answers on the choices package 19 made where the spec was silent

## Summary

Building package 19 (the fixed scenarios, the golden digests, `mech-bench` and the `scenario` command of `mech-harness`) in pull request 40 left five places where the spec said nothing or less than the code does. They were put to treemom on one page of five rows, Q95 to Q99 here in the page's order, each with the code's choice as the proposal. She approved all five as proposed, with no notes. The code of pull request 40 already does all five; the spec's text follows.

## Details

| Question | Row of the page | Her choice | Against the proposal | Her note |
| --- | --- | --- | --- | --- |
| Q95 | 1: is the 5,000-unit free-for-all a golden battle too? | "Pin both, first 300 ticks" | as proposed | |
| Q96 | 2: what the scenario command prints | "Keep this layout" | as proposed | |
| Q97 | 3: wrong arguments to the harness and benchmark | "Keep it" | as proposed | |
| Q98 | 4: golden fingerprints committed from Linux first | "Keep it: Windows CI is the comparison" | as proposed | |
| Q99 | 5: what counts as "every tech in use" | "Owned and fielded in a small battle" | as proposed | |

What changes:

- **Q95.** Section 13.8: `ffa-5000` is a golden scenario, like `duel-2000`, and both are pinned over their first 300 ticks (10 s of battle), not the 900 ticks of a benchmark run.
- **Q96.** Section 13.5: `mech-harness scenario NAME` prints `digest NAME TICK HEX` for the ticks of R6.28, then one line `result NAME TICK OUTCOME WINNER_TEAM`, where OUTCOME is `win`, `draw` or `timeout`, or `stopped` when the run reached its tick limit first, and a team that does not apply is `-`. `--list` prints one name per line. Section 13.8: the golden file is every scenario's output in the order of `--list`.
- **Q97.** Section 13.1: the usage texts of `mech-harness` and `mech-bench` go to the error stream; an unknown scenario name is an argument the program does not understand (status 2). Section 9.3: `mech-bench` exits with status 1 when a first-milestone limit is over. The statuses themselves were already in 13.1.
- **Q98.** Sections 13.8 and 13.9: the golden digests were committed from Linux, and on both runners CI compares its own output with the committed file, uploading its output when they differ. A Windows job that passes is the comparison of the two systems. The interim third job of 13.9, which compared the two systems' uploaded files until the digests were committed, is not built.
- **Q99.** Section 13.8: "every tech in use at least once" means each tech is owned by a player who fields units of its kind in one of the small scenarios, not only in `duel-2000`, where both players own every tech; a tech whose effect is an event of its own (a dodge, an intercepted rocket, a spawn, a barrier hit) is also seen to fire. Pull request 40 has one such scenario per kind, 13 in all, covering the 31 techs.

The page's settled note, that the test of a state field left out of the digest already exists from package 14, needed no answer and changes nothing.

No definition-of-done item changes: HR9's check ("golden digests match on Windows and Linux") holds when each system matches the same committed file, and DV1 and DV3 ask for nothing these answers alter.

## Open questions

Q81 and Q83 to Q85, as before.

## Related

- [open-questions.md](../open-questions.md), Q95 to Q99
- [2026-12-10-package-21-gaps.md](2026-12-10-package-21-gaps.md), the page before this one

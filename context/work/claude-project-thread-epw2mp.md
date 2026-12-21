# Spec the playtest 3 changes as SPECS.md section 18

- Branch: `claude/project-thread-epw2mp`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/173 (draft).
- State: treemom's list is in the brief (B0.19, B0.20); Q426 to Q438 are open in `context/open-questions/playtest-3.md` and on a decision page for her; section 18 is written on their defaults (R18.1 to R18.24, AC106 to AC117, packages 54 to 61) and has had its second reading; definition-of-done items UN28 to UN30, UI21 to UI26 and LG7 are added. Left out: the level marks that do not show, which the branch of A188 releases as 0.6.1.
- Next action: read her answers from the page, write the decision note and the rows of `SPECS-decisions/` and `questions-answered/`, correct section 18 in a commit of its own, then the closing commit and mark the pull request ready. No package is built until she says so.
- Sim: no. This branch changes only `SPECS.md` and `context/`; the packages it plans (the Echo's pack, selling a tech) change the simulation and say so themselves.
- Numbers: A192 to A203, Q426 to Q438
- Tried and ruled out: Delete as a fixed key for selling a tech (a player may have bound it; `build.sell` on the focused tile serves). AC100 to AC105, UN27, B0.18 and section 19 belong to the AI builder's branch (pull request 172).
- Waiting on treemom: her answers to Q426 to Q438.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-21.

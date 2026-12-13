# Cleanup follow-ups, Q287: one stepper rebuilds a match for the game's replay and the mismatch report's re-run

- Branch: `claude/project-thread-ra550j`. PR: not opened yet.
- State: built on package 44's code and read a second time, as seven commits on a local branch.
- Next action: replay the seven commits here, run the gate, close out and open the pull request.
- Numbers: none
- Tried and ruled out: a switch that read a free-for-all or round-robin file with duel rules, which the first version needed for the old replay; package 44 made the replay read each mode, so the switch is gone.
- Waiting on treemom: nothing
- Last verified: the gate before the last two commits (comments and spec wording), 2,734 passed, 0 failed, 2 ignored; golden digests match (2026-12-13)

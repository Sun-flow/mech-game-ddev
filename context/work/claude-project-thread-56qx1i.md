# With more than two players, the round is fought without a player who is put out, and counts when the players still there confirm it

- Branch: `claude/project-thread-56qx1i`. PR: not opened yet.
- State: claimed. treemom settled the rule on 2026-12-20 (Q385, Q398: "remove offending player", the round still counting for everyone else; [decision note](../decisions/2026-12-20-refactor-pass-findings.md)).
- Next action: read today's handling (R7.11 in `flow/exchange.rs`, R7.13 in `flow/fight/`, the stepper, the harness's replay, the match file's attempts); then the spec change (R7.11, R7.13, the phase table of 4.1, 10.7, 13.3, 16.9), alone in a commit before the code.
- Sim: no. `crates/sim` is not changed and the battle result for the same inputs stays; which rounds are fought and counted changes, with three or more players only.
- Numbers: A176, A177, Q399
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, OK, 2026-12-20.

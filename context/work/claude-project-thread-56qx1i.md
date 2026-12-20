# The refactor pass's follow-ups, part 1: record treemom's answers; three rules

- Branch: `claude/project-thread-56qx1i`. PR: not opened yet.
- State: answers recorded (decision note, Q382 to Q397 answered, Q398 open). treemom answered the page "Refactor pass: what the agents found and did not change" on 2026-12-20 (16 rows); the pass itself merged as pull request 152.
- Next action: the spec for two rules, each before its code: a round robin's boards run as long as the host chose (A174); a replayed free-for-all round lists no life-point losses (A175). The rule for a plan that breaks the rules and a round not confirmed with more than two players waits for Q398.
- Sim: no. The battle result for the same inputs does not change; a round robin whose host chose a longest battle other than 90 s is given that number, as the other modes are.
- Numbers: A174 to A177, Q382 to Q398
- Tried and ruled out: nothing yet.
- Waiting on treemom: Q398 (a card in the project thread, 2026-12-20). The screens and the small fixes she approved follow in pull requests of their own (parts 2 and 3), and the simulation's rule code after package 53.
- Last verified: `python3 context/check.py`, OK, 2026-12-20.

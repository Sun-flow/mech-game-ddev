# Battles last more ticks

- Branch: `claude/project-thread-h7j5dn`. PR: not opened yet.
- State: treemom chose (A253): all actions take twice as long, the boards of the duel, the free-for-all and the round robin about 40% larger, no gap, and 0.7.0 waits for it.
  The spec and the data tables are changed; the tests that pin the old numbers are being brought up to the new ones, so the test gate does not pass yet.
  Measurements from before her choice are kept with the project's files as `balance/battle-length-2026-12-25/summary.md`.
- Next action: the pinned tests of `sim`, then of the other crates; the golden and benchmark scenarios' places; the AI's counter table (balance README step 5a); `mech-bench`; the balance entry, patch notes and log entry.
- Sim: yes
- Numbers: A253, Q477, Q478, Q479, Q480
- Tried and ruled out: a 0.5x battle speed (not what she asked for). A gap between the deploy zones (she does not want one).
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, 2026-12-25

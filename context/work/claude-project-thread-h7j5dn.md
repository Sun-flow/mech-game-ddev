# Battles last more ticks: treemom's answers to Q478 to Q480

- Branch: `claude/project-thread-h7j5dn`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/215, reopened after its closing commit for her answers.
- State: the longer battles and larger boards of A253 are built and closed out (log entry of 2026-12-25).
  treemom answered Q478 to Q480 on 2026-12-26: the benchmark runs become 60 seconds after version 0.7.0; the Chaff gains move speed (100) and perhaps damage, the Summoner stays as it is; a level's gain in DPS shows its true value.
  The card balance pass's branch is merged in again with A256 (burning 30 a second).
- Next action: measure the Chaff at move speed 100 with damage 30 and 60 in `mech-harness balance` and report to treemom; then the spec, the data, the AI's tables of sections 12.16 and 12.19, the Build screen's DPS, the records.
- Sim: yes
- Numbers: A253, Q477, Q478, Q479, Q480, A257, A258
- Tried and ruled out: a 0.5x battle speed (not what she asked for). A gap between the deploy zones (she does not want one).
- Waiting on treemom: the Chaff's damage, once she has the measurements.
- Last verified: `python3 context/check.py`, 2026-12-26

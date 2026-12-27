# Tests start from the situation they need

- Branch: `claude/project-thread-4nuqiy`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/221, a draft.
- State: the spec section (13.11) is approved; the code is being built.
- Next action: build in the order situation (`sim`), match file and stepper, session, harness, Replays row, then the tests that search for a seed.
- Sim: no
- Numbers: A265 to A267, Q481 to Q483
- Tried and ruled out: tests that try seeds until one gives the situation (A262 as merged): they do not break, but still depend on seeds and on playing the earlier rounds.
- Waiting on treemom: Q482 and Q483, built on their defaults; the tag of v0.7.0, before which this must not merge (it changes the match file).
- Last verified: `python3 context/check.py`, 2026-12-27

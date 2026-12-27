# Tests start from the situation they need

- Branch: `claude/project-thread-4nuqiy`. PR: a draft, opened with the spec commit.
- State: the spec section is written (13.11) and waits for treemom's reading; no code yet.
- Next action: once she agrees, build it in the order builder, session, match file and stepper, harness, then the tests that search for a seed.
- Sim: no
- Numbers: A265 to A267, Q481 to Q483
- Tried and ruled out: tests that try seeds until one gives the situation (A262 as merged): they do not break, but still depend on seeds and on playing the earlier rounds.
- Waiting on treemom: the spec section and its three questions; the tag of v0.7.0, before which this must not merge (it changes the match file).
- Last verified: `python3 context/check.py`, 2026-12-27

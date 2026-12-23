# Corrosive Darts by chance, and an AI that chooses cards by their worth

- Branch: `claude/project-thread-phlwir`. PR: [208](https://github.com/Sun-flow/mech-game-ddev/pull/208), which also holds package 72's measurements.
- State: treemom asked on 2026-12-23 for Corrosive Darts at 200 gold with a chance instead of every hit, and for an AI that is efficient with cards. The chance is measured (20% fits the target); the AI's table of worth is being tuned in matches.
- Next action: `SPECS.md` first (R20.26, R20.31, 12.4, 12.17), then the code: Fable at medium effort writes it, Opus reads it.
- Sim: yes
- Numbers: A246, A247
- Tried and ruled out: see `context/design/balance-testing.md`, "What a card is worth in gold"
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, passed, 2026-12-23

# Fill the AI's card worths again at the longer pace

- Branch: `claude/project-thread-34vl4v`. PR: not opened yet.
- State: claimed. `main` has the longer battles (A253), the card pass (A254 to A256) and the Chaff's change (A257); section 12.18 still holds worths measured at the old pace.
- Next action: measure every battle card in round 5 with `mech-harness balance` on `main`, then change `SPECS.md` 12.18 and `crates/sim/src/data/card_worth.rs`.
- Sim: no
- Numbers: A259
- Tried and ruled out: nothing
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-27

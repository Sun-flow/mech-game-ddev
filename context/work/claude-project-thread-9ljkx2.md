# Package 66: unit drops, prices, gold grants and Bulk Order, and experience, levels and techs from cards

- Branch: `claude/project-thread-9ljkx2`. PR: not opened yet.
- State: the rules of the package are in `SPECS.md` 6.5 and 8.9, with treemom's answer to P65.6 (A231); no code yet.
- Next action: the code, in `crates/sim/src/rules/cards/` and the draft of `crates/session`.
- Sim: yes (the battle state's header gains `salvage`, so every golden digest moves; no battle ends otherwise)
- Numbers: A231
- Tried and ruled out: nothing yet
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py` passed on the base commit, 2026-12-22

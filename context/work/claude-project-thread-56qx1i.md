# Consolidate and refactor the code: one implementation per behaviour, in every crate

- Branch: `claude/project-thread-56qx1i`. PR: not opened yet.
- State: claimed.
  treemom asked (2026-12-19) for a pass over the whole repository that breaks behaviour into small named functions and removes code that is repeated for the same purpose, so that duel, free-for-all and round robin share one set of mechanics for what the interface shows, for battles and for deployment; networking, the interface, the balance tools and the rest are in scope too.
- Next action: survey each crate and refactor it, behaviour unchanged, in this order: the session's match flow; networking, protocol, logs and settings; the balance tools, bench and AI; the interface's base and the game's shell; then what the three modes show on screen, in replays and in the harness.
- Sim: no.
  The battle result and the golden digests stay the same; `sim`'s rule code, which packages 46 to 49 and 53 own while they are open (`SPECS.md` 17.13), is surveyed and not moved.
- Numbers: none
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-19.

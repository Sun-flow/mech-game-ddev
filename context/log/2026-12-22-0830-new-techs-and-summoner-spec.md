# The spec of the new techs and the Summoner (SPECS.md section 21)

- Date and who: 2026-12-22, a cloud session for treemom (Fable; second reading by Opus at high effort)
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/187, `claude/project-thread-59o54g`
- Input: treemom's list of 2026-12-22 (brief B0.22), her word that the techs ship in 0.7.0 and the Summoner in the release after, her answers to Q456 to Q471 the same day, and her word after them that every summon, a copy too, has the summon effects.
- Changed: `SPECS.md` gains section 21 (R21.1 to R21.19, techs 41 to 52, the Summoner and the Thrall, AC129 to AC147, packages 73 to 79); `context/brief.md` B0.22; `context/definition-of-done.md` UN37 to UN40, UI29, UI30; `context/deliverables/prototype.md`; the decision note; A216, A225, A227 and A228 in `SPECS-decisions/`; sixteen answered questions in `context/questions-answered/`.
- Player-facing: none (a spec; each package writes its own patch notes)
- Compatibility: none (the packages it plans change `sim`, and the Summoner's also the plan's allowed values)
- Verified: `python3 context/check.py`, all checks passed; the second reading's 30 findings applied. Not run: no number of section 21 is measured; packages 75 and 79 measure them.
- Open: packages 73 to 75 wait for treemom's word to start, and 76 to 79 merge only after 0.7.0 is tagged; `context/todo.md` has no box for them, being at its word limit; she noted that Acidic Retribution could be renamed "Acidic Retort"; after package 67 or 68 merges, the order of a hit's amount (R21.2) is checked against the code they brought.

# The AI builder, stage 1: the spec of the difficulty levels

- Date and who: 2026-12-21, an agent session for treemom
- PR and branch: [pull request 172](https://github.com/Sun-flow/mech-game-ddev/pull/172), `claude/project-thread-nj45jc`
- Input: treemom's list for a better AI builder (brief B0.18), her "yes, great plan" to a plan in stages, and her answers to Q413 to Q425 on a page ([decision note](../decisions/2026-12-21-ai-builder-stage-1.md)).
- Changed: `SPECS.md` gains section 19 (the levels Easy, Medium and Hard per AI seat, what each reads, placement in rows by role with wide and deep packs and flanks, buying by a counter table, levels and techs, `mech-harness ladder`, acceptance criteria AC100 to AC105, packages 62 to 64), in a commit of its own. `context/brief.md` B0.18; the decision note; A191 in `SPECS-decisions/`; Q413 to Q425 in `context/questions-answered/`; definition of done UN12 changed and UN27 added; `deliverables/prototype.md` gains its line.
- Player-facing: none. Nothing is built yet.
- Compatibility: none. The packages will carry `protocol`, `match-file` and `settings`.
- Verified: `python3 context/check.py`, all checks passed. No code changed, so the test gate was not run.
- Open: the readings section 19 marks "our reading" wait for treemom in the pull request (the fourth level's name, Medium as the level a seat starts at, whom an AI reads in a free-for-all and when unpaired). Every number of sections 19.3 to 19.7 is a first number. `context/todo.md` has no box for packages 62 to 64: it is at 898 of its 900 words, and only treemom changes a limit. Section 18 is left for the playtest 3 spec, which another branch writes. The cause of the upright packs: R8.34 never rotates a pack, and a pack's long side then lies along the depth of a duel's zone.

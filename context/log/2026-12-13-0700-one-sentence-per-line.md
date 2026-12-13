# One sentence per line and one re-export per line

- Date and who: 2026-12-13, Claude (Opus 5.5) for treemom
- PR and branch: see the pull request of `claude/project-thread-mae67s`
- Input: treemom's mc9 ([decision note](../decisions/2026-12-13-merge-conflicts.md)) and her message of 2026-12-13 05:57 UTC, "you can do it now, i would like all of the rules preventing conflicts to go in as fast as possible"
- Changed: `SPECS.md` and the living files of `context/` (README, status, notes, todo, setup, definition of done, open questions, domain, the reference notes, the folder READMEs, `deliverables/`) reflowed to one sentence per line; records (brief, legacy, questions answered, decisions, log entries, design notes, playtest, balance and release entries) left as written. Tables, code blocks and quoted text are untouched, and a split never falls before a parenthesis or inside quotes. Grouped `pub use` and `pub(crate) use` lines in 27 files of `crates/` split to one item per line.
- Player-facing: none
- Compatibility: none
- Verified: for each reflowed file, joining all whitespace gives the same text as before; `python3 context/check.py` OK; test gate (`SPECS.md` 13.8: fmt, clippy, tests) 2,686 passed, 0 failed, 2 ignored, Linux, after merging PR 113, including the tests that read `SPECS.md` tables and blocks. `main` after PR 113 failed four harness leaver tests (`OutOfRange`: fixtures older than the names in the match file); the two fixtures were written again with `MECH_WRITE_FIXTURES=1`.
- Open: none. PR 113 merged while this was built; its text was reflowed in the merge.

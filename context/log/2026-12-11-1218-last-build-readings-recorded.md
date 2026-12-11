# The last build packages' readings recorded as open questions, a spec erratum, and what was seen on screen

- Date and who: 2026-12-11 UTC, Claude (cloud session, Opus 5.5), for treemom. The on-screen checks below were played on treemom's two Windows PCs, by treemom and the build thread.
- PR and branch: not opened yet when this was written; `claude/project-thread-rq6hjq`
- Input: the build thread's request to record, without deciding anything, the readings of build packages 29 to 35 that change what a player sees or does, or what a log records, and the erratum left by package 34; and to record the results of the Windows pass of 2026-12-11.
- Changed:
  - `context/open-questions.md`: Q215 to Q225 added as open questions, each with a proposed default, most of them "as built"; the paragraph under "Open" says where they come from. Q221 holds the `match_file_saved` row of section 13.2: it names `game` as the writer, as treemom chose for Q92, while `gamelog` writes both the file and the event, so it is a question and not an erratum.
  - `SPECS.md`, in a commit of its own: section 1 no longer says the prototype is in `src/`; its code was removed from the tree on 2026-12-11 and stays in git history at the baseline commit. No decision is added for this.
  - `context/todo.md` is not changed: the boxes of `context/deliverables/prototype.md` sections 1 to 3 are not ticked (only the README line is), although all 35 packages of section 15.6 have merged; ticking them needs each item's checks, which this change did not run.
- A wording difference, recorded and not corrected: the decision note `context/decisions/2026-12-11-controls-and-packages-23-24-27.md` writes the sentence for a replayed round as "This round does not count either.", where `SPECS.md` section 10.7 has "The replay does not count either." `SPECS.md` is right; decision notes are not edited after merge.
- Seen on screen on 2026-12-11, with the release zip built from commit `752de02`, on two Windows machines:

  | Check | Result |
  | --- | --- |
  | Two-machine match over the internet: host, invite, join, lobby chat, three rounds, surrender, Game over, Save match file | pass |
  | Fault injection with `--debug-corrupt 30`: both machines showed "Results differ", then the not-verified ending; first bad tick 30; two mismatch reports | pass |
  | Match against the AI with terrain walls: two rounds, surrender | pass |

  No match was played to a life-point ending on screen.
- Verified: `python3 context/check.py`, all checks passed before each commit. No code changed, so the test command was not run.
- Open: Q81, Q83 to Q85 and Q215 to Q225 wait on treemom. Still open on treemom's PC: budgets 5 to 7 on integrated graphics; the memory saw on the OpenGL backend; and why the hosting game's event log held only an `app_started` line after a whole match (settings were at their defaults; not reproduced on Linux).

# Record treemom's correction: an attack needs line of sight

- Branch: `claude/design-phase`. PR: not opened yet.
- State: reviewing the spec's pull request (#7, now a draft), treemom corrected one of its readings on 2026-12-09: an attack needs both range and line of sight. The spec had kept the baseline behaviour (range only). The answer is being written into `open-questions.md` as Q43, a decision note, and the definition of done.
- Next action: record the answer, run `python3 context/check.py`, close this file with a log entry, open the pull request.
- Tried and ruled out: nothing.
- Waiting on treemom: merging the pull request for this record; then the corrected `SPECS.md` replaces the commit in #7.
- Last verified: `python3 context/check.py` exited 0 at `358131a`, 2026-12-09 UTC.

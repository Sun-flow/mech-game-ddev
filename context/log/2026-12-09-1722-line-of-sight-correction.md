# treemom's correction on line of sight recorded

- Date and who: 2026-12-09 UTC, Claude (cloud session), for treemom
- PR and branch: opened right after this commit, `claude/design-phase` (restarted from `main` at `358131a`)
- Input: reviewing the spec's pull request (#7), treemom wrote at 17:13 UTC: "an attack needs both range AND line of sight." The spec draft had kept the baseline behaviour (range only) and listed it as a reading for her to confirm.
- Changed: `definition-of-done.md` changed first: UN11 says a unit attacks only a target that is in range and in its line of sight. `decisions/2026-12-09-line-of-sight-to-attack.md` is new, quotes her and says how the spec applies it. `open-questions.md` has Q43 in Answered and nothing open. `deliverables/specs.md` says Q1 to Q43 are answered.
- Verified: `python3 context/check.py` exits 0 on this branch. `python3 context/test_check.py` passes. No file outside `context/` changed.
- Open: #7 was put back to draft; once this record is on `main`, the corrected `SPECS.md` replaces its one commit and it is marked ready again.

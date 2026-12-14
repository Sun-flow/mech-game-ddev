# Tidy the Unreleased patch notes

- Date and who: 2026-12-14, Claude for treemom
- PR and branch: see the pull request of `claude/project-thread-wev25w`
- Input: treemom asked what the patch notes of a build made now would be, then approved committing the tidied draft (project thread, 2026-12-14).
- Changed: `PATCH_NOTES.md`, Unreleased section only: rows ordered New, Changed, Fixed; the two free-for-all camera rows (PR 124 and PR 126) that disagreed on where the Build screen starts merged into one that matches PR 126; the two Replays rows merged; the "locked in" mark folded into the Standings row; the row on match files from earlier builds of 0.3.0 dropped, since players only had the released 0.3.0; a Known issues table added. No version heading and no version raise.
- Player-facing: the Unreleased rows as above; no change to what the game does.
- Compatibility: none
- Verified: `python3 context/check.py`, all checks passed; no code changed, so no tests run.
- Open: when the next build is made, the section gets its version (0.4.0 suggested, the simulation changed since 0.3.0) and the known issues "this version" wording gets the number.

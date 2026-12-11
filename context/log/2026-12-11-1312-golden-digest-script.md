# A script checks and rewrites the golden digests

- Date and who: 2026-12-11, Claude (Fable 5.2).
- PR and branch: pull request "Add the golden digest script", `claude/project-thread-0t73e1`.
- Input: treemom's choice "Add the script", row M12 of [the decision note](../decisions/2026-12-11-memory-bank-format.md).
- Changed: new `context/golden_digests.py` (compare by default, `--write` rewrites `crates/sim/golden-digests.txt`; it does what the CI step "Golden scenarios" does); `context/balance/README.md` step 5 and the golden digests hazard in `context/notes.md` name the command; the index has its row. One gotcha was removed from `notes.md` as wrong: the committed file holds the `result` lines too.
- Player-facing: none
- Compatibility: none
- Verified: `python3 context/golden_digests.py`: "OK: 807 lines match", in 2 min 16 s on Linux; with one digest of the file changed by hand it printed the difference and "FAIL" (the file was restored). `python3 context/check.py`: all checks passed. Not run: `--write` to a changed file, and the script on Windows. The CI workflow is unchanged.
- Open: CI could call the script in place of its own loop; that is a change to shared code and needs a pull request of its own. Row M11 (the answered questions in their own file) waits until the branch that is moving fifteen rows to Answered has merged.

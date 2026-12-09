# Main brought in line after the Gate 1 and Gate 2 merges

- Date and who: 2026-12-09 UTC, Claude (cloud session), for treemom
- PR and branch: opened from `claude/design-phase` to `main` after this commit; the link is in the pull request list
- Input: treemom merged PR 1 and PR 3 at 10:00 UTC ("merged the stack"), with merge commits. The last commit on the design branch was pushed in the same minute and was not included.
- Changed: this pull request carries that commit to `main` (see the log entry of 10:05): it removes the temporary workflow and the leftover work file and adds the two-network result and Q28. Also: the two gate boxes in `todo.md` are ticked; five of the six "before writing" boxes in `deliverables/specs.md` are ticked (the sixth waits on Q28); `setup.md` rule 6 now names the reviewer by handle, and has two new gotchas.
- Verified: `python3 context/check.py` on this branch fails only check 6 ("work file survives on origin/main"), which is the state of `main` this pull request repairs; with the same tree as `main` it exits 0 (checked by pointing a local `origin/main` at this commit in a scratch clone). Check 9 no longer fires.
- Known and not changed: because the merges kept every commit, `main`'s history now holds the old commit messages and file versions from before the reviewer was renamed, and one old spike note version with a processor model. The current files hold neither. Rewriting `main`'s history is treemom's decision.
- Open: Q28. Next action after the merge: write `SPECS.md` (Phase 4), committed alone in its own pull request.

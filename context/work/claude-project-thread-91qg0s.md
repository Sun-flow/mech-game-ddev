# Package 35: the final review, and fixes for the Windows pass's findings

- Branch: `claude/project-thread-91qg0s`. PR: not opened yet.
- State: claimed. Input: the Windows pass of 2026-12-11 (all steps passed; four findings: budgets measured on the discrete GPU only, memory over budget 7 on the OpenGL fallback, bench result not in the diagnostics file, full-parallel test linking out of memory on Windows).
- Next action: fix the findings, tests first, in small pull requests; then run `deliverables/final-review.md` on Linux.
- Tried and ruled out: nothing yet.
- Waiting on treemom: the two-machine match, AC3 and a match against the AI, played by hand.
- Last verified: branch cut from `origin/main` at 4373ce9, 2026-12-11.

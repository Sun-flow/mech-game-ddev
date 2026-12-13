# Cleanup follow-ups, group 2: playtest diagnostics

- Branch: `claude/project-thread-ra550j`. PR: not opened yet.
- State: built and tested on a local branch before this one was restarted from `main`: a crash line in the diagnostics file (Q295), a message box when the window or graphics cannot start (Q296), connection failures and closes logged with reason codes (Q297), hosting and connecting off the window's thread (Q298), the harness names a match file's other version and writes out a mismatch report's match file (Q303). Spec commits come before the code.
- Next action: bring the commits over, run the gate, close out and open the pull request.
- Tried and ruled out: nothing.
- Waiting on treemom: nothing.
- Last verified: `cargo test --workspace --locked` on the local branch with groups 3 and 5 on top, 2,641 passed, 0 failed, 2 ignored, 2026-12-13.

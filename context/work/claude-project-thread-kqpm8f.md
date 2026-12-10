# Make the screen mockups (Phase 4b)

- Branch: `claude/project-thread-kqpm8f`. PR: not opened yet.
- State: twelve images drawn and rendered (ten screens, a second Build state, a look sheet), contrast check passing. The task is `context/deliverables/mockups.md` and `SPECS.md` section 15.4 "Mockups": one static mockup per screen of section 10 (10.2 to 10.11) under `context/design/mockups/`, each a 1,920 x 1,080 PNG with its SVG source, using sections 12.6, 12.9 and 12.12 and obeying section 11's contrast and not-by-colour-alone rules.
- Next action: open the pull request, then close with a log entry and give treemom the review page.
- Tried and ruled out: nothing yet.
- Waiting on treemom: her review of each image and of the seven findings in `context/design/mockups/README.md`. She reviews the mockups before any screen package (11, 12, 25 to 28) starts.
- Last verified: `python3 context/check.py`, "OK: all checks passed", 2026-12-10 UTC, on `origin/main` at `bd1ecf3`.
- Scope: only `context/` is touched; no Rust. The build thread works package 1 on `claude/project-thread-rq6hjq` and does not touch `context/design/`.

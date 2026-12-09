# The reviewer is referred to as treemom

- Date and who: 2026-12-09 UTC, Claude (cloud session), for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/1, `claude/project-thread-41bpda`
- Input: the reviewer's answer to Q19: "refer me as treemom anywhere that a name or reference to me is necessary."
- Changed: every tracked file that named the reviewer now uses the handle; `context/decisions/2026-12-09-reviewer-name.md` added; HR5 changed; Q19 moved to Answered; approved departure 2 added to the brief.
- Verified: `python3 context/check.py` exit 0; a search of the tracked files for the earlier name finds nothing. Not run: `cargo test` (no code changed).
- Open: earlier commits on this branch keep their text (no force-push). When merging, use "Squash and merge" and edit the squash message so the earlier name does not reach the default branch.

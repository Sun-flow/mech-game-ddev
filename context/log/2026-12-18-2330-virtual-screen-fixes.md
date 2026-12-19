# The virtual-screen review's defects fixed

- Date and who: 2026-12-18, Claude (Opus 5.5), for treemom
- PR and branch: not opened yet when this entry was written, `claude/project-thread-207rwc`
- Input: treemom's answers on the page "Virtual-screen review: what to fix", rows vs-1 to vs-9 ([decision note](../decisions/2026-12-18-virtual-screen-fixes.md)): fix eight, leave vs-2, lower the largest interface scale to 150%, and show focus only once the keyboard is in use.
- Changed: `SPECS.md` first (10.1 Focus, 10.5 labels, 10.8, 10.9, 10.11 closed chat, 10.13, R11.2, R11.8, 12.11 and its file block, AC58), `SPECS-decisions.md` (A155 to A158), definition-of-done W2; then `crates/ui` (focus, theme, router, harness, build field, chat, battle top bar, settings, game over, draft/ban, lobby, round result) and `crates/settings` (scale range); `PATCH_NOTES.md`; `status.md`.
- Player-facing: eight rows in Unreleased of `PATCH_NOTES.md`.
- Compatibility: none. A settings file with a scale above 150 is clamped on loading, as every out-of-range value is.
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt, clippy pass; 2,761 passed, 0 failed, 2 ignored. On a virtual screen at 150%, software graphics: see the table.
- Open: the focus ring's keys are our reading of treemom's note (A155, marked for her review); after a menu closed by the mouse, focus is not given back to the control that opened it, so the first Tab starts at the first control (not changed here).

## Seen on screen

| Row | Check | Result |
| --- | --- | --- |
| vs-1 | main menu and Settings open with no ring and no bright outline; the first Tab shows the ring | pass |
| vs-1 | Apply by keyboard, focus on Back; Save match file by keyboard, focus stays | pass |
| vs-1 | a mouse click hides the ring; the field's ring returns after Enter in the chat field | pass |
| vs-3 | scale stops at 150%; Build top bar whole at 150% (vs-2 needs nothing more) | pass |
| vs-3 | hosted lobby at 150%: colour names took two rows (they overlapped before this branch) | pass, fixed here |
| vs-4 | sandbox at 150%: the clock shows whole; caption and "Round n" give way | pass |
| vs-6 | three packs bought into one spot: labels stacked, none overlapping | pass |
| vs-8 | Draft/ban cards with the left margin | pass; Game over panels by code and tests only |
| vs-9 | a chat line during Build appears in the arena view, right of the shop | pass |
| vs-5, vs-7 | "0 Hz" and the Controls text | by tests only |

New tests: the keyboard-in-use rule, the ring waiting for it, Apply handing focus to Back, Save match file keeping its id when "Saved as" appears, a mode with no rate.

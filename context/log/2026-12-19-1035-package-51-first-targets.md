# Package 51: first targets, facing and focus lines

- Date and who: 2026-12-19, Claude (Opus 5.5), for treemom
- PR and branch: not opened yet when this entry was written, `claude/project-thread-k76unc`
- Input: `SPECS.md` 17.13, package 51 (R17.16, UI17, AC94); treemom's word to build the playtest 2 packages, 2026-12-19.
- Changed: `SPECS.md` first, in its own commit: R17.16 moved to section 8.3, the focus lines to 10.5, the facing to 12.9, and 17.10 points there. Then `crates/sim/src/movement/first_targets.rs` (new: `first_targets`, `FirstTarget`), with one line each in `movement/mod.rs`, `state/mod.rs` and `lib.rs` to export it; `crates/render/src/world/planning.rs` (the draft placed in the match state, facing, focus lines), `memory.rs` (the targets kept until the packs change; Build screen facings kept into the battle), `paint.rs`, `frame.rs` (a comment). `ui` and `game` needed no change: the renderer already receives the match state, the draft and the selection.
- Player-facing: one row in Unreleased of `PATCH_NOTES.md`.
- Compatibility: none. No battle result changes: the function only reads.
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt and clippy pass; 2,773 passed, 0 failed, 2 ignored. `python3 context/golden_digests.py`: the 956 lines match the base's. On a virtual screen, software graphics, a match against the AI: see the table. Not run: Windows; a round robin or a free-for-all on screen.
- Open: three readings, below, for treemom's review.

## Seen on screen

| Check | Result |
| --- | --- |
| Round 1, no enemy pack known: bought Strikers point up the screen, towards the enemy side | pass |
| Round 2, the Strikers selected: a dashed line in the focus ring colour runs from their box to the AI's Berserkers and ends in an arrowhead at that box's edge | pass |

## Readings

| Where | Reading |
| --- | --- |
| 12.9 | A unit keeps its Build screen facing in the battle until it has a target or moves, so the first frame does not show it turned to the arena's centre. |
| 12.9 | A unit with no first target that stands beyond the arena's centre along its seat's direction faces the opposite way. Only an opponent's turned packs on a round robin's board do, when the local player has no pack yet. |
| 16.8 | On a round robin's Build screen the opponent's packs are the planning frame's: each pack's centre is turned, not each unit, so which unit of a pack a line or a facing starts from can differ by one place from the battle's; the pack a line points to does not. |

New tests: `sim` 6 (AC94 over three wall layouts, order and packs, targets are enemies, no enemy, any seed, a player who is out); `render` 7 (facing a first target, the seat's direction, kept into the battle, the focus line's dashes, width and arrowhead, any pack and locked in, the box edge, the draft in the match state), in place of the test of facing the centre.

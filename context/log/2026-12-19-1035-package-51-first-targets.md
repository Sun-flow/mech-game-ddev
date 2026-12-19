# Package 51: first targets, facing and focus lines

- Date and who: 2026-12-19, Claude (Opus 5.5 wrote it; a Fable 5.2 agent read the diff and Fable fixed what it found), for treemom
- PR and branch: not opened yet when this entry was written, `claude/project-thread-k76unc`
- Input: `SPECS.md` 17.13, package 51 (R17.16, UI17, AC94); treemom's word to build the playtest 2 packages, 2026-12-19.
- Changed: `SPECS.md` first, in its own commit: R17.16 moved to section 8.3, the focus lines to 10.5, the facing to 12.9, and 17.10 points there. Then `crates/sim/src/movement/first_targets.rs` (new: `first_targets`, `FirstTarget`), with one line each in `movement/mod.rs`, `state/mod.rs` and `lib.rs` to export it; `crates/render/src/world/planning.rs` (the draft placed in the match state, facing, focus lines), `memory.rs` (the targets kept until the packs change; Build screen facings kept into the battle), `paint.rs`, `frame.rs` (a comment). `crates/game/src/scene.rs` tells the renderer which board a round robin's field shows (`PlanningBoard`); `ui` needed no change.
  After the second reading: `first_targets_on_board` in `sim`, which turns board seat 1 unit by unit as R16.6 does, and in `render` the opponent's units drawn turned, a copy of a player who is out kept in the battle, and the kept facing turned for a player in board seat 1.
- Player-facing: one row in Unreleased of `PATCH_NOTES.md`.
- Compatibility: none. No battle result changes: the function only reads.
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt and clippy pass; 2,780 passed, 0 failed, 2 ignored. `python3 context/golden_digests.py`: the 956 lines match the base's. On a virtual screen, software graphics, a match against the AI: see the table. Not run: Windows; a round robin or a free-for-all on screen, so the round robin's board is covered by tests only.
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

## Second reading

A Fable agent read the diff against the same sections (treemom's word, 2026-12-19).
It found the round robin wrong: the Build screen's battle turned packs, not units, and never the local player in board seat 1, so lines could point at the wrong pack.
Fixed as above; it also asked for stronger tests, which are in.
Left as it is: a replayed round and a replay start with units facing the arena's centre, as 12.9 says where no Build screen showed them.

New tests: `sim` 8 (AC94 over three wall layouts and in a free-for-all, a board with seat 1 turned, order and packs, targets are enemies, no enemy, any seed, a player who is out); `render` 12 (facing a first target, the seat's direction, kept into the battle and turned for seat 1, the focus line's dashes, width, share and arrowhead, any pack while locked in, a dragged pack, the box edge, the draft in the match state, the targets after an edit, a board's opponent), in place of the test of facing the centre.

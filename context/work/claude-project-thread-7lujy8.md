# A dropped pack stays where it was dropped, with no frame at its old place

- Branch: `claude/project-thread-7lujy8`. PR: not opened yet.
- State: cause found in a player's recording and in the code: in the frame the button is let go the drag has ended and the plan does not hold the move yet, so the world draws the pack at its old place for one frame.
- Next action: the spec's sentence, failing tests, then the fix in `crates/ui/src/screens/build/`.
- Sim: no
- Numbers: none
- Tried and ruled out: drawing only on a change: the game draws every frame, on the frame-rate cap's beat.
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py` passes, 2027-01-02

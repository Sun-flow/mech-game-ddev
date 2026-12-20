# Fix the crash when Borderless is applied under a window manager

- Branch: `claude/project-thread-vsnbx9`. PR: not opened yet.
- State: claimed. The cause is read from the code: the interface is drawn with the window's size while the frame's texture still has the surface's earlier size (`crates/game/src/shell.rs`, `View::draw`).
- Next action: reproduce on Xvfb with openbox, then draw the interface at the frame's own size.
- Sim: no
- Numbers: none
- Tried and ruled out: nothing yet
- Waiting on treemom: nothing
- Last verified: `python3 context/check.py` passes on the claim (Linux, 2026-12-20)

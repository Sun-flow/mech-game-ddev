# Replays screen on the main menu

- Branch: `claude/project-thread-c5xb5v`. PR: not opened yet.
- State: treemom approved cleanup proposal CL-13 with a note: a main-menu button "Replays" opens a screen that lists the saved match files and plays the chosen one in the game. Mockups drawn (`context/design/mockups/make_mockups_replays.py`, images `10-16-*`); the questions on the screen (Q310 to Q315) are on treemom's decision page.
- Next action: record treemom's answers, then write `SPECS.md` 10.16 (and 10.1, 10.2, 10.10, 13.3) in its own commit; merge `main` after the cleanup pull request (110) and its first follow-up land, then build in `ui` and `game`.
- Tried and ruled out: nothing yet.
- Waiting on treemom: answers to Q310 to Q315.
- Last verified: `python3 context/check.py`, see the branch's last push, 2026-12-13.

# Record treemom's answers on the default controls and on packages 23, 24 and 27, and write them into the spec

- Branch: `claude/project-thread-rq6hjq`. PR: not opened yet.
- State: claimed. treemom answered four approval pages on 2026-12-11: the default controls (the page owed to her by Q149), package 23 (the online match, pull request 56), package 24 (the mismatch-report re-run and the harness, pull request 57) and package 27 (the ban, battle, result and game over screens, pull request 54). Most rows stand as proposed. The changes: the arrow keys become the camera's second pan keys; Space recentres the camera unless a button has focus; Z sells; W, A, S and D also move through menus; a player who is out is no longer watched for lateness and follows the host's later phases; a match file that decodes but cannot be replayed prints what it could replay before failing; Draft/ban and Game over have no match top bar; focus on Game over starts on the first control; and outside the debug tools no verification state is shown to players.
- Next action: add the decision note, the Answered rows and the definition-of-done change (UI6); then, in a commit of its own, change `SPECS.md` with decisions A108 to A111; then close with a log entry.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing new. Q81 and Q83 to Q85 stay open as before.
- Last verified: `python3 context/check.py`, one failure not caused here (package 26's work file on `origin/main`), 2026-12-11 UTC.

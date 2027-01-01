# Match uploads: finished matches go to the game's service, with the player's consent (package 80)

- Branch: `claude/project-thread-4i2ef7`. PR: 228, open; reopened after its close for treemom's answers.
- State: treemom answered P80.1 to P80.8 on 2027-01-01 ([decision note](../decisions/2027-01-01-match-uploads.md)); `SPECS.md` section 22 is rewritten to them; the code still follows the defaults.
- Next action: change the build to the spec: the main menu's prompt in place of the Game over question and line, names kept in the copy, the new words; then update the log entry, the patch notes and the README, and delete this file.
- Sim: no
- Numbers: A268 to A271
- Tried and ruled out: nothing yet
- Waiting on treemom: P80.9 to P80.12, built on their defaults
- Last verified: `python3 context/check.py`, all checks passed, 2027-01-01

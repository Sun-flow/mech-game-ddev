# Match uploads: finished matches go to the game's service, with the player's consent (package 80)

- Branch: `claude/project-thread-4i2ef7`. PR: 228, open; reopened a second time, for treemom's answer to P80.12.
- State: treemom answered P80.12 on 2027-01-01 ("strip the names of declined players"); `SPECS.md` R22.4 says a copy keeps the sender's own name and no other person's (A273); the code still keeps every name.
- Next action: change `MatchFile::shared_copy` and its callers, the prompt's small text, the tests, the README and the log entry; then delete this file.
- Sim: no
- Numbers: A268 to A271, A273
- Tried and ruled out: the lobby passing each player's choice on, which changes the protocol and tells the choice to the others
- Waiting on treemom: P80.9 to P80.11, built on their defaults
- Last verified: `python3 context/check.py`, all checks passed, 2027-01-01

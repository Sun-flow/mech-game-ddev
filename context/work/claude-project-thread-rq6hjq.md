# Record treemom's choice of where chat sits in the lobby, and her word on the chat key, and write them into the spec

- Branch: `claude/project-thread-rq6hjq`. PR: not opened yet.
- State: claimed. On 2026-12-10 treemom chose, on a decision card, that chat in the lobby is docked on the right and always open, as in the lobby mockup she approved, where section 10.11 of the spec had closed chat at the lower left on every screen. In the project chat she also confirmed that the chat key can stay a rebindable T so long as Enter opens chat by default.
- Next action: add the decision note and a new Answered row to `open-questions.md`; then, in a commit of its own, change sections 10.3 and 10.11 of `SPECS.md` with a new decision entry; then close with a log entry.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing new. Q81 and Q83 to Q85 stay open as before.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10 UTC.

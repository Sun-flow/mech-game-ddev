# Record treemom's answers on package 25's readings and write them into the spec

- Branch: `claude/project-thread-rq6hjq`. PR: not opened yet.
- State: claimed. On 2026-12-10 treemom answered the ten rows of the approval page "Package 25: choices the spec left open", made from pull request 52 (package 25: the main menu, the Join panel, the lobby and the settings screen). Three answers change the spec: focus starts on Ready when the lobby opens, as in the mockup; the invite is copied to the clipboard only when Copy is pressed, never on hosting; percentages in the settings step by 1. The other seven rows are approved as built.
- Next action: add the decision note and ten new Answered rows to `open-questions.md`; then, in a commit of its own, change sections 3, 7.3, 10.2, 10.3, 10.9, 12.10 and 12.11 of `SPECS.md` with a new decision entry; then close with a log entry.
- Tried and ruled out: nothing yet.
- Waiting on treemom: nothing new. Q81 and Q83 to Q85 stay open as before.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10 UTC.

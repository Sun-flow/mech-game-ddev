# Feedback files are packed before they are sent

- Branch: `claude/project-thread-9daq0x`. PR: not opened yet.
- State: the service's side is tried in Cloudflare's local runtime; the spec change comes next.
- Next action: `SPECS.md` 2.2, 5.3, 10.14 and 13.10, then `game`, `server/` and `fetch.py`.
- Sim: no
- Numbers: A246
- Tried and ruled out: unpacking the whole file in the service (the free plan gives a request 10 ms of processor time); piping it through the unpacking stream and stopping early (the host unpacks everything it was piped).
- Waiting on treemom: nothing
- Last verified: none

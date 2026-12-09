# Wireframe: play online (host or join)

**Replaced on 2026-12-09.** treemom chose the streamlined flow (Q39, [decision note](../../decisions/2026-12-09-rule-questions.md)): there is no separate Play online screen. The Host panel's content moves into the Lobby and the Join panel becomes a small panel opened from the main menu. The states and messages below still apply to those two places.

Drawn for the recommended invite flow ([hosting-and-joining.md](../hosting-and-joining.md), option A). With a short room code instead, the code box shrinks and nothing else changes.

```
+----------------------------------------------------------------------+
| < Back                        PLAY ONLINE                            |
|                                                                      |
|   +---------------- HOST ----------------+  +-------- JOIN --------+ |
|   | [ Host a match ]                     |  | Invite code:         | |
|   |                                      |  | [__________________] | |
|   | (after pressing:)                    |  | [ Paste ]            | |
|   | Invite code                          |  |                      | |
|   | [ k7f3...q2m9 ]   [ Copy ]           |  | [ Connect ]          | |
|   | Copied to clipboard.                 |  |                      | |
|   | Waiting for a player...  [ Cancel ]  |  | (message area)       | |
|   +--------------------------------------+  +----------------------+ |
+----------------------------------------------------------------------+
```

## States

- **Idle:** both panels as drawn, Host panel showing only its button.
- **Hosting:** the Host panel shows the code, "Copied to clipboard" and a waiting line; the Join panel is disabled. When a player connects, both go to the Lobby.
- **Connecting:** the Join panel shows "Connecting..." with Cancel.
- **Failed:** the Join panel's message area shows one of the messages listed in the hosting note (invalid code, host not reachable, version mismatch, match full) and keeps the typed code.
- **Could not start hosting:** the Host panel shows "Could not start a session. Check your connection." with Retry.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Back | Escape | [Main menu](main-menu.md); cancels hosting or connecting |
| Host a match | Enter | Hosting state; then [Lobby](lobby.md) when someone joins |
| Copy | Enter | Copies the code again |
| Cancel | Enter | Idle state |
| Invite code field | Type or Ctrl+V | Text is trimmed and checked as it is entered |
| Paste | Enter | Fills the field from the clipboard |
| Connect | Enter (also from the field) | Connecting state; then [Lobby](lobby.md) or a failure message |

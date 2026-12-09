# Wireframe: lobby

```
+----------------------------------------------------------------------+
| < Leave                          LOBBY                 invite: [Copy] |
|                                                                      |
|  PLAYERS                               MATCH SETTINGS (host edits)   |
|  +--------------------------------+    Terrain walls      [ on  ]    |
|  | (circle) Name A   host   READY |    Draft/ban          [ off ]    |
|  | (square) Name B          ...   |    AI opponent        [ -   ]    |
|  | (empty slot)                   |                                  |
|  +--------------------------------+    (others see these greyed,     |
|                                         with the host's values)      |
|  YOUR COLOUR AND MARKER                                              |
|  [ red/circle ] [ blue/square ] [ green/triangle ] ...               |
|                                                                      |
|                 [ Ready ]            (host only:) [ Start match ]    |
|  (banner: "Waiting for all players to be ready")                     |
+----------------------------------------------------------------------+
```

## States

- **Waiting:** fewer players than needed; Start is disabled with the reason beside it.
- **Not all ready:** Start disabled; each row shows READY or "...".
- **All ready:** the host's Start is enabled. Pressing it sends the match settings and the match begins for everyone.
- **Play vs AI:** the second row is "AI opponent, READY"; no invite control.
- **Rematch:** reached from Game over with the same players, colours and settings (Lesson 18).
- **Colour taken:** a colour and marker another player holds is shown as taken and cannot be picked.
- **Connection lost:** banner "Connection lost", then back to Play online.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Leave | Escape, then confirm | [Play online](play-online.md); if the host leaves, the lobby closes for everyone |
| Copy (invite) | Enter | Copies the invite code again (host only) |
| Match settings | Tab to each, Space to toggle | Changes are sent to all players at once (host only) |
| Colour and marker | Arrow keys, Enter | Updates this player's row for everyone |
| Ready | Enter | Toggles ready |
| Start match | Enter | [Draft/ban](draft-ban.md) if on, else [Build](build.md) |

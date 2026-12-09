# Wireframe: main menu

```
+----------------------------------------------------------------------+
|                                                                      |
|                          MECH GAME (title)                           |
|                                                                      |
|                        [ Play online        ]                        |
|                        [ Play vs AI         ]                        |
|                        [ Settings           ]                        |
|                        [ Quit               ]                        |
|                                                                      |
|  version 0.x.y                                    display name: ____ |
+----------------------------------------------------------------------+
```

## States

- **Default:** focus starts on Play online.
- **First run:** the display-name field is empty and shows a generated placeholder ("Player 4821"); the game is fully usable without typing a name.
- **Play vs AI hidden** if treemom leaves the AI opponent (legacy row L12) out of the first milestone.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Play online | Enter | [Play online](play-online.md) |
| Play vs AI | Enter | [Lobby](lobby.md) with an AI opponent in the second slot |
| Settings | Enter | [Settings](settings.md); Back returns here |
| Quit | Enter | Closes the game |
| Display name | Tab to it, type, Enter | Saved locally; shown to other players in a match only |
| (anywhere) | Escape | Moves focus to Quit; a second Escape does nothing |

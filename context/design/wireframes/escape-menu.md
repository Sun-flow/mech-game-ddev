# Wireframe: escape menu

Opens over Draft/ban, Build, Battle and Round result (legacy row L23). While it is open, game and camera input are blocked (W6, Lesson 17). An online match does not pause.

```
        (the game stays visible, dimmed, behind the menu)

              +------------------ MENU -------------------+
              |                                           |
              |            [ Resume            ]          |
              |            [ Settings          ]          |
              |            [ Surrender         ]          |
              |            [ Leave match       ]          |
              |                                           |
              |  Build timer still running: 0:31          |
              +-------------------------------------------+

              +------------- Surrender? ------------------+
              |  You will lose this match.                |
              |        [ Surrender ]     [ Cancel ]       |
              +-------------------------------------------+
```

## States

- **Online match:** as drawn; the line at the bottom reminds the player that the timer is running.
- **Offline against the AI:** the game pauses, and the line reads "Paused".
- **Confirming:** Surrender and Leave match each ask for confirmation; focus starts on Cancel.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Resume | Escape, or Enter on the button | Back to the screen underneath, with focus where it was |
| Settings | Enter | [Settings](settings.md); Back returns here |
| Surrender | Enter, then confirm | Sends the surrender at once (Lesson 18); [Game over](game-over.md) for all players |
| Leave match | Enter, then confirm | Counts as a surrender in an online match; [Main menu](main-menu.md) |

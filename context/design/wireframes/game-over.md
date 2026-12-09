# Wireframe: game over

```
+----------------------------------------------------------------------+
|                            MATCH OVER                                |
|                                                                      |
|                     (circle) Name A wins the match                   |
|                     Reason: Name B reached 0 LP in round 7           |
|                                                                      |
|     [check mark] Verified in every round    match code 51b0-77aa     |
|                                                                      |
|     Rounds   1   2   3   4   5   6   7                               |
|     Winner   A   B   A   A   B   A   A                               |
|                                                                      |
|     Best packs (whole match): damage, soaked, kills                  |
|                                                                      |
|        [ Rematch ]        [ Save match file ]      [ Main menu ]     |
|  (banner: "Name B wants a rematch")                                  |
+----------------------------------------------------------------------+
```

## States

- **Won or lost on life points:** as drawn. The headline is the same on both screens; only wording such as "You win" depends on which player is looking.
- **Surrender:** Reason reads "Name B surrendered".
- **Forfeit by disconnect:** Reason reads "Name B disconnected"; Rematch is disabled.
- **Not verified:** if the match ended because two rounds in a row could not be verified, the headline is "Match ended: results could not be verified" and no winner is shown.
- **Rematch requested:** the banner shows who asked; when both have asked, the Lobby opens with the same players, colours and settings.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Rematch | R, or Enter on the button | Sends a rematch request; then [Lobby](lobby.md) when all agree |
| Save match file | Enter | Writes the recorded inputs to the match folder for replay; shows the file name, not the full path |
| Main menu | Escape, or Enter on the button | [Main menu](main-menu.md); leaves the session |

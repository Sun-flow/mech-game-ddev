# Wireframes

Rough layouts of each core screen (brief B10.5, definition of done VZ1): boxes and labels only, for discussing what is on each screen, its states, and where each control leads. They say nothing about appearance; the mockup images are in [`../mockups/`](../mockups/README.md) (brief B6.2). Every screen is drawn for keyboard use as well as mouse (W1): the "Keys" column gives the keyboard route.

Written 2026-12-09 against the recommendations in the [design index](../README.md). If treemom decides differently on hosting ([hosting-and-joining.md](../hosting-and-joining.md)), draft/ban (legacy row L9), techs (L5) or the AI opponent (L12), the affected screens change.

**Changed by treemom's answers of 2026-12-09** ([decision note](../../decisions/2026-12-09-rule-questions.md)): the streamlined menu flow (Q39) replaces the separate Play online screen. The main menu has Host match, Join match and Play against the AI; hosting opens the Lobby at once with the invite shown, and joining is a small panel with one field. The battle screen gains speed buttons (Q38). `SPECS.md` section 10 carries the screens as decided; the files here stay as the record of what was discussed.

## Screens

| Screen | File | Replaces (legacy row) |
| --- | --- | --- |
| Main menu | [main-menu.md](main-menu.md) | L17 |
| Play online: host or join | [play-online.md](play-online.md) | L17 |
| Lobby | [lobby.md](lobby.md) | L17 |
| Draft/ban | [draft-ban.md](draft-ban.md) | L18 |
| Build (planning) | [build.md](build.md) | L19, L20 |
| Battle | [battle.md](battle.md) | L21 |
| Round result | [round-result.md](round-result.md) | L22 |
| Game over | [game-over.md](game-over.md) | L22 |
| Settings | [settings.md](settings.md) | L24 |
| Escape menu | [escape-menu.md](escape-menu.md) | L23 |

## Flow

```
Main menu
  |-- Play online --> Host --> Lobby --+
  |               \-> Join --> Lobby --+--> [Draft/ban] --> Build --> Battle --> Round result --+
  |-- Play vs AI ----------------------+                      ^                                  |
  |-- Settings                                                +---------- next round -----------+
  \-- Quit                                                                                       |
                                                              Game over <-- a player is out -----+
                                                                 |-- Rematch --> Lobby
                                                                 \-- Main menu

Escape menu: opens over Draft/ban, Build, Battle, Round result (Resume, Settings, Surrender, Leave).
Settings: opens from Main menu and from the Escape menu; Back returns to where it was opened.
```

Square brackets mark a screen that appears only if the host turned it on.

## Rules that hold on every screen

- Tab and Shift+Tab move focus in reading order; arrow keys move within a group; Enter or Space activates; Escape goes back or opens the Escape menu (W1, W6).
- The focused control has a visible ring (W2). Every control has a text label or a tooltip (W7).
- Nothing is shown by colour alone: each player has a colour and a marker shape (W4).
- A banner area at the top centre is reserved for connection messages ("Connection lost", "Waiting for the other player").
- An open menu or dialog blocks game and camera input (W6).

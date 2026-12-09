# Wireframe: draft/ban

Shown only when the host turned draft/ban on (legacy rows L9, L18). Numbers are today's: up to 2 bans each.

```
+----------------------------------------------------------------------+
|  DRAFT / BAN                 Choose up to 2 kinds to ban      0:30   |
|                                                                      |
|  +--------+ +--------+ +--------+ +--------+ +--------+ +--------+   |
|  | shape  | | shape  | | shape  | | shape  | | shape  | | shape  |   |
|  | Chaff  | | Skirm. | | Scout  | | Sniper | | Striker| | Bruiser|   |
|  | tier 1 | | tier 1 | | tier 1 | | tier 1 | | tier 2 | | tier 2 |   |
|  +--------+ +--------+ +--------+ +--------+ +--------+ +--------+   |
|  ... (13 cards in tier order; a banned card shows a cross and        |
|       the word BANNED) ...                                           |
|                                                                      |
|  Selected card: name, role in one line, key stats                    |
|                                                                      |
|  Your bans: 1 / 2                         [ Confirm bans ]           |
|  (banner: "Waiting for the other player" after confirming)           |
+----------------------------------------------------------------------+
```

## States

- **Choosing:** cards toggle between normal and banned; the counter updates; a third pick is refused with "You can ban 2".
- **Confirmed:** cards lock; banner shows waiting.
- **Timer ran out:** current picks are confirmed automatically.
- **Revealed:** both players' bans are shown for a moment on the cards, then the Build screen opens. Bans are sent as commit, then reveal, like builds.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Unit card | Arrow keys to move, Space to toggle ban | Updates "Your bans" |
| Confirm bans | Enter | Confirmed state; then [Build](build.md) when all players have confirmed |
| (anywhere) | Escape | [Escape menu](escape-menu.md) |

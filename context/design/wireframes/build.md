# Wireframe: build (planning)

The planning half of each round (legacy rows L7, L19, L20). Numbers are today's: 60 seconds, at most 3 packs bought per round.

```
+----------------------------------------------------------------------+
| Round 3   BUILD  0:42     Gold 600    Packs 1/3    You 2400 LP       |
|                                                    Opp. 2100 LP      |
| +--------+ +--------------------------------------------------------+|
| | SHOP   | |                                                        ||
| | tier 1 | |   opponent's deploy zone (their packs from earlier     ||
| | Chaff  | |   rounds are visible; this round's are hidden)         ||
| | Skirm. | |                                                        ||
| | Scout  | |- - - - - - - - - - centre line - - - - - - - - - - - - ||
| | Sniper | |                                                        ||
| | tier 2 | |   your deploy zone        [pack] [pack]                ||
| | ...    | |                 [selected pack, outlined]              ||
| | tier 3 | |   (placement cursor / ghost of the pack being placed)  ||
| | ...    | |                                                        ||
| +--------+ +--------------------------------------------------------+|
| [Undo] [Grid] [Rotate] [Sell]        +------ SELECTED PACK ---------+|
|                                      | Strikers x3   stats | TECHS  ||
| [ Lock in ]                          | dmg / soaked / kills| cards  ||
+----------------------------------------------------------------------+
```

## States

- **Planning:** as drawn. Packs placed in earlier rounds are locked and drawn differently from this round's.
- **Placing:** after choosing a shop item, a ghost follows the placement cursor; invalid spots (overlap, outside the zone) show a marker and a short reason, not only a colour.
- **Pack selected:** the lower-right panel shows its stats, combat record and tech cards; a tech card shows its cost and "Buy".
- **Cannot afford or limit reached:** the shop item or tech card is disabled with the reason ("Not enough gold", "3 packs already bought this round").
- **Locked in:** controls disable; banner "Waiting for the other player". Lock-in sends the commitment ([netcode-model.md](../netcode-model.md)).
- **Timer ran out:** locks in automatically.
- **Banned kinds** are absent from the shop.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Shop item | Tab to the shop, arrow keys, Enter | Placing state |
| Placement cursor | Arrow keys move by one grid step; Enter places; Escape cancels | Pack placed, gold reduced |
| Select a pack | Click, or Tab cycles through this round's packs | Selected-pack panel |
| Select several packs | Drag a box over them, as on a desktop (treemom, 2026-12-09); keyboard: hold Shift while moving between packs (proposed) | The boxed packs are selected |
| Move a pack | Drag, or select then arrow keys | Pack moved (this round's packs only) |
| Rotate | R | Rotates the ghost or the selected pack |
| Sell | Delete | Refunds an unlocked pack |
| Undo | Ctrl+Z | Reverts the last planning action |
| Grid | G | Shows or hides the placement grid |
| Tech card | Tab into the panel, Enter on Buy | Tech bought for that unit kind |
| Lock in | Ctrl+Enter | Locked-in state; then [Battle](battle.md) when all builds are revealed |
| Camera | WASD or arrows when nothing is being placed, wheel, middle-drag, Q and E | Moves the view only ([camera.md](../camera.md)) |
| (anywhere) | Escape with nothing to cancel | [Escape menu](escape-menu.md) |

Arrow keys move the placement cursor while placing or while a pack is selected, and pan the camera otherwise; WASD always pans.

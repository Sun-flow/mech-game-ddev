# Wireframe: battle

Players watch; nothing they do here changes the fight (Q10). Numbers are today's: a battle lasts at most 90 seconds.

```
+----------------------------------------------------------------------+
| Round 3   BATTLE  1:12        You 2400 LP          Opp. 2100 LP      |
|                               units 42             units 37          |
| +------------------------------------------------------------------+ |
| |                                                                  | |
| |     (arena: units as shapes with a team marker and a health      | |
| |      bar; barriers as rings; projectiles; walls)                 | |
| |                                                                  | |
| |                                                                  | |
| +------------------------------------------------------------------+ |
| In sync (tick 2140)                         [1x] [2x] (if allowed)   |
| (debug overlay, off by default: tick time, unit count, digest)       |
+----------------------------------------------------------------------+
```

## States

- **Fighting:** as drawn. The sync line shows "In sync" while the periodic digests match.
- **Waiting for digests:** if the other client's digests are late, the line reads "Waiting for the other player's check"; the battle does not pause.
- **Mismatch detected:** the line changes to "Results differ" with an icon; the battle plays to the end and the Round result screen explains what happens.
- **Other player disconnected:** banner "The other player disconnected"; the battle continues locally.
- **Unit hovered or focused:** a small card shows its kind, HP and owner.
- **Speed buttons** appear only if treemom wants a battle speed control; in an online match both players would have to agree, so the first milestone may offer it offline only.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Camera | WASD or arrows, wheel, middle-drag, Q and E, Home to recentre | Moves the view only ([camera.md](../camera.md)) |
| Inspect a unit | Hover, or Tab cycles through units near the screen centre | Unit card |
| Debug overlay | F3 (debug builds, or release started with the debug flag) | Shows or hides the overlay |
| (anywhere) | Escape | [Escape menu](escape-menu.md) |
| (automatic) | when the battle ends | [Round result](round-result.md) |

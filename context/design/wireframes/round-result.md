# Wireframe: round result

Must show that both clients agree on the result (legacy row L22; HR3; [netcode-model.md](../netcode-model.md)).

```
+----------------------------------------------------------------------+
|                         ROUND 3 RESULT                               |
|                                                                      |
|                 (circle) Name A wins the round                       |
|                                                                      |
|     Name A   2400 LP   (no change)        survivors worth 350        |
|     Name B   2100 LP   -350  ->  1750 LP                             |
|                                                                      |
|     [check mark] Verified: both players computed the same result     |
|                  result code 9f3a-c2e1                               |
|                                                                      |
|     Top packs this round: Strikers 4,210 dmg | Sentinels 3,900 soaked|
|                                                                      |
|                     [ Continue ]   (0:10)                            |
+----------------------------------------------------------------------+
```

## States

- **Verified:** as drawn; the result code is a short form of the final digest, the same on both screens.
- **Waiting for confirmation:** "Checking with the other player..." in place of the check mark; life-point changes are shown as pending.
- **Not verified (mismatch):** a warning mark and "The two games computed different results. This round does not count and will be replayed." No life points change. A second line says a report was saved to the log folder. (Proposed rule; open question Q26.)
- **Not confirmed (other player gone):** "The other player disconnected before confirming."
- **Draw or timeout:** the headline says so and shows how timeout damage was applied.

## Controls

| Control | Keys | Leads to |
| --- | --- | --- |
| Continue | Enter or Space | [Build](build.md) for the next round, or [Game over](game-over.md) if a player is out; both players continue, or the countdown ends |
| (anywhere) | Escape | [Escape menu](escape-menu.md) |

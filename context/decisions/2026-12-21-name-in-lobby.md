---
title: treemom asks for the display name to be changeable in the lobby (A190)
topic: decision
sources:
  - treemom, project thread, 2026-12-21 09:36 UTC (brief B0.17)
updated: 2026-12-21
status: stable
---

# The display name can be changed in the lobby

## Summary

Until now a display name was set on the main menu or in Settings and held from hosting or joining on; a player who wanted another had to leave the lobby.
treemom asked: "allow players to change display name in lobby".
Recorded as A190 and definition-of-done item UI20.

## Details

Hers: a player can change their display name while in the lobby.

Our readings, for her to confirm or change:

| Point | Reading | Why |
| --- | --- | --- |
| Where | A text field in the player's own seat of the seat list, in place of the name | The name is already shown there, so nothing new is added to the screen |
| When it is sent | Enter, or moving focus away | As the main menu's Display name field saves |
| How it travels | A new message `SetName`, joiner to host; the host answers with `Lobby` | As `SetColour` does; a new message makes the protocol version 5 |
| The settings file | Keeps the new name | So the name does not go back at the next match |
| Ready | A changed name clears nobody's ready, and a ready player can change it | It changes nothing about the match |
| An empty name | "Player" and the seat's number | As for a joiner with an empty name (R7.6) |
| The same name twice | Allowed | Two joiners could always arrive with one name |
| Chat | Earlier lines show the new name | Chat shows a sender by their seat |
| Against the AI | The field is there too | The name goes into the match file |
| Settings opened from the lobby | Its Display name field still takes effect at the next hosting or joining | The lobby's own field is the way to change it there |
| After Start | The name stays until the players are back in the lobby | The match file and every screen of a match hold the names of `Start` |

---
title: Match uploads, the lobby's sharing agreement
topic: decision
sources:
  - treemom, project thread, 2027-01-02 00:22 UTC
  - treemom, decision card in the project thread, 2027-01-02 08:49 UTC
updated: 2027-01-02
status: stable
---

# Match uploads: the lobby's sharing agreement

## Summary

Package 80 sent a match with its sender's own display name and no other person's (A273), and told no other player's game what a player had chosen (A271).
The other way had been put to treemom beside it: each game tells the lobby whether its player shares, and a copy keeps the names of everyone who agreed.
One minute after she merged package 80, treemom wrote that this is a fine way for it to work too.
Package 81 builds it as a follow-up, in a pull request of its own.
Asked on a card whether to build it, she chose "Build the lobby agreement".

## Details

### Her words

> I think the lobby sharing agreement Is a fine way for it to work, too, and probably more replay robust for players.

She was then asked, on a card, whether to build it as a follow-up or to keep package 80 as merged.
The card was not answered when the work began, and the build went ahead on her words above.
On 2027-01-02 at 08:49 UTC, with the pull request open, she chose "Build the lobby agreement" on the card.

### What changes (A274)

- Each game tells the other players' games of an online lobby and match whether its player shares their matches.
  This replaces the part of A271 that said the others are not told; the rest of A271 holds.
- A copy keeps its sender's name and the names of the other players who agreed.
  A273 holds as she gave it: the name of a player who declined, or has not agreed, is in no copy.
- So one copy replays the match with every sharing player named, which is what "more replay robust" is read as.

### What is ours, hers to change

- **How the choice travels (A275).** In `Hello`, in each seat of `Lobby`, and in a new message, `SetShare`, for a change; the protocol version rises to 8.
  A change made during a match counts: a copy goes by the choices as they stand when its file is written.
- **The prompt's small text (A276).** "A match is sent with the display names of the players who share, and without chat. You can change this in Settings, under Network."
  It said "with your display name"; a player who says yes is now also named in the copies the other sharing players send.
- **No screen shows a player's choice to the others.**

These three are the readings P81.1 to P81.3 of [open-questions/P81.md](../open-questions/P81.md).

## Decision

treemom, 2027-01-02: the lobby's sharing agreement is a fine way for match uploads to work, and it is built as a follow-up to package 80 (A274).
Definition-of-done item LG8 changes its words on names; no item is added.

## Open questions

P81.1 to P81.3, each built on its default.

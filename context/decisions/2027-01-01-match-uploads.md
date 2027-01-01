---
title: Match uploads, how a player is asked and what is sent
topic: decision
sources:
  - treemom, decision page "Match uploads: eight choices", answered 2027-01-01
  - treemom, project thread, 2027-01-01 23:48 UTC
updated: 2027-01-01
status: stable
---

# Match uploads: how a player is asked and what is sent

## Summary

Package 80 was built on eight proposed defaults (`SPECS.md` section 22).
treemom answered all eight on 2027-01-01: three differently from the proposal, one with a change of words, four as proposed.
The spec and the build were changed to her answers in the same pull request, before it merged.

## Details

### Answered differently from the proposal

**P80.1, how a player is asked.** The proposal was a question on the Game over screen after the first real match.
treemom wrote her own answer:

> I think players should receive a prompt when the game opens for the first time asking them if they consent to share their match data with developers.

So the main menu opens with a dialog while the player has not answered (A268).
Nothing is sent before a yes, as before.

**P80.2, display names.** The proposal emptied every name in the copy.
treemom chose "Keep names", whose line on the page read "Names are sent and stored, so you could follow one player's boards across matches. The question's wording would have to say so.", and wrote:

> display name is not going to be considered "personal information", so don't worry about it if it's included. it should be.

So the copy keeps display names, and the prompt and the README say that a name is sent (A269).
Whose names it keeps she settled the same day: the sender's own alone (A273, below).
This is her ruling for the copy of a match that is uploaded.
It does not change the feedback file, whose copy of a match still has no names, or the logs (HR7).

**P80.7, whether the player sees that a match was sent.** The proposal was one small line on the Game over screen.
treemom chose "Nothing": "Sending is silent; only the log says what happened." (A270).

### Answered as proposed, with a change of words

**P80.5, the words.** treemom chose "These words" and wrote:

> drop the line about "so.the ai can learn," and replace it with "for improving and balancing the game"

The texts now read (A270):

| Where | Text |
| --- | --- |
| The prompt | "Share your finished matches with the game's developers, for improving and balancing the game?" |
| Its buttons | "Share matches", "No thanks" |
| Its small text | "A match is sent with your display name and without chat. You can change this in Settings, under Network." |
| The setting's line | "Send each finished match to the game's developers, for improving and balancing the game" |

The small text said "without names or chat" on the page; it says that the player's own name is sent, because of her answers to P80.2 and P80.12.
Its new words are ours, hers to change.

### Answered as proposed (A271)

| Question | Her choice |
| --- | --- |
| P80.3, whose choice sends an online match | Each player's own choice: "A player who shares sends their copy. The others are not asked or told. Nothing changes in how games connect." |
| P80.4, which matches | Every real match: any that reached Game over with a battle that counted, against the AI or online, also after a surrender or a player leaving; never the tutorial or a replay |
| P80.6, a match that cannot be sent | Drop it: one try in the background |
| P80.8, a developer's own build | No: nothing from a debug build or a game started with the debug tools on |

### What follows from the answers, and is ours

- The prompt is a dialog of the kind the game has (A179): focus starts on "No thanks" and Escape answers it. That is P80.11.
- The page said of P80.3 that a sharer's copy holds the other players' boards "without any name".
  With names kept, it held the other players' display names too, also of a player who answered "No thanks".
  That was put to her as P80.12, and she answered it the same day (below).
- A player who had the game before this build is asked at the first start of the new one.
- `LG8` and `UI31` of the definition of done are reworded to the prompt, the names and the silent sending.

### P80.12, the names of players who declined (A273)

Told that a sharer's copy of an online match also held the display names of the other players, even of one who had said "No thanks", treemom wrote:

> strip the names of declined players is a good privacy choice, let's do that.

So a copy keeps the sender's own display name and the names of the AI seats, and the name of every other person's seat is emptied.
A player's name is then sent only by their own game, after their own yes, and the name of a player who declined is in no copy.
The copies that the sharing players of one match send carry the same match ID, so together they hold the names of exactly the players who agreed.

How it is done is ours, hers to change: the other way was for the lobby to pass each player's choice to the others, so that a sharer's copy could keep the names of the others who share.
That changes the protocol and tells each player's choice to the others, which her answer to P80.3 ruled out ("The others are not asked or told. Nothing changes in how games connect.").
The prompt's small text now reads "A match is sent with your display name and without chat. You can change this in Settings, under Network."

## Open questions

P80.9 to P80.11 in [open-questions/P80.md](../open-questions/P80.md).

## Related

- [2026-12-23-feedback-and-upload.md](2026-12-23-feedback-and-upload.md): the upload service this route was added to.

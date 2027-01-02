---
title: Design note: hosting and joining
topic: design
sources:
  - Brief B7.3, B4.3; definition of done NE1, NE2, NE5, HR7, W1; legacy.md rows L14, L17, L29, L54 and Lessons 15, 18
  - networking-transport.md; crates.io API for arboard, checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: hosting and joining

## Summary

This note is about what the player does to get into a match, whatever transport carries it. The recommendation is an invite flow: Host creates a session and puts an invite code on the clipboard; the other player chooses Join, pastes it, and both land in a lobby where they set name and colour and press Ready. That is three steps for the host and three for the joiner, with every failure shown as a plain message and a way back. Whether the code is a long pasted string or a short typed one follows from the transport decision.

## What it must do

- Host and join over the internet from the main menu, in the few steps the spec lists, without editing files or configuring a router (NE1). Replaces the old lobby's room-code screens (L17).
- Show a clear message and return to a usable screen for a wrong code, a host that has gone, a timeout and a version mismatch (NE2, NE5).
- Be fully usable by keyboard (W1).
- Keep match settings with the host in the lobby (Lesson 15); keep surrender and rematch if treemom keeps L14 (Lesson 18).

## Constraints

- The form of the invite depends on [networking-transport.md](networking-transport.md): with iroh it is a string of about 52 characters; with our own relay it can be a short code.
- No accounts, no friends list, no matchmaking service (Q11).
- The display name is the only personal detail a player types; it goes to the other players in the match and nowhere else (HR7).
  Since 2027-01-01 it also goes to the game's service in the copy of a match the player shares themselves, and in no other player's copy (A269, A273; `SPECS.md` R22.4).

## Options

### A. Invite code, copied and pasted (recommended)

- **How it works.** Main menu, Play online, then Host or Join. Host shows the invite code, already copied to the clipboard, with a Copy button and "Waiting for player". Join shows one field with a Paste button and Connect. Both then see the lobby: players, colours, the host's match settings, Ready. The match starts when everyone is ready.
- **Costs.** A clipboard library (`arboard` 3.7.0). Players need some other channel (a chat app) to pass the code, which they need anyway to arrange a game.
- **Risks.** A long code cannot be read out over voice. A pasted code may carry stray spaces; the field trims and validates before connecting.
- **Rules out.** Nothing.

### B. Short room code, typed

- **How it works.** As A, but the code is five or six characters, looked up through a service.
- **Costs.** Needs a lookup or relay service at a known address (option C of the transport note).
- **Risks.** Short codes can be guessed; the lobby must let the host see who joined and remove them.
- **Rules out.** Playing with no server.

### C. Also offer play on a local network

- **How it works.** In addition to A or B: Host shows the machine's local address, or clients find hosts on the same network automatically.
- **Costs.** A second path to build and test.
- **Risks.** Shows a local address on screen, which must stay out of logs.
- **Rules out.** Nothing; proposed for later, not the first milestone.

## Failure messages (proposed)

| Situation | Message shown | Where the player lands |
| --- | --- | --- |
| Code is not a valid invite | "That code is not valid. Check that you copied all of it." | Join screen, field kept |
| No host found, or timed out | "Could not reach the host. They may have closed the game." | Join screen, with Retry |
| Versions differ | "The host is on version X and you are on version Y. Both players need the same version." | Join screen |
| Host closed the lobby | "The host closed the lobby." | Play online screen |
| Connection lost in the lobby | "Connection lost." | Play online screen, with Rejoin if the code is still held |
| Lobby is full | "That match is full." | Join screen |

## Evidence

- Step count for the old flow, read from `src/lobby.rs` (L17): Multiplayer, type a name, Create Room or Join Room, type or read the room code, pick a colour, Ready. The new flow keeps the name and colour in the lobby with remembered values, so a returning player's path is Play online, Host (or Join and paste), Ready.
- `arboard` 3.7.0, released 2026-10-15, MIT or Apache-2.0, "Image and text handling for the OS clipboard": https://crates.io/crates/arboard, checked 2026-12-09.
- Mechabellum's lobby flow could not be read from its files ([reference-mechabellum.md](../reference-mechabellum.md)); nothing here is taken from it.
- Not measured: time to connect. The spec's step count is checked by walking the flow on two machines (NE1).

## Recommendation

Option A, with the code's length following the transport decision. It asks nothing of the player beyond pasting, it works with either transport, and every failure has a written message. The trade-off treemom is choosing between is a pasted invite with no service to run (A) against a short typed code that needs one (B).

## Decision

treemom, 2026-12-09: option A, an invite code that is copied and pasted. Identity is a typed display name saved locally; no accounts (Q11).

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q4, Q11.
- Whether the lobby shows a typed display name or a fixed label such as "Player 2" until names arrive.

## Related

- [networking-transport.md](networking-transport.md), [netcode-model.md](netcode-model.md), [ui.md](ui.md)
- Wireframes: [main-menu](wireframes/main-menu.md), [play-online](wireframes/play-online.md), [lobby](wireframes/lobby.md)

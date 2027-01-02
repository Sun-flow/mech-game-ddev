---
title: Reference note on Mechabellum
topic: reference
sources:
  - Mechabellum install folder on treemom's PC (Steam, read through approved read-only folder access, 2026-12-09). Files are cited by their path inside the install folder.
  - Public sources are added to the Details section with a link and the date checked.
updated: 2027-01-02
status: draft
---

# Reference note on Mechabellum

Mechabellum is a reference to learn from, not a game to clone, and nothing here is law (brief B2.2).
No file, asset or extracted data from the game is in this repository (B2.3): this note describes, in our own words, what can be seen from the outside.
The game's code was not decompiled, and no data file was opened beyond the client's plain-text logs and a directory listing (Q13).

## Summary

What the install folder shows is mostly about **how the game keeps players in step**, which is the part our hard rule B4.1 cares about.
Planning-phase choices travel as small, named player actions; each round has a logged seed; the fight is then run on each client from the same actions and seed; an end-of-round record and a hash-like value are logged; and the client has a dedicated window for a battle-sync error.
Replays are stored as local files that replay recorded actions.
The folder does not show how the camera or the settings menu feel: those need treemom's own description or a look at the running game.

## Details

### What kind of program it is

- A Unity game compiled to native code, with the Steam client library and a separately shipped native library whose name suggests a custom random-number implementation.
  Source: file names in `Mechabellum_Data/Plugins/x86_64/`.
- Idea for us: a random generator that the game owns, apart from the engine's, matches legacy lessons 23 and 12.

### Planning phase: actions, not state

- The client log records each planning step as a named action: buying a unit, moving units, upgrading a unit, unlocking a unit, activating a technology, an undo, and others.
  Each is sent as a small message carrying the player's index and the action's data, is relayed back to the other client, and is then "performed" on the match.
  Source: `ProjectDatas/Log/[Auto]*.txt`, lines of the form "send message ... player message", "recv message ... PushOperate", "perform match action".
- Unit positions being dragged during planning are also sent as light position updates.
  Source: same logs, "RequestSyncUnitPosition" lines.
- The end of planning is an explicit per-player event ("player N finish deploy"), followed by "match enter fight state".
- Idea for us: model every planning choice as an explicit, serializable action applied through one code path, locally and remotely.
  That gives undo, replays and logs from the same record, and it is how the old prototype's ID-drift bug (legacy lesson 4) is avoided by design.
  Our old prototype instead sent the finished build once (legacy row L30).

### The fight: seeded and simulated on each client

- Each round logs a round seed and a short list of "round random" numbers before the fight.
  Source: same logs, "round seed" and "round random" lines.
- During the fight the log shows no per-tick network traffic; the only fight-time messages seen are a vote to speed the fight up.
  Source: same logs, "PushVoteSpeedUp" lines.
- Idea for us: with no commands during battle (Q10), the inputs to a battle are complete before it starts, so clients need to exchange proof of agreement, not a stream of state.

### Confirming the outcome

- When a fight ends the log writes a per-player record line (a score, a dead score, a count of surviving units, a fight record) and a pair of hash-like fields.
  Source: same logs, lines beginning "RN :" and the "[...hash] / [...hash]" line after "match on fight over".
- The client loads a window named for battle-sync errors at start-up, so a disagreement between clients is something the game shows to the player.
  Source: same logs, "Open Window" lines.
- Idea for us: this is the shape of the default proposed for Q7: compare a digest of the result on every client, and surface a mismatch instead of hiding it.

### Replays

- 195 replay files, from about 54 KB to about 1.5 MB, averaging about 560 KB.
  Source: directory listing of `ProjectDatas/Replay/`.
- Watching one makes the log print "play record begin" and then a "play record action" line per recorded action.
  Source: `ProjectDatas/Log/[Auto]*.txt`.
- Idea for us: a replay is the recorded action list plus seeds, re-simulated.
  That is our DV4 (replay a match from a recorded input file), and it only works if the simulation is deterministic across versions of the game, or the replay records the version.

### Logging, as a counter-example for privacy

- The client keeps one plain-text log per session, named by start time, in `ProjectDatas/Log/`.
  It opens with the operating system, processor and computer model, and it contains other players' display names, account numbers and avatar addresses in the lobby and match messages.
  Replay file names contain both players' names.
- Lesson for us: this is exactly what Q12 and HR7 rule out.
  Our logs identify players by per-match player ID only and record no machine details, so a log can be shared safely.

### Camera, settings and lobby flow

Not visible from the files: the logs and file names say nothing about camera behaviour, the settings menu or the lobby screens.
Two web searches on 2026-12-09 for the game's camera controls returned nothing about it (one result was about a different game), so no public source is cited.
What treemom finds "crisp and intuitive" about the camera is asked as Q25, and the camera note ([design/camera.md](design/camera.md)) proposes behaviours without copying any.
Watching the running game on treemom's machine, if treemom offers it, would fill this section.

### Recommended formations in round 1

treemom knows the game to show players "common deployment" patterns for their units in the first round of setup.
Public sources confirm a button for it and little more (searched 2027-01-02):

- A [beginners' guide](https://gamepretty.com/mechabellum-beginners-guide/) advises trying the recommended formations button in round 1, and calls most of them decent and not all good.
- The notes of [update 0.7.17](https://wiki.mbxmas.com/updates/update-0717/) add such formations for one more mode, a compact 2v2.
- In a [forum thread](https://steamcommunity.com/app/669330/discussions/0/5756210821487261765/) of June 2023 players ask that they be updated more often, be open to players' own, and show their win rate.

No source found says where the formations come from or how the screen looks; the running game would show it.
Idea for us: shared matches (`SPECS.md` section 22) hold every plan and result, so they could show which deployments of a player's packs are common, and how often each won.

## Open questions

- Q13 (how the install folder may be read) and Q10 (commands during battle) bear on this note.
- Q25: what exactly treemom finds "crisp and intuitive" about the camera (B7.2).

## Related

- [legacy.md](legacy.md), Lessons 4, 12, 23 and rows L30, L31, L41
- [open-questions.md](open-questions.md), Q7, Q10, Q12, Q13

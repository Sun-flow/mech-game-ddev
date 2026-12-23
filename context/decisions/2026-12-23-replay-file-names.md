---
title: Replay files get names a person can read
topic: decision
sources:
  - treemom, project thread, 2026-12-23
updated: 2026-12-23
status: stable
---

# Replay files get names a person can read

## Summary

A match file is named by who played, the mode, the date and the game's version, not by a time and an ID.
`SPECS.md` 13.3, A236 and A245 hold the rule.
Replays the player sorts into folders stay in the list (10.16, A246).

## Her words

Asked for on three saved replays, and then for all to come: "name it in the format [players]_[game_mode]_[date]. I think going forward, we should update to a replay name schema that is human-readable like this."

Later the same day, once she knew that a replay plays only in the version that recorded it: "maybe we should add the version number to the file name as well" (A245).
That it stands last, after a start time, and is written `v0.7.0` are our readings.

And on whether the Replays screen should show replays she sorts into folders, as she had done with the three of the third playtest: "show them" (A246).
One level of folders, inside `matches/kept/` only, and a line with the folder's name above its rows are our readings.

## What changes

- `SPECS.md`: 13.3 (the name, what a match file is, when a match started, the new field `started`); 10.14 and 10.16 (files found by what they hold, not by name); 13.2 (`match_file_saved` holds `kept` in place of the file's name); 13.10 (the name of a match file inside a feedback file); 2.2 and 5.1 (`chrono` in `gamelog`); AC82 and AC148.
- Definition of done: UI14.
- Two things follow from the format, and are not her words.
  A name in this form cannot hold the start time and the match's ID, which the Replays screen and the feedback form read from the old one, so the file itself now holds the start time.
  And the name now holds display names, which no log may (HR7), so the event log and feedback files no longer carry it.

## Open questions

Q473 to Q476, what the format leaves open, each with the default that was built.

## Related

[The Replays screen](2026-12-13-replays-screen.md); [open questions](../open-questions/replay-names.md).

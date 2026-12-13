---
title: treemom's answers on the cleanup pass's proposals
topic: decision
sources:
  - treemom, the page "Cleanup pass: proposals", answered 2026-12-13 00:52 to 01:03 UTC (18 rows)
  - treemom, project thread, 2026-12-13 01:03 UTC: "answers are up!"
  - the cleanup pass's log entry, [2026-12-12-1600-cleanup-pass.md](../log/2026-12-12-1600-cleanup-pass.md)
updated: 2026-12-13
status: stable
---

# The cleanup pass's proposals

## Summary

The cleanup pass changed nothing a player can see and put everything else it found to treemom: eight larger cleanups and ten gaps a playtester is likely to meet. She took sixteen as proposed and changed two: attacks per second reads "1.0" on every screen, and Escape on Game over stays as it is (A132). Each answer is built in a pull request of its own group, with the spec change first where it changes what the game does.

## Her answers

| # | Question | Answer | Her note |
| --- | --- | --- | --- |
| Q287 | Replay a match file in one place? | The in-game replay and the mismatch report share one stepper; the harness keeps its own | "why does the harness need its own copy?" Answered in the thread: it does not need one to work; its copy makes `mech-harness verify` a second opinion on the game's replay rules. She may still choose one copy everywhere. |
| Q288 | Online play reads the match flow directly? | Yes, one fact at a time | |
| Q289 | Narrow public items so the compiler finds dead code? | Yes, in a pull request of its own | |
| Q290 | The "Owned by package" notes and the tests that require them? | Retire after packages 37 to 44 | |
| Q291 | Unused dependencies? | The test checks "at most" its row; the unused ones go | |
| Q292 | The slow interface tests? | Every screen walks the Tab order at every fifth scale | |
| Q293 | Per-frame and per-tick work? | Measure first; change only what shows | |
| Q294 | "1.0" or "1", and three tick marks? | "1.0" everywhere, one tick. **Differs from the proposal ("1").** | |
| Q295 | A crash leaves no cause? | Write it to the diagnostics file | |
| Q296 | Nothing appears when the window or graphics cannot start? | A message box | |
| Q297 | Connection failures leave an empty log? | Log them with a reason code | |
| Q298 | Host and Connect freeze the window? | Move the wait off the window's thread | |
| Q299 | A saved match is watched only from a command line? | Add it to the main menu | "The "Watch a saved match" menu button can be a button that says "replays" and leads to an interface that allows the user to select and launch replays from their saved replays folder (without leaving game)" |
| Q300 | No sign that a timer is about to lock the plan in? | Warn in the last 10 seconds | |
| Q301 | The Battle screen names none of its keys? | Tooltips on the speed buttons | "we could have this be a tooltip that pops up during hover, just showing the key, or a brief legend beside the speed buttons" |
| Q302 | Escape on Game over leaves at once? | Keep. **Differs from the proposal (ask first).** | |
| Q303 | Harness: old match files, and files inside mismatch reports? | Add both | |
| Q304 | Reconnect, a font for other scripts, a resolution list? | All three to the Later list | "when are we stepping through 50 or more modes in one time". Answered in the thread: only on Settings, Display, with exclusive fullscreen chosen, where the Resolution row steps through every mode the monitor reports. |

## How they are read

- Q294: the Draft/ban card's form, at least one decimal, becomes the one form for attacks per second on the Build panel, the shop's stat block and the Units guide. The one tick is the lobby and settings shape.
- Q299: the button reads "Replays"; the list shows the files of the data folder's kept matches. It is built in a thread of its own, with its screen in section 10 first.
- Q301: the hover tooltip that shows the key, as the Build toolbar's buttons do.
- Q290: nothing is built now; the item is on the Later list of `todo.md`.

## What it changes

| What | Change |
| --- | --- |
| `SPECS.md` | A132 in section 3; 5.1 (a row is a ceiling) now; the other sections in the pull request that builds each answer |
| `context/todo.md` | Later: reconnecting, a font for other scripts, a resolution list, retiring the package notes |
| Code | In five groups: this record with Q289, Q291, Q292; Q295 to Q298 and Q303; Q294, Q300, Q301; Q287 and Q288; Q293. Q299 in its own thread |

## Open questions

None.

## Related

[questions-answered.md](../questions-answered.md), rows Q287 to Q304.

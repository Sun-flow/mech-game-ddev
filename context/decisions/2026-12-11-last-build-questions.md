---
title: treemom's answers to the last open questions of the build
topic: decision
sources:
  - treemom, answers on an approval page, 2026-12-11: fifteen questions, Q81, Q83 to Q85 and Q215 to Q225, each with a choice and some with a note
updated: 2026-12-11
status: stable
---

# treemom's answers to the last open questions of the build

## Summary

treemom answered every question that was still open. Twelve she settled as proposed, most of them as built, with a note on one. Three she settled otherwise. Space on the Build, Battle and Result screens now always recentres the camera, and no longer presses the focused control there, unless the accessibility setting "Arrow keys move packs" is on. The Build screen now opens with focus on the field. The field pans the camera only through the pan actions' bindings. A replay's Result and Game over screens show the same charts as a live match. These three need code that is not written yet. The other twelve change only the spec's words, except one later idea added to the to-do list.

## Her notes, word for word

- On Q216, where she chose "Open with focus on the field": "i think "space as confirm" should only be enabled when the accessibility controls are active (controlling UI with arrow keys and space). Otherwise, space should always just center the board when in game. its fine for it to function as a confirm in menus, but in game it should default to being the home button."
- On Q222, where she chose "Only the bound keys pan": "default the arrow keys to panning, but let players change them if they want (including in accessibility mode)"
- On Q218, where she chose the proposal: "we can make an interesting strikeout animation for banned units, then axe them from the pool when they enter game. this can be a down-line improvement."

## Details

Where a sentence says "our reading", it is ours and not hers.

| Question | Her choice | Against the proposal |
| --- | --- | --- |
| Q81 | as proposed: reword R6.19; code unchanged | as proposed |
| Q83 | as proposed: reword R7.6; code unchanged | as proposed |
| Q84 | as proposed: reword section 6.8; code unchanged | as proposed |
| Q85 | as proposed: reword section 13.3; code unchanged | as proposed |
| Q215 | as proposed: the fullscreen key does nothing while "Keep these settings?" is showing | as proposed |
| Q216 | "Open with focus on the field", with her note on Space | against |
| Q217 | as proposed: "Leave replay" asks nothing | as proposed |
| Q218 | as proposed: locked and revealed ban cards are drawn as disabled controls, with her note on a later animation | as proposed |
| Q219 | as proposed: the bench scene's diagnostics line is at warn, with the adapter's fields | as proposed |
| Q220 | as proposed: the spec names the high-performance adapter and the two environment variables | as proposed |
| Q221 | as proposed: `gamelog` writes `match_file_saved` | as proposed |
| Q222 | "Only the bound keys pan", with her note | against |
| Q223 | "Charts in replays too" | against |
| Q224 | as proposed: an attempt that did not finish is played to its recorded tick, with no Result screen | as proposed |
| Q225 | as proposed: the game, like the harness, shows what it can replay, then the unreadable-file sentence | as proposed |

### Space, and where the Build screen's focus starts (Q216)

This replaces part of her answer of 2026-12-11 on Space, "Recentre unless a button has focus" ([2026-12-11-controls-and-packages-23-24-27.md](2026-12-11-controls-and-packages-23-24-27.md)).

- On the Build, Battle and Result screens, where `camera.recentre` is active (`SPECS.md` section 12.10), Space recentres the camera whatever has focus. It does not press, toggle or step the focused control there. Enter still activates the focused control on those screens.
- In menus, the lobby, dialogs and on every other screen, Space activates the focused control as before.
- With the setting "Arrow keys move packs" on (`arrows_move_packs`, section 12.11; Q148), Space activates the focused control on those three screens too, as it did until now, and recentres only while no control it activates has focus.
- The Build screen opens with focus on the field.
- Our reading:
  - "The accessibility controls" means the existing setting "Arrow keys move packs". No new setting is added, and the setting's default, its key in the settings file and the file's example stay as they are.
  - A dialog or the escape menu open over one of the three screens counts as a menu, so Space activates there.
  - The Result screen's Continue is pressed with Enter or the mouse, and with Space only while the setting is on. Section 10.7's "Continue (Enter or Space)" changes to match.
  - The rule is stated for the key Space, as a fixed key. On those three screens Space loses its fixed meaning while the setting is off. `camera.recentre` stays rebindable: whatever action Space is bound to fires there, and by default that is `camera.recentre`.

### How the Build field pans (Q222)

- The field pans the camera only through the bindings of the pan actions. By default those are W, A, S and D in the first slots and the arrow keys in the second slots. A player who rebinds or clears the arrow keys pans with the keys they chose, and the arrow keys then do in the field what they are bound to.
- Our reading: with "Arrow keys move packs" on, the arrow keys move the selected packs, as section 12.11 already says, whatever they are bound to. Panning stays on whatever keys the player bound, the pan actions' second slots included. While no selected pack can be moved, the arrow keys act through their bindings, as they do with the setting off.

### Charts in replays (Q223)

- A replay's Result screen shows the round's "Damage this round" chart, and its Game over screen the match statistics, the same as a live match. The replay works out what the charts need as it plays the battles. The code does not do this yet: it is a line under Phase 5 in `todo.md`.

### The rest

- Q81: R6.19 says that no two packs of a match hold the same counter value at the same time, and that a value is not used twice within one build phase, also after a sale or an undo. A counter value of a pack sold in an earlier build phase can be given out again. The domain check of section 12.14 says the same.
- Q83: R7.6 says that the 10 s run from the moment the host learns of the connection, and that a connection which never sends anything is never seen by the game and holds no seat.
- Q84: section 6.8 says that `session` keeps the two positions and `render` blends them.
- Q85: section 13.3 says that the 20 newest match files are checked at start and after every write.
- Q215: sections 10.9, 12.10 and 5.4 say that the fullscreen key does nothing while "Keep these settings?" is showing.
- Q217: section 10.10 says that "Leave replay" leaves at once and asks nothing.
- Q218: section 10.4 says that locked cards, and the cards while the bans are shown, are drawn as disabled controls. Her idea of a strike-out animation for banned kinds is a line under Later in `todo.md`.
- Q219: section 13.1 says that the bench scene's line in the diagnostics file is at level warn and carries the adapter's name, type and backend.
- Q220: section 13.1 says that the game asks for the high-performance adapter and honours `WGPU_POWER_PREF` and `WGPU_BACKEND`.
- Q221: section 13.2's `match_file_saved` row says that `gamelog` writes the event after it writes or keeps the file.
- Q224 and Q225: section 13.3 says what a replay does with an attempt that did not finish, and with a file it cannot replay to the end.

### What this changes

- Questions Q81, Q83 to Q85 and Q215 to Q225 move to Answered. No question is left open.
- The definition of done does not change. No item states the old rule for Space, the old rule for the field's arrow keys, or what a replay shows. W1 still holds, because Enter activates every control on every screen.
- `SPECS.md` changes in a commit of its own, with three new rows in its decision table.
- `todo.md`: a line under Phase 5 for charts in replays, and a line under Later for the strike-out animation.
- Code owed: Space and the Build screen's first focus (`ui`, `game`); the field panning only through bindings (`ui`, `game`); charts in replays (`game`, `session`). Tests that state the old rules change with that code.

## Open questions

none.

## Related

- [2026-12-11-controls-and-packages-23-24-27.md](2026-12-11-controls-and-packages-23-24-27.md), whose answer on Space this partly replaces
- [2026-12-11-package-26-build-screen.md](2026-12-11-package-26-build-screen.md), the setting "Arrow keys move packs"
- `SPECS.md` sections 5.4, 6.3, 6.8, 7.3, 10.1, 10.4, 10.5, 10.7, 10.9, 10.10, 12.10, 12.11, 12.14, 13.1, 13.2, 13.3

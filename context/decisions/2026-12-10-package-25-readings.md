---
title: treemom's answers on the choices package 25 made where the spec was silent
topic: decision
sources:
  - treemom, answers on the approval page "Package 25: choices the spec left open", 2026-12-10 (read at 12:11 UTC)
  - pull request 52 (package 25, the main menu, the Join panel, the lobby and the settings screen), its description: the readings the page was made from
updated: 2026-12-10
status: stable
---

# treemom's answers on the choices package 25 made where the spec was silent

## Summary

Building package 25 (the screens outside a match in `ui`: the main menu and the Join panel, the lobby, and the settings screen with rebinding; sections 7.3, 10.2, 10.3, 10.9, 12.10 and 12.11) in pull request 52 left ten places where the spec said nothing, or where the approved mockups and the spec differed, and the code picked an answer. They were put to treemom on one page of ten rows, Q112 to Q121 here in the page's order, each with the code's choice as the proposal. She chose the proposal on eight rows. On row 2 she chose the other option: the invite is copied only when Copy is pressed. On row 8 she wrote her own answer: percentages step by 1. Row 1's proposal was itself a change to the spec: focus starts on Ready in the lobby, as in the mockup. So three answers change the spec; the other seven rows stand as built and are written in where the spec does not yet say them.

## Details

| Question | Row of the page | Her choice | Against the proposal | Her note |
| --- | --- | --- | --- | --- |
| Q112 | 1: where focus starts in the lobby | "Ready (as in the mockup)" | as proposed | |
| Q113 | 2: the invite code is copied to the clipboard automatically | "Only when Copy is pressed" | against: the proposal was "Copy once automatically" | |
| Q114 | 3: invite code and Copy layout | "Stacked" | as proposed | |
| Q115 | 4: other lobby readings | "Approve all" | as proposed | |
| Q116 | 5: a Sandbox button on the main menu | "Keep it, debug tools only" | as proposed | |
| Q117 | 6: a very long invite code in the Join panel | "Wrap up to two lines, then scroll" | as proposed | |
| Q118 | 7: other Join panel and menu readings | "Approve all" | as proposed | |
| Q119 | 8: steps of the number settings | her own answer, in place of both options | against: the proposal was "Use 10.9's steps" | "single percentage steos are ok" |
| Q120 | 9: rebinding: fixed keys, Escape and conflicts | "Approve" | as proposed | |
| Q121 | 10: other Settings readings | "Approve all" | as proposed | |

What changes:

- **Q112.** Section 10.3: when the lobby opens, focus is on Ready, as in the lobby mockup she approved, where section 10.1's general rule would put it on the first control, Leave. The Tab order is unchanged.
- **Q113.** Section 7.3 said hosting "shows the invite and copies it to the clipboard"; the code copied it once when the host's lobby first opened. Now nothing touches the clipboard until the host presses Copy; Copy puts the invite on the clipboard and the line "Copied to clipboard" appears. Hosting still reaches the lobby in one action; sharing the code takes one more, Copy. This replaces the words "and copied" in her answer to Q39 (the streamlined flow); the rest of that answer stands. Sections 3 (A22), 7.3, 10.2 and 10.3 change.
- **Q114.** Section 10.3: the invite code is drawn above its Copy button, not beside it as in the mockup, so a long code wraps without pushing Copy out of the panel.
- **Q115.** Section 10.3: the "host" mark shows only in an online lobby; the host's own question on Leave, "Close the lobby?", is for the host of an online lobby, and against the AI Leave asks "Leave the lobby?"; Left and Right both flip Draft/ban and AI builder, and Terrain walls goes round its seven values, from Two bars back to Off; a taken team entry stays in the arrow keys' path but cannot be picked. Our reading, not hers: section 10.1's rule that the arrow keys stop at the first and last items of a group (Q110) is about moving between a group's items; a setting with a list of choices is one control whose value changes, so a choice that goes round at its ends does not break that rule.
- **Q116.** Section 10.2 names the Sandbox button among the main menu's buttons, shown only while the debug tools are on, as section 13.7 already describes it (and, like every debug screen, in English only).
- **Q117.** Section 10.2: an invite code in the Join panel wraps onto a second line where it does not fit; one that does not fit on two lines is shown on one line that scrolls sideways.
- **Q118.** Sections 7.3 and 10.2: the version message says "another version" also when the host's version text holds a character that is not printable ASCII; returning from the lobby closes the Join panel but keeps its text; a valid invite on the clipboard replaces that text when the panel opens; after "Could not reach the host" focus goes to Retry, after any other failure to the field; pasted text loses its control characters and is cut to 512 characters; Host match is disabled while hosting starts; the version reads "Version N"; the key press or click that clears the message line still does what it would otherwise do. Already in the spec, so not written again: Cancel always closes the panel and stops a connection attempt (section 10.2's controls table).
- **Q119.** Her words: "single percentage steos are ok". The rest of this item is our reading of her words, not hers: "steos" is read as "steps". The page's row was about the steps of the number settings; the settings code (package 6) lets every number take any whole value in its range, and section 10.9 had the settings screen move percentages in steps of 5. Her answer is read as: every setting given in per cent moves in steps of 1%. Those are three: the interface scale (75% to 200%), pan speed and zoom speed (25% to 300% each). The settings she was not asked about keep their steps: rotation speed in steps of 10, camera easing in steps of 10 ms, the frame-rate cap in steps of 10 with "Off" below 30. So sections 10.9 and 12.11 change: the screen steps percentages by 1, and the loader no longer rounds the interface scale to a multiple of 5, so every number keeps any whole value in its range. The rest of the row stood unopposed and is written in as built: a value between steps (one from the file) moves to the next step in the direction pressed; a choice goes round at its ends and a number stops at them; Space and Enter on a value step it forward.
- **Q120.** Sections 10.9 and 12.10: while waiting for a key, a dialog with Cancel shows; Escape pressed alone cancels the wait, and any other fixed key pressed alone shows a short note and the wait goes on; a key already in use shows "KEY is already used by ACTION." with Swap and Cancel, focus on Cancel; the debug actions are always listed, also while the debug tools are off. Code only, so not written in: the names the code wrote for the 10 actions the mockup does not show, and its descriptions of the fixed keys; they are entries of the text table and can be reworded at any time.
- **Q121.** Section 10.9: Settings opens on the page it was last left on; a setting changed from outside the screen while it is open shows its new value in a row the player has not changed; Apply keeps the window size and the log folder as they are in effect; Monitor offers "Primary monitor" and then each monitor by name, and Resolution "Current mode" and then the chosen monitor's modes; the display check counts down "Reverting in N seconds." (always "seconds") and Escape there is Revert; the network diagnostics row is named "Network diagnostics", with "Records network addresses in the diagnostics log" under its name; the relay address is a field of up to 255 characters that the screen does not check; numbers read "N%", "N° per second", "N ms" and "N fps"; in a narrow window an action's key slots stack under its name.

Not a row, so not answered here: the page also said that two things belong to the interface base and went to the build thread: a confirmation dialog opened by a mouse click did not put focus on its safe button (pull request 53 fixed the base), and chat was drawn at the lower left over the lobby where the mockup docks it at the right (settled by Q111).

No definition-of-done item changes. UI1 asks that hosting opens the lobby at once "with the invite shown", not copied; NE1 counts "the few steps the spec lists"; W1 asks for the visual order, which starting on Ready does not change; W2 asks for a visible focus indicator wherever focus is; W10 asks that the layout hold "at every supported scale", which now means every whole per cent from 75% to 200%. None names a step size, the clipboard or where focus starts.

## Open questions

Q81 and Q83 to Q85, as before. Not questions with a number, and noted for the code: the settings code of package 6 still rounds the interface scale to a multiple of 5 when it loads the file, offers it in steps of 5, and writes "in steps of 5" in the file's comment; and the accessibility check of package 12 lays out each screen at every fifth per cent only. Both follow in a code pull request.

## Related

- [open-questions.md](../open-questions.md), Q112 to Q121, and Q39
- [2026-12-09-rule-questions.md](2026-12-09-rule-questions.md), Q39: the streamlined menu flow, whose "copied" this note replaces
- [2026-12-10-lobby-chat.md](2026-12-10-lobby-chat.md), Q111: chat docked in the lobby
- [2026-12-10-package-12-readings.md](2026-12-10-package-12-readings.md), Q110: the arrow keys stop at the ends of a group

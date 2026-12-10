---
title: treemom's answers on the choices package 12 made where the spec was silent
topic: decision
sources:
  - treemom, answers on the decision page "Package 12: choices the spec left open", 2026-12-10 (read at 11:24 UTC)
  - pull request 44 (package 12, the interface base), its description: the readings the page was made from
updated: 2026-12-10
status: stable
---

# treemom's answers on the choices package 12 made where the spec was silent

## Summary

Building package 12 (the interface base in `ui`: theme, text table, scale, focus and keyboard rules, the screen router, the pieces several screens share, the chat panel and the accessibility checks) in pull request 44 left six places where the spec gave no colour or number, or said nothing, and the code picked an answer. They were put to treemom on one page of six rows, Q105 to Q110 here in the page's order, each with the code's choice as the proposal. She approved all six as proposed. On the chat row she added a note; our reading is that it confirms what Q75 already put into the spec and changes nothing. The code of pull request 44 already does all six; the spec's text follows.

## Details

| Question | Row of the page | Her choice | Against the proposal | Her note |
| --- | --- | --- | --- | --- |
| Q105 | 1: outline around controls | "Slate #6B7686 (built)" | as proposed | |
| Q106 | 2: divider lines | "Dark grey #3A424E (built)" | as proposed | |
| Q107 | 3: how a disabled control looks | "Half opacity (built)" | as proposed | |
| Q108 | 4: chat sizes and timing | "As built" | as proposed | "chat should open with enter" |
| Q109 | 5: size of controls | "24-point minimum, 32-point controls (built)" | as proposed | |
| Q110 | 6: the other readings stand | "They stand" | as proposed | |

What changes:

- **Q105.** Section 12.12 gains the control outline, `#6B7686`, the same grey as the walls: buttons, fields and check boxes have a 1-point outline in it, as in the mockups. A control's outline is a boundary of the control, so it needs 3 : 1 on the surfaces controls sit on, the background and a panel (3.9 : 1 and 3.4 : 1 by the WCAG formula); the automated check computes those two pairs. On a raised control it is 2.8 : 1, which no rule asks of it.
- **Q106.** Section 12.12 gains the divider, `#3A424E`, for the thin lines between the rows and parts of a panel. A divider is decoration, so no contrast rule applies and the automated check does not compute it.
- **Q107.** Section 10.1: a disabled control stays in place and is drawn whole at 50% opacity, the interface library's way, with no colour of its own. The contrast rules do not apply to a disabled control; its text stays readable (the page put it at about 4 to 4.6 : 1).
- **Q108.** Section 10.11: closed, at most the 5 newest messages show, each for 8 s and then fading out over 1 s; open, the panel is 480 points wide and shows 8 lines of messages before its list scrolls. Her note, in her words: "chat should open with enter". The rest of this item is our reading of her words, not hers. Section 10.11 and decision A17 already say this, from her answer to Q75: `chat.open` is rebindable, and Enter also opens chat while no control of the interface has keyboard focus (section 12.10 lists the action). So the note is read as confirming what Q75 put into the spec, and nothing changes: the default key of `chat.open` stays T.
- **Q109.** Section 10.13 and R11.8: everything that can be clicked is at least 24 points on each side (the WCAG minimum target size), and buttons and fields are 32 points high; the automated check enforces the 24 points at every interface scale from 75% to 200%.
- **Q110.** The other readings listed in pull request 44 are written into the spec, as for Q104 (decision A103). Section 10.1: a time left is shown in whole seconds, a part second counting as a whole one, so 42.2 s shows as 0:43; inside a group the arrow keys stop at its first and last items instead of wrapping round; on a screen the escape menu opens over, an Escape that the screen does not use opens the escape menu. Section 10.11: the input field is named "Message"; chat is hidden while the settings or the escape menu is open. Section 12.10: a key is shown on screen by its name in the text table ("Page Down", "Numpad 5"), or by its physical name when the table has none. Already in the spec, so not written again: the escape menu pauses a replay (section 13.3), and the list of messages is a focus stop of its own (section 10.11). Code only, so not written in: how placeholders are filled, the prefixes of the text table's keys, and that one shared piece draws the top bar of every match screen.

No definition-of-done item changes. W2 and W3 ask for the contrast of the focus indicator and of text, W8 for a check of the pairs the interface uses, and W10 for a layout that holds at every scale; none names the colour table or a size, and the two new colours and the control sizes ask for nothing they do not already cover.

## Open questions

Q81 and Q83 to Q85, as before. Not a question with a number yet: pull request 44 also treats the open chat panel like a menu, so that no action but `display.toggle_fullscreen` fires while it is open, even with focus on its list or a Mute button. Section 12.10 lets the arrow keys pan the camera in Battle and Result "unless the focused control is a group that uses them (the chat panel's list)", which reads as if they still pan with the panel open and focus elsewhere in it. That reading was not named on the page and sits uneasily with that text, so it is not written into the spec and waits for treemom's word.

## Related

- [open-questions.md](../open-questions.md), Q105 to Q110, and Q75
- [2026-12-10-build-questions-batch-2.md](2026-12-10-build-questions-batch-2.md), Q75: the chat key is rebindable and Enter also opens chat
- [2026-12-10-package-11-readings.md](2026-12-10-package-11-readings.md), the page before this one

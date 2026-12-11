---
title: treemom's choice of where chat sits in the lobby, and her word on the chat key
topic: decision
sources:
  - treemom, answer on the decision card "Choose where chat sits in the lobby", 2026-12-10
  - treemom, message in the project chat on the chat key, 2026-12-10
  - the lobby mockup, `context/design/mockups/10-03-lobby.svg`, which she approved on 2026-12-10
updated: 2026-12-10
status: stable
---

# treemom's choice of where chat sits in the lobby, and her word on the chat key

## Summary

`SPECS.md` section 10.11 put closed chat at the lower left on every screen, the lobby included, while the lobby mockup she approved docks chat on the right, always open. Asked which wins, treemom chose the mockup: in the lobby only, chat is a panel docked on the right and always open (Q111). Separately, she confirmed in the project chat that the chat key may stay a rebindable T so long as Enter opens chat by default, which is what the spec already says since Q75 and Q108; the spec needs no change for that.

## Details

### Where chat sits in the lobby (Q111)

The card "Choose where chat sits in the lobby" offered two options:

- "Docked right, always open (mockup)": in the lobby only, chat is a panel on the right with the input field and player list, as in the lobby mockup she approved; sections 10.3 and 10.11 change. This was the proposal.
- "Lower left, as on other screens": the lobby shows closed chat lines at the lower left like Build and Battle; the spec is unchanged.

She chose "Docked right, always open (mockup)", as proposed.

What the lobby mockup draws (host's view, 1,920 x 1,080 at 100% scale): a panel with an outline at the right of the screen, 520 pixels wide, from the level of the "Players" heading down to the bottom of the row of Ready, Start match and Settings, beside the seat list, the match settings and the team entries, which stay at the left. In it, top to bottom: the heading "Chat"; the two players, each as swatch and name, with a Mute button for the other player only; a divider; four messages, each as swatch, name and text; and the input field with the placeholder "Type a message", not focused (focus is on Ready). Nothing is dimmed or covered, and there are no chat lines at the lower left.

What changes, and from here on this is our reading of her choice, not her words:

- **Section 10.11.** On the screens of a match chat keeps its two states, closed and open, unchanged. The lobby has neither: it has one panel of its own, always shown, docked at the right of the lobby beside its other contents, as the lobby mockup draws it. The panel has the same content as the open panel of a match screen, with the numbers section 10.11 already gives: 480 points wide, the players with a Mute button for every other player, the last 50 messages with 8 lines showing before the list scrolls, and the input field named "Message". It does not dim or cover the rest of the lobby, whose controls stay usable beside it. `chat.open` and Enter while no control has keyboard focus move keyboard focus to its field instead of opening anything. In the field, Enter sends the text and the panel stays as it is, with focus in the field; with an empty field nothing is sent. Escape in the field gives focus back to the control that had it before, or to none, and neither closes the panel nor leaves the lobby. The panel's list, Mute buttons and field take their place in the lobby's Tab order, since nothing has opened over the lobby to keep Tab inside. The lobby has no closed state, so no chat lines fade at its lower left. Chat is still hidden while the settings are open, and there is still no chat against the AI, so a lobby against the AI has no panel.
- **Section 10.3.** The lobby's contents list the panel as online only, docked at the right and always open; the controls table gains a row for it.
- **Every other screen** is unchanged: closed lines at the lower left, and the panel that `chat.open` or Enter opens.
- **Width.** The mockup draws the panel 520 pixels wide; the spec keeps the 480 points of section 10.11 that she chose as built (Q108). The mockup of the open panel over the Battle screen also draws it at 500, so we read the mockups' widths as guidance and the spec's number as the rule.

### The chat key (no new question)

In the project chat she wrote: "no, sorry, this is okay. t can be a rebindable key, so long as enter is default function."

Our reading: this confirms what Q75 and Q108 recorded. `chat.open` keeps T as its default key and stays rebindable like every action, and Enter opens chat while no control of the interface has keyboard focus. Section 10.11, the `chat.open` row of section 12.10 and decision A17 already say this, and none of them marks it as waiting for her word, so their text does not change. Decision A104 had recorded her earlier note "chat should open with enter" as read to confirm Q75; it now says that she confirmed that reading. In the lobby the same two keys move focus to the field of the docked panel (above).

No definition-of-done item changes. NE7 asks for text chat between the players of a match, limited to 200 characters, never logged, with a per-player mute; no item says where the panel sits or how it opens.

The code does not follow yet: the router of package 12 opens and closes chat in the lobby as on every other screen, and the lobby screen of package 25 is laid out without the docked panel. Both change in their follow-up pull requests.

## Open questions

Q81 and Q83 to Q85, as before. Still not a question with a number: whether the open chat panel of a match screen blocks every action but fullscreen, as pull request 44 builds it (see [2026-12-10-package-12-readings.md](2026-12-10-package-12-readings.md)). The lobby's panel blocks nothing, by her choice here.

## Related

- [open-questions.md](../open-questions.md), Q111, and Q75 and Q108
- [2026-12-10-build-questions-batch-2.md](2026-12-10-build-questions-batch-2.md), Q75: the chat key is rebindable and Enter also opens chat
- [2026-12-10-package-12-readings.md](2026-12-10-package-12-readings.md), Q108: the sizes of chat, and her note "chat should open with enter"
- [2026-12-10-mockup-review.md](2026-12-10-mockup-review.md), where she approved the lobby mockup as drawn
- [the mockups' README](../design/mockups/README.md)

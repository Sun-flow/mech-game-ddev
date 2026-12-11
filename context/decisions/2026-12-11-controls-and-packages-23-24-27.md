---
title: treemom's answers on the default controls and on the readings of packages 23, 24 and 27
topic: decision
sources:
  - treemom, answers on the approval page "Default controls", 2026-12-11 (read at 02:57 UTC), 20 rows: the page owed to her by Q149
  - treemom, her choice "Recentre unless a button has focus" on a follow-up question about Space, 2026-12-11
  - treemom, answers on the approval page "Package 23: the online match", 2026-12-11 (read at 03:10 UTC), 8 rows
  - treemom, answers on the approval page "Package 24: the mismatch report and the test harness", 2026-12-11 (read at 03:14 UTC), 13 rows
  - treemom, answers on the approval page "Package 27: choices the spec left open", 2026-12-11 (read at 03:21 UTC), 11 rows
  - pull requests 56 (package 23), 57 (package 24) and 54 (package 27), their descriptions: the readings the three package pages were made from
updated: 2026-12-11
status: stable
---

# treemom's answers on the default controls and on the readings of packages 23, 24 and 27

## Summary

Four approval pages, 52 rows, Q153 to Q204. On the default controls (Q153 to Q172) she kept 18 defaults and changed two: Space recentres the camera, unless a button has focus, and Z sells; her notes add the arrow keys as the camera's second pan keys and let W, A, S and D move through menus. On package 23, the online match (Q173 to Q180), she chose the proposal on seven rows and on the first chose that a player who is out is not watched for being late. On package 24, the mismatch report and the harness (Q181 to Q193), she chose the proposal on twelve rows and on one chose that a match file that decodes but cannot be replayed prints what can be replayed, then fails. On package 27, the ban, battle, result and game over screens (Q194 to Q204), she kept eight rows as built and changed three: no match top bar on Draft/ban and Game over, focus on Game over starts on the first control, and no indication of verification is shown to players outside the debug tools. The spec follows in decisions A108 to A111.

## Her notes, word for word

Default controls:

- Row 1 (pan the camera, W, A, S, D; "Keep"): "secondary default for this is arrow keys"
- Row 4 (recentre the camera, Home; "Change"): "spacebar, if it isnt already in use"
- Row 7 (sell the selected packs, Delete; "Change"): "z, if it's not in use"
- Row 19 (arrow keys; "Keep"): "wasd should also be valid for moving selection in menus."

Space was already in use, as the fixed key that presses the focused control. Asked how Space should share, she chose "Recentre unless a button has focus".

Package 23:

- Row 1 (a player who is out but still connected; "Stop watching them"): "the whole point of the DC rule is that if a player dcs, they should forfeit the match. in this case, spectators have no bearing on the match, so it shouldnt matter if they time out or not. the host should accept connections from spectators, but shouldn't care whether they persist or not."
- Row 3 (a different result beats a missing player; "Not verified wins: replay"): "if a player DCs and that is why the rounds are not verified, it should be a forfeit for the player. Otherwise, it should be replayable, and the DCd player will just forfeir during the replay. right?"

Package 24:

- Row 1 (where the report looks when no digest differs; "Keep as built"): "what is the situation here? A dc? that should result in a valid game up until terminated connection, and should result in the dc'd player surrendering, as we've discussed elsewhere"

Package 27:

- Row 10 (the Round result while checking; "Change"): "no indication of verification needs to be shown to players in the native client, verification is only important to track in client during debug."

## Details

Where a sentence says "our reading", it is ours and not hers.

### The default controls, rows 1 to 20

| Question | Row | Her choice | Against the proposal |
| --- | --- | --- | --- |
| Q153 | 1: pan the camera, W, A, S, D | "Keep", with a note: the arrow keys as second keys | as proposed, with an addition |
| Q154 | 2: rotate the camera, Q and E | "Keep" | as proposed |
| Q155 | 3: zoom, = and - (and the wheel) | "Keep" | as proposed |
| Q156 | 4: recentre the camera, Home | "Change": Space, unless a button has focus | against |
| Q157 | 5: reset the camera's rotation, End | "Keep" | as proposed |
| Q158 | 6: rotate the selected packs, R | "Keep" | as proposed |
| Q159 | 7: sell the selected packs, Delete | "Change": Z | against |
| Q160 | 8: Undo, Ctrl+Z | "Keep" | as proposed |
| Q161 | 9: grid on or off, G | "Keep" | as proposed |
| Q162 | 10: next and previous pack, . and , (Shift adds) | "Keep" | as proposed |
| Q163 | 11: Lock in, Ctrl+Enter | "Keep" | as proposed |
| Q164 | 12: battle speed, ] and [ | "Keep" | as proposed |
| Q165 | 13: inspect the next and previous unit, . and , | "Keep" | as proposed |
| Q166 | 14: open chat, T (and Enter when nothing has focus) | "Keep" | as proposed |
| Q167 | 15: Rematch on Game over, R | "Keep" | as proposed |
| Q168 | 16: fullscreen, F11 | "Keep" | as proposed |
| Q169 | 17: debug overlay and panel, F3 and F4 | "Keep" | as proposed |
| Q170 | 18: the fixed menu keys, Tab, Shift+Tab, Enter, Space, Escape | "Keep" | as proposed |
| Q171 | 19: the arrow keys | "Keep", with a note: W, A, S and D in menus too | as proposed, with an addition |
| Q172 | 20: the mouse (the right button has no use) | "Keep" | as proposed |

This page answers Q149: it is the page of every action and its default key that she asked for.

What changes, in section 12.10 of the spec (and the hint line of section 10.5):

- **Q153. The arrow keys pan the camera as second keys.** The four pan actions keep W, S, A and D in their first slot and get the arrow keys Up, Down, Left and Right in their second, so a player can rebind or clear them like any key. Until now the arrow keys were fixed keys that panned the camera in Build, Battle and Result; now that panning is their default binding. Inside a menu or a group the arrow keys still move between items, as row 19 keeps: the interface sees a key before the actions do (section 5.4), so a focused list or row of cards uses them and they pan only when the focused control does not. The accessibility setting "Arrow keys move packs" (Q148) is unchanged: with it on, the arrow keys in the field of the Build screen move the selected packs, whatever they are bound to, and pan the camera while no selected pack can be moved. Our reading: the rebinding rule that refused the arrow keys alone in a slot now accepts them, and Space with them (Q156), because the defaults use them; Tab, Enter and Escape alone stay refused.
- **Q156. Space recentres the camera, unless a button has focus.** `camera.recentre` gets Space in its first slot and nothing in its second, in place of Home. With a button focused, Space presses the button, as the fixed keys of row 18 say; otherwise it recentres. That a control which Space toggles or steps (a check box, a setting, a ban card) counts like a button is our reading, and follows from the interface seeing the key first. On the Result screen, which opens with focus on Continue, Space therefore presses Continue.
- **Q159. Z sells.** `build.sell` gets Z in its first slot and nothing in its second, in place of Delete. Z alone is used by no other action (Undo is Ctrl+Z, which is another binding: section 12.10 matches the Ctrl state exactly). The hint line of the Build screen reads "Z: sell". Her answers on rows 4 and 7 replace the key; keeping Home or Delete in the second slot was not asked, so they are not kept.
- **Q171. W, A, S and D in menus.** Wherever the arrow keys move between items or change a value in a menu or a group, W, A, S and D do the same as Up, Left, Down and Right. How that sits with text fields and the camera is our reading: they never act this way while a text field has focus (they type); on the Build, Battle and Result screens, where they pan the camera by default, they keep panning, except inside a menu or dialog opened over those screens (the escape menu, settings), which blocks the camera anyway. So on the main menu, the Join panel, the lobby, Draft/ban, Game over, settings, the escape menu and every dialog, W, A, S and D move between items. They stay ordinary keys: a player can still bind them to actions, and the rebinding wait takes them like any key.
- The other 16 rows keep the defaults as section 12.10 has them.

### Package 23, the online match, rows 1 to 8

| Question | Row | Her choice | Against the proposal |
| --- | --- | --- | --- |
| Q173 | 1: is a player who is out, but still connected, watched for being late (R7.14)? | "Stop watching them", with a note (above) | against: the proposal was to keep watching them |
| Q174 | 2: a player who is out gets a phase message they cannot follow (R7.7) | "An out player follows the host's phases" | as proposed |
| Q175 | 3: with three or more players, a differing result and a missing player in one round | "Not verified wins: replay", with a question (above) | as proposed |
| Q176 | 4: the host relays match messages only during a match (R7.20) | "Relay only during a match" | as proposed |
| Q177 | 5: when a mute ends on the other players' computers | "As built" | as proposed |
| Q178 | 6: which lost connections the log calls "silent" | "As built" | as proposed |
| Q179 | 7: the order of the connection banners, and the 2 s before "Waiting for" | "As built, and add the 2 seconds to 12.4" | as proposed |
| Q180 | 8: the other readings of pull request 56 | "They stand" | as proposed |

What changes:

- **Q173. A player who is out is not watched for lateness.** With three or more players a player can be out (after a plan that breaks the rules, at 0 LP, or after a surrender) and still connected, watching. Her choice: once out, a player is never late and has no allowance running down; in the words of the option she chose, "only the 30-second silence limit can disconnect them". Her note: the host accepts their connection but does not care whether it lasts. R7.14 and section 7.6 change: the 30 s silence limit, so far only outside a match, also applies in a match to a player who is out, and closing such a connection changes nothing about the match. Our reading: the log calls that close "silent", as for the 30 s limit outside a match (Q178).
- **Q174. A player who is out follows the host's later phases.** R7.7 gets a line: a client whose local player is out while the match goes on accepts every `Phase` from the host for a later round, attempt or phase than its own, and keeps watching to the end of the match. Until now such a `Phase` was a protocol error, which disconnected the spectator.
- **Q175. A differing result outweighs a missing player.** With three or more players, when a round has both a player whose digest differed and another player who is gone before their `last` digest, the round is not verified and is replayed (R7.12); every client decides the same way. Her question, "right?": yes, in effect. A disconnect by itself never makes a round not verified; it makes it not confirmed, the round counts as nothing, and the player who went forfeits (R7.13). Only when another player's digest also differed is the round replayed, and the player who went forfeits all the same, when the Result screen ends (section 7.6), so before the replay starts rather than during it. The spec did not say this for a round that is replayed; R7.12 now does. That timing is our reading, to be checked against pull request 56.
- **Q176.** R7.20: a match message (`Phase`, `Commit`, `Reveal`, `Digest`, `Continue`, `Surrender`, `Speed`) that reaches the host while it is in the lobby is neither used nor relayed.
- **Q177.** Section 10.11: on the host a mute ends when that player leaves. Other clients know a seat only by its name, so on them a mute ends when the seat empties, when another name sits in it, or when the player is gone from the match; a rematch keeps it.
- **Q178.** Section 13.2: `connection_lost` with "silent" is written only for the 30 s silence limit; a connection the transport gave up on, a refused join and a connection that never sent `Hello` are written as "closed".
- **Q179.** Section 10.1: one banner shows at a time, in this order of precedence: "Connection lost", "Waiting for NAME", "NAME disconnected" (the latest player gone), "Waiting for the other player". The 2 s of lateness before "Waiting for NAME" shows gets a row in the table of section 12.4.
- **Q180. The other readings stand.** The page named ten; pull request 56 lists twelve readings beyond those the rows above cover, and the page's four examples come from them, so our reading is that the row covers all twelve. They are written into the rules they belong to: a Join with a text that is not a valid invite is accepted and fails on screen as a join failure (section 7.3); the sender's own chat is held to the rate limit locally, the host's included (R7.15); before `Welcome` a joiner expects only `Welcome` or `Refuse`, ignores `Ping` and `Pong`, and treats anything else as a protocol error, shown as an unreachable host (R7.19); a relayed message that carries the receiver's own `from` is ignored, except `Surrender` (R7.19); a `Commit` or `Reveal` whose phase does not fit its round is ignored, not an offence, and "match over" is judged before a digest's tick (R7.19); a digest for the current round is kept from Build on, and a second `last` digest at another tick counts as differing, not as an offence (R7.19); commits, reveals and digests from players who are out are ignored and never waited for (section 7.12); a mismatch report and a `mismatch` event are written whenever a digest differed, also when the round is not confirmed (R7.13); `Gone` is not sent to a player who left or whose connection closed, is sent to an offender or an overdue player before closing, makes a client it names write `connection_lost`, and when it names the host shows "NAME disconnected", not "Connection lost" (section 7.6); when the host leaves, connections not yet seated and later arrivals get `Refuse` 4 (R7.6); the sync line also shows on the Result screen and is empty until a first digest matched (section 7.5; since Q203 only with the debug tools on); and only one `Rematch` per sender is kept (R7.16).

### Package 24, the mismatch report and the harness, rows 1 to 13

| Question | Row | Her choice | Against the proposal |
| --- | --- | --- | --- |
| Q181 | 1: where the report's window points when no digest differs | "Keep as built", with a question (above) | as proposed |
| Q182 | 2: a report whose battle cannot be rebuilt | "Keep as built" | as proposed |
| Q183 | 3: where a missing or extra digest counts | "Keep as built" | as proposed |
| Q184 | 4: what "reproduced" means | "Keep as built" | as proposed |
| Q185 | 5: fault injection in earlier rounds during the re-run | "Keep as built" | as proposed |
| Q186 | 6: a match file that decodes but cannot be replayed | "Print what can be replayed, then fail" | against: the proposal treated it as an unreadable file |
| Q187 | 7: a forfeit in the ban phase in the harness's output | "Keep as built" | as proposed |
| Q188 | 8: checking the AI's bans and plans | "Keep as built" | as proposed |
| Q189 | 9: a round with an invalid plan but battles recorded | "Keep as built" | as proposed |
| Q190 | 10: how `verify` reports differences | "Keep as built" | as proposed |
| Q191 | 11: the details of `play` | "Keep as built" | as proposed |
| Q192 | 12: other output formats | "Keep as built" | as proposed |
| Q193 | 13: a draw on life points is recorded as "both out", never "lp" | "Leave it" | as proposed |

What changes:

- **Q181.** Section 13.4: when no received digest differed, `first_bad_tick` is the local final tick, so the window shows the end of the battle. Her question, whether this is a disconnect: yes. A round becomes not confirmed when a player is gone before their `last` digest (R7.13); the game is valid up to the lost connection, and the player who went forfeits, which ends the match for them as a surrender would. That already holds and is not changed. The row is only about the mismatch report in that case: a not-confirmed round in which no digest that did arrive differed has no first differing tick, so the report needs a place to look.
- **Q182.** Section 13.4: when the match file cannot rebuild the battle, the report is still written, with an empty window and `self_consistent` false; the window also ends early when the second run's battle ends before `first_bad_tick`.
- **Q183.** Section 7.5 already says it: a digest with no counterpart counts as differing at the lower of its own tick and the client's final tick. Nothing new is written.
- **Q184.** Section 13.4: `self_consistent` is true only when the second run gives every digest this client sent again, the same tick, `last` flag and value.
- **Q185.** Section 13.7: the fault injection applies in the re-run to the earlier rounds' battles too, as they ran on this client.
- **Q186. A file that cannot be replayed to the end.** A match file that decodes but cannot be replayed (its rounds out of order, for example) is no longer treated as unreadable: `run` and `verify` print the lines of what they could replay, then the sentence "That match file could not be read.", and exit with status 1. Section 13.3 changes. Our reading: the game's own `--replay` of such a file is not changed, as the row was about the harness.
- **Q187.** Section 13.5: a plan that breaks the rules in the ban phase is printed as round 0, `forfeit 0 SLOT invalid_plan`.
- **Q188.** Section 13.5: `verify` checks that an AI seat banned nothing (the AI never bans) and that each AI plan is what the AI builder makes again from the state at the start of that build phase.
- **Q189.** Section 13.5: a round with an invalid plan but battles recorded is a difference for `verify`; `run` ignores those battles.
- **Q190.** Section 13.5: `verify` prints exactly what `run` prints; each difference goes to the error stream as a `difference: ...` line, and the status is 1.
- **Q191.** Section 13.5: `play` takes its options in any order, each once, `--builder` exactly twice (the first is slot 0); `--rounds 0` is an argument not understood; it stops when the match is decided or the asked rounds are played, gives up with status 1 after 10,000 updates without progress, writes no event log and prints nothing when it works.
- **Q192.** Section 13.5: a `result` line lists every player's LP in slot order, players who are out included; `end` prints `-` for no winner. Section 13.4: `compare` does not check that both reports are of the same match, and prints `no difference` when they agree.
- **Q193.** Nothing changes: a draw where both players reach 0 LP keeps the reason `both_out` (R8.30), and `verify`'s life-point check covers wins only. Section 13.5 says so.

### Package 27, the ban, battle, result and game over screens, rows 1 to 11

| Question | Row | Her choice | Against the proposal |
| --- | --- | --- | --- |
| Q194 | 1: the match top bar on Draft/ban and Game over | "Drop it there" | against: the proposal kept the bar, as section 10.1 says |
| Q195 | 2: unit names on the ban cards | "Singular kind name" | as proposed |
| Q196 | 3: no speed buttons on the Round result | "Leave them out" | as proposed |
| Q197 | 4: the player chooser of the damage chart on Game over | "Row of buttons" | as proposed |
| Q198 | 5: where focus starts on Game over | "First control" | against: the proposal was Rematch, as in the mockup |
| Q199 | 6: taking back a rematch request | "Keep as built" | as proposed |
| Q200 | 7: how rounds that did not count are shown | "Keep as built" | as proposed |
| Q201 | 8: best packs and the rounding of the statistics | "Keep as built" | as proposed |
| Q202 | 9: battle numbers and inspecting units | "Keep as built" | as proposed |
| Q203 | 10: the Round result while the round is being checked | "Change", with a note (above) | against |
| Q204 | 11: details of the escape menu | "Keep as built" | as proposed |

What changes:

- **Q194. No top bar on Draft/ban and Game over.** As the mockups draw them, these two screens have no match top bar; section 10.1 gets the exception. Our reading: the banner line of section 10.1 keeps its place at the top centre of these screens, without the bar, and on Game over the line "NAME wants a rematch" sits there, as the mockup draws it.
- **Q195.** Section 10.4: a ban card carries the kind's name, as "Bruiser", not the pack's.
- **Q196.** Section 10.7: the Round result has no status row and no speed control.
- **Q197.** Section 10.8: the damage chart's player chooser is a row of buttons, one stop, moved through with the arrow keys, starting on the local player.
- **Q198.** Section 10.8: focus starts on the first control, as section 10.1 says, not on Rematch.
- **Q199.** Section 10.8: after asking, Rematch reads "Cancel rematch" and takes the request back (R7.16); "NAME wants a rematch" shows only for players still in the match.
- **Q200.** Section 10.8: when some round did not count, a line with a warning icon under the headline reads "Did not count: rounds 2 (not verified), 4 (not confirmed)"; in the rounds table such a round shows a warning sign and those words; a timeout reads "Time ran out: draw" and a round that did not finish "Not finished"; when no round reached a battle the screen says "No round reached a battle." and shows no charts.
- **Q201.** Section 10.8: a tie for a best pack goes to the lower pack number, and a value of 0 is never best ("None"); tech share is rounded to the nearest whole per cent; the army chart's scale steps are 1, 2 or 5 times a power of ten.
- **Q202.** Section 10.6: HP is shown rounded up, so a living unit never shows 0; summed statistics are rounded down; damage numbers are rounded up and float for 0.6 s, and a hit that removed no HP shows none; inspecting by key starts on the nearest unit, then goes by ID and wraps round; the card closes when its unit dies; the clock is labelled "Battle clock".
- **Q203. No verification state on screen outside the debug tools.** Her note: "no indication of verification needs to be shown to players in the native client, verification is only important to track in client during debug." What exactly that removes is our reading: while the debug tools are off (the default of a release build), a player sees no sync line (on the Battle screen or the Result screen), no "Checking with the other player...", no "pending" marks, no word that a round was or was not verified and no line about the mismatch report; the Result screen shows the round's numbers at once. A round that does not count still says so in plain words: the headline "Round not counted", "no change" on each player's line, and one sentence, "This round does not count and will be replayed." (on the replay: "This round does not count either. The match cannot be completed."), or, for a round not confirmed, "The other player disconnected. This round does not count."; the escape menu's note on the Result screen reads "Not available on the Result screen". The status is always written to the log. While the debug tools are on, every verification text shows as before, in the overlay and on the screens. The rules do not change: Continue stays disabled and the 4 s count waits until the status is final (R7.22), without a word. The wording of Game over, approved as built in Q200, is kept, "(not verified)" and the headline "Match ended: results could not be verified" included, because she approved it on the same page. Sections 4.3, 7.5, R7.12, R7.13, R7.21, R7.22, 10.1, 10.6, 10.7, 10.10, 11 (R11.4), 13.7 and 14 (AC3, AC28) change. The rest of the row stands as built, as her note is only about verification: the damage chart shows while the round is checked; Continue is disabled once pressed; the countdown reads "Next round in M:SS", or "Waiting for the host...".
- **Q204.** Section 10.10: on the Result screen and while the bans are shown, the status line reads "Waiting for the other player"; "Paused" shows against the AI and in a replay; Surrender and Leave match each ask to confirm, with focus on Cancel; where surrender is not allowed the button is disabled with a note saying why; a surrender confirmed just after it stopped being allowed is not sent.

Definition-of-done item changed, before the spec:

- **UI6**, from "They say so when a round or the match could not be verified, and show nothing when it was; the agreement itself is in the log and the debug overlay (HR3)." to "They say in plain words when a round did not count or the match could not be completed; outside the debug tools they show nothing about verification itself, which is in the log and, with the debug tools on, on screen (HR3)." (Q203)

No definition-of-done ID is added or removed. HR3 still holds: the log records the agreement, the debug overlay shows it, and an injected mismatch is reported on every client as a round that does not count, with a mismatch report written.

## Open questions

Q81 and Q83 to Q85, as before. Readings marked above that she may wish to see: Space and the arrow keys accepted alone when rebinding; which controls count as "a button" for Space; where W, A, S and D move through menus and where they pan; the "silent" log reason for a spectator closed after 30 s; the forfeit of a gone player before a replay; the game's own replay of a file that cannot be replayed; the banner's place on screens without a top bar; exactly which texts the debug tools now gate, and the plain sentences that replace them.

Noted for the code (it follows in code pull requests): crate `settings` (package 6) holds the default bindings: the arrow keys as second pan keys, Space for `camera.recentre`, Z for `build.sell`, and Space and the arrow keys accepted alone; the example file of section 12.11 is not changed, since it lists only bindings that differ from the defaults. Crate `ui` (packages 25 to 27) gets W, A, S and D in menus, the screens without top bar, Game over's first focus, the hint line's "Z: sell" and the verification texts behind the debug tools. Crate `session`, package 23 (pull request 56): R7.14 for players who are out, R7.7 for their phases. Package 24 (pull request 57): the harness's partial output for a file that cannot be replayed.

## Related

- [open-questions.md](../open-questions.md), Q153 to Q204
- [2026-12-11-package-26-build-screen.md](2026-12-11-package-26-build-screen.md): Q148 (the arrow keys and the accessibility setting), Q149 (the page of default keys)
- [2026-12-10-mockup-review.md](2026-12-10-mockup-review.md): the screens' look, and the verified mark left off the Result and Game over screens
- [2026-12-10-package-25-readings.md](2026-12-10-package-25-readings.md), Q120: what the fixed keys do while waiting for a key

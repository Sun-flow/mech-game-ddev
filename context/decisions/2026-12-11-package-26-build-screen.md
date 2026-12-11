---
title: treemom's answers on the Build screen of package 26, over two approval pages
topic: decision
sources:
  - treemom, answers on the approval page "Package 26: choices the spec left open (Build screen)", 2026-12-10 (read at 23:48 UTC), 23 rows
  - treemom, answers on the approval page "Package 26, round 2: Build screen comparisons", 2026-12-11 (read at 02:48 UTC), 8 rows that follow up her notes on the first page
  - pull request 51 (package 26, the Build screen), its description: the readings the first page was made from
updated: 2026-12-11
status: stable
---

# treemom's answers on the Build screen of package 26, over two approval pages

## Summary

Building package 26 (the Build screen in `ui`; sections 8.9, 10.5, 12.2 and 12.3) in pull request 51 left 21 places where the spec was silent or where the mockup and the spec differ, and two interface gaps: the 23 rows of a first page, Q122 to Q144 here. treemom chose the proposal on 14 rows (on five of them with a note), the other option on two, and on the remaining seven wrote a note in place of a choice; several notes change the design. A second page of 8 rows, Q145 to Q152, put her notes back to her as comparisons, with pictures where the question was about looks; she chose the proposal on six and wrote her own answer on the other two. Together they change the Build screen and the planning rules: the pack panel floats over the field; there is no placement ghost and no Shift-placing, and a pack bought from the shop drops into the deploy zone at the free spot nearest its centre, selected; the arrow keys pan the camera, and an accessibility setting, off by default, gives them to the selected packs; a pack from an earlier round only cannot be moved (nor sold), and its techs stay within reach; selling the last pack of a kind keeps its techs; Undo retraces every edit of the build phase and is never refused; an unaffordable shop item is only faded. She also set a working rule: where a mockup and the spec differ in looks, she decides from a comparison, and neither wins by default.

## Her notes, word for word

First page:

- Row 1 (toolbar width): "aesthetic decisions like these should be determined intentionally. the mockup is a arbitrary attempt at UI for the game, and so is the SPEC, so generally if they are in conflict we should be in discussion about what elements of them are preferable. show me this vs that comparisons for UI decisions, where cheap and possible."
- Row 5 (where a refused edit is explained): "Can you tell me a time where an edit would be invalid? is this in the case of cheating, or something? It seems to me that our game should not be generating refused edits like this, and we keep fielding questions about hypotheticals that insinuate to me they are not based on data, but on "imagining failure cases" without truly considering the basis."
- Row 6 (shop wording): "show me the proposed text or menu"
- Row 8 (disabled shop items and the arrow keys): "only show the reason if the player attempts to buy an invalid unit. otherwise, just fade the units that cannot be afforded."
- Row 9 (what still works after Lock in): "The only thing a "locked" unit cannot experience is being moved. All other things, like checking stats or accessing and purchasing techs, should be valid. "locking" refers only to locking the units starting position (and preventing movement by the player), and nothing else about it (if you see a conflict here that should also be locked, let me know)"
- Row 10 (when the arrow keys pan the camera): "Why do you think the arrow keys would move the selected pack? Is that a feature we've discussed?"
- Row 11 (arrow direction): "i am not sure arrow keys should be moving packs. Maybe this is an enable-able accessibility feature? maybe I should set starting/default controls somewhere explicitly, so they aren't conflated"
- Row 13 (panel during a drag): "the panel should be an overlay on the map, not a whole UI element that needs to resize the viewport. this way, it can pop up at any time without having to trigger any restructuring of the battlefield viewport. Unless you think it's more efficient to do this way?"
- Row 15 (selection after Shift-placing): "rather than selecting units from the shop and then "placing" them, we have a deployment zone that units drop into when they are clicked from the shop. That is in the original build, was it removed? there should be no case for "shift-placing" in the game right now, though I agree it is a good feature if we ever introduced placeable entities rather than movable entities."
- Row 18 (techs bought this round in your own panel): "the note on this doesnt seem to match what it's discussing. is this about undo, or is it about displaying total army value?"
- Row 19 (army value in the top bar): "it would be ridiculous not to include, who reviewed this"
- Row 22 (explaining a refused Undo), two paragraphs: "I still don't see where we would get a situation where a unit could be undone in a way that would reduce the board to 0 units of a type while still having tech." and "the intended interface should be: buy unit -> click on it on board -> tech tree window pops up -> techs can be bought. In this situation, it should never be possible to have 0 units and 1 tech, unless the files are edited externally, which should cause other issues anyways. undoing a tech should always be possible. undoing anythign should be possible, as long as it's a correct trace of actions. trace the actions, and it will always be undoable. undo should only work for actions in the current build phase, though, never past build phases."

Second page:

- Row 6 (selling packs from earlier rounds): "future implementation of spells/abilities might allow something like one sell per turn, of any unit, or something like that. currently, selling a unit placed this round is similar to un-purchasing it, just without having to do all the undoing."
- Row 7 (selling the only pack of a kind after buying its tech): "if the player sells units they bought tech for, the tech can remain but the unit can be sold. this is useful in the case that players invest in an early game unit, but sell out of it later. right now the only valid sells are this-round-bought units, but later on we might add ability to sell, and in that case i would like it to be possible to sell out of teched units."
- Row 8 (wording on the shop and the panel): "the note is unnecessary, because the cost for each unit is on its tile. the tile price is sufficient."

## Details

The first page, rows 1 to 23:

| Question | Row of the first page | Her choice | Against the proposal | Settled by |
| --- | --- | --- | --- | --- |
| Q122 | 1: toolbar width | her own answer (note above) | against: the proposal was "As built", because "the spec wins" | Q145 |
| Q123 | 2: panel heading | "As built": the kind name | as proposed | |
| Q124 | 3: shop contents | "As built": every kind not banned | as proposed | |
| Q125 | 4: a key with no binding in the hint line | "Change": shown with "unbound" | against: the proposal was to leave it out | |
| Q126 | 5: where a refused edit is explained | none; a note (above) | not chosen | Q129, Q143, Q151 in part |
| Q127 | 6: shop wording | none; "show me the proposed text or menu" | not chosen | Q152 |
| Q128 | 7: showing that the grid is on | "As built": pressed, with a tick | as proposed | |
| Q129 | 8: disabled shop items and the arrow keys | "As built", with a note (above) | as proposed, changed by her note | |
| Q130 | 9: what still works after Lock in | "As built", with a note (above) | as proposed | Q150 for selling |
| Q131 | 10: when the arrow keys pan the camera | her own answer, a question | against | Q148 |
| Q132 | 11: arrow direction | none; a note (above) | not chosen | Q148 |
| Q133 | 12: several edits in one frame | "Change": every edit asked for is queued | against: the proposal was one per frame | |
| Q134 | 13: panel during a drag | her own answer: an overlay | against | Q146 |
| Q135 | 14: pack labels during a drag | "As built": the label follows the pack | as proposed | |
| Q136 | 15: selection after Shift-placing | her own answer: packs drop into the zone | against | Q147 |
| Q137 | 16: ghost when you can no longer buy | "As built" | as proposed, made moot by Q136 | Q147 |
| Q138 | 17: optional stats in the panel | "As built": each only when not zero | as proposed | |
| Q139 | 18: techs bought this round in your own panel | "As built", with a question | as proposed | |
| Q140 | 19: army value in the top bar | "As built", with a note (above) | as proposed | |
| Q141 | 20: clock when there is no time limit | "As built": hidden | as proposed | |
| Q142 | 21: the field's name | "As built": accessibility label only | as proposed | |
| Q143 | 22: explaining a refused Undo | "Small interface change", with a note (above) that makes it unneeded | as proposed in name; her note decides | |
| Q144 | 23: "Waiting for the other player" against the AI | "Leave it" | as proposed | |

The second page, rows 1 to 8:

| Question | Row of the second page | Her choice | Against the proposal | Settles |
| --- | --- | --- | --- | --- |
| Q145 | 1: toolbar width, with pictures | "Full width" | as proposed | Q122 |
| Q146 | 2: pack panel docked or floating over the field, with pictures | "Overlay" | as proposed | Q134 |
| Q147 | 3: where a bought pack lands, with pictures | "Nearest the zone's centre" | as proposed | Q136, Q137 |
| Q148 | 4: arrow keys | "Pan only; option to move" | as proposed | Q131, Q132 |
| Q149 | 5: setting the default controls yourself | "Make me a page" | as proposed | her note on Q132 |
| Q150 | 6: selling packs from earlier rounds | "Cannot be sold", with a note (above) | as proposed | |
| Q151 | 7: selling the only pack of a kind after buying its tech | her own answer (note above) | against: the proposal was "Sell both" | Q126 in part |
| Q152 | 8: wording on the shop and the panel | her own answer (note above) | against: the proposal was "Approve" | Q127 |

What changes, and what is written in. Where a sentence says "our reading", it is ours and not hers.

- **Q122, Q145. Looks are decided by comparison.** Her rule from row 1: where the mockup and the spec differ in looks, neither wins by default; the difference is put to her, with pictures of both where that is cheap. For this case she chose the full-width toolbar (as built): it runs under the shop and the panel, the panel ends above it, and Lock in sits at its right end. Definition-of-done item VZ4 and section 15.4's mockup rule change to say that such a difference goes to her.
- **Q123, Q124.** Already in the spec, so nothing is written: the panel heading is the kind's name, and the shop offers every kind that is not banned.
- **Q125.** In the hint line (and the tooltips of the toolbar), an action with no key keeps its place and shows "unbound" where its key would be. That it reads as "unbound: rotate" is our reading of the row.
- **Q126, Q129. Refused edits and the reason line.** Her note asks when an edit can be refused at all and says she does not want questions about imagined failure cases. The answer to her question: in normal play only three things a player does can fail, and the spec now names only these: buying a shop item without the gold, without a free pack this round (3 already bought) or without room in the deploy zone; buying a tech without the gold; and moving or rotating packs onto a spot that is not valid (overlapping another pack or a wall, or outside the zone), which is shown by the warning colour and a cross, without a sentence (A93). The refusals no player action reaches are removed: the refused sale (Q151), the refused Undo (Q143), and "You need a pack of this kind" (a tech card is only ever shown in the panel of one of the player's own packs, so a pack of that kind always exists when its tech is bought). From row 8: a shop item that cannot be bought is only faded, as a disabled control is; the arrow keys still reach it (as built), and its reason ("Not enough gold", "3 packs already bought this round", "No room in the deploy zone") appears only when the player clicks it or presses Enter on it. Our readings: the same holds for a tech card the player cannot afford, so the panel follows the shop; the reason appears where pull request 51 shows it, in place of the hint line for 5 seconds or until the next edit, because row 5 was not chosen and the screen needs one place for it; the words "No room in the deploy zone" are ours.
- **Q127, Q152. Wording.** She was shown the texts in a picture and wrote that the tier headings' "N gold each" is unnecessary, as each item shows its own price. The tier headings therefore carry no price. Our reading: the rest of the wording on that row stands, as her note objects only to that line: with several packs selected the panel reads "3 packs selected", "Total cost 700 gold", then one line per pack with its round and cost; the hint line reads as section 10.5 gives it.
- **Q128.** Section 10.5: while the grid is shown, Grid looks pressed in and carries a tick. That the tick is painted, because the default fonts have no tick, is code only.
- **Q130, Q150. Locked packs and Lock in.** Row 9 asked what still works after Lock in; she chose the proposal (selecting packs, the drag box and reading the panel still work; only changes are off), and her note is about "locked" units. The second page read the note as being about packs from earlier rounds, which are locked, and she did not object; so do we. A pack from an earlier round can be selected and inspected, its panel has the tech cards of its kind, and techs can be bought from it; it cannot be moved. Row 6 of the second page adds that it cannot be sold either: "Cannot be sold", as built; in her note, selling a pack bought this round "is similar to un-purchasing it". Conflicts she asked us to name: (1) rotating a pack changes where its units stand, so our reading is that a locked pack cannot be rotated, as moving it; (2) selling was put to her and she chose that it stays locked (Q150); (3) after Lock in the whole plan is committed (section 7.4), so no tech can be bought then, from any panel; that is about Lock in, not about locked packs. Sections 8.9 (R8.21, R8.27), 4.1, 10.1, 10.5 and 12.10 change: after Lock in, and while waiting for plans, selecting packs (`build.next_pack` and `build.previous_pack` included) and reading the panel still work.
- **Q131, Q132, Q148. The arrow keys.** The spec had the arrow keys move the selected packs in the field, so that packs can be moved without a mouse (R11.1, from brief B8); this had not been put to her. She chose: the arrow keys pan the camera; an accessibility setting, off by default, makes them move the selected packs instead. Section 11's keyboard rule (R11.1, definition-of-done item W1) is met through that setting: a keyboard-only player turns it on, by keyboard, on the settings screen, and then moves packs with the arrow keys. W1 is reworded to say so; it never required this to work without a setting. Our readings: the setting is named "Arrow keys move packs", sits on the Controls page and is stored as `arrows_move_packs` in the `[controls]` table of the settings file; with it on, the arrow keys still pan the camera while no selected pack can be moved (the as-built answer of row 10), and they move packs along the seat's world axis nearest the screen direction pressed, so Up is always away from the player (the as-built answer of row 11), by 10, or 1 with Shift.
- **Q149. A page of default keys is owed.** She asked for "a page listing every action and its default key on every screen, approve or change per row". It is owed to her and is not a spec change; until she answers it, the defaults of section 12.10 stand, apart from the arrow keys above.
- **Q133.** Every edit asked for in one frame is carried out, in the order asked, where the code sent one per frame.
- **Q134, Q146. The panel floats.** The pack panel floats over the right edge of the field, between the top bar and the toolbar; the arena view never changes when it opens or closes, so nothing on the field moves, also during a drag, and what lies under it is reached by panning the camera. Her question on row 13, whether docking is more efficient: no, the overlay is simpler (no re-layout, nothing to freeze during a drag). Sections 10.5 and 10.12 change; decision A91 gains a pointer.
- **Q135.** Section 10.5: a pack's label follows it while it is dragged.
- **Q136, Q137, Q147. Buying drops the pack into the zone.** No placement ghost and no Shift-placing. A click on a shop item, or Enter on it, buys the pack at once; it drops into the player's deploy zone at the free spot nearest the zone's centre and becomes the selection, ready to be dragged from there. If the zone has no free spot for it, the item is faded like one that cannot be afforded. Her question on row 15, whether this was removed: yes. The original build (`src/game_state.rs` at the baseline) put a bought pack at the centre of the deploy zone and searched outward in rings for a free spot; the spec replaced that with a ghost without asking her. Row 16 ("As built": the ghost goes away once the pack cannot be bought) is moot, as there is no ghost; its aim, never offering what cannot be bought, lives on in the faded item. The row she approved says "the first free spot, searching outward from the middle of your zone"; it leaves open what "free" and "outward" mean exactly, so the rule written is our reading, the smallest deterministic one: of all centres in whole world units at which the pack would be validly placed (R8.24), the nearest to the zone's centre in straight-line distance; on a tie, the one with the smaller y, then the smaller x. The pack lies across its owner's screen as a fresh ghost did (A90), so in `duel` it starts rotated. Our reading: after a buy, focus stays on the shop item, so several packs can be bought in a row. Sections 8.9 (R8.25), 10.5, 11, 12.4 and 12.10 change; decisions A90 and A93 gain pointers.
- **Q138.** Section 10.5: minimum range, splash radius, barrier radius and barrier HP each show only when not 0.
- **Q139.** Section 10.5: the stats and tech costs in the panel of one of the player's own packs count the techs bought this round. Her question, what the row was about: it was about the panel's stats, not Undo and not the army value; the row mentioned Undo only because a tech bought this round can still be undone, which is why it asked whether to count it.
- **Q140.** R8.26 and section 10.5: the army value counts this round's packs. The row was asked because the spec did not say so.
- **Q141.** Code only, not written in: every match has a 60 s build timer (section 4.2), so no player sees a build phase without one.
- **Q142.** Section 10.5: the field has no tooltip; its accessibility label "Field" serves the check of R11.8.
- **Q143. Undo is a strict trace.** She chose the option to add a reason for a refused Undo, but her note says Undo should always be possible as a correct trace of actions, limited to the current build phase. Our reading is that the note decides and no reason is needed, because Undo is never refused: it reverts the most recent edit of this build phase that has not been undone, a sale included, and each step brings the plan back to a state it was in. It never reaches into an earlier build phase. An undone sale brings the pack back where it stood, with its ID and its place in the purchase order, and takes its cost again. Our reading: Undo is disabled only while no edit of the build phase is left to undo. Removed: "a sale cannot be undone", the refusal of an Undo of a buy that would leave a tech without a pack, "the Undo button stays enabled meanwhile", and the rule that a sale removes the pack's earlier steps from the undo history. Her first paragraph (no way to have a tech and no pack) was overtaken by her answer on the second page (Q151), where selling the last pack of a teched kind is allowed. Sections 8.9 (R8.25) and 10.5 change.
- **Q144.** Section 10.5: against the AI no waiting line is shown after Lock in, as the AI's plan is ready at once.
- **Q151. Selling a teched kind.** Selling is allowed, and the tech stays: in her words, "the tech can remain but the unit can be sold". So the plan rules no longer ask for a pack of a tech's kind. Changed: R8.22 step 4 drops "the player has at least one placed pack of that kind (from this plan or earlier)", because a plan cannot show the order of a purchase and a later sale (sales leave no trace in it, R8.21), so a plan whose only pack of a kind was sold this round, keeping its tech, must pass every client's check; R8.25 states that a sale keeps the techs; section 10.5 drops "A sale that would leave a tech bought this round without a pack of its kind is refused", and its state "Cannot buy" drops "You need a pack of this kind". The AI's own rule (R8.32), which only buys techs for kinds it has a pack of, is unchanged.

Not a row, so not answered here: her note on the second page's row 6 (spells or abilities that might allow one sale per turn of any pack) and on row 7 (selling out of teched packs once selling widens) and her remark on the first page's row 15 (Shift-placing, if entities that are placed rather than moved ever come) are ideas for later; section 15.2 lists them.

Definition-of-done items changed, before the spec:

- **UN8**, from "within the timer a player buys, places, moves, rotates and sells packs, with undo, locked packs from earlier rounds, and the overlap and deploy-zone checks." to "within the timer a player buys packs, which drop into their deploy zone, and moves, rotates and sells them, with an undo that retraces every edit of the build phase, packs from earlier rounds that cannot be moved, rotated or sold but whose kinds can still be teched, and the overlap and deploy-zone checks." (Q130, Q136, Q143, Q147, Q150)
- **W1**, "placing and moving packs" becomes "buying and moving packs (moving them by keyboard once the accessibility setting for it, off by default, is on)". (Q148)
- **VZ4**, from "the divergence is recorded and either adopted through a spec change or rejected in writing." to "the divergence is recorded and put to treemom, with a picture of each side where that is cheap; what she chooses is adopted through a spec change, and the rest is rejected in writing." (Q122)

No definition-of-done ID is added or removed. UI3 ("an invalid placement is shown by the warning colour and a cross") still holds, for packs dragged onto an invalid spot.

## Open questions

Q81 and Q83 to Q85, as before. Owed to her, without a number: the page of every action and its default key (Q149). Readings marked above that she may wish to see: the drop spot's tie-break; the setting's name, page and file key; that rotating counts as moving; that a faded tech card behaves like a faded shop item; where the reason line shows; focus staying on the shop after a buy.

Noted for the code (it follows in code pull requests): crate `sim` (package 15) still refuses a tech with no pack of its kind in plan validation (`TechFault::NoPackOfKind`); crate `session` (package 22) still refuses such a sale (`EditRefusal::TechNeedsPack`), cannot undo a sale, and places a bought pack where it is told; crate `settings` (package 6) lacks the new setting, and its test compares the default file with the example block of section 12.11, which now has the new key; crate `ui` (package 26, pull request 51) has the ghost, Shift-placing, a docked panel and the old arrow keys; crate `render` (package 28) draws a placement ghost.

## Related

- [open-questions.md](../open-questions.md), Q122 to Q152
- [2026-12-10-mockup-review.md](2026-12-10-mockup-review.md), Q63 to Q66: the ghost's direction, the panel shown only with a selection, the marks of movable packs, the invalid ghost
- [2026-12-10-package-12-readings.md](2026-12-10-package-12-readings.md), Q107: disabled controls at 50% opacity
- [2026-12-10-old-prototype-look.md](2026-12-10-old-prototype-look.md), Q82: the tier stripe, pack labels and hint line

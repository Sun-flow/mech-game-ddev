---
title: treemom's answers on the readings of the AI's levels (packages 62 to 64 and section 19)
topic: decision
sources:
  - treemom, page "AI levels: readings to confirm" in the project thread, read 2026-12-25 07:03 UTC
  - treemom, project thread, 2026-12-25 07:08 UTC ("techs dont need to infinitely repeat ...")
  - treemom, project thread, 2026-12-25 08:34 UTC (flanks stay for now)
updated: 2026-12-25
status: stable
---

# The readings of the AI's levels

## Summary

A page put seventeen readings to treemom: the questions of packages 62 to 64 and three readings of section 19 that had no number.
Twelve stand as built, three change what the AI does (A250, A251, A252), and one is not answered: her note on the protocol number was "what?".
Her note on the flank side asked how flanks work at all; once told, she left them as built for now (P62.4), with a more serious pass on the AI to come after the levels have been played.
`SPECS.md` section 8.12 holds the rules.

## Details

Each row is the page's row, the option she chose, and her note word for word where she wrote one.

- **A new AI seat starts at Medium (R19.2).** A, as built. No note.
- **In a free-for-all, whom the AI looks at (R19.5).** A, "Everyone's units, the facing player's positions", with the note: "the ai should see the ffa board as it is, just like any player would. why is there a different system for representing what the ai sees?"
  The note goes further than the option, and we follow the note (A250): Medium and Hard read every player's positions.
  How that is done is ours: a pack stands across where it stands in the arena, so a neighbour's packs stand past an end of the AI's zone, and whether a pack is exposed is judged along its owner's own zone.
- **An unpaired AI in a round robin (R19.5).** A, it looks at the player being copied. No note.
- **P63.1, changing a level and the Ready marks.** A, the marks stay, with the note: "other match settings should still unready players".
  They do: section 10.3, and `session`'s lobby clears every ready on a setting.
- **P63.2 and P63.3.** A: seats that stay keep their level; one remembered level for everything. No notes.
- **P62.6, Hard with no kind it can afford.** A, it does not count as saving. No note.
- **P62.7, how techs are taken.** Her own answer: "i dont need to define how it decides its techs directly, probably. it could buy the same tech twice, or different techs, and there should be some variance in which it does. for instance, medium could evaluate the top 5ev techs and purchase one randomly, while hard evaluates the top 3ev techs and purchases one randomly. then repeat for any tech purchase. something like this?"
  Told that this would be built as repeating while gold lasts, she wrote: "techs dont need to infinitely repeat, the ai should still be making decisions about how to split its money between packs, levels, and techs".
  Built as A252: after the packs, levels and techs are options of one list, each with a rate of worth for its price; Medium picks at random among the best five and Hard among the best three, one at a time; at most two techs a round; an option that returns under half its price is left out, so the gold is kept.
  Ours, and hers to change: the measure of worth (section 12.19, from `mech-harness balance techs`), a level being worth its pack's cost, the two techs, the half, and the packs coming first.
- **P62.8, a flank with no room.** A, a later fast pack may try again. No note.
- **P62.5, Easy's stop.** Her own answer: "easy should still spend its deploys".
  Easy no longer stops buying early (A251); this replaces "Easy sometimes leaves gold unspent by mistake" of her answer to Q424.
- **P62.10, a replay with a leaver.** A, leave it. No note.
- **P62.2, P62.3, P62.9, P64.1.** As proposed. No notes.
- **P62.1, the protocol number.** Her own answer: "what?".
  Not an answer: the row asked nothing she needs to decide, the number 6 has been in the game since package 62, and it was explained to her. The row stays open.
- **P62.4, a pack exactly in the middle.** No choice, with the note: "flanks seem weird and arbitrary, how are they defined and how are they interacted with? what is the code that determines what a flank is and what it means to the ai?"
  Explained to her in the project thread, she answered at 08:34 UTC: "its fine to leave the flank artifact for now. we will do another more serious pass on AI later, once we've tested the existing tiered structure".
  Flanks stay as built, the tie included, until that pass.

## Open questions

P62.1.

## Related

- [2026-12-21-ai-builder-stage-1.md](2026-12-21-ai-builder-stage-1.md), the answers these readings followed
- [definition-of-done.md](../definition-of-done.md), UN27

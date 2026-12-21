---
title: treemom's answers on the AI builder's difficulty levels (Q413 to Q425)
topic: decision
sources:
  - treemom, project thread, 2026-12-21 06:35 UTC (the ask, brief B0.18) and 10:19 UTC ("yes, great plan", to starting with the rule-based builder alone)
  - treemom, page "AI builder, stage 1: difficulty levels and placement" in the project thread, read 2026-12-21 11:52 UTC
updated: 2026-12-21
status: stable
---

# The AI builder's difficulty levels

## Summary

treemom asked for a better AI builder (brief B0.18) and approved a plan in stages, the first of which is a builder made of rules alone, with difficulty levels, that turns and groups its packs.
A page asked her thirteen questions about that stage; eight stand as proposed and five differ (Q413, Q417, Q419, Q421 and Q425).
Together they are decision A191, specified in `SPECS.md` section 19.
The later stages (a builder that test-fights its boards, match reporting, a board database, a local model) are not decided beyond her "yes, great plan" to the order; each gets its own questions.

## Details

Each row is the page's question, the option she chose with its text, and her note word for word where she wrote one.

- **Q413, names and number of levels.** C, "Four levels": A fourth level above Hard is reserved now for stage 2 (the AI that test-fights its boards). No note. The proposal was A.
- **Q414, one difficulty for the match, or one per ai seat.** A, "Per seat": Each AI seat has its own level, chosen on the seat in the lobby. A free-for-all can mix an Easy, a Medium and a Hard. No note.
- **Q415, the two old builders.** A, "Remove Counter-picking, keep Random for tests only": Random stays in the harness as the baseline the new levels are measured against. Neither shows in the lobby. No note.
- **Q416, what the ai may read about its opponent.** A, "Everything a person saw": Easy reads nothing. Medium reads the opponent's mix of kinds and where their mass stands. Hard also reads their techs and pack levels. No note.
- **Q417, in a free-for-all or round robin, whose army does it answer.** Her own answer: "it should match what the human would see, so the last round board of the upcoming opponent". The proposal was the army it fought last.
- **Q418, does the ai ban kinds in draft/ban.** A, "Still never, in stage 1": Bans stay a human-only tool for now. No note.
- **Q419, formation by role.** B, "Easy keeps random placement": Only Medium and Hard use formations; Easy places as today but rotated sensibly. No note. The proposal was A.
- **Q420, rotation.** A, "Wide by default, deep when it helps": Packs are placed wide (long side across the field). Hard turns a pack deep when it is sent down a flank or must fit a gap. No note.
- **Q421, flanks.** B, "Medium and Hard": Medium flanks too, less often. No note. The proposal was A.
- **Q422, how it chooses packs.** A, "Counter table plus own needs": Each affordable pack gets a score: how well its kind does against the opponent's kinds (from the harness's measured matchups, stored as a data table), plus a bonus for a role its own army lacks. Easy ignores the opponent and picks at random within balanced shares; Medium picks from the top few; Hard picks the top. No note.
- **Q423, levels and techs.** A, "By value, on Medium and Hard": Medium and Hard put techs and levels on the kind they field most, and only when the round's packs are bought. Easy keeps today's random rule. No note.
- **Q424, saving gold.** A, "Hard may save": Hard may hold gold for a round when a pack it scores much higher is one round away. Easy sometimes leaves gold unspent by mistake; Medium spends all it can. No note.
- **Q425, the measure of success.** C, "No fixed number": Report the win rates; you judge them by playing. No note. The proposal was A.

Readings made in writing the spec, which she has not chosen and which section 19 marks as such: the fourth level has no name yet and is not offered; a lobby starts an AI seat at Medium (the proposal of Q413 that she did not pick said so, her option did not); in a free-for-all "the upcoming opponent" is every other player for the mix of kinds and the facing seat for positions; an unpaired player in a round robin reads the player whose army it will fight a copy of; every number of the rules (depths, gaps, scores, chances) is a first number.

What changes: Q413 to Q425 leave [open-questions/](../open-questions/README.md) for the branch's file of [questions-answered/](../questions-answered/README.md).
Definition-of-done item UN12 names the levels in place of the two builders, and UN27 is added.

## Open questions

none

## Related

- [brief.md](../brief.md), B0.18
- [definition-of-done.md](../definition-of-done.md), UN12 and UN27

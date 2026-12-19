---
title: treemom's answers to the balance review of section 17's numbers (Q361 to Q369)
topic: decision
sources:
  - treemom, project thread, 2026-12-19 01:50 UTC: asked for a review of the balance and proposals "regarding diversifying units or bringing them in line with one another ... (such as adjusting break points between units)"
  - treemom, page "Balance review: further unit changes" in the project thread, 2026-12-19 09:45 to 09:55 UTC
  - treemom, decision card, 2026-12-19 09:56 UTC: chose "3,500" for the Shield's barrier
updated: 2026-12-19
status: stable
---

# The balance review of section 17's numbers

## Summary

A review ran `mech-harness balance` on `main` at `903f284` and on section 17.1's numbers (with melee splash at 70%, the Splash tech per kind and the Ranger's pierce coded in a scratch copy) and proposed nine changes on a page.
treemom took seven as proposed (Q361 to Q365, Q368, Q369), kept melee splash at 70% for every kind (Q366), and chose a barrier of 3,500 for the Shield on a card after a note on Q367.
The answers are decisions A161 to A167 in `SPECS-decisions.md` and `SPECS.md` 17.1 and 17.11; Chaff's HP is a separate choice, A160 ([note](2026-12-19-chaff-hp-110.md)).

## Details

Worth is the fitted worth per 100 gold of `mixes` at 2,000 gold; each change was measured alone on section 17.1's numbers (runs in the project files, `balance/review-2026-12-19/`).

- **Q361, Ranger damage 170 to 185.** As proposed. Her note: "seems like you might be mixing up scout and ranger and striker? ... rangers are worth 200 gold, i thought." The row named them correctly (a Ranger's shot on Scouts and Strikers); the pack costs 200, and "worth" is the fitted measure, not the price. With Scout HP 340 (Q365) a Ranger of 170 already kills a Scout in 2, so 185's own breakpoint is a High-Caliber Ranger (212.75) killing a Striker in 3. Measured: Ranger -2.1 to -1.7.
- **Q362, Dragoon HP 1,000 to 900.** As proposed, with 875 offered for the Striker at 210. A Striker of 210 needs 6 hits again (900 / 175). Measured alone: Dragoon 2.1 to 1.3.
- **Q363, Striker damage 220 to 210.** As proposed. Measured: Striker 1.7 to 1.4.
- **Q364, Artillery HP 800 to 850.** As proposed: it survives one Sniper shot.
- **Q365, Scout HP 350 to 340.** As proposed. Measured: Scout 1.1 to 0.7.
- **Q366, Bruiser splash at full damage.** Not taken: melee splash stays 70% for every kind. Her note: "having one unit deal full damage splash would be difficult for players to understand ... our mechanics should stay consistent and simple. I believe a different PR currently has a nerf for chaff, so let's see how this works before we go for bruiser."
- **Q367, Shield barrier 2,500 to 3,500.** No option chosen on the page; her note: "shield is meant to lose all 1v1 matchups, but should start to become extremely dominant as armies become more complex and varied. We can buff the shield, but I wouldn't worry about its matchup numbers too much -- im not sure our test cases are complex enough to draw out its strength." On a card she chose 3,500. Measured: Shield -2.9 to -1.9.
- **Q368, Overwhelm counts at most 6 Chaff, not 10.** As proposed. Measured: its `techs` margin 66 to 32.
- **Q369, berserker-v-artillery.** As proposed: package 52 measures it with the Berserkers on a flank. Her note asks whether the check is needed and what it rests on: it rests on her answer to Q267 in balance pass 1: "artillery should lose to getting rushed, that's an intended impact" ([2026-12-12-balance-pass-1.md](2026-12-12-balance-pass-1.md)); with the packs in lines, Berserkers walk into the shells ahead of their Sentinels.
- All seven together with Chaff at 110 were not measured as one set; package 52 measures every first number of section 17.

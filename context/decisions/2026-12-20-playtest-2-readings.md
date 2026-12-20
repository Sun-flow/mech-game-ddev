---
title: treemom's answers on the readings of packages 45 to 50 (Q372 to Q381)
topic: decision
sources:
  - treemom, page "Playtest 2 build: one open question and the readings worth your eye" in the project thread, read 2026-12-20 11:12 UTC
  - pull request 153 (packages 46, 48, 49 and 50), whose readings the page showed with the built screens
updated: 2026-12-20
status: stable
---

# The readings of packages 45 to 50

## Summary

Packages 45 to 50 read the spec more exactly in places and built each reading; a page showed treemom the ten a player would notice, each built as its option A.
Six stand as built (Q372, Q373, Q376, Q377, Q379, Q381) and four change (Q374, Q375, Q378, Q380): the Health bars setting becomes Never, Impaired, Always; Toxin and Incendiary Rounds say what their effects do; the info box gains the level's diamonds, DPS and the gains of a level; every stat block gains a projectile speed row.
They are decisions A168 to A172 in `SPECS-decisions.md`.
On the page's first row, Q371 (budget 9, a round plan's size), she asked "what is the purpose of this size limit?". Told that it is a test's tripwire for a plan that grows by accident and that players never see it, she chose "Keep it: under 500 bytes" on a card in the project thread the same day (A173): a plan that buys no pack level is under 500 bytes, and each pack level adds at most 5.

## Details

Each row is the page's question, the option she chose, and her note word for word where she wrote one.

- **Q372, Berserker Splash tech across levels.** A, "12, then 17, then 22": each later level adds 5 to the 12. No note.
- **Q373, what poison's percentage is taken from.** A, "The unit's own maximum HP at its level". Her note: "whatever the implications of this question are for how this is coded is terrifying. How should a %maxhp debuff deal damage, except by max hp? is a level 2 unit just coded as level 1 + stats? it seems like it should deal the same %max no matter what the hp max is, it should be of that max."
  The code does what she describes: a unit carries its own maximum HP, which its level has already raised, and poison takes its share of that number (R8.11).
- **Q374, poison and burn marks when health bars are off.** A, "Marks follow the health bar". Her note: "statuses should also reveal the health bar, as if they were damage. never, impaired, and always should be the settings. impaired includes debuffs and damage."
  So the middle choice of the Health bars setting, "When damaged", becomes "Impaired": a unit's bar shows when it has lost HP or carries poison or burn (A169).
- **Q375, effect texts of Toxin and Incendiary Rounds.** B, "Add what it does": "...a stack of poison: 2% of its maximum HP a second for 4 s, up to 5 stacks." and "...burning: 20 damage a second for 3 s." No note (A170).
- **Q376, Aftershock's effect text.** A, "Approve": "One second after its shot bursts, a second blast in the same area deals half the shot's damage." No note.
- **Q377, how the AI levels its packs.** A, "A coin flip per pack, each round". No note.
- **Q378, the info box as built.** B, "Add the diamonds for the level": a row of small diamonds beside "Lv N", as the mockup of 2026-12-16 drew. Her note: "when hovering the level up button, show the stat increases as \"+ increase\" in green next to the stat. After leveling, just show the new totals. next to damage and attack speed, show dps."
  The row's other two readings stand with it: a changed stat's base value is the smaller number beside it, without the word "base", and costs on tiles and on Level up are bare numbers (A171).
- **Q379, the shop's stat block as icons.** A, "Approve": the same icons, three to a row, names as tooltips; the Units guide keeps names as lines. No note.
- **Q380, where the Sniper says "instant".** B, "Add a projectile speed row everywhere": every kind's stats gain a projectile speed line; the Sniper's reads "instant". No note (A172).
- **Q381, a tech card names one level.** A, "Approve": the level to buy next, or the level reached once nothing more can be bought. No note.

What changes: Q372 to Q381 are rows of [questions-answered.md](../questions-answered.md); they were asked on the page and never stood in `open-questions.md`.
`SPECS.md` says "confirmed" where sections 17.2, 17.6, 17.8 and 17.10 said "for treemom to confirm" about these readings; the other readings listed there were not on the page and still wait.
Definition-of-done item UI16 gains the diamonds, DPS, the gains of a level and the projectile speed row, and UI18 is the Health bars setting.
No game number or battle rule changes.

Readings made in building the four changes, for treemom to confirm, are listed in `SPECS.md` section 17.10 under "Readings of A169 to A172".

## Open questions

None.

## Related

- [The second playtest's answers](2026-12-18-playtest-2.md)
- `SPECS.md` sections 10.5, 10.9, 10.15, 12.3, 12.9, 12.11 and 17.10

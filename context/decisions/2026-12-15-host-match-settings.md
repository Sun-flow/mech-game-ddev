---
title: treemom's answers on host match settings (Q326 to Q337)
topic: decision
sources:
  - treemom, project thread, 2026-12-15 09:14 UTC (brief B0.12)
  - treemom, page "Host match settings" in the project thread, 2026-12-15 09:19 to 10:41 UTC
updated: 2026-12-15
status: stable
---

# Host match settings

## Summary

treemom asked for the build timer to become a setting the host changes in the lobby, with longer choices and "No limit", and for other settings worth giving the host (B0.12).
Twelve proposals went on a page: she took six as proposed, two of those with a note that adds to them (Q329, Q330), wrote her own answer on one (Q326), and chose the other option on four (Q333 to Q336), which gives the host gold, packs and battle length too.
The answers are decision A142 in `SPECS-decisions.md`; the settings are `SPECS.md` section 4.4.

## Details

- **Q326, build timer choices.** Proposed 30 s to 5 min or No limit.
  Her answer: "30, 60, 90, 120, 180, and no limit". The online default stays 60 s.
- **Q327, against the AI.** As proposed: the same setting, starting at No limit, which is today's behaviour (A126).
- **Q328, the ban timer.** As proposed: it follows the build timer, none with No limit and 30 s otherwise.
- **Q329, the last player.** As proposed, everyone waits, with her note: "host can set an option to put a 60s timer on the final player to lock in once all other players have locked in".
  So a host setting, Last player timer, off or 60 s, off to start; on, once every other player still in has locked in, the last one has at most 60 s left.
- **Q330, starting life points.** As proposed, 1,500, 3,000 or 5,000, with her note: "option to set your own hp limit, up to 10,000, in whatever increments you want."
  So a fourth choice, Custom, takes any whole number from 1 to 10,000.
- **Q331, points to win a free-for-all.** As proposed: 2,000, 3,000 or 5,000.
- **Q332, bans per player.** As proposed: 1, 2 or 3 while Draft/ban is on; the free-for-all and round robin keep their cap of 4 banned kinds.
- **Q333, gold per round.** Proposed: keep 200 x n. Chosen: Low, Standard, High, 150, 200 or 300 x n.
- **Q334, packs per round.** Proposed: keep 3. Chosen: 2 to 5.
- **Q335, longest battle.** Proposed: keep 90 s. Chosen: 90 s, 2 min or 3 min.
- **Q336, the lobby.** Proposed: one list. Chosen: Mode, Build timer, Terrain walls and Draft/ban in the list, the rest under a "More settings" fold.
- **Q337, remembered settings.** As proposed: a host's new lobby starts with the settings of the last match they hosted in that mode, kept in their settings file, with the AI lobby remembered on its own.

Starting LP, points to win, bans, gold, packs and battle length change what the simulation computes.
They travel in the lobby message and the match file like the walls setting, so every client and every replay uses the same values; at the standard values a battle is the same as before.
The balance numbers and the AI builders were measured only at the standard values.

## Open questions

none

## Related

- [Playtest 1 rule changes: no AI build timer (A126)](2026-12-11-playtest-rule-changes.md)
- [Larger battles decisions](2026-12-12-larger-battles.md)

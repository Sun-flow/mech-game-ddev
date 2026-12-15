# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md).
Work continues on the default until treemom answers (B10.1 rule 6).
A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

When treemom answers: record the answer in `decisions/`, move the row to the table in [questions-answered.md](questions-answered.md) with a link to the note, and change the definition of done first if a requirement changed.

## Open

Host match settings (treemom, project thread, 2026-12-15: the build timer as a host setting with longer choices and "No limit", and other settings the host should have). On a decision page; nothing is built until she answers.

| # | Question | Proposed default |
| --- | --- | --- |
| Q326 | Which build timer choices does the host get? | 30 s, 60 s, 90 s, 2 min, 3 min, 5 min, No limit; 60 s to start |
| Q327 | Does the timer setting apply against the AI? | Yes, starting at No limit (today's behaviour) |
| Q328 | What happens to the ban timer? | It follows the build timer: none with No limit, else 30 s |
| Q329 | With No limit, does the last player get a countdown once all others locked in? | No: everyone waits |
| Q330 | Can the host set starting life points? | 1,500, 3,000 or 5,000; 3,000 to start |
| Q331 | Can the host set the free-for-all's points to win? | 2,000, 3,000 or 5,000; 3,000 to start |
| Q332 | Can the host set bans per player? | 1, 2 or 3 while Draft/ban is on; 2 to start |
| Q333 | Can the host set gold per round? | No: 200 x n stays |
| Q334 | Can the host set packs per round? | No: 3 stays |
| Q335 | Can the host set the longest battle? | No: 90 s stays |
| Q336 | How are the settings laid out in the lobby? | One list: Mode, Build timer, Starting LP or Points to win, Terrain walls, Draft/ban, Bans per player, AI builder |
| Q337 | Does a host's new lobby remember their last settings? | Yes, per mode, in the settings file |
treemom answered Q316 to Q320, the larger battles' follow-ups, on 2026-12-13 ([decision note](decisions/2026-12-13-larger-battles-followups.md)), and Q321 to Q325, the four-player UI fixes, the same day ([decision note](decisions/2026-12-13-four-player-ui-fixes.md)).

## Answered

Every answered question, with its answer and decision note, is in [questions-answered.md](questions-answered.md).

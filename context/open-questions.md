# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md).
Work continues on the default until treemom answers (B10.1 rule 6).
A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

When treemom answers: record the answer in `decisions/`, move the row to the table in [questions-answered.md](questions-answered.md) with a link to the note, and change the definition of done first if a requirement changed.
The Open section holds only open rows, or "Nothing is open." with nothing after it: what was answered last is in questions-answered.md, so no two branches rewrite one line here.

## Open

| # | Question | Proposed default |
| --- | --- | --- |
| Q399 | The Echo's worth is -4.6 and -3.1 per 100 gold, outside the band (package 52's measurement). Change it? | Attacks per second 0.4 to 0.6; until answered it stays 0.4. |
| Q400 | The Seeder's worth is -7.5 and -4.5, the same as unspent gold. Change it? | Burning ground 20 to 60 each 15 ticks, and a counter check of its own in place of its worth; until answered 20. |
| Q401 | Cryo Canisters and Wide Canisters hit their target on an army that wins about half. Keep them? | No change. |
| Q402 | Twin Launch adds 3 points, not more than 3. | Left for the tech redesign pass of the Later list. |
| Q403 | The Echo's Range, Hardened Frame and Slow Shells add 0 to 1 point. | Left for the tech redesign pass. |
| Q404 | `dragoon-v-echo`: the Dragoons lose 14% where 15% is asked. | No change of its own: it passes with Q399's default. |
| Q405 | `berserker-v-artillery` wins 20% with the Berserkers on the flank (A167). | The check places them in the middle line, where it passes at 79%; until answered the flank stays. |
| Q406 | `melee-v-shield` wins 50% where 65% is asked, since the Berserker's change. | Kept as a known miss. |
| Q407 | `interceptor-v-artillery` wins 100% and loses 19% against a band of 65% to 90% and 20%. | Band: win 65% or more, lose 15% or more; until answered the band stays. |
| Q408 | `shield-v-ranged` wins 0%, also with the barrier's 3,500. | Rewrite it as a mixed army with Shields against the same gold without; until answered it stays. |
| Q409 | `mixed-even` wins 95% against a band of 35% to 65%. | Drop the check, as `mixes` measures mixed armies; until answered it stays. |
| Q410 | The spread of worth of the first 13 kinds is 1.09 at 2,000 gold against a target of 1.0. | No change. |
| Q411 | A match file holds each revealed plan and no commitment, so a replay cannot see a plan that was invalid only because it did not match its commitment (a changed client, or a bug). Since A176 a round with such a plan is fought without its player when three or more play; where the plan's bytes are a valid plan, a replay applies it, and that round's battles in `verify`, the Replays screen and a mismatch report's re-run can differ from the match's (another seed, and another army for a copy of that player). Should the match file record which plans every client found invalid? | No: leave the file as it is. `verify` reports the difference, which is true of such a match, and the case needs a client that cheats. Recording it means a new field of the match file (13.3) for rounds and for the ban lists, which have had the same gap since section 16. |

## Answered

Every answered question, with its answer and decision note, is in [questions-answered.md](questions-answered.md).

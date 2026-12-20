# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md).
Work continues on the default until treemom answers (B10.1 rule 6).
A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

When treemom answers: record the answer in `decisions/`, move the row to the table in [questions-answered.md](questions-answered.md) with a link to the note, and change the definition of done first if a requirement changed.
The Open section holds only open rows, or "Nothing is open." with nothing after it: what was answered last is in questions-answered.md, so no two branches rewrite one line here.

## Open

| # | Question | Proposed default |
| --- | --- | --- |
| Q399 | A match file holds each revealed plan and no commitment, so a replay cannot see a plan that was invalid only because it did not match its commitment (a changed client, or a bug). Since A176 a round with such a plan is fought without its player when three or more play; where the plan's bytes are a valid plan, a replay applies it, and that round's battles in `verify`, the Replays screen and a mismatch report's re-run can differ from the match's (another seed, and another army for a copy of that player). Should the match file record which plans every client found invalid? | No: leave the file as it is. `verify` reports the difference, which is true of such a match, and the case needs a client that cheats. Recording it means a new field of the match file (13.3) for rounds and for the ban lists, which have had the same gap since section 16. |

## Answered

Every answered question, with its answer and decision note, is in [questions-answered.md](questions-answered.md).

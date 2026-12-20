# The offending-player rule: what a replay cannot see

| # | Question | Proposed default |
| --- | --- | --- |
| Q411 | A match file holds each revealed plan and no commitment, so a replay cannot see a plan that was invalid only because it did not match its commitment (a changed client, or a bug). Since A176 a round with such a plan is fought without its player when three or more play; where the plan's bytes are a valid plan, a replay applies it, and that round's battles in `verify`, the Replays screen and a mismatch report's re-run can differ from the match's (another seed, and another army for a copy of that player). Should the match file record which plans every client found invalid? | No: leave the file as it is. `verify` reports the difference, which is true of such a match, and the case needs a client that cheats. Recording it means a new field of the match file (13.3) for rounds and for the ban lists, which have had the same gap since section 16. |

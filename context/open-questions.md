# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md).
Work continues on the default until treemom answers (B10.1 rule 6).
A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

When treemom answers: record the answer in `decisions/`, move the row to the table in [questions-answered.md](questions-answered.md) with a link to the note, and change the definition of done first if a requirement changed.

## Open

treemom answered Q361 to Q370, the balance review of section 17's numbers, on 2026-12-19 ([decision note](decisions/2026-12-19-balance-review.md)).

| # | Question | Proposed default |
| --- | --- | --- |
| Q371 | Budget 9 (section 9.3) says a round plan is under 400 bytes. Pack levels (package 48) add up to 5 bytes for each level a plan buys, with no highest count, and the Seeder's techs (package 53) add entries too. What should the budget say? | A round plan that buys no pack level is under 500 bytes; each pack level adds at most 5 bytes; the decoder's limit stays 64 KiB. Package 53 sets the exact number with its techs. Until answered the text of 9.3 stands and its test measures a plan with no level. |

## Answered

Every answered question, with its answer and decision note, is in [questions-answered.md](questions-answered.md).

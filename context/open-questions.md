# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md).
Work continues on the default until treemom answers (B10.1 rule 6).
A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

This file holds no rows.
The open questions are in [open-questions/](open-questions/README.md), one file per package or branch, so no two pull requests write the same line ([decision note](decisions/2026-12-20-open-questions-per-package.md)); its README says how a question is numbered and where its row goes.
`python3 context/check.py` prints how many are open.

When treemom answers: record the answer in `decisions/`, move the row from its file to your branch's file of [questions-answered/](questions-answered/README.md) with a link to the note, and change the definition of done first if a requirement changed.
A file whose last row has gone is deleted.

## Answered

Every answered question, with its answer and decision note, is in [questions-answered.md](questions-answered.md), or in [questions-answered/](questions-answered/README.md) until the next release.

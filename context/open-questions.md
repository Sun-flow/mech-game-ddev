# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md). Work continues on the default until treemom answers (B10.1 rule 6). A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

When treemom answers: record the answer in `decisions/`, move the row to the table in [questions-answered.md](questions-answered.md) with a link to the note, and change the definition of done first if a requirement changed.

## Open

treemom answered Q275 to Q286, her review of the larger battles mockups, on 2026-12-12 ([decision note](decisions/2026-12-12-larger-battles-mockups.md)). The balance pass's questions are recorded when she answers them. A new question is added here with a proposed default.

The Replays screen (cleanup proposal CL-13, approved with a note: a main-menu button "Replays" opens a list of saved matches to watch in the game). Mockups: `design/mockups/10-16-*.png`.

| # | Question | Proposed default |
| --- | --- | --- |
| Q310 | Which matches does the list show? | Saved, then Recent (the 20 recorded automatically), each newest first |
| Q311 | Can a recent match be saved from the list? | Yes: a Save button moves it to Saved, as Game over's "Save match file" |
| Q312 | What does each row show? | When it was played (local time), mode, players, rounds, result |
| Q313 | Where does leaving a replay go? | Back to the list, that match chosen; Game over's button reads "Back to replays" |
| Q314 | What about matches from an older version? | Listed faded with "Made by version N: cannot be watched"; Watch disabled |
| Q315 | The main menu button and the screen | As the mockups draw them |

## Answered

Every answered question, with its answer and decision note, is in [questions-answered.md](questions-answered.md).

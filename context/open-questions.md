# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md). Work continues on the default until treemom answers (B10.1 rule 6). A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

When treemom answers: record the answer in `decisions/`, move the row to the table in [questions-answered.md](questions-answered.md) with a link to the note, and change the definition of done first if a requirement changed.

## Open

Q242 to Q251 were raised on 2026-12-12 by the larger battles of the second milestone (brief B0.8, `SPECS.md` section 16), and asked on a decision page. Every question up to Q241 is answered. A new question is added here with a proposed default.

| # | Question | Proposed default |
| --- | --- | --- |
| Q242 | What does "round robin, one board at a time" mean for eight players? | Each round pairs the players into four duels, each on a board of its own, fought at the same time; every client runs every board, and each player watches their own and can switch to any other. |
| Q243 | How are the round-robin pairs chosen? | A fixed round robin by the circle method over the players still in: everyone meets everyone once in seven rounds, and the opponent is known when the build phase starts. |
| Q244 | What happens to a player left without an opponent when an odd number is still in? | A bye: no battle that round and no LP change. |
| Q245 | How is the four-player arena laid out? | A square arena of 1,920 with a deploy zone of 1,080 by 420 in the middle of each edge, an opposite player and two neighbours for everyone, and two wall layouts that are the same after a quarter turn. |
| Q246 | In a free-for-all, how much LP does each loser of a round lose? | As in the duel: every player not on the winning team loses the value of the winner's survivors; a timeout costs 1 LP per living enemy unit. |
| Q247 | Do the larger modes change starting LP, gold or packs per round? | No: 3,000 LP, 200 x round gold and 3 packs per round, as in the duel, until playtests say otherwise. |
| Q248 | How does draft/ban work with four or eight players? | A vote: each player names up to 2 kinds and the most-named kinds are banned, at most 4, ties broken by a shuffle seeded from the match; a duel is unchanged. |
| Q249 | Can AI players fill seats in an online match? | Yes: the host can put an AI in any empty seat of any mode, and every client works out its plans. |
| Q250 | How are players placed at the end, and how are ties placed? | By when they went out, later better; players out in the same round share the place. |
| Q251 | Which mode is built first? | Both side by side after the shared packages, as `SPECS.md` 16.11 plans them; if only one can be, the free-for-all. |

## Answered

Every answered question, with its answer and decision note, is in [questions-answered.md](questions-answered.md).

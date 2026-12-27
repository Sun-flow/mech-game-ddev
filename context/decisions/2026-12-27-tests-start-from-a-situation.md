---
title: Tests start from the situation they need
topic: decision
sources:
  - treemom, project thread, 2026-12-27 07:38 to 07:41 and 10:01 UTC
updated: 2026-12-27
status: stable
---

# Tests start from the situation they need

## Summary

A262 let a test try seeds until one gave the situation it needs.
treemom read it as the reverse of what was agreed, which was that a test sets its situation up, and proposed starting a match from the situation itself.
She approved the plan of `SPECS.md` 13.11 ("I like the plan youve proposed").

## Details

> is it possible for us to instantiate a round with the conditions we desire, and use a seed to determine rng from there? ie, build a board with the expected situation, then seed it for playing out the battle.

> rather than having to play a battle up to R3 with a certain card offered, I would be curious about starting a game with the initial conditions of round 3 and that car (by creating our own match file, etc). we could also build a dev tool with limitations removed (infinite gold, infinite deploys, etc) for the tests to be able to just generate the situation they desire to test, rather than having to search for it.

| Point | What the spec says | Where |
| --- | --- | --- |
| Start a game with the conditions of round 3 and a given card | a situation, and a match that runs on from it | A265 |
| By creating our own match file | a match file may hold the situation it starts from | A266 |
| A dev tool with the limits removed, for the tests | a situation is not checked against gold, packs per round, prices or places; the harness reads one from a file | A265 |
| Rather than having to search for it | the tests that search for a seed start from a situation instead | A267 |

She named what matters most to her: starting a match in any round from given conditions, the normal match flow after that, match files that hold the start, a check of the accuracy, replays that work with it, and later a sandbox for players (Q481).

## Open questions

Q482 and Q483.

## Related

- [2026-12-27-faster-tests.md](2026-12-27-faster-tests.md): A262, which A267 replaces in part.

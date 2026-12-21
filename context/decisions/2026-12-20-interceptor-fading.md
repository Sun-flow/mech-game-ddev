---
title: treemom's choice of the Interceptor's fading interception (Q407)
topic: decision
sources:
  - treemom, page "Playtest 2 balance: the numbers that miss their target", 2026-12-20, her note on Q407
  - treemom, decision card, 2026-12-20: chose "-20 per kill, floor 20%, miss is final"
  - the measurement of seven variants on a scratch tree, 2026-12-20 (its reports are outside the repository)
updated: 2026-12-20
status: stable
---

# The Interceptor's fading interception

## Summary

On Q407 treemom chose no option and wrote a rule of her own: "interceptor efficiency should decrease with continued interception, gaining a chance to fail interception and allow artillery through".
Seven variants of that rule were measured on a scratch tree and shown to her on a card.
She chose "-20 per kill, floor 20%, miss is final", which the card described as "Each rocket shot down costs that Interceptor 20 points of chance; a missed rocket flies on."
The rule is A186; the band of the counter check `interceptor-v-artillery`, which no variant could meet, is A187 and is a reading for her to confirm.

## Details

What she chose, in the words of the rule as built:

- Each Interceptor counts the rockets it has shot down in this battle.
- Its chance to shoot a rocket down is 100% less 20 points for each rocket it has shot down, and never under 20%.
- A rocket that an Interceptor has missed flies on and lands as any rocket; no Interceptor tries it again.

What the card did not say, and the build reads as follows, for her to confirm (`SPECS.md` R8.7 lists them):

| Point | Reading |
| --- | --- |
| The cooldown on a miss | Spent, as for a rocket shot down: the Interceptor fired and missed. |
| Dual Weapon | A miss counts as the tick's interception, so the Interceptor may also attack a unit. |
| Flak Burst | Only a rocket shot down bursts. |
| Recovery | None: the count never falls within a battle, and every battle starts at 0. |
| The roll | Made as Toxin's is, Interceptors in ID order; at 100% no value is drawn from the generator. |
| On screen | A line on the unit card in battle, as "Interception 60%"; a sentence in the Units guide; an event for a miss in the simulation's list and the game event log; no mark on the unit. |

The measurement, 24 battles a check and `mixes` at 2,000 and 4,000 gold, on the scratch tree:

| Measure | Today | The variant chosen |
| --- | --- | --- |
| `interceptor-v-artillery`: win %, value the Interceptor side lost % | 100, 19 | 100, 32 |
| Rockets that land in that check, % of those fired | 29 | 48 |
| Counter bands met | 19 of 21 | 20 of 21 with the band of A187, 19 of 21 against the old band |
| The Interceptor's worth per 100 gold | 2.0, 2.0 | 1.2, 1.4 |
| The Artillery's worth per 100 gold | -1.2, -0.4 | -0.7, 0.1 |

The other variants: 10 or 5 points a rocket with floors of 40% and 50%, each with and without a second try at a missed rocket, and one count for a player's whole army.
Without "a miss is final" a missed rocket was shot down by the next free Interceptor and the rule was barely felt.

**The check's band.** `interceptor-v-artillery` asked for a win of 65% to 90% with 20% or more of the Interceptor side's value lost.
No variant brings the win under 100%: the Interceptor side wins with more than half the rockets landing, because other ranged kinds in the Interceptors' place already beat those Artillery armies 81% to 89% of the time.
The band becomes "win 65% or more, and lose 20% or more of its value" (A187).
She has not seen this band: it is our reading, and the check's old band returns if she says so.

What changes: Q407 moves to [questions-answered.md](../questions-answered.md).
`SPECS.md` sections 6.1, 6.4, 6.5, 8.5 (R8.7, R8.11), 10.6, 10.15, 12.4, 13.2 and 13.5 change; the balance entry of the same day, in `context/balance/`, has the numbers.
No definition-of-done item changes.

## Decision

A186 and A187, in `SPECS.md` R8.7 and section 13.5.

## Related

- [The numbers and checks that miss their target](2026-12-20-playtest-2-balance.md), which holds her note on Q407
- `context/design/balance-testing.md`, the targets a counter check aims for

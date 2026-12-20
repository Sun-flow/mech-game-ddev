# Package 48: levels and experience, starting gold, protocol version 4

- Date and who: 2026-12-19, Claude (a Fable 5.2 agent at medium effort wrote it; an Opus 5.5 agent at high effort read the diff), for treemom
- PR and branch: not opened yet when this entry was written, `claude/project-thread-k76unc`, stacked on package 47 (pull request 149)
- Input: `SPECS.md` 17.13, package 48 (R17.6 to R17.11, R17.13, AC89, AC90, AC93); treemom's word of 2026-12-19 to build every package with Fable at medium effort.
- Changed: `SPECS.md` first, in its own commit: 17.5, 17.7 and this package's parts of 17.11 moved into 4.4, 6.5, 7.2, 8.8, 8.9, 8.12, 8.13 (example 21), 10.3, 12.4, 12.11, 13.2 and 13.3. Then:
  - `sim`: the unit fields `level`, `xp_earned` and `damagers` after `kills`, in the digest; a pack's `level` and `xp`; the plan's `levels` and their check (`PlanFault::Level`); `MatchRules.starting_gold`; `rules/experience.rs`; stats at a level.
  - `protocol`: version 4; `levels` after `techs`; `starting_gold` in the lobby settings; the `level` reason.
  - `session`: `DraftEdit::BuyLevel`; the match, the replay stepper and the boards record experience once per verified round.
  - `ai`: levels before techs (`levels.rs`).
  - Outside the four crates: `settings` and `ui` for the lobby's Starting gold row; `render` reads stats at the unit's level; `harness` replays experience; test values in `game`, `gamelog`, `harness`, `ui`, `render` for protocol 4 and the 100 gold.
- Player-facing: 3 rows in `patch-notes/2026-12-19-1400-package-48-levels-and-experience.md` (Match, Units, Online)
- Compatibility: `sim`, `protocol`, `match-file`, `settings` (the lobby table gains a key), `events` (`plan_invalid` gains the reason `level`), `report` (the battle state's new fields).
- Verified: the gate (`SPECS.md` 13.8), Linux: fmt and clippy pass; 2,870 passed, 0 failed, 2 ignored. `python3 context/check.py` passes. The second reader ran the bench against the base: budgets 1 to 4 and 10 to 13 within noise (budget 13: 9.93 ms against 9.87 ms). Not run: Windows; the lobby's Starting gold row on screen; `golden_digests.py` (the digests change, as declared).
- Open: Q371 (budget 9 and the size of a round plan) waits on treemom. Left for other packages: the Level up button and "Not enough XP" (50); `mech-harness xp`, a starting-gold flag for `play`, suite levels, `third-1` (52); the kind and tech ranges of protocol version 4 (46, 53); Poison and Burn kills must pass through `deal_damage` to give experience (49).

## Readings

| Where | Reading |
| --- | --- |
| 7.2, 13.3, 12.11 | `starting_gold` is the last field on the wire, in the match file and in the lobby table. |
| R8.22 | The check of `levels` runs after the techs and before the gold, as a step between 4 and 5; a pack named there must have been placed in an earlier round. |
| 8.12 | The AI draws once a round for each pack that can level and that it can pay for with the gold it has left, and buys on the first of two. |
| R17.7 | A pack's level is a `u32`; a unit's level stops at 255 and its HP at the largest fixed-point value; neither can be reached in a match. |
| 6.5 | A levelled kind's stats are worked out from the header's techs and the unit's level, both in the digest, and are not written again. |
| 13.2 | `plan_revealed` and `match_started` gain no field; 17.11 names only the new reason. |

## Second reading

Nothing that had to be fixed: the spec move is faithful, example 21 recomputed by hand matches its test, and experience is recorded once per verified round on every path, copies left out.
Fixed after it: the session's test of AC90 now levels a pack of this round and, in a second test, a pack without the experience; a stale sentence of 4.4; the AI rule's "gold it has left"; R8.21's layout; the budget test's comment.
Left as it is: units are cloned where they were copied (attacks, projectile contacts), which the bench does not show today but grows with the list of damagers.

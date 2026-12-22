# Package 76: the Summoner and the Thrall

- Branch: `claude/project-thread-tg4o1z`. PR: https://github.com/Sun-flow/mech-game-ddev/pull/192 (draft).
- State: built in `sim`, `protocol` and `session` (R21.12 to R21.15, R21.19); read by a second agent, its findings fixed; `main` merged in after packages 73 and 65.
- Next action: once 0.7.0 is tagged, merge `main` in, make the closing commit and mark the pull request ready.
- Sim: yes
- Numbers: none.
- Stopgaps for package 78: `render` look rows for the Summoner and the Thrall are stand-ins (`UNWRITTEN_ROWS`), `look_table` stays at 15; `ui` offers fifteen kinds (`OFFERED_KINDS` in `base/pieces.rs`: Draft/ban, shop, guide, feedback form), has names for both kinds, tile texts for techs 48 and 52 from section 12.3, letters "SL", the role word "summons"; no guide texts.
- Stopgaps for package 79: `ai` never buys the Summoner (`NOT_BOUGHT_YET` in `packs.rs`); `sim` gives it the Support role, row depth 180 and counters of 0; `harness` balance: `mixes`, `matrix` and `techs` already field the Summoner, so their runs differ from older ones; a line of 1, short names "Sum" and "Thr", and reads a Thrall's techs from the Summoner; the sandbox pin in `game` sets Summoner packs to 0.
- Still to meet: package 74 (its unit fields go before `summon_ticks`); package 67, whose stat cards must change the Thrall's row too (R21.13); header fields of section 20 go before `spawns`; package 77 puts `essence` and `acid_ticks` between `summoned` and `copied`, replaces placeholders 49 to 51, and must add a stats row for a copy's kind and level (`stats_at` falls back to level 1) and settle that a Summoner copied in step 8 counts down in that same tick.
- Tried and ruled out: sixteen kinds on the screens before package 78.
- Waiting on treemom: P76.1 to P76.8. The pull request must not merge before 0.7.0 is tagged (`SPECS.md` 21.12).
- Last verified: `cargo fmt --check`, clippy with `-D warnings`, `cargo test` (3,627 passed, 0 failed, 2 ignored) on the merged code, 2026-12-22.

# Package 76: the Summoner and the Thrall

- Branch: `claude/project-thread-tg4o1z`. PR: not opened yet.
- State: built in `sim`, `protocol` and `session` (R21.12 to R21.15, R21.19), with `main` merged in after package 73; the gate passes.
- Next action: the second reading of the diff, then a draft pull request.
- Sim: yes
- Numbers: none.
- Stopgaps for package 78: `render` look rows for the Summoner and the Thrall are stand-ins (`UNWRITTEN_ROWS`), `look_table` stays at 15; `ui` offers fifteen kinds (`OFFERED_KINDS` in `base/pieces.rs`: Draft/ban, shop, guide, feedback form), has names for both kinds, tile texts for techs 48 and 52 from section 12.3, letters "SL", the role word "summons"; no guide texts.
- Stopgaps for package 79: `ai` never buys the Summoner (`NOT_BOUGHT_YET` in `packs.rs`); `sim` gives it the Support role, row depth 180 and counters of 0; `harness` balance has a line of 1, short names "Sum" and "Thr", and reads a Thrall's techs from the Summoner; the sandbox pin in `game` sets Summoner packs to 0.
- Still to meet: package 74 (its unit fields go before `summon_ticks`); the cards (R20.19 for the Thrall's row, the header's fields before `spawns`, budget 9 at 700: P76.7); package 77 puts `essence` and `acid_ticks` between `summoned` and `copied`, and replaces placeholders 49 to 51.
- Tried and ruled out: sixteen kinds on the screens before package 78.
- Waiting on treemom: P76.1 to P76.7. The pull request must not merge before 0.7.0 is tagged (`SPECS.md` 21.12).
- Last verified: `cargo fmt --check`, clippy with `-D warnings`, `cargo test` (3,540 passed, 0 failed, 2 ignored) on the merged code, 2026-12-22.

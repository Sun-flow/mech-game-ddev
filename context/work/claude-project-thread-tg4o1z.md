# Package 76: the Summoner and the Thrall

- Branch: `claude/project-thread-tg4o1z`. PR: not opened yet.
- State: built in `sim`, `protocol` and `session` (R21.12 to R21.15, R21.19); the gate passes. Not closed.
- Next action: the closing commit and a draft pull request, once treemom says so; then merge `main` when packages 73 and 74 are in.
- Sim: yes
- Numbers: none.
- Stopgaps for package 78: `render` look rows for the Summoner and the Thrall are stand-ins (`UNWRITTEN_ROWS`), `look_table` stays at 15; `ui` offers fifteen kinds (`OFFERED_KINDS` in `base/pieces.rs`: Draft/ban, shop, guide, feedback form), has names for both kinds, tile texts for techs 48 and 52 from section 12.3, letters "SL", the role word "summons"; no guide texts.
- Stopgaps for package 79: `ai` never buys the Summoner (`NOT_BOUGHT_YET` in `packs.rs`); `sim` gives it the Support role, row depth 180 and counters of 0; `harness` balance has a line of 1, short names "Sum" and "Thr", and reads a Thrall's techs from the Summoner; the sandbox pin in `game` sets Summoner packs to 0.
- When `main` is merged in: tech placeholders 41 to 47 give way to 73's and 74's rows; an Undying fall must not call `spawn_died`, and a reviving or intangible Summoner's timer needs its rule; R21.2's order of amounts with Soul Link's armour; cards for the Thrall's row (R20.19) and the header's fields after section 20's; package 77 puts `essence` and `acid_ticks` between `summoned` and `copied`, and replaces placeholders 49 to 51.
- Tried and ruled out: sixteen kinds on the screens before package 78.
- Waiting on treemom: P76.1 to P76.6. The pull request must not merge before 0.7.0 is tagged (`SPECS.md` 21.12).
- Last verified: `cargo fmt --check`, clippy with `-D warnings`, `cargo test` (3,494 passed), 2026-12-22.

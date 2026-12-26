# The card balance pass: Elite and 27 other cards, and burning at 30 a second

- Date and who: 2026-12-25 and 2026-12-26, Claude (Fable 5.2; tests by two Fable agents at medium effort; read a second time by Opus at high effort in a session of its own) for treemom
- PR and branch: not opened when this was written (the pull request links this entry), `claude/project-thread-34vl4v`
- Input: treemom, 2026-12-25: "let's do a quick balance pass on the outlier reinforcement cards, like elite"; her answers on the page "Card balance: the numbers that miss" and in the project thread ([note](../decisions/2026-12-25-card-balance-pass.md)); decisions A254, A255; her choice of 2026-12-26 on burning at the longer pace, A256.
- Changed:
  - `SPECS.md`, in commits before the code: R20.19's table and its examples; R8.11, R8.12, R8.14 and R20.21 (Last Stand, shields, Field Repairs, Attrition Doctrine); R20.27, R20.28 and R20.30 (mark, chill, the variants); R20.11 to R20.13 and R20.16 (Investment, costs, Elite); sections 12.3, 12.4, 12.17, 12.18 and 12.19; worked examples 23 and 25.
  - `sim`, data: `data/cards.rs` (costs, first rounds, `OpenTo::MeleeKinds` and `ExtendedKinds`), `card_effects.rs`, `card_economy.rs`, `constants.rs`, `card_worth.rs`, `tech_worth.rs`.
  - `sim`, rules: `attack/variants.rs`: Concussive Blows chills, Shock Hammer freezes each unit its blow reaches every second attack, Static Barrier chills each third tick, Incendiary Shells sets the units its shell hits burning.
  - `ui`: the card texts of `base/card_texts.rs` and the Build screen's burn line.
  - Tests of `sim`, `ai`, `session`, `harness` and `ui` recomputed, with new ones for each new rule; seeds picked again in `session/tests/support/gold_cards.rs`, `leavers.rs`, `match_flow.rs` and `harness/tests/cards.rs`, `leavers.rs`, `cards_command.rs`, as the offers' cards changed rounds.
  - `context/`: P72.1 to P72.19 answered and `open-questions/P72.md` gone; the balance entry; `design/balance-testing.md`, "After the balance pass".
  - `patch-notes/2026-12-23-0935-card-small-fixes.md`: its row no longer says Elite's packs cost 50% more.
- Player-facing: `patch-notes/2026-12-25-1115-card-balance-pass.md`: burning takes 30 damage a second. The cards are in no released version.
- Compatibility: sim
- Verified (Linux, 2026-12-25, and again on 2026-12-26 after A256): `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass.
  `cargo test --workspace --no-fail-fast`: 4,225 passed, 0 failed, 2 ignored.
  `python3 context/golden_digests.py`: 271 lines changed, passed as the branch changes the simulation. `python3 context/check.py` passes.
  `mech-harness balance` for each changed card in round 5, and `balance techs`: the tables of [balance-testing.md](../design/balance-testing.md) and sections 12.18 and 12.19; files kept as `balance/cards-2026-12-25/after-pass/`.
  Not run: a match of the AI levels against each other with the new card table (`mech-harness ladder`), and nothing was seen in the running game.
- Open:
  - Battles become about twice as long (A253, on another branch). Every card was measured once on that pace with the two branches together (`balance/cards-2026-12-25/longer-pace/`; the rows that miss are in balance-testing.md), which gave A256; the tables of 12.18 and 12.19 are still to be filled again on that pace before 0.7.0; whichever of the two branches merges second takes `main` and measures.
  - A256 was built after the second reading and after PR 215 had merged this branch: that branch takes this one again.
  - Ours in A254 and A255, hers to change: the first rounds, the freeze numbers, Incendiary Shells' burn on a hit, "melee kinds", and Investment's worth to the AI (Rounds 60).
  - Mass-Produced still loses about 400 gold of army value at 25%, by her choice; the AI never takes it.
  - Static Barrier (50 ± 33 for 50) and Field Repairs (51 for 200) stay under their targets on today's battles.
  - `OpenTo::RangedKinds` is used by no card now.
  - The game version is still 0.6.1: it must be raised before a build with this change reaches players.

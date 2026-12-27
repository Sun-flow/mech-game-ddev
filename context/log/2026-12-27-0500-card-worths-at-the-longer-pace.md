# The AI's card worths filled again at the longer pace

- Date and who: 2026-12-27, Claude (Fable 5.2; read a second time by Opus at high effort in a session of its own) for treemom
- PR and branch: not opened when this was written (the pull request links this entry), `claude/project-thread-34vl4v`
- Input: the open point of the card balance pass ([log](2026-12-25-1115-card-balance-pass.md)): section 12.18 was measured at the old pace; decision A259.
- Changed:
  - `SPECS.md` 12.18, in a commit before the code: the Army and Kind rows.
  - `sim` (data only): `data/card_worth.rs`, with `tests/card_worth.rs` comparing the two.
  - `ai`: the hand-worked worths of `src/cards.rs` and `tests/cards.rs` recomputed.
  - `context/design/balance-testing.md`: "At the longer pace", the measured table.
- Player-facing: none. Medium and Hard choose other cards than before; the cards are in no released version.
- Compatibility: none. A match file with AI players from an unreleased build before this one no longer verifies, because `verify` makes the AI's plans again.
- Verified (Linux, 2026-12-27): `cargo fmt --check` passes; `cargo test -p sim --test card_worth` and `cargo test -p ai` pass after the second reading's changes; `cargo test -p session -p harness`: 750 passed, 0 failed, before them (Toxic Swarm then went from nothing to Kind 3). The whole suite is left to CI (treemom, 2026-12-26).
  `python3 context/golden_digests.py`: OK, the lines match the base's. `python3 context/check.py` passes.
  `mech-harness balance` in round 5, 17 suites: the table of [balance-testing.md](../design/balance-testing.md); files kept as `balance/cards-2026-12-27/`.
  Not run: `mech-harness ladder` with the new table.
- Open:
  - Cards worth less than their cost in round 5 at this pace, hers to change: Attrition Doctrine (34), Field Repairs (117), Corrosive Darts (116) and Toxic Pulse (144) for 200; Toxic Swarm (44) and Incendiary Shells (74) for 100; Frost Bolts (21) and Static Barrier (30) for 50. Free and under the skip's 50: Forced March (2), Hunter's Mark (33), Concussive Blows (22). More than twice their cost: Toxic Canisters (389 for 100), Flame Lance (216 for 100), Improved, Rapid, Tracer Rounds, Scorch Flak.
  - The Gold and Rounds rows (drops, economy) were not measured again: they come from prices and from what the AI buys.

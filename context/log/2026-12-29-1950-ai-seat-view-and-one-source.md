# A view of its own seat for the AI; one source for each piece of data (CQ17)

- Date and who: 2026-12-29, Claude (Fable 5.2) for treemom
- PR and branch: opened with this entry, `claude/project-thread-2nxi8c`
- Input: treemom, project thread, 2026-12-27 13:06 UTC (the AI being handed the whole match state is worth looking into) and 2026-12-29 19:42 UTC (the whole repo follows source, then lookup: [decision](../decisions/2026-12-29-one-source-everything-else-reads.md))
- Changed: `crates/ai/src/seat.rs` (new: `SeatView`, the match as one seat may know it: its own player, the round, the arena and its own seat's row, the bans, the host's settings, the round's offer, and the rules of `sim` that check this seat); `ai::plan_round` keeps its signature and makes the view at once, and the card choice (`cards.rs`), the purchases (`packs.rs`), the placer (`placer.rs`, `placement.rs`, `field.rs`) take it in place of the match state; `Opponent::of_round` stays the one reader of another player (R19.5); `crates/ui/src/base/pieces/boards.rs`: `choose` takes the match ID; CQ17 in `definition-of-done.md` and `deliverables/prototype.md`
- Player-facing: none
- Compatibility: none
- Verified: `cargo test -p ai -p session -p harness` passed (563 tests, 0 failed); `python3 context/golden_digests.py`: the 2722 lines match the base's, so every recorded AI match plays out the same; `cargo clippy --all-targets --locked -- -D warnings` and `cargo fmt --all --check` clean; `python3 context/check.py` passes. The whole gate is GitHub's (A259).
- Open: of the 24 helpers of `crates/ui` that take the match view, one read a single value; the others read names, colours and standings through it and were left. Next on CQ17, not in this pull request: one match view per frame in `crates/game`, the field's pack list and the buying position in the planning picture, the pack total of a card, the deploy zone lookup.

# Cleanup follow-ups, Q287: one stepper rebuilds a match for the game's replay and the mismatch report's re-run

- Date and who: 2026-12-13, a Claude Fable 5.2 agent at high effort as writer, Claude Opus 5.5 at high effort as second reader, and a Claude Fable 5.2 session for the record, for treemom
- PR and branch: see the pull request of `claude/project-thread-ra550j`
- Input: treemom's answer to Q287 on the cleanup proposals page ([decision note](../decisions/2026-12-13-cleanup-proposals.md)): one stepper for the game's replay and the mismatch report's re-run, the harness keeps its own.
  It was first built before package 44 and written again on top of it, since package 44 changed the match file (pairs and players out, A134) and the replay of the larger modes.
- Changed: `SPECS.md` first: 5.1 (the `session` row) and 13.3 ("One stepper").
  - `crates/session/src/replay.rs` and `replay/battle.rs`: `Stepper` applies the ban lists, each round's gold and plans, a round robin's pairs, the players of an attempt's `out`, builds the battle or the boards, counts a finished attempt and applies `out_at_end`; `BattleRun` holds the ticks, the ticks at which a digest is due and the `--debug-corrupt` fault.
  - `crates/session/src/report/rerun/`: the re-run drives the stepper; `round_robin.rs` and `ticks.rs` are gone and `rebuild.rs` lost its copy of the rules.
  - `crates/game/src/tools/replay.rs`, `replay/boards.rs`, `runner.rs`: the replay drives the stepper, and `Runner::of` takes a `BattleRun`. Charts, the "went out on life points" notes and a round robin's shown board stay in `game` as presentation.
  - `crates/harness/tests/stepper_cross_check.rs`: a played duel, a free-for-all and a round robin, both leaver fixtures and a hand-made file go through the stepper and through `mech-harness run`, compared line for line.
  - The match flow's overlay match line and Result status line are each one shared function.
- Player-facing: none
- Compatibility: none.
  Nothing on the wire, in a match file or in a digest changes.
- Verified: on Linux on `main` at `d38684f` (groups 3 to 5 merged): `cargo fmt --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` pass; `cargo test --workspace --locked`: 2,734 passed, 0 failed, 2 ignored; `python3 context/golden_digests.py`: OK, 906 lines, unchanged; `python3 context/check.py`: OK.
  - The existing tests of the game's replay, package 44's leaver tests among them, and of `tests/report_rerun.rs` pass unchanged; the three unit tests of `rerun/rebuild.rs`, which tested private functions that are gone, are stepper tests now.
  - Second reading (Opus at high effort): nothing that must be fixed; each caller and mode walked against the code before. Its small points are applied: the spec paragraph's lines and wording, the doc of `Stepper::match_status`, two test comments.
  - Not run: Windows; a replay watched on screen after the change; two machines.
- Open: what differs from before, none of it reachable with a file or a request that a session makes:
  - In the re-run of a round robin, a player with no plan in a round is put out at the start of that round, as 16.9's "as a replay does" says; before, only the request's `out` list did that.
  - A counted earlier round in a re-run also records pack statistics, which no battle reads.
  - In the game's replay the refusal of a round-robin round with an attempt and no pairs comes after the round's plans are applied instead of before; both end in the same broken-file state.
  - `Stepper::match_status` is the worst status counted, which is section 13.7's line only when a caller counts one attempt a round, as the game's replay does.
  - The game still works out `counted_units` and `board_result` per board for its chart, which the stepper also does; the results are equal.
  - `corrupt_if_due` stays public in `session::match_flow` though only session's own tests name it from outside.

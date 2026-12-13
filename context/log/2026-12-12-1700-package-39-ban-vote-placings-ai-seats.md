# Package 39: the ban vote, placings and AI seats in an online match

- Date and who: 2026-12-12, written by a Fable agent at medium effort, read by an Opus agent at high effort, closed by the thread "Build the larger battles modes".
- PR and branch: see the pull request of `claude/project-thread-xekqve`.
- Input: treemom's message of 2026-12-12 starting packages 37 to 44 (`SPECS.md` 16.11, row 39).
- Changed:
  - `crates/protocol/src/hash.rs`: `ai_nonce` (`mgd/ainonce/1`) and `ban_order_seed` (`mgd/bans/1`).
  - `crates/session`: `match_flow/flow/vote.rs` (R16.10, `ban_vote`, public), `placings.rs` (R16.11), `lobby.rs` (`AI_NAMES`, `add_ai`, `remove_ai`), commands `AddAi` and `RemoveAi`; AI seats online commit on every client with `ai_nonce`, lock in after the last person, are never late and send no digests; outs recorded as `Player::went_out`; placings written to `match_ended` and the match file; the mismatch re-run applies the vote.
  - `crates/harness/src/replay.rs`, `crates/game/src/tools/replay.rs`: replays apply the vote, not every named kind.
  - `SPECS.md` 16.4, 16.6, 16.7: no draw for place 0 in the shuffles; the AI nonce's attempt is always 0; an added AI takes the lowest free colour, is ready, and clears no `ready`; a match with no winner shares first place among the players still in; a duel is placed by the round-robin rule.
- Player-facing: none yet (no screen adds AI seats or shows placings).
- Compatibility: none for duels: banned sets, digests and golden digests unchanged. `match_ended` and the match file now hold placings for duels too (package 38 had left them empty).
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked` 2,479 passed, 0 failed, 2 ignored; `python3 context/golden_digests.py` matches; `check.py` passed. Linux only; Windows by CI.
- Open:
  - The `SPECS.md` commit came after the code, as the readings surfaced while writing and in the second reading; treemom to confirm them.
  - A client that loses the host treats AI seats as gone too (7.6), so it wins; this writes `connection_lost` events for AI seats.
  - No test covers an online match where every person is out and two AI teams remain.
  - No session command changes the layout in a lobby (16.5) or removes AI seats beyond the new layout's seats; package 43 needs it.
  - For 40: `Match::standings()` gives every player 0 points until package 40 fills them. For 43: the Ban reveal marks every named kind banned (`draft_ban.rs`); read `state.banned` instead. "How they went out" is not in any view yet. The offline vs-AI three layouts are not built (need 40 and 41).
  - No replay test covers a vote over more than 4 kinds.

# Package 41: the round robin

- Date and who: 2026-12-13, written by a Fable agent at high effort, read by an Opus agent at high effort, findings fixed by a Fable agent at medium effort, closed by the thread "Build the larger battles modes".
- PR and branch: see the pull request of `claude/project-thread-xekqve`.
- Input: treemom's message of 2026-12-13 01:04Z, "let's begin on 40 and 41" (`SPECS.md` 16.11, row 41).
- Changed:
  - `SPECS.md` 13.4, 16.3, 16.5, 16.9 (two commits before their code): what "fought" means; when the copy is drawn; no N in a board seed for a player with no plan; a `Digest` judged per board and ignored from an out player; `digest_received` and `battle_ended` gain `board`; report files `mismatch-XXXXXXXX-rN-aM-bB.json` in a round robin; the match file's round digest over the boards (`mgd/round/1`); the re-run is handed the round's pairs and the players out at board creation; the limit of a match-file replay (below).
  - `crates/protocol`: `pairs_seed`, `board_seed`, `round_digest`; `board` on two events; `report_file_name` takes the board.
  - `crates/gamelog`: writes the board, names reports by board, the Feedback report list reads `-bN`.
  - `crates/session`: new `match_flow/flow/round_robin.rs` (R16.4 to R16.6 pure rules), `robin.rs` (pairing at build start, the view), `fight/boards.rs` (running and settling every board, R16.7, R16.8), `view/round_robin.rs`, `report/rerun/round_robin.rs`; per-board digests in `online/`; AC75 and AC76 tests.
  - `crates/game/src/worker.rs`: `Job::Report` boxed (clippy, larger request).
- Player-facing: none yet (no screen offers the round robin; package 43).
- Compatibility: `events` (`board` on `digest_received`, `battle_ended`); `report` file names in a round robin only. Duels unchanged; golden digests unchanged.
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked` 2,515 passed, 0 failed, 2 ignored, after merging the cleanup pass; `python3 context/golden_digests.py` matches; `check.py` passed. Linux only; Windows by CI. AC75 measured the host's busiest second at 14,294 bytes of the 16 KiB limit at 1x.
- Open:
  - For treemom: a replay of a match file cannot recover a round's pairs when a player went out during its build phase after pairing, and every later round can then differ; fixing it needs the match file to record each round's pairs or outs (a format change).
  - The host is not throttled to 16 KiB/s; jitter, chat or 4x speed could pass it.
  - Detail and presentation events are for the local player's own board only. No command opens a lobby on `rr-8`, and no offline round robin against the AI exists yet (package 40 owns the layout command).
  - For 44: a replay must pair and build boards as `report/rerun/round_robin.rs` does; `rr8-4000` builds its boards by hand.

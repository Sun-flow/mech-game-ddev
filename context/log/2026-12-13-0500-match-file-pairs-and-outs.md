# The match file records each round's pairs and who was out (A134)

- Date and who: 2026-12-13, written by a Fable agent at medium effort, read by an Opus agent at high effort, closed by the thread "Build the larger battles modes".
- PR and branch: see the pull request of `claude/project-thread-xekqve` (with package 44).
- Input: treemom's choice on a decision card, 2026-12-13 04:23Z ([decision note](../decisions/2026-12-13-match-file-pairs-and-outs.md)).
- Changed:
  - `SPECS.md` 13.3, 13.4, 16.9 and A134: `FileRound.pairs` (a round robin's pairs), `FileAttempt.out` (slots out when the attempt's battle or boards were created, every mode), `MatchFile.out_at_end`; decoder checks; replays use them; `verify` reports a player the replay has out that `out_at_end` does not list.
  - `crates/protocol/src/match_file.rs`; `crates/session` record writes the fields; the re-run outside a round robin reads `out`; harness and game replays use the file's pairs and outs (`PairingHistory` is live-only).
  - Tests: session scenarios with leavers (`tests/support/leavers.rs`) in a free-for-all and a round robin, used by session and game tests; the harness reads their files from `crates/harness/tests/fixtures/`, which a session test keeps equal to the live matches (`MECH_WRITE_FIXTURES=1` writes them again, needed after a version raise or a match-file change).
  - `context/deliverables/final-review.md` section G: the replay caveats removed.
- Player-facing: one row in `PATCH_NOTES.md`.
- Compatibility: `match-file` (version-2 files written before this change no longer decode; 0.3.0 files were already refused).
- Verified: `cargo test --workspace --locked` 2,612 passed, 0 failed, 2 ignored; fmt, clippy clean; golden digests 906 lines match; `check.py` passed.
- Open:
  - For treemom, found by the second reading and older than this change: a player who locks in and then surrenders before the reveal may still reveal; `resolve` waits only for players still in, so clients can disagree on whether that plan is applied, giving different seeds. Needs a rule (ignore commits and reveals from players out at resolve) and a fix.
  - `out_at_end` is our reading for treemom: without it a surrender during the last battle of a match decided on LP replays as no decision.
  - No test has a player leave on the Result screen between attempts, or a round-robin attempt 1 with a leaver. `verify` trusts the file's pairs and does not work R16.4 out again; it does not check the file's placings. The game replay shows a mid-match surrender as out without "surrendered in round n".

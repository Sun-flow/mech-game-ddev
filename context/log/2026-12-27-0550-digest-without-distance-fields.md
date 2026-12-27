# The state digest leaves out the distance fields

- Date and who: 2026-12-27, Claude (Fable 5.2) for treemom
- PR and branch: https://github.com/Sun-flow/mech-game-ddev/pull/219, `claude/project-thread-2nxi8c`
- Input: treemom, decision card, 2026-12-27 05:24 UTC: "Leave them out, in 0.7.0" ([decision note](../decisions/2026-12-27-digest-without-distance-fields.md))
- Changed: HR9 in `definition-of-done.md`; `SPECS.md` 6.5 and R6.26 (A264); `crates/sim/src/state/digest.rs` (`write_state_bytes` no longer writes the fields; its tests count 4 bytes fewer for a bare state and check that a change to a field changes no byte)
- Player-facing: none
- Compatibility: `sim`: no battle plays differently, but every digest, result code and golden digest has another value, so a build with this change and one without disagree on every digest, and a match file recorded before it does not verify after it
- Verified: `cargo test -p sim -p protocol` passed (1,272 in `sim`'s library); `cargo clippy -p sim --all-targets` clean; `mech-harness run` on two match files recorded before the change (a duel of 6 rounds, `ffa-4` of 5) prints the same results, life points and round ends before and after, with other digests; `mech-harness play` then `verify` on a new file passes; `mech-bench`: budget 4 reads 0.117 ms in place of 0.42 ms on `duel-2000`. The whole gate is GitHub's (A259); its golden digest comparison differs from `main` on every line, as `Sim: yes` in the work file said it would.
- Open: the gain is small while every field is still filled every 6 ticks (a 6-round duel of AI players 2.7 s to 2.4 s); with the fields filled only when read (branch `claude/project-thread-4nuqiy`) the digest was 68% of that match. That branch's field writer for the digest is then deleted, by whichever merges second.

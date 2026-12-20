# Package 52: the harness for playtest 2, the golden scenario and the balance measurement

- Branch: `claude/project-thread-k76unc`. PR: not opened yet.
- State: the spec text is moved (sections 9.3, 13.5, 13.8; a note with the readings in 17.11) and the code is built: levels and the flank in suite files, the `melee` reference army, the Echo checks in the counter suite, `mech-harness xp`, `play --starting-gold`, the golden scenario `third-1`, and `golden_digests.py` leaving out a scenario its base does not list.
  The balance suites were run on the finished code; their reports and `summary.md` are outside the repository, in the project files under `balance/playtest-2-build-2026-12-20/`.
  No game number was changed.
- Next action: treemom reads the numbers that miss their targets on a decision page made from that summary; then the close-out: log entry, the file in `patch-notes/`, this file deleted.
- Sim: no
- Numbers: none
- Tried and ruled out: the flank at 0, 100, 200, 400, 600 and 900 beyond the lines: `berserker-v-artillery` fails at every distance (0% to 25%, against 45% in the front line); with the Berserkers in the middle line, behind their Sentinels, it passes (79%, 67% lost).
- Waiting on treemom: the readings in `SPECS.md` 17.11; the numbers that miss their targets.
- Last verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (3,075 passed, 0 failed, 2 ignored), `python3 context/check.py` and `python3 context/golden_digests.py` (the 1,091 older lines match, `third-1` is new), Linux, 2026-12-20; the third-milestone lines of `deliverables/final-review.md` hold the rest.

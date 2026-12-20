# Package 52: the harness for playtest 2, the golden scenario and the balance measurement

- Branch: `claude/project-thread-k76unc`. PR: not opened yet.
- State: the spec text is moved (sections 9.3, 13.5, 13.8; readings in 17.9 and 17.11) and the code is built: levels and the flank in suite files, the `melee` reference army, the Echo checks, `mech-harness xp`, `play --starting-gold`, the golden scenario `third-1`, and `golden_digests.py` leaving out a scenario its base does not list.
  A second reading's findings are fixed: the flank's distance, an error for a flank pack with no place, `xp` tests worked by hand, `third-1`'s tech levels, the Seeder's dash on the Draft/ban screen.
  The balance reports and `summary.md` are outside the repository, in the project files under `balance/playtest-2-build-2026-12-20/`.
  No game number was changed.
- Next action: treemom reads the misses on a decision page made from the table at the top of that summary; then the close-out: log entry, the file in `patch-notes/`, this file deleted.
  AC96's reports before and after go in the pull request's description, as `context/balance/README.md` step 0 says; none is committed.
- Sim: no
- Numbers: none
- Tried and ruled out: the flank at 0 to 600 beyond the lines: `berserker-v-artillery` fails at every distance (16% to 25%, against 45% in the front line); in the middle line it passes (79%).
  The `techs` suite's base armies for the Echo and the Seeder lose every battle, so a survival tech reads 0 there: measure those two on a mixed base (`mixed-base-tables.md`).
- Waiting on treemom: the readings in `SPECS.md` 17.9 and 17.11; the numbers that miss their targets.
- Last verified: `cargo fmt --check`, clippy, `cargo test -p harness` and `-p ui`, `check.py` and `golden_digests.py`, Linux, 2026-12-20; the whole workspace last at `d8ba74c` (3,075 passed).

# Package 65: the base of the reinforcement cards

- Branch: `claude/project-thread-x1acr6`. PR: not opened yet.
- State: built and committed on the branch, with `main` merged in (package 55) and the second reader's points applied; not pushed, no pull request, no closing commit.
  `SPECS.md` holds the rules of row 65 in sections 4.4, 7.2, 8.9, 9.3, 12.17, 13.2, 13.3 and 16.9; the code is in `sim` (the card table, `rules/cards/`, the plan's fields and step 0, `paid`), `protocol` (version 7, the settings, the plan's bytes, the seeds, the events, `out_at_build`), `session` (the offer in the live match and the stepper, the draft's card edits), `settings`, `gamelog`, `ui` (the remembered setting) and `harness` (its own replay).
  The plan check's later steps read the player as step 0 leaves them (`player_for_plan`, `sells_per_round`, `check_placement_for`), for packages 66 and 69.
  Four readings wait in `context/open-questions/P65.md`.
- Next action: run the gate, `check.py` and `golden_digests.py` on the final tree if not yet reported; then the closing commit (log entry, patch note, this file deleted, `status.md` and `notes.md`), push and open the pull request.
  Packages 66 to 69 fill in the files of `crates/sim/src/rules/cards/`, one per category; until package 71 no lobby row shows the setting, so every match has the cards on.
- Sim: no
  The battle result for the same battle inputs does not change; plan checking and the match state do.
  `python3 context/golden_digests.py` shows the digests equal to the base's.
- Numbers: none
- Tried and ruled out: nothing yet.
- Waiting on treemom: the four rows of `context/open-questions/P65.md`, each built as its default.
- Last verified: `python3 context/check.py` passes on `main` at `0a86cb4`, 2026-12-22.

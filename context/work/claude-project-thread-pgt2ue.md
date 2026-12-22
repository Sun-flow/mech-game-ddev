# Package 58: stat cards in the info box and the Units guide

- Branch: `claude/project-thread-pgt2ue`. PR: not opened yet.
- State: built and tested; not pushed past the claim, no pull request, no log entry or patch note yet. Readings: P58.1 (where a card stands, and that it opens at once), P58.2 (the heading "Attacks per second").
- Next action: a second reading of the diff, then the close-out: the log entry, the file in `patch-notes/`, the pull request.
- Sim: no
- Numbers: none
- Tried and ruled out: the card at the box's foot where a tile's card stands (the two would cover each other when a tile has the keyboard focus); a test file beside `build/tests.rs` cannot reach that file's private driver, so `build/tests_stat_cards.rs` uses the shared harness; the count of the Build texts in `build/tests.rs` had to change, one line.
- Waiting on treemom: nothing
- Last verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -p ui` (565 passed, 0 failed), the whole `cargo test` (3,259 passed, 0 failed, 2 ignored), `python3 context/check.py`; seen on a virtual display, 2026-12-22

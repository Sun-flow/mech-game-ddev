# The duel AI's made-up name, and unused code removed (A136, Q290)

- Date and who: 2026-12-13, the thread "Name the AI and remove unused code" (Opus, high effort; Standard tier, so the tests are the review).
- PR and branch: see the pull request of `claude/project-thread-1w1o24`.
- Input: treemom in the project thread, 2026-12-13 10:32 UTC: "lets do names, and remove any unused or deprecated code" ([decision note](../decisions/2026-12-13-ai-name-and-unused-code.md)).
- Changed:
  - `SPECS.md` 4.3, 10.3 and 16.4, `SPECS-decisions.md` A136: the AI of a duel against the AI takes a made-up name like the AIs of larger matches, skipping a name the player holds.
  - `session` lobby: `free_ai_name` gives the first free name of `AI_NAMES` to an online host's added AI and to every AI against the AI, the duel's included; `against_ai` seats its AI through `seat_ai_opponents`.
    Tests changed in `ai_seats.rs`, `lobby_layout.rs` and `match_flow.rs` (the AI is now "Anvil"), and one added: a player named Anvil plays Bastion.
  - `ui` lobby: the "AI opponent" text and the branch for a nameless AI seat are gone, as no lobby holds one now; its tests check the name and the "AI" mark.
  - `bytemuck` left `SPECS.md` 2.2 and 5.1, the root `Cargo.toml` and the workspace test's tables (`Cargo.lock` never held it).
  - Q290: the "Owned by package" notes, the "Written by package" lines and the Package columns of the `ui` module tables are gone from 42 source files, with the three module-layout tests (`render`, `session`, `ui` `tests/interface.rs`) that read them.
  - `todo.md`: the Q290 item left Later; the box for packages 37 to 44 is ticked, as they are all merged.
- Searched and found nothing more to remove: no item of any crate is used by nothing (a word count of every `pub` item over the workspace, and rustc's own dead-code lint), no text-table entry is unread, every declared dependency is used, no source file is outside the module tree, and `look/` and `release/` are used.
- Player-facing: one row in `PATCH_NOTES.md`.
- Compatibility: none (no layout change; a duel's match file now holds the AI's name where it held an empty one; golden digests unchanged).
- Verified: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test --no-fail-fast` 2,736 passed, 0 failed, 2 ignored; `python3 context/golden_digests.py` 906 lines match; `check.py` passed.
  Not seen on a screen: the lobby's "Anvil" with its "AI" mark is checked by the lobby's tests only.
- Open: `AI_NAMES` gives an AI-only match (harness, bench) no names, as before.

# The Build screen follows treemom's answers of 2026-12-11

- Date and who: 2026-12-11, a Claude session (Opus at high effort)
- PR and branch: pull request "Build screen: treemom's answers" (number in its description), `claude/project-thread-i9jowe`, stacked on pull request 65
- Input: treemom's answers on the package 26 pages, recorded as Q122 to Q152 (decision A107, pull request 59)
- Changed: `crates/ui/src/screens/build.rs` and `build/*.rs`: buying by click or Enter (the session drops the pack), the pack panel floats over the field, arrow keys pan unless "Arrow keys move packs" is on, shop items that cannot be bought are faded and say why only when tried, "unbound" in the hint line and tooltips, every edit of a frame sent, no price on tier headings, locked packs selectable and teched, words for "No room in the deploy zone"
- Verified: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (1,760 passed, 1 ignored; 43 Build screen tests), `python3 context/check.py` all pass; nothing run in a real window
- Open: after pull request 67, read kind and pack names and the new default keys from the shared tables

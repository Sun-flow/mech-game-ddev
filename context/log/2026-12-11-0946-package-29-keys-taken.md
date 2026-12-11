# Package 29 follow-up: game honours the keys the interface took

- Date and who: 2026-12-11, Claude (writer Fable 5.2; second reading by Opus 5.5 at high effort, read-only; its findings applied by Opus 5.5), for treemom.
- PR and branch: pull request "Package 29 follow-up: Space and arrow keys act only when no control took them", `claude/project-thread-vdessk` (restarted from main after PR 69 merged), after PR 80 (`UiOutput::keys_taken`) merged.
- Input: package 12's interface change (PR 80), section 12.10 (Q153, Q156) and section 5.4 step 1.
- Changed: `crates/game/src/input.rs`: bound presses of Space and the arrow keys alone wait for the same frame's interface pass and fire only when no focused control listed the key and no text field or menu has the input after the pass (`display.toggle_fullscreen` under a menu that was already open excepted); a held key does not pan while listed. `crates/game/src/core.rs`: settles them after the pass, joining the lists of both passes on a match's first frame. Tests in `input/tests.rs` and `core/tests.rs`.
- Verified: `cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --workspace --locked`: 2,155 passed, 0 failed, 1 ignored; `game` 184 passed. `python3 context/check.py`: passes. Not run: anything with a real window.
- Open: readings in the pull request (a taken press never pans later; the Build field pans from the physical arrows whatever they are bound to; Build opens with focus on the shop, so Space there buys).

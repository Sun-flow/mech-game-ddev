# Package 54: the Build screen after Lock in, the round mark out of the info box, the timer alert

- Date and who: 2026-12-22, an agent session for treemom; written by an agent at medium effort and read by a second, lower-tier model
- PR and branch: [pull request 178](https://github.com/Sun-flow/mech-game-ddev/pull/178), `claude/project-thread-epw2mp`
- Input: `SPECS.md` section 18.13, package 54 (pull request 173, merged by treemom on 2026-12-22, then "begin implementation" in the project thread).
- Changed:
  - `SPECS.md`, in commits before the code: R18.1 into section 10.5 ("Locked in") and 12.10; R18.10 and R18.11 into section 10.1 ("Times", "The timer alert") with their places in 10.4 and 10.5; the `timer_alert` row into 10.9 and 12.11; the round mark out of the info box; section 4.2's Reveal row; a "Moved by package 54" note in section 18.
  - `settings`: the key `timer_alert` in `[interface]`, on by default; the build actions that only show (the grid toggle, the pack stepping) stay active after Lock in, as section 12.10 had it and the code did not.
  - `ui`: the Build screen keeps every part after Lock in, the controls that edit faded, focusable and answering "Locked in"; the info box writes no round; the piece `timer_alert`, on the Build and Draft/ban screens; the Timer alert row on the Settings screen; the test harness records a painted text's opacity and walks disabled stops.
  - `game`, `render`: tests only, and one comment.
  - `context/open-questions/P54.md`: six readings. `context/definition-of-done.md`: UI21 and UI24 point at sections 10.5 and 10.1.
- Player-facing: [patch notes](../../patch-notes/2026-12-22-0320-package-54-locked-build-screen.md): the Build screen after Lock in, the timer alert and its setting, the warning from 0:15, no round in the info box.
- Compatibility: none. The settings file gains a key with a default, and its version stays.
- Verified: `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` clean; `cargo test --workspace --locked` 3,268 passed, 0 failed, 2 ignored before the second reading, and the tests of `ui`, `game` and `settings` again after its fixes, 1,029 passed, 0 failed; `python3 context/check.py` passes. Seen on a virtual screen: the alert in the middle at 0:13 and in the corner from 0:09, the top bar's warning. Not seen: the Build screen after Lock in, since against an AI the battle starts at once and a join does not connect in a cloud session; the half second of the alert's move; the Draft/ban screen's alert. `python3 context/golden_digests.py` was not run: nothing under `sim`, `protocol` or `session` changed, and CI compares the digests.
- Open:
  - The readings P54.1 to P54.6 wait for treemom; P54.6 (this round's packs lose their movable mark at Lock in, as before) is the one closest to her words "all UI in build phase should exist in waiting phase".
  - `session`'s comment on the stage `LockedIn` still says every control is disabled; this package does not touch `session`.
  - The pack's label on the field still names the round until package 57 merges; the text `build.pack_label` goes with it.
  - Packages 56, 57 and 58 change neighbouring lines (`info_box.rs`, the `[interface]` keys and rows); the second to merge merges `main` first.

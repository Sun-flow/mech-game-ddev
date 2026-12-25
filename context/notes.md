# Notes

What a session could not learn from the code, git or a command.
Write an item in the turn you learn it, because sessions end without warning.
Date each item `(YYYY-MM-DD)`, because gotchas go stale as tools change without a commit here.
Only what applies to everyone working here goes here.
A preference stated a second time is marked "(repeated)", and the session proposes to treemom that it become a rule in [setup.md](setup.md).

## Preferences

- The reviewer is named only treemom, in files, commits and pull requests ([decision note](decisions/2026-12-09-reviewer-name.md)). (2026-12-09)
- treemom chose the model for each effort tier; the table is in [setup.md](setup.md) ([decision note](decisions/2026-12-09-effort-tier-models.md)). (2026-12-09)
- A second reading of any work is done by a lower-tier model than the writer: Fable's work is read by Opus at high effort ([decision note](decisions/2026-12-10-second-reader-model.md)). (2026-12-10)
- A package whose agent has failed its own tests twice stops, and treemom decides what happens next; it is never moved up a tier without her word ([decision note](decisions/2026-12-10-before-the-spec-merges.md)). (2026-12-10)
- Reference games are there to learn from: notes on them, in our own words, are welcome.
  What is never committed is anything that belongs to Mechabellum or another owner: files, assets, extracted data (rule 7 in [setup.md](setup.md); treemom, project thread, 2026-12-11). (2026-12-11)
- A question about a change to a screen shows the picture or the lines of code only where that helps the choice (treemom, project thread, 2026-12-10). (2026-12-10)
- Recorded data such as results, logs and match outcomes uses discrete formats wherever possible (clear error codes, tables of booleans), not plain-text descriptions (treemom, project thread, 2026-12-11). (2026-12-11)

## Gotchas

- A cloud session can run the game on a virtual display with software graphics: start `Xvfb :99`, run the game with `DISPLAY=:99` and a `HOME` of its own, click and type with `xdotool`, take pictures with `import -window root` (packages `libxkbcommon-x11-0`, `xdotool`, `imagemagick`, and for the graphics `mesa-vulkan-drivers`, `libegl1`, `libgl1-mesa-dri`).
  That shows looks, layout, flows and log lines.
  The display modes need a window manager (`openbox`): on a bare Xvfb, borderless does nothing and the window has no frame. (2026-12-16)
  Feel (camera, frame times) and budgets 5 to 7 still need treemom's machine, and a join does not connect there: the network policy keeps the transport's discovery host out. (2026-12-13)
- treemom's local clone can hold work that GitHub does not.
  Ask before assuming GitHub is complete. (2026-12-09)
- treemom once merged a pull request in the same minute as a push to its branch, and that commit was left out.
  After any merge, compare `origin/main` with the branch head before assuming everything landed, and never leave a temporary file on a branch that is ready to merge. (2026-12-09)
- A workflow file added on a branch runs on GitHub's runners when its trigger names that branch, and a running job's log cannot be read through the API. (2026-12-09)
- A game started from an agent's desktop app on Windows can see a redirected copy of `%APPDATA%`.
  Start it from Explorer or a plain terminal to read the real logs and settings ([final-review.md](deliverables/final-review.md), Results). (2026-12-11)
- In a shallow clone `python3 context/check.py` reports false commit-order failures.
  Run `git fetch --unshallow origin` first. (2026-12-10)
- Never run `golden_digests.py` beside `cargo test`: it swaps the harness in `target/debug` for the base's. (2026-12-23)

## Conventions

- Definition-of-done IDs use the prefixes listed at the top of [definition-of-done.md](definition-of-done.md).
  Unit tiers are written "tier 1", never as a letter and number, which would look like an ID.
  `check.py` does not scan `brief.md` for IDs, because the brief quotes other projects' numbering. (2026-12-09)
- Every game number lives in the data tables in `crates/sim/src/data/` and in `SPECS.md` section 12, and a test compares the two, so a balance change edits both in the same pull request ([SPECS.md](../SPECS.md) 5.5). (2026-12-11)
- Every player-facing string lives in the text table of `crates/ui`: the `TEXT` of `base/pieces.rs` and of each screen's module (shape in `base/text.rs`), so a new string goes in its screen's `texts!` block, which lists it in `TEXT`, never inline; rustfmt does not format inside the block.
  Debug screens are English only and outside it (`SPECS.md` 5.5, 13.7). (2026-12-12)
- Tests in `crates/sim/src` build units and battles with `crate::testing`; a screen's tests use the driver and `check_screen_with` of `ui/src/base/access/harness.rs`.
  Add to those before writing a helper in a test file. (2026-12-12)
  `session`'s tests take a lone session (`Solo`), seats and plain settings from `tests/support`; a screen's test clicks with the harness's `click`. (2026-12-19)
- The numbers a host can change (`SPECS.md` 4.4: life points, gold, packs, bans, longest battle, points to win) are read from the match state's `rules`, never from `rule_constants()`, whose values are only where a lobby starts (A142). (2026-12-15)
- Ideas ruled out for good: none yet. (2026-12-09)

## Where the code misleads

- egui_kittest lets about 0.75 s pass between two clicks, so a double-click test needs a fresh harness and a larger `input_options.max_double_click_delay`; and an accessibility Click is a "fake primary click": `clicked()` is true, `clicked_by(Primary)` false, so it reads as a keyboard activation (Replays screen, 2026-12-13). (2026-12-13)
- egui's `top_modal_layer()` reports the previous frame, so a check "is a dialog showing?" made in the router (F8, `feedback.open`) sees a dialog one frame late; and `game` carries out the interface's requests at the start of the next frame, before it reads the worker's answers, so a screen must not assume its request and the answer arrive in different frames (package 36 found this as a Feedback screen stuck on "Saving..."). (2026-12-11)

## Hazards

- **Determinism.** `crates/sim` must give the same result bit for bit on every platform, so it uses no floats, no clock, file, network, environment or global, no unordered containers and no threads (`SPECS.md` 6.1).
  `crates/sim/clippy.toml` makes most of these lint errors, but not a file or environment read. (2026-12-11)
- **Golden digests.** They are not committed (A144): CI compares a pull request's digests with `main`'s on each system, and Windows with Linux ([ci.yml](../.github/workflows/ci.yml)); `python3 context/golden_digests.py` does it locally against the merge base.
  A difference passes only when the branch says it changes the simulation (`Sim: yes` in its work file, `sim` in its log entry's Compatibility); otherwise the code is wrong.
  Every player carries every kind's stats in the battle state, so any number, arena or rule change moves nearly every digest. (2026-12-15)
- **Same version, different numbers.** A host compares only the game version text with a joiner's (`SPECS.md` R7.6), so two builds with one version and different simulation numbers can join each other and will disagree on every battle.
  Raise `version` in `[workspace.package]` of the root `Cargo.toml` before a zip with a changed simulation reaches players, and never rebuild a released version from another commit ([releases/](releases/README.md)).
  A change to the match file's layout needs a raised version too: the Replays screen (`SPECS.md` 10.16) tells an older file apart only by its version, and lists one of the same version as "Cannot be read" (2026-12-13). (2026-12-11)
- **Codes that look like IDs.** `check.py` reads a capital letter followed by a number as a definition-of-done ID or a question number anywhere in this folder.
  Playtest entries therefore write severities as `sev1` to `sev4` and testers as `tester-1`; new codes follow that pattern. (2026-12-11)
  A package's open question has a dot and a second number (`P52.1`), which a definition-of-done `P` item never has; written outside a code span it needs its row ([open-questions/](open-questions/README.md)). (2026-12-20)
- **A tester's data folder** (`logs/`, `matches/`, `reports/`) and settings file (`SPECS.md` 13.1) are never committed: the settings file holds the display name, the diagnostics file holds network addresses when network diagnostics are on, and a bug can leak more than the spec allows.
  A playtest entry names files by file name only, but a match file by its match ID: its name holds players' names (A236). (2026-12-23)
- **Pushing for treemom.** GitHub declines a push whose commits carry a private author address.
  Commits made for treemom use the GitHub no-reply identity; never work around the block any other way. (2026-12-09)
- **Decompiling the reference game.** treemom's answer to Q13 allows it, but it has not been used.
  First check the game's licence terms and tell treemom what they say; what is learned goes into notes in our own words, and nothing is copied or committed (HR8). (2026-12-09)
- **treemom's untracked `outputs/` logs** include third-party network debug lines and must never be committed. (2026-12-09)

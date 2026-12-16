# The overhaul build closed out: open boxes audited against the record

- Date and who: 2026-12-16, Claude (Opus 5.5), for treemom; documents only.
- PR and branch: not opened yet when this entry was written, `claude/project-thread-rq6hjq`
- Input: close out Phases 5 and 6 of `todo.md` honestly: tick a box only where the repository holds the evidence its text asks for.
- Changed: `deliverables/prototype.md` (15 boxes ticked), `deliverables/final-review.md` (1), `todo.md` (2), `status.md` (the Final review row).
- Player-facing: none
- Compatibility: none

## The build of section 15.6

The build of `SPECS.md` section 15.6 is complete and merged: packages 1 to 35, in pull requests 14 to 84 (package 1 in 14, packages 30 to 34 together in 82, package 35 in 84), each with its log entry; 85 and 87 closed package 35.

## Ticked, and the evidence

| Box | Evidence |
| --- | --- |
| prototype 1, all five | packages 1, 3, 8, 9, 13, 14, 19, 23, 24 (logs, gate passed); budgets 1 to 4 and 10 by `mech-bench`, 5 to 7 by the bench scene, 8 and 9 by tests (package 33); Results: harness `play`, `run`, `verify` |
| prototype 2, all seven | packages 4 to 7, 10 to 12, 15 to 18, 20 to 31 (logs, gate passed); P16: `legacy-coverage.md` before package 34 removed `src/`; Results: two-machine match, fault injection |
| prototype 3, accessibility | package 32's log; the R11.8 check runs on every screen in `cargo test` |
| prototype 3, look files | `look/palette.toml`, `look/rules.md`, `crates/render/tests/palette.rs`, `crates/ui/tests/palette.rs` (VZ5) |
| prototype 3, Windows and Linux builds | Results: each release zip started on its system; CI builds on both (package 34 left it for exactly this) |
| final review E, automated check (W8) | every screen's tests call the check (debug screens are outside it, R11.8); the gate passes (Results, CI on Windows and Linux) |
| todo, Phase 5: foundation; feature areas | every box of sections 1 and 2 ticked; `src/` removed by package 34 |

## Left open, and what each needs

| Box | Missing |
| --- | --- |
| prototype 3, display modes and scale on every screen (W10) | every screen is laid out at every scale in the smallest window by the check; no record of every screen seen in each display mode |
| prototype 4, run the final review | the open boxes below |
| final A, spec alone and build matches it (P3, P11) | `check.py` proves the spec was committed alone; a pass over the pull request history for later spec changes, and a record that the build matches the spec |
| final A, personal information and reference-game material | Results record the search for private information only |
| final A, nothing beyond the milestone; report (P13, P14) | the report to treemom; the second milestone, which she opened, is built |
| final B, same winner, confirmation, mismatch (HR1 to HR3) | the mismatch showed on both machines and a match reached Game over by surrender; a match ended on life points, with the confirmation seen on both screens and in both logs |
| final B, budgets on reference hardware | budgets 5 to 7 were measured only on a newer laptop; none on the reference class |
| final C, B7.1 to B7.6 | walkthroughs: each kind bought and fighting; camera; hosting and joining failure cases; every settings group and display mode; both clients' logs joined; the other sections |
| final D, Rust only, headless, simple visuals, both systems | the review's record; the renderer has one WGSL shader file, so "Rust only" needs a ruling |
| final D, tools | replay, sandbox and debug views on screen |
| final E, manual walkthrough | not run |
| final F, mockups | not run; `design/mockups/README.md` notes some divergences |
| final G, five boxes (second milestone) | Windows `play`/`verify`; budgets 11 to 13 on the reference machine; four-machine matches |
| todo, Phase 5: cross-cutting passes; Phase 6 | the boxes above |

## For the record

On 2026-12-11 treemom confirmed the readings recorded with decision A116 in her own words, "yes, correct on your reading": in a match Space always recentres and Enter presses; Space confirms in menus and dialogs; "the accessibility controls" is the setting "Arrow keys move packs".

- Verified: `python3 context/check.py`, all checks passed, no new warning. Cargo and the game were not run: documents only.
- Open: the boxes above, most of them for treemom's machines.

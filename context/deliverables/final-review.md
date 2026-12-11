# Final review script

Mirrors how the work will be evaluated: the brief's hard rules (B4), the first-milestone list (B7), the technical constraints (B5) and the reused rules (B8). Run it against every first-milestone item of [the definition of done](../definition-of-done.md), on Windows and on Linux (B10.8). Record each result with the command or the steps taken; fix what fails and re-run only the failing checks.

## A. Repository and process

- [ ] `git fetch origin --prune` then `python3 context/check.py` passes (P2, P4, P8)
- [ ] History: every change reached `main` by a pull request treemom merged; no shared branch was force-pushed (P1, P15)
- [ ] `SPECS.md` was committed alone and the build matches it; spec changes preceded build changes (P3, P11)
- [ ] Search the repository and its new history for personal information and reference-game material (HR5, HR6, HR8)
- [ ] `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` passes; report the test count and what was not run (CQ1, CQ6)
- [ ] Nothing beyond the first milestone was built (P13); the report to treemom follows B10.9 (P14)

## B. Hard rules

- [ ] Same winner on all clients, same final state, confirmation shown and logged, an injected mismatch surfaced on every client (HR1, HR2, HR3)
- [ ] Benchmarks meet every performance budget on the reference hardware; no per-tick step is quadratic in entity count (HR4, TC7, DV3)
  - Budgets 5 to 7 are judged on integrated graphics: on a machine that also has a discrete card, run the bench scene with `WGPU_POWER_PREF=low` and check that its diagnostics line names an integrated adapter.
- [ ] A log from a two-client match holds no personal information (HR7)

## C. First milestone, item by item (B7)

- [ ] A 2-player online match plays from hosting to game over between two machines, in sync throughout (NE1, NE3, TC4)
- [ ] B7.1 units: each of the 13 kinds bought, fielded and functioning (UN1, UN2)
- [ ] B7.2 camera: pan and zoom walkthrough at several zooms and rotations, during a full-size battle (CA1, CA2, CA3, CA4)
- [ ] B7.3 hosting and joining: step count, and every failure case (NE1, NE2, NE4, NE5)
- [ ] B7.4 settings: every group, every display mode, persistence, no effect on the outcome (ST1, ST2, ST3, ST4, ST5)
- [ ] B7.5 logging: one match traced end to end across both clients' logs; mismatch report; two clients on one machine (LG1, LG2, LG3, LG4)
- [ ] B7.6 the other sections treemom chose (UN3, P16), with the rulings of 2026-12-09 on battle rules, rule-breaking plans and battle speed (UN17-UN19), and the rulings of 2026-12-10 on the battle (UN20)

## D. Technical constraints and tools

- [ ] Rust only; simulation headless and separate; simple visuals; runs on Windows and Linux (TC1, TC5, TC6, TC8)
- [ ] Harness, two-client rig, replay and debug tools work as the spec says (DV1, DV2, DV4, DV5, DV6)

## E. Accessibility walkthrough

- [ ] Automated check passes (W8)
- [ ] Manual walkthrough of every screen, keyboard only, in greyscale, with reduced motion on, at minimum and maximum interface scale; results recorded here per screen (W1, W2, W3, W4, W5, W6, W7, W9, W10)

## F. Visual proposals

- [ ] Each screen compared with its mockup; divergences recorded (VZ2, VZ3, VZ4)

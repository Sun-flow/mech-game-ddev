# Final review script

Mirrors how the work will be evaluated: the brief's hard rules (B4), the first-milestone list (B7), the technical constraints (B5) and the reused rules (B8). Run it against every first-milestone item of [the definition of done](../definition-of-done.md), on Windows and on Linux (B10.8). Record each result with the command or the steps taken; fix what fails and re-run only the failing checks.

## A. Repository and process

- [x] `git fetch origin --prune` then `python3 context/check.py` passes (P2, P4, P8)
- [x] History: every change reached `main` by a pull request treemom merged; no shared branch was force-pushed (P1, P15)
- [ ] `SPECS.md` was committed alone and the build matches it; spec changes preceded build changes (P3, P11)
- [ ] Search the repository and its new history for personal information and reference-game material (HR5, HR6, HR8)
- [x] `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` passes; report the test count and what was not run (CQ1, CQ6)
- [ ] Nothing beyond the first milestone was built (P13); the report to treemom follows B10.9 (P14)

## B. Hard rules

- [ ] Same winner on all clients, same final state, confirmation shown and logged, an injected mismatch surfaced on every client (HR1, HR2, HR3)
- [ ] Benchmarks meet every performance budget on the reference hardware; no per-tick step is quadratic in entity count (HR4, TC7, DV3)
  - Budgets 5 to 7 are judged on integrated graphics: on a machine that also has a discrete card, run the bench scene with `WGPU_POWER_PREF=low` and check that its diagnostics line names an integrated adapter.
- [x] A log from a two-client match holds no personal information (HR7)

## C. First milestone, item by item (B7)

- [x] A 2-player online match plays from hosting to game over between two machines, in sync throughout (NE1, NE3, TC4)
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

## Results

Run of 2026-12-11 (package 35). A box is ticked only where the check was really run; what was not run is listed below. Machine classes only (HR5).

- **Linux:** a cloud container, 4 cores (Xeon, 2.1 GHz), 15 GB, no graphics card (Mesa's software OpenGL and Vulkan under a virtual 1,920 x 1,080 X screen), Rust 1.100.1, branch `claude/project-thread-91qg0s`.
- **Windows:** a laptop, 16 threads, 23 GB, a discrete graphics card and integrated graphics, a 1,920 x 1,080 display, commit `752de02` (treemom's machine, run through a remote session and by treemom by hand).

| Item | Linux | Windows |
| --- | --- | --- |
| A1 check.py | pass on a fresh fetch | one failure from the local clone only (old local commits not on `origin/main`) |
| A2 history | every first-parent commit on `main` since the baseline is a merge of a pull request | (same repository) |
| A4 private information | tracked files: only the spikes' committed build folders held a home path (a cloud container's); untracked by this branch. History: commits treemom made carry the author identity treemom committed with, and some old commit messages a first name (the latter known to treemom since 2026-12-09); reported to treemom, not changed (it would mean rewriting `main`) | (same repository) |
| A5 gate | fmt, clippy pass; 2,242 passed, 0 failed, 2 ignored (the internet tests) | at `752de02`: 2,210 passed, 0 failed, 2 ignored with `-j 2`; at full parallelism the linker ran out of memory (now in the README) |
| Golden scenarios | identical to `crates/sim/golden-digests.txt`, debug and release | identical, debug and release |
| Budgets 1 to 4, 10 (`mech-bench`) | all ok: tick average 0.686 ms, slowest 4.185 ms, digest 0.215 ms, ffa-5000 2.568 ms, field 0.706 ms | not run |
| Budgets 5 to 7 (bench scene) | not judged: software rendering only (over, p95 about 30 ms) | discrete card only: p95 2.926 ms, with camera 1.921 ms, memory peak 139 MB. Integrated graphics not measured (now possible with `WGPU_POWER_PREF=low`). OpenGL fallback: frame time passes, memory saws up to about 700 MB, not reproduced on Linux's OpenGL (flat at 220 to 280 MB) |
| Harness | `play --seed 7 --rounds 20` (random against counter), `run` twice byte-identical, `verify` exit 0 | not run |
| Release zip | `mech-game-0.2.0-linux-x86_64.zip`, 15,032,340 bytes; started from the unpacked zip, `app_started` written | `mech-game-0.2.0-windows-x86_64.zip`, 11,290,979 bytes; started from the unpacked zip |
| B3 log of a two-client match | | the host's events file of the fault-injection match (53 lines): no names, chat, addresses or paths |
| C1 two machines | | two Windows PCs over the internet, hosted to Game over, three rounds in sync, ended by surrender; seen on the host's screen, and the joiner's by treemom |
| AC3 fault injection | | `--debug-corrupt 30` on the host: "Results differ" on both PCs, round replayed, "results could not be verified"; reports `first_bad_tick` 30 on both attempts, `self_consistent` true as 13.7 says (the re-run applies the fault) |
| Match against the AI | | played on screen to Game over (by surrender) |

Found and fixed in this run: the Build panel showed damage as raw fixed-point sums; the bench scene's result was not in the diagnostics file. Open: on the Windows host of the two-machine match, the events file held only an earlier copy's `app_started` line, while its match file was saved (not reproduced on Linux: starting the same instance three times, once after a kill, appends every line).

Not run: budgets 5 to 7 on integrated graphics; the match decided on life points between two machines; B7.2 to B7.6 walkthroughs (camera, the failure cases of hosting and joining, every settings group and display mode, the logs of both clients joined); section D's walkthrough of the tools on screen; section E (accessibility) and F (mockup comparison).

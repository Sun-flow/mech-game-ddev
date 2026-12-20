# Final review script

Mirrors how the work will be evaluated: the brief's hard rules (B4), the first-milestone list (B7), the technical constraints (B5) and the reused rules (B8).
Run it against every first-milestone item of [the definition of done](../definition-of-done.md), on Windows and on Linux (B10.8).
Record each result with the command or the steps taken; fix what fails and re-run only the failing checks.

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
- [x] B7.1 units: each of the 13 kinds bought, fielded and functioning (UN1, UN2)
- [x] B7.2 camera: pan and zoom walkthrough at several zooms and rotations, during a full-size battle (CA1, CA2, CA3, CA4)
- [ ] B7.3 hosting and joining: step count, and every failure case (NE1, NE2, NE4, NE5)
- [ ] B7.4 settings: every group, every display mode, persistence, no effect on the outcome (ST1, ST2, ST3, ST4, ST5)
- [ ] B7.5 logging: one match traced end to end across both clients' logs; mismatch report; two clients on one machine (LG1, LG2, LG3, LG4)
- [ ] B7.6 the other sections treemom chose (UN3, P16), with the rulings of 2026-12-09 on battle rules, rule-breaking plans and battle speed (UN17-UN19), and the rulings of 2026-12-10 on the battle (UN20)

## D. Technical constraints and tools

- [ ] Rust only; simulation headless and separate; simple visuals; runs on Windows and Linux (TC1, TC5, TC6, TC8)
- [x] Harness, two-client rig, replay and debug tools work as the spec says (DV1, DV2, DV4, DV5, DV6)

## E. Accessibility walkthrough

- [x] Automated check passes (W8)
- [ ] Manual walkthrough of every screen, keyboard only, in greyscale, with reduced motion on, at minimum and maximum interface scale; results recorded here per screen (W1, W2, W3, W4, W5, W6, W7, W9, W10)

## F. Visual proposals

- [x] Each screen compared with its mockup; divergences recorded (VZ2, VZ3, VZ4)

## G. Second milestone: larger battles (`SPECS.md` section 16)

For treemom's machines.
Results go in "Results, second milestone".

- [ ] The gate (with the four- and eight-client tests, AC74, AC75, AC77), the golden scenarios and `mech-harness play --layout ffa-4` and `rr-8` with `verify` pass on Windows and Linux
- [ ] Budgets 11 to 13 on the reference machine: `cargo run --release -p bench` (AC80)
- [ ] AC81, free-for-all on four machines:
  1. Every machine starts the same build; one hosts and sets Mode to free-for-all; three join.
  2. The lobby lists all three modes and shows four seats and only that mode's wall layouts; an added AI can be removed; Start needs every seat filled and ready (AC73).
  3. Play to Game over without surrendering: every machine shows the same points after each round.
  4. The match ends in the round a player first has 3,000 points, with the same placings on all four machines (AC79).
  5. `mech-harness verify` of each match file exits 0, also when a person went out mid-round.
- [ ] AC81, round robin of eight seats, people and AIs:
  1. The host sets Mode to round robin, turns on draft and ban, three join, and the host adds an AI to each empty seat; every machine bans the same kinds, at most 4 (AC78).
  2. In each build phase every machine shows its own board and opponent.
  3. In each battle every person switches boards with the tabs, Page Down and Page Up; the camera follows, and a board shows the same battle everywhere.
  4. After a player is out, one player fights a copy each round, never the same player twice running.
  5. Play to Game over: the same placings and Rounds panel on all four machines.
  6. `mech-harness verify` of each match file exits 0, also when a person went out mid-round (A134).
  7. `mech-game --replay` of the file shows every board with its tabs, and the placings.
- [ ] A round robin with `--debug-corrupt 30` on one machine: every board is fought again, with one report per differing board (AC76)

## Results

Run of 2026-12-11 (package 35).
A box is ticked only where the check was really run; what was not run is listed below.
Machine classes only (HR5).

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
| Budgets 5 to 7 (bench scene) | not judged: software rendering only (over, p95 about 30 ms) | discrete card, at `752de02`: p95 2.926 ms, with camera 1.921 ms, memory peak 139 MB. Integrated graphics (`WGPU_POWER_PREF=low`, Vulkan, the diagnostics line names an integrated adapter), at `0dd17c5`: p95 2.166 ms, with camera 1.510 ms, private bytes at most 309 MB, private working set at most 271 MB: all within budget. That laptop's integrated graphics and processor are newer than the reference machine's (9.1), so this is not a result on reference hardware. OpenGL fallback, integrated: p95 3.640 ms, but memory saws up to 664 MB private bytes (630 MB working set), see below |
| Harness | `play --seed 7 --rounds 20` (random against counter), `run` twice byte-identical, `verify` exit 0 | not run |
| Release zip | `mech-game-0.2.0-linux-x86_64.zip`, 15,032,340 bytes; started from the unpacked zip, `app_started` written | `mech-game-0.2.0-windows-x86_64.zip`, 11,290,979 bytes; started from the unpacked zip |
| B3 log of a two-client match | | the host's events file of the fault-injection match (53 lines): no names, chat, addresses or paths |
| C1 two machines | | two Windows PCs over the internet, hosted to Game over, three rounds in sync, ended by surrender; seen on the host's screen, and the joiner's by treemom |
| AC3 fault injection | | `--debug-corrupt 30` on the host: "Results differ" on both PCs, round replayed, "results could not be verified"; reports `first_bad_tick` 30 on both attempts, `self_consistent` true as 13.7 says (the re-run applies the fault) |
| Match against the AI | | played on screen to Game over (by surrender) |

Found and fixed in this run: the Build panel showed damage as raw fixed-point sums; the bench scene's result was not in the diagnostics file.

The OpenGL memory saw (Windows, Intel integrated graphics, 2026-12-11 12:15Z to 12:25Z; private bytes, MB, minimum / maximum / maximum in the last 10 s):

| Run | Frame bound | Adapter | p95 ms | Private bytes |
| --- | --- | --- | --- | --- |
| Vulkan | yes | integrated | 2.166 | 286 / 309 / 309 |
| OpenGL | yes | integrated | 3.640 | 92 / 664 / 664 |
| OpenGL | no | integrated | 3.378 | 94 / 737 / 737 |
| OpenGL, no `WGPU_POWER_PREF` | yes | integrated (the OpenGL backend offers only that one) | 3.534 | 84 / 689 / 618 |
| OpenGL, no `WGPU_POWER_PREF` | no | integrated | 3.452 | 89 / 698 / 699 |

The peaks come every 27 to 30 s, each when the scenario starts again with 2,000 units, and memory falls steadily as units die: it follows the size of each frame's upload times the frame rate (about 650 to 750 frames per second with vertical sync off).
Vulkan on the same adapter is flat, Linux's software OpenGL is flat, and bounding the frames in flight to two changes nothing, so the driver's OpenGL keeps freed upload memory for a while before it gives it back.
Budget 7 is judged on the primary backend, where it passes; the fallback's peak is over 500 MB and is reported here, not hidden.

Not a defect: the events file that seemed to stop after `app_started` on the Windows host.
Programs started from the Claude desktop app on Windows see a redirected copy of `%APPDATA%`; the copy of the game that hosted the match wrote all 88 lines to the real folder.
Starting the same instance twice writes both lines (checked on Windows and Linux).
For later reviews: start the game from Explorer or a normal terminal, or read the real folder.

Not run on 2026-12-11: any budget on a machine of the reference class (9.1); the match decided on life points between two machines; the walkthroughs of sections C to F, since run on a virtual screen (below).

### Virtual-screen run

2026-12-16, Linux only: a cloud container, a virtual X screen with a window manager, software OpenGL, a debug build of `main` at `c67a89a`.
Detail and the defects found are in the [log entry](../log/2026-12-16-0400-virtual-screen-review.md).

| Box | Result | Still open |
| --- | --- | --- |
| B7.1 units | pass: each kind fielded in a mirror battle and losing units on both sides; all 13 bought and sold in a match | |
| B7.2 camera | pass: in an 831-unit battle, drag pan at five zooms and rotations kept the grabbed point within 3 px; keys pan, zoom, rotate, recentre | feel and frame time |
| B7.3 hosting and joining | partial: invalid code message and log lines; hosting offline | a join, its failure cases |
| B7.4 settings | pass on Linux: five pages, three display modes, F11, Keep/revert, persistence; one battle gave one digest under default and changed settings | Windows display modes |
| B7.5 logging | partial: three copies, separate files; a match traced in one log, its 21 digests equal to `mech-harness run` | both clients, mismatch report |
| D tools | pass: `verify`, `run` twice, `scenario --list`, `play`, the online tests; replay, sandbox, overlay and debug views on screen | D1 needs the shader ruling |
| E accessibility | partial: keyboard only on every screen; greyscale; 75%; 200% | defects at 200%, reduced motion |
| F mockups | pass: every screen of section 10 compared; divergences in the log | |

## H. Third milestone: playtest 2 (`SPECS.md` section 17)

Results go in "Results, third milestone".

- [ ] The gate, which holds the tests of AC85 to AC94, AC97 and AC98; the golden scenarios with `third-1`, on Windows and Linux
- [ ] `mech-harness play --starting-gold` at 0, 100 and 200 to the end, then `verify`, and `run` and `xp` twice with the same bytes (AC93)
- [ ] Budgets 1 to 4 and 10 with the state's new fields: `cargo run --release -p bench`
- [ ] AC96: `cargo run --release -p harness -- balance crates/harness/suites/counters.json` exits 0
- [ ] AC95, on screen: the info box with its diamonds, icons, DPS and gains; a level and a tech level bought with the mouse and with the keyboard; an opponent's techs; the arrowed focus lines

### Results, second milestone

Package 44, 2026-12-13.
Linux is a cloud container (4 cores, Xeon, 2.3 GHz), not the reference machine.

| Item | Linux | Windows | Four machines |
| --- | --- | --- | --- |
| Golden scenarios, with the four new ones | identical to the committed file, debug build | not run | |
| `play --layout ffa-4` and `rr-8` to the end (seed 7), `verify` | exit 0; `run` twice byte-identical | not run | |
| Budgets 11 to 13 | ok, not on reference hardware: 1.591 ms, 4.866 ms, 5.118 ms | not run | |
| AC81 and AC76, every line above | | | not run |

### Results, third milestone

Package 52, 2026-12-20.
Linux is a cloud container (4 cores), not the reference machine.

| Item | Linux | Windows |
| --- | --- | --- |
| The gate | 3,075 passed, 0 failed, 2 ignored | not run |
| Golden scenarios | the 1,091 lines of the older scenarios match `main`'s; `third-1` is new | not run |
| `play --starting-gold` 0, 100, 200 (seed 7), `verify`, `run` and `xp` twice | exit 0; byte-identical | not run |
| Budgets 1 to 4 and 10 | ok, not on reference hardware: 1.957 ms, 9.063 ms, 2.771 ms, 0.440 ms, 2.158 ms | not run |
| AC96, the counter checks | exit 1: 14 of 20 bands met; of the Echo's five, `dragoon-v-echo` misses by one point (Dragoons lose 14%, 15% asked); `berserker-v-artillery` on the flank wins 20% | not run |
| AC95, on screen | not run | not run |

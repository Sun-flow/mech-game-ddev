# Final-review walkthroughs run on a virtual screen

- Date and who: 2026-12-16, Claude (Opus 5.5), for treemom; documents only.
- PR and branch: not opened yet when this entry was written, `claude/project-thread-207rwc`
- Input: treemom, 2026-12-16: "do any that can be done with a virtual screen": the hands-on boxes of `deliverables/final-review.md` sections C to F that a cloud container can show.
- Changed: `deliverables/final-review.md` (B7.1, B7.2, D tools and F ticked; a "Virtual-screen run" table), `status.md` (Final review row).
- Player-facing: none
- Compatibility: none

## How it ran

A cloud container: Xvfb at 1,920 x 1,080 with the openbox window manager, Mesa software OpenGL, a debug build of `main` at `c67a89a`, the game in a 1,280 x 720 window, its own `HOME`, driven with `xdotool` and screenshots.
Screenshots stay outside the repository.
Software graphics judge look, layout, flows and log lines, never feel or budgets.

## Results

| Check | Result | How |
| --- | --- | --- |
| B7.1 each kind fielded and fighting | pass | sandbox mirror battle per kind; all 13 lost units on both sides; Sentinel and Shield ended 1 v 1 at the time limit |
| B7.1 each kind bought | pass | all 13 bought and sold in a match against the AI |
| B7.1 shields, bullets, deaths | pass | Shields and Artillery against Interceptors and Strikers, zoomed in |
| B7.2 drag pan | pass | 831 units; grabbed point within 3 px at fit, zoom 2, zoom 4, zoom 4 rotated 90 and 45 degrees (image shift measured); middle drag too |
| B7.2 keys in battle and on Result | pass | pan, zoom, Q/E rotate, End, Space recentre |
| B7.3 invalid invite | pass | message shown; `join_attempt`, `join_failed` logged |
| B7.3 hosting offline | pass | invite code, lobby, chat, Add AI, Draft/ban |
| B7.3 a join | not run | the network policy blocks the transport's discovery host |
| B7.4 groups | pass | Display, Controls, Interface, Network, Logging; from main menu, escape menu, lobby |
| B7.4 display modes | pass on Linux | windowed, borderless, exclusive with resolution row; Keep, and revert after 10 s; F11 cycles and saves |
| B7.4 persistence | pass | eleven changed settings and a display name kept after Quit and restart |
| B7.4 outcome (ST5) | pass | sandbox seed 1, default and changed settings: tick 963, same digest, 71 units left both times |
| B7.5 two copies | pass | three copies: `main`, `--instance two`, `main-2` chosen by itself; separate files |
| B7.5 one match traced | pass | hosted match against the AI: `match_started` to `match_file_saved`; its 21 digests equal `mech-harness run` of its file; no paths or personal data |
| B7.5 both clients, mismatch report | not run | two machines |
| D harness | pass | `verify` exit 0 on three files; `run` twice byte-identical; `scenario --list` 64; `play --seed 7 --rounds 5` then `verify` |
| D two-client rig | pass | `cargo test -p session --test online`: 107 passed, 0 failed |
| D replay, sandbox, debug views | pass | replay round 1 equal to the match; Leave replay; F3 overlay; F4 views: distance field, grid, IDs, targets, hit discs |
| E keyboard only | pass with defects | every screen of section 10; tooltips on focus; focus back on the opener after Escape |
| E greyscale | pass | Result screen keeps teams apart by pattern |
| E 75% and 200% | pass with defects | settings scroll to focus at 200% |
| E reduced motion | not checked on its own | |
| F mockups | pass | all 13 mockups of section 10 compared; divergences below |

## Defects found, not fixed

| Code | Sev | Screen | What |
| --- | --- | --- | --- |
| vs-1 | sev3 | Settings, Game over | focus lost after Apply and after Save match file; Tab starts again at the first control |
| vs-2 | sev3 | Build at 200% | top bar cuts "Packs" to "Pac" and hides the army value |
| vs-3 | sev3 | Lobby at 200% | the More settings summary runs off the right edge |
| vs-4 | sev4 | Sandbox at 150% | battle clock cut to "B" (debug screen) |
| vs-5 | sev4 | Display, exclusive | "1920 x 1080, 0 Hz" when the system gives no rate |
| vs-6 | sev4 | Build | labels of packs placed close together overlap |
| vs-7 | sev4 | Controls | fixed-keys text "Enter and Space: Activate" simplifies the Space rule (A116) |
| vs-8 | sev4 | Draft/ban, Game over | cards and the Rounds panel touch the window's left edge |
| vs-9 | sev4 | Build | a sent chat line fades over the shop's bottom row |

## Mockup divergences

Main menu adds Replays, Send feedback, Sandbox, Units guide (later decisions).
Lobby: match settings beside Players, chat docked at the right, Draft/ban a selector.
Draft/ban: smaller cards, centred tier headings, no bar on the detail line, Confirm at the left.
Build: the tier price text is missing.
Battle: the sync line is debug-only.
Round result and Game over: Continue and Rematch are not filled primary buttons; Game over's buttons span the bottom, Send feedback added; damage chart picks a player with two buttons, not arrows.
Settings: default keys Space and Z (later decisions).
Escape menu adds the Units guide and Send feedback; Replays adds Save; chat matches.

- Verified: `python3 context/check.py` passes; no code changed, so the gate was not run.
- Open: B7.3 joins, B7.5 both clients, B7.4 on Windows, E reduced motion and the 200% defects, D1's shader ruling, section G; defects vs-1 to vs-9 wait on treemom.

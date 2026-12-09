# Open questions

Every gap, ambiguity, unstated format and conflict between sources, each with a proposed default that stays within [the brief](brief.md). Work continues on the default until treemom answers (B10.1 rule 6). A default never settles a design choice or the fate of anything in [legacy.md](legacy.md): those go through the design gate (B10.1 rule 7).

When treemom answers: record the answer in `decisions/`, move the row to Answered with a link to the note, and change the definition of done first if a requirement changed.

## Open

| # | Question | Proposed default | Affects |
| --- | --- | --- | --- |
| Q1 | "All units currently enabled" (B3.2, B7.1): the code has 13 kinds, including Interceptor; the old `.claude/GUIDELINES.md` lists 12. Is the list the 13 in `src/unit.rs`? | Yes: the 13 kinds that have a pack in `all_packs()`. A kind banned in a match by draft/ban still counts as enabled. | UN1, UN2 |
| Q2 | B7.6: which other sections of the original game join the first milestone? | The rows marked M1 in `legacy.md`: techs (L5), economy and scoring (L6), build phase (L7), draft/ban (L9), terrain walls (L10), a minimal AI opponent (L12), surrender and rematch (L14), team colours (L15), combat statistics (L16). Chat (L13), destructible cover and the smart AI wait. | UN3, scope of the spec and the build |
| Q3 | Which numbers are "current": the code at the baseline, or the tables in `balance/`? Their parity was never checked. | The code at `9c2f526`. I will diff it against `balance/` during the design phase and list every mismatch for treemom. | UN1, S7, L45 |
| Q4 | B7.3 "easy" hosting: may the game depend on a network service (a signalling or relay server), and who runs it? The old game uses a third party's public demo server. | A room-code flow with no accounts and no router setup. If a service is needed, it is one small program in this repository that anyone can run, with a default address configurable in settings; no paid service is assumed. Options go in the networking design note. | NE1, NE2, L29, L54 |
| Q5 | B5.7 "average hardware" and B4.2 "1000s of entities": what machine and what count do the budgets use? | Reference machine: a 4-core desktop CPU from about 2018, integrated graphics, 8 GB RAM, 1080p. Design target: 5,000 live units plus their projectiles across 8 players. M1 acceptance: 2,000 units in a 2-player battle at 60 simulation ticks per second with headroom. Exact budgets are set from spike measurements. | TC7, HR4, CA3, DV3 |
| Q6 | B7.4 "multiple display modes": which ones? | Windowed (resizable), borderless fullscreen and exclusive fullscreen, with resolution, monitor and vertical-sync choices, switchable without a restart. | ST2 |
| Q7 | B4.1 "confirmable as aligned": confirmed how, and to whom? | At the end of every round each client sends a digest of its final state and result; all clients compare. The result screen shows a "verified" mark, the log records every client's digest, and a mismatch is shown to every player and logged with enough detail to find the first differing tick. No client's answer overrides another's silently. | HR1, HR2, HR3, LG3 |
| Q8 | B5.6: which Windows and Linux versions and architectures? | Windows 10 and 11, x86-64. Linux x86-64 with glibc, on X11 and Wayland. No macOS, web or ARM in M1. | TC6 |
| Q9 | B5.4 "2 to 8 players": free-for-all, teams, or both? This shapes the arena and the result rules. | The data model gives every player a team ID, so both free-for-all and teams (2v2, 4v4) are possible later. M1 is 1v1. Which larger modes ship is decided in a later milestone. | TC4, L11 |
| Q10 | Do players ever issue commands during a battle? Today they cannot. | No commands during battle in M1; the only inputs to the simulation are what each player set up in planning. The netcode is designed so that timed commands can be added later without a rewrite. | netcode design, HR1 |
| Q11 | Player identity: are there accounts or only a typed name? | A display name typed by the player and saved locally. No accounts, no login, no telemetry, nothing sent anywhere except to the other players in the match. | HR7, NE1 |
| Q12 | What may log files contain (B4.3 and B7.5 pull against each other)? | Logs stay on the player's machine. They identify players by per-match player ID only: no display names, IP addresses, OS user names or home paths. A player who shares a log shares no personal information. | HR7, LG1, LG2 |
| Q13 | Reading the Mechabellum install (B2.3): which files may I open, and how? | Through folder access to that one folder, read-only. I list the folder, read only what bears on a design question (camera, settings, lobby flow, unit data layout), and write notes in my own words citing file names. Nothing is copied into the repository, and I do not decompile code. | HR8, reference notes |
| Q14 | Licences: the repository has no LICENSE. May dependencies carry any licence? | Only permissive licences (MIT, Apache-2.0, Zlib, BSD, ISC, and MPL-2.0 for unmodified crates); no GPL-family code. No LICENSE file is added until treemom chooses one. | P9, S10 |
| Q15 | The repository has no CI. Should one be added to run `check.py` (and later the test command) on every pull request? | Not in this pull request (the brief asks for it only "if the repository has CI"). I propose adding a GitHub Actions workflow with the first build pull request, running `check.py` and the test command on Windows and Linux. | P8, CQ1, TC6 |
| Q16 | Accessibility beyond the brief's list: is screen-reader support expected? | Not in M1. The carried-over rules are keyboard use, contrast, not-by-colour-alone, reduced motion, and the automated and manual checks. | W group |
| Q17 | B6.2 mockups: what format and size? | One PNG per core screen at 1920 x 1080 under `design/`, with its SVG source beside it. | VZ2 |
| Q18 | `.claude/GUIDELINES.md` is not in B3.4's retire list or its keep list. | Left untouched in this pull request, and proposed for removal when the rewrite lands (legacy row L49). `context/setup.md` says it describes the old code only. | L49 |
| Q20 | Audio is listed in B5.2 but not in the first milestone. | An audio design note is written with the others; M1 ships without audio unless treemom adds it. | TC2 |
| Q21 | Language of the interface. | English only in M1; all player-facing text comes from one table so other languages can be added later. | CQ12 |
| Q22 | B1 "aesthetic customizations": what does M1 include? | Team colour choice only (L15). Other customization waits for a later milestone. | L15 |
| Q23 | B7.5 names logging for "servers". Does a server exist? | Whatever network service the networking decision introduces (if any) writes the same structured log format as the clients. If the design has no server, this covers connection events on the clients. | LG1, Q4 |
| Q24 | Round and match rules today (3,000 LP, 200 x round gold, 3 packs per round, 60 s build, 90 s battle, 2 bans): are these the starting values for the new game? | Yes, carried as data under Q3's rule, to be tuned later. | L6, L7, L9 |

## Answered

| # | Question | Answer | Decision note |
| --- | --- | --- | --- |
| Q19 | B4.3 and the reviewer's name: the brief names the reviewer by first name. | "refer me as treemom anywhere that a name or reference to me is necessary." The repository uses that handle everywhere and no other name. | [2026-12-09-reviewer-name.md](decisions/2026-12-09-reviewer-name.md) |

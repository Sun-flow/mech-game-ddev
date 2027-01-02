# Mech Game Dev: specification

This document is the single specification the game is built from.
It records decisions that treemom made; it does not make any.
A coding agent given only this file must be able to build the first milestone without asking a question.
If the build needs something this file does not say, or must differ from it, this file changes first, in a commit of its own.

**Marks.** Everything here belongs to the **first milestone** unless a sentence, row or section is marked **[Later]**, except section 16, which belongs as a whole to the **second milestone** (larger battles).
The acceptance criteria in section 14 carry their own mark.
IDs such as HR1 or UN6 refer to the definition of done in `context/definition-of-done.md`; `Q`, `L` and `D` numbers refer to the open questions, the legacy audit and the design index in `context/`.
A question numbered by its package, such as `P52.1`, is an open question too, not a definition-of-done item.
Rules are numbered R, the section, and a number (R8.3); decisions are numbered A; acceptance criteria AC.

## 1. Product description

Mech Game Dev is the skeleton of an auto-battler strategy game in the manner of Mechabellum, written in Rust.
Players plan in turns: each round they spend gold on packs of units and on techs, and place the packs on their side of the field, without seeing what the opponent does this round.
Then all armies fight automatically, with no player commands, and the round's loser loses life points.
Armies grow from round to round until one side's life points are gone.
Matches are played online, by 2 players in the first milestone and by up to 8 in later ones, or alone against an AI opponent.

The players are people who enjoy competitive online strategy games.
For them the one thing that must never fail is fairness: every client must reach the same result of every battle, for the same reasons, and be able to show it.
The game therefore never trusts one player's machine: every client simulates each battle itself, deterministically, and the clients compare digests of their states.

This deliverable replaces the two-player prototype from April 2026 that was in the repository's `src/` folder; the prototype's code was removed from the tree on 2026-12-11 and stays in git history at the baseline commit.
The prototype's game content is carried over (13 unit kinds, 31 techs, the economy, the build phase, draft/ban, walls, the AI opponent, chat), and everything under it is rebuilt: a simulation sized for thousands of units, fixed-point arithmetic, plan exchange with digest confirmation, easy hosting by invite code, a fluid camera, a full settings menu with display modes, traceable logs, and tools to prove determinism and performance.
Visuals are deliberately simple flat shapes; nothing depends on advanced rendering (TC5).

## 2. Tech stack and constraints

### 2.1 Language and toolchain

- Rust, edition 2024 (TC1; D19).
  The toolchain is pinned in `rust-toolchain.toml` to **1.100.1** (stable), with the `rustfmt` and `clippy` components (D17).
  It moves only by a deliberate pull request.
- One Cargo workspace (section 5.1).
  `Cargo.lock` is committed; CI and release builds use `--locked`.
- The test command, which gates every change (CQ1; D21): `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run --workspace && cargo test --workspace --doc`.
  Its test runner is cargo-nextest 0.9.154 (A261), a tool installed beside the toolchain and not a dependency of any crate; section 13.8 says why.
  GitHub's checks run it on every pull request; section 13.8 says what a branch runs itself (A259).

### 2.2 Crates and versions

Exact versions, checked on crates.io on 2026-12-09.
Each is pinned with `=` in the workspace's dependency table; a crate marked [Later] is not in `Cargo.toml` until its milestone.
A version changes only together with this table.

| Crate | Version | Used for | Decision |
| --- | --- | --- | --- |
| `wgpu` | 30.0.2 | Drawing (the version the interface library supports) | D8 |
| `winit` | 0.30.13 | Window, monitors, input events | D9 |
| `egui`, `egui-wgpu`, `egui-winit` | 0.38.0 | Interface | D10 |
| `egui_kittest` | 0.38.0 | Interface tests (development only) | D10, W8 |
| `iroh` | 1.6.0 | Network transport | D6 |
| `tokio` | 1.54.1 | The async runtime the transport needs, named only by `net`; the feedback upload's client runs a runtime of its own inside `reqwest`, on a thread `reqwest` starts (section 5.3) | D6 |
| `serde` | 1.0.230 | Deriving encodings | D13 |
| `postcard` | 1.2.0 | Message and match-file encoding | D13 |
| `blake3` | 1.8.9 | Digests, commitments, seeds | D13 |
| `toml` | 1.2.3 | Settings file | D12 |
| `directories` | 6.0.0 | Per-user folders | D12 |
| `arboard` | 3.7.0 | Clipboard, for the invite | D7 |
| `chrono` | 0.4.45 | The local date and time of a recorded match, on the Replays screen and in a match file's name (in `game` and `gamelog` only; default features off, `clock` on) | A133, A236 |
| `tracing` | 0.1.44 | Diagnostics | D14 |
| `tracing-subscriber` | 0.3.23 | Diagnostics output | D14 |
| `tracing-log` | 0.2.0 | Capturing dependencies' `log` output | D14 |
| `serde_json` | 1.0.157 | Game events as JSON lines | D14 |
| `pollster` | 1.0.3 | Waiting for the graphics device at start | D8 |
| `getrandom` | 0.4.4 | Nonces, match IDs and the first-run name, from the operating system (in `game` only) | D5 |
| `win-msgbox` | 0.2.2 | The message box when the game cannot start; Windows only (section 13.1) | A132 (Q296) |
| `reqwest` | 0.13.5 | The feedback upload (in `game` only; default features off, features `blocking` and `rustls-no-provider`) | A200 (P60.3) |
| `rustls` | 0.23.48 | The crypto provider `game` gives the feedback upload's client (in `game` only; default features off, features `ring` and `std`) | A200 (P60.3) |
| `flate2` | 1.1.11 | Packing a feedback file with gzip before its upload (in `game` only; default features off, feature `rust_backend`: no C library) | A248 |
| `webbrowser` | 1.2.8 | Opening the issue page in the system's browser (in `game` only; feature `hardened`: web addresses only) | A244 (P60.2) |
| `proptest` | 1.12.0 | Property tests (development only) | D15 |
| `kira` | 0.12.6 | Sound [Later] | D16 |

The three graphics and interface libraries are one set: egui 0.38 needs winit 0.30 and wgpu 30, so none of them is upgraded alone.
The interfaces of `wgpu` and `iroh` change between releases: read the source of the pinned version before writing code against them.

`webbrowser` was already in `Cargo.lock` and in the build through `egui-winit`, so naming it in `game` added no crate; it is MIT or Apache-2.0.
`flate2` was there too, with this feature, through the interface library's clipboard images; it is MIT or Apache-2.0.

**The feedback upload's two crates (R18.15; P60.3).** `Cargo.lock` already held `reqwest` 0.13.5 and `rustls` 0.23.48 through `iroh`, which uses them with the same TLS features, so naming them in `game` added no crate to the lock file.
The lock file gained three lines: `reqwest` and `rustls` among `game`'s dependencies, and `futures-channel` 0.3.34 (MIT or Apache-2.0), which it already held, among `reqwest`'s, for the `blocking` feature.
`blocking` makes one request at a time on the thread that asks, with no runtime of ours.
`rustls-no-provider` is TLS by `rustls`, with the server's certificate checked by `rustls-platform-verifier` against the system's roots; it leaves the choice of crypto provider to `game`, which gives the client the `ring` provider that `iroh` uses.
`reqwest`'s feature `rustls` is not used: it adds the `aws-lc-rs` provider and its C library, which need a C compiler at build time and would bring crates to list for treemom under section 2.4.
Not asked for: `http2`, `system-proxy`, `charset`, `json`, `cookies` and every decompression feature; `iroh` asks for `http2` and `stream`, and cargo builds a crate once with every feature asked of it, so the built `reqwest` has those two as well.
With `system-proxy` off the upload does not read a proxy from the system or the environment.

### 2.3 Platforms

- Windows 10 and 11 on x86-64; Linux on x86-64 with glibc, under X11 and under Wayland (TC6; D20, Q8).
  No macOS, web or ARM build.
  [Later]
- Graphics through Direct3D 12 or Vulkan, with OpenGL as the library's fallback.
  On all three `render` asks the graphics card only for the features the OpenGL fallback has (the WebGL2 level), so whatever it draws also works on the fallback; thousands of units are drawn by instancing (Q103).
  It reports a lost graphics device as no device, and an error of the window's surface as a surface error (Q104).
- A release is `cargo build --release --locked` on each platform, zipped with a short README (D17).
  On Windows the C runtime is linked statically.
  Windows builds are not signed in the first milestone, and the README in the zip says that a PC with Smart App Control switched on will refuse to run the game and that Windows may show a warning elsewhere (Q28).
  Signing is decided before a build goes to playtesters beyond treemom's own machines.
- English only; all player-facing text is in one table so other languages can be added (Q21).
  [Later: other languages.]

### 2.4 Banned

- The old stack: `macroquad`, `matchbox_socket`, `bincode` 1, `simplelog`, and any global random generator (L28, L29, L38, L39, L41).
- Inside `sim`: any dependency; floats; `HashMap` and `HashSet`; clocks; threads; input or output (section 6.1).
- `unsafe` in our own crates; `unwrap`, `expect` or unchecked indexing on input from the network, files or the clipboard (CQ9).
- Dependencies under a GPL-family licence.
  Only MIT, Apache-2.0, Zlib, BSD, ISC, and MPL-2.0 for unmodified crates (Q14); the list applies to every crate in the dependency tree.
  Should the tree hold a crate or a bundled font under another permissive licence (for example the Unicode licence of Unicode data tables, the Boost licence, or an open font licence), the first build pull request lists each one for treemom to accept or refuse, and is not merged before she has.
  Accepted by treemom for the tree as first resolved (Q54), in the uses named: Unicode-3.0 (the Unicode data tables used by the network library's address handling and the interface library's text layout), the SIL Open Font License 1.1 with the Ubuntu Font Licence 1.0 (the fonts bundled with the interface library), the Boost Software License 1.0 (the Windows clipboard), CDLA-Permissive-2.0 (the list of root certificates) and the Unlicense (crates in the lock file for the web only, never compiled).
  A crate under any other licence, or under one of these five in a new use, is listed for her again.
  No licence file is added to the repository until treemom chooses one.
- Accounts, logins, telemetry, analytics, or any network traffic other than to the players of a match, to the relay and the address lookup of the network library that connect them, the network library's request to the player's own router to open a port for the match, and, when the player presses Send on the Feedback screen, the game's own feedback service (Q11, Q71; R18.19; section 7.11), and, while the player has turned on Share matches, the game's own service for each finished match (R22.11).
  A feedback file is written to the player's own disk and sent by the game only on Send; the feedback form can hand the system's browser the address of a new issue on the game's GitHub repository, filled in with the form's codes, and the browser sends it only when the player submits it there (sections 10.14 and 13.10; Q226, A200).
- Any file, asset or extracted data from Mechabellum or another game (HR8).
- Real names, email addresses, account, machine or user names, network addresses or home paths anywhere in the repository, its examples, logs or tests; examples use slot numbers ("player 0", "player 1"), "Player 1" and "Player 2", or the placeholder NAME (HR5, HR6; domain rule 18).
- Copying code from the design phase's throwaway experiments into the build (P10).

## 3. Decisions and assumptions

Every decision this spec is written from is a numbered row of [SPECS-decisions.md](SPECS-decisions.md), or of a file of [SPECS-decisions/](SPECS-decisions/README.md) until the next release moves it there, with its source: an answered question (`Q`), a row of the legacy audit (`L`) or a row of the design index (`D`), all recorded in `context/decisions/`.
That table is part of this spec; it is a file of its own only so that parallel branches can each add a row without a merge conflict.

Approved departures from the brief: (1) the three unpushed prototype commits were published after the kickoff began and count as baseline; (2) the repository uses the handle treemom in place of the reviewer's name.

**Index by source.** Every answered question, legacy row and design row, with the decisions that carry it, is printed by `python3 context/spec_index.py` (or `python3 context/spec_index.py Q260` for one), from the table's Source column.
It is not kept by hand, so it is never out of date and never conflicts.

## 4. Core loop and match flow

A match is a sequence of rounds.
In each round every player plans in secret (buys and places packs, buys techs), then all armies fight automatically while the players watch, then the round's result is shown.
Armies accumulate from round to round.
The match ends when only one team has life points left, or someone surrenders or forfeits.

### 4.1 The state machine

The match state lives in the `session` crate (section 5) and is the same on every client.
A state is left only by the exits listed for it.

| State | Entered when | What a player can do | Timer | Exits |
| --- | --- | --- | --- | --- |
| **Lobby** | A host opens a lobby; a joiner is welcomed; all players asked for a rematch | Pick a free colour; toggle ready; chat; leave. The host also edits the match settings and, once every seat is filled and ready, starts the match | none | Start (host) -> Ban if draft/ban is on, else Build 1. Leave or lost connection -> main menu |
| **Ban** | The match starts with draft/ban on | Pick up to the match's bans per player (section 4.4), 2 to start; confirm; chat; camera does not apply | 30 s; none when the build timer is No limit (section 4.4) | All picks revealed and checked (a player whose list breaks the rules forfeits, R7.11), shown until the host's `Phase` arrives, 2 s later (R7.9) -> Build 1. Timer end confirms the current picks |
| **Build n** | Ban is done, or the match starts without it (n = 1); a counted round n - 1 ended and the match goes on | Buy, place, move, rotate and sell this round's packs; undo; buy techs; inspect any pack; lock in; move the camera; chat | the build timer of section 4.4: 60 s to start online, none to start against the AI; shortened by the last player timer (section 4.4) | The local player has locked in (the timer end locks in automatically) and every player's commitment has arrived -> Reveal n |
| **Reveal n** | Every commitment for round n is in | Move the camera; select and inspect packs; chat. Nothing that changes a plan; the Build screen stays up as section 10.5's "Locked in" has it, with no control changing the plan (Q130, A192), and a banner says "Waiting for the other player" until the plans arrive | none (the waiting allowance, R7.14) | Every plan revealed, checked and applied -> Battle n. A plan that breaks the rules (R7.11): its player forfeits; if two or more teams are left the battle is fought without them (A176), otherwise it is not run -> Game over |
| **Battle n** (attempt 0 or 1) | Reveal n is done; or a round that was not verified is replayed | Watch; move the camera; inspect units; choose a battle speed; chat. No action changes the fight | at most the match's longest battle (section 4.4), 5,400 ticks to start | The battle is over on this client (R8.15) -> Result n |
| **Result n** | Battle n is over on this client | Read the result; move the camera over the final field; continue; chat | 10 s, counted from the moment the status is final (R7.22; Q325) | When the screen is done (R7.22): verified and the match goes on -> Build n + 1, on the host's `Phase`; verified and the match is decided (R8.30) -> Game over; not verified on attempt 0 -> Battle n attempt 1, on the host's `Phase`; not verified on attempt 1 -> Game over with no winner; not confirmed, which only a duel's round can be (R7.13; no LP changes; the absent player forfeits) -> Game over |
| **Game over** | See above; or a surrender or a forfeit that ends the match, from any state after the lobby (R7.21) | See the outcome; ask for a rematch; save the match file; chat; go to the main menu | none | All players asked for a rematch -> Lobby (same seats, colours and settings). Main menu -> leaves the session |

Rules that hold in every state after the lobby:

- **Surrender.** A player can surrender from the escape menu in Ban, Build, Reveal and Battle (R7.21).
  The host puts surrenders in order; when one takes effect that player is out, and in a duel every client moves to Game over with the other player as winner and the reason "surrendered".
  "Leave match" is a surrender followed by leaving the session.
- **Forfeit.** A player forfeits when they are gone (their connection closed, or their waiting allowance ran out, R7.14) during Ban, Build or Reveal; with three or more players, when they are gone in Battle before their `last` digest arrived (R7.13); when they send a plan that breaks the rules (R7.11); or when they are gone at the end of a Result screen, unless that round already settled the match (section 7.6).
  A player who forfeits is out, as after a surrender, with the reason shown and logged.
  With three or more players a player who leaves or forfeits is out like a player at 0 LP, from wherever the match stood, and the match goes on while two or more teams are left (Q86).
- **The escape menu** opens over Ban, Build, Reveal, Battle and Result. **The settings screen** opens from the escape menu, and from buttons on the Lobby and Game over screens.
  Neither changes the match state.
  In an online match time keeps running underneath.
  In a match against the AI, opening the escape menu pauses the timers and the battle.
- **Round and attempt.** Rounds are numbered from 1.
  A round's first battle is attempt 0; its single possible replay is attempt 1.

### 4.2 Timers and limits

All are data (section 12.4).
Each client runs its own timer from the moment it receives the phase message from the host (R7.7); the simulation reads none of them but the battle's tick limit (R8.15).

| Timer or limit | Value |
| --- | --- |
| Ban phase | 30 s; none when the build timer is No limit (section 4.4) |
| Showing the revealed bans | 2 s |
| Build phase | the build timer of section 4.4: 60 s to start online, none to start against the AI |
| The last player's build time, with the last player timer on | at most 60 s (section 4.4) |
| Battle | at most the match's longest battle (section 4.4): 5,400 ticks (3 min) to start |
| Result screen | 10 s (Q325) |
| Waiting allowance, per player, for the whole match | 60 s |
| Grace before a player counts as late | 5 s |
| Battle speed | 1x, 2x or 4x: the lowest any player has chosen (R7.18) |

### 4.3 Against the AI

"Play against the AI" opens the same lobby with the AI in the second seat and no network session.
The AI has a made-up name, as section 16.4 gives it (A136), and a level, Easy, Medium or Hard, which starts at the level the player last gave an AI seat and which the player changes on its seat (R19.2 in section 16.4).
The match settings start as section 4.4 says, and the player can change them before starting (Q90, A142).
The match runs through the same state machine, with the AI's plans produced by section 8.12 at its seat's level.
`session` produces the AI's nonce, commitment and plan itself and handles them exactly as if they had arrived from another player, so the round seed, the validation and the match file are the same as in an online match.
There is no waiting, no allowance and no chat.
The build timer starts at No limit: the build phase lasts until the player locks in, however long that takes, so a new player can take their time with the units (A126); the player can choose a timer instead (section 4.4, A142).
The AI's battle speed does not count.
Results need no confirmation (there is nobody to compare with) and, like a verified round, show nothing about it on the Result screen (section 10.7, A94); the digests are still computed and written to the log (as `digest_sent` events) and the match file, where each finished battle has the status "verified".
LP changes are applied when the battle ends.

### 4.4 Match settings

The host chooses the match settings in the lobby (section 10.3); against the AI the player does.
They hold for the whole match, a rematch keeps them, `Lobby` and `Start` carry them (section 7.2) and the match file records them (section 13.3), so every client and every replay uses the same values (A142).
Their fields in `Lobby` make the protocol version 3 (R7.2); clients of version 2 and 3 refuse each other as section 7.3 says.
Starting gold (R17.13) and the round plan's `levels` (R8.21) make it version 4; clients of versions 3 and 4 refuse each other the same way.
`SetName` (section 7.2; A190) makes it version 5; clients of versions 4 and 5 refuse each other the same way.
The level of each AI seat in `Lobby`, in place of the setting `ai_builder` (R19.3), makes it version 6; clients of versions 5 and 6 refuse each other the same way.
The settings `cards` and `card_ruleset` (R20.1, R20.4) and the round plan's card fields (R20.8) make it version 7; clients of versions 6 and 7 refuse each other the same way.
`shares` in `Hello` and in each seat of `Lobby`, and `SetShare` (R22.12; A274), make it version 8; clients of versions 7 and 8 refuse each other the same way.

| Setting | Values | Starts at online | Starts at against the AI | Changes the simulation |
| --- | --- | --- | --- | --- |
| Mode | Duel, Free-for-all, Round robin (section 16.1) | Duel | Duel | yes: the layout |
| Build timer | 30 s, 60 s, 90 s, 2 min, 3 min, No limit | 60 s | No limit | no |
| Terrain walls | section 10.3 and R16.1 | Off | Off | yes |
| Draft/ban | on, off | off | off | yes |
| Last player timer | off, 60 s | off | off | no |
| Starting life points (duel and round robin) | 1,500, 3,000, 5,000, or Custom: any whole number from 1 to 10,000 | 3,000 | 3,000 | yes |
| Points to win (free-for-all) | 2,000, 3,000, 5,000 | 3,000 | 3,000 | yes |
| Bans per player (while draft/ban is on) | 1, 2, 3 | 2 | 2 | yes: plan checking (R8.29) |
| Gold per round | 150, 200, 300 x n | 200 x n | 200 x n | yes |
| Starting gold | 0, 100, 200 | 100 | 100 | yes: plan checking (R8.22) |
| Packs per round | 2, 3, 4, 5 | 3 | 3 | yes: plan checking (R8.22) |
| Longest battle | 3 min, 4 min, 6 min: 5,400, 7,200 or 10,800 ticks | 3 min | 3 min | yes |
| Reinforcement cards (R20.1) | on, off | on | on | yes: plan checking (R8.22) |

The setting "AI builder" was removed with the counter-picking builder (R19.2): each AI seat has a level of its own, which is no match setting (section 8.12): the host changes it on the seat (sections 10.3 and 16.4), changing it clears no READY, and a rematch keeps it with the seats.
A host whose settings file remembers a match they hosted in a mode starts that mode's lobby from it instead (section 12.11).
At the values a lobby starts at online, but for Starting gold (R17.13), a battle is the same as before A142.
The balance numbers were measured at those values only, but for Starting gold, with which they were measured at 0 (R17.13), and without reinforcement cards, which package 72 measures (section 20.14).
The AI's levels are not measured: their numbers are first numbers from reasoning (section 8.12), and `mech-harness ladder` shows what they do at the values a lobby starts at (section 13.5).

- **R4.1 The build timer.** Each client runs the build timer of the setting from the moment the build phase's `Phase` arrives (R7.7); with No limit there is none, and the build phase ends only when every player still in the match has locked in.
  The ban phase follows it: 30 s, and no timer when the build timer is No limit.
- **R4.2 The last player timer (treemom: "host can set an option to put a 60s timer on the final player to lock in once all other players have locked in").** With it on, once a client holds a `Commit` for the build phase from every person still in the match but one (its own included), that one person's build time ends 60 s later by that client's clock, or when the build timer ends if that is sooner.
  AI seats are not counted: they lock in after every person (section 8.12).
  On the last player's own client the build timer shows the time left and the plan is locked in when it ends, as R8.28 says; on the others it is the phase's timer of R7.14.
  It does not apply to the ban phase, nor to a player alone in the build phase.
- **R4.3 What the simulation reads.** The starting life points (R8.20), the points to win (R16.3), the bans per player (R8.29, R16.10), the gold per round (R8.20), the starting gold (R8.20), the packs per round (R8.22) and the longest battle (R8.15) are read from the match's settings instead of section 12.4, whose values are those a lobby starts at; whether reinforcement cards are on (R20.1) is read from them too.
  They are part of the match state (R8.17), and the longest battle also of the battle state, outside its canonical bytes (section 6.5).
- **R17.13 Starting gold (Q351, A151).** A match setting: 0, 100 or 200, starting at 100 online and against the AI, shown under "More settings" in the lobby (section 10.3) after Gold per round.
  Each player starts the match with that much gold instead of 0 (R8.20), so at the values a lobby starts at round 1 has 300 gold, and later rounds grant 400, 600 and so on as before.
  It changes the simulation (plan checking), is the field `starting_gold` (`u16`) of the lobby settings (section 7.2), is recorded in the match file (section 13.3) and is remembered with the host's other settings (section 12.11).
  The balance numbers were measured with 0.
- **R20.1 The setting (A204).** A match setting, "Reinforcement cards": on or off, starting at on online and against the AI, shown under "More settings" in the lobby (section 10.3).
  It changes the simulation, is the field `cards` (yes/no) of the lobby settings (section 7.2), is recorded in the match file (section 13.3) and is remembered with the host's other settings (section 12.11).
  With it off none of R20.2 to R20.30 applies but R20.9 and R20.24, and a match plays as before.
  The lobby's row for it is package 71's (section 20.10); until that is built no lobby shows or changes it.
  A lobby then starts with it on, or with the value the host's settings file remembers for the mode (section 12.11): a file whose table holds `cards = false` starts that lobby, and so its match, with it off.

## 5. Architecture

### 5.1 Crates

One Cargo workspace whose root is a virtual manifest (it has no package of its own, so every cargo command covers every crate).
Cargo enforces the direction of dependencies: a crate can use only what its row lists (and the standard library).
A row is a ceiling, not a list to fill: a crate declares only the dependencies its code uses (Q291).
The old `src/` folder is removed as the new crates replace it.

| Crate | Owns | May depend on (workspace) | Outside crates |
| --- | --- | --- | --- |
| `sim` | The `Fx` type; the data tables of section 12 (the single source of every game number, CQ12); the match state and plan validation (R8.17 to R8.29); the battle state, the tick procedure and its events; the canonical bytes of the state; the generator; the round result and match-end rules; the fixed scenarios of sections 9.3 and 13.8 | nothing | none |
| `protocol` | Network messages and their envelope; encoding and decoding; BLAKE3 digests, commitments and seeds; the invite code; the match file's layout; the game-event type, the mismatch-report type and the feedback-file type (plain data, sections 13.2, 13.4 and 13.10) | `sim` | `serde`, `postcard`, `blake3` |
| `net` | The `Transport` interface; the iroh transport; the in-memory transport for tests | `protocol` | `iroh`, `tokio` |
| `ai` | The AI's levels and the random builder of section 8.12 | `sim`, `protocol` | none |
| `session` | The lobby and the match state machine of section 4 for one client, headless: it takes messages, the current time and a random source as input, steps the battle, and produces messages, game events, presentation events, the match file's contents, and a view of the match for the interface; it also holds the stepper that rebuilds a match from its match file, which the game's replay drives (section 13.3), and the re-run function that builds a mismatch report (section 13.4), which drives the same stepper (Q287) | `sim`, `protocol`, `net` (the types of the `Transport` interface only), `ai` | none |
| `gamelog` | Everything written to the data folder: game events as JSON lines, diagnostics through `tracing`, match files, mismatch reports, feedback files; the folders and file names of section 13.1 | `sim` (read-only types: the events and reports of `protocol` are made of them), `protocol` | `serde`, `serde_json`, `tracing-subscriber`, `tracing-log`, `directories`, `chrono` |
| `settings` | Client settings, the input-action table and key bindings; the TOML file | none | `serde`, `toml`, `directories` |
| `camera` | The camera value and its maths (section 10.12), with no window | none | none |
| `render` | The wgpu renderer, and the two tables that say how things look: the look table (section 12.9) and the team table (section 12.6). It creates the graphics device and surface for the window `game` hands it. It draws everything that lives in the world: ground, grid, centre and deploy-zone lines, walls, units with their patterns, health bars, barrier rings, projectiles, splash and death marks, hit flashes, pack outlines and the ground tint of this round's packs, the selection, range circles, the packs being dragged, and the debug views | `sim` (read-only types), `camera`, `settings` | `wgpu` |
| `ui` | Every screen of section 10 in egui; the theme (section 12.12); the text table (all player-facing text, Q21). It draws everything that lives on the screen: panels, cards, the drag box, the unit card, damage numbers, and kind icons and team swatches, which it paints from `render`'s two tables | `sim`, `protocol`, `session`, `settings`, `camera`, `render` (the two tables only, read through `render`'s functions; `ui` keeps its own copies of the dragged-pack and debug-view types, so it names nothing else of `render`) | `egui` |
| `game` | The binary `mech-game`: window, event loop, input layer, the frame loop, the clock, the random source, the clipboard, the first-run display name, the worker thread of section 5.3; the feedback upload's client and the service address (R18.15, R18.16); the keep-or-revert countdown of a display change and the key capture of the Controls page (section 10.9); the view of a replay and of the sandbox (sections 13.3 and 13.7) | every crate above | `winit`, `egui-winit`, `egui-wgpu`, `arboard`, `pollster`, `getrandom`, `reqwest`, `rustls`, `flate2`, `webbrowser`; on Windows only, `win-msgbox` |
| `harness` | The binary `mech-harness` (section 13.5) | `sim`, `protocol`, `ai`, `session`, `net`, `gamelog` | `serde`, `serde_json` |
| `bench` | The binary `mech-bench` (section 13.6) | `sim`, `protocol` | none |

Besides its row, every crate except `sim` may use the `tracing` macros for diagnostics.
Development-only dependencies: `proptest` in `protocol` and `session`; `net` in `harness`, for the tests that play the matches with leavers on the in-memory transport (A144); `egui_kittest` in `ui`; `toml` in `render` and `ui`, for the tests that read the palette file (section 12.12).
Cargo features are the crates' defaults unless the first build pull request finds that one must change; a change is written in `Cargo.toml` with a comment saying why.

Rules:

- **R5.1** `sim` has no dependencies and does no input or output, so it runs headless and can be tested and measured alone (TC8).
- **R5.2** Only `net` names the network library and the async runtime.
  Everything else talks to the `Transport` interface, so tests replace the network with the in-memory transport (DV2) and a different transport can be added later.
- **R5.3 Clocks and randomness come from outside.** `game` reads the monotonic clock that drives timers and frames, and passes it in: `session.update(now)` takes the time since the program started, in milliseconds, so tests drive it with a fake clock (CQ5).
  `game` also hands `session` its random source (the operating system's, through `getrandom`), used for match IDs and nonces, an AI seat's included (a source of bytes: 16 for a match ID, 32 for a nonce, drawn when the value is needed); tests and the harness hand it a seeded one.
  `gamelog` reads the wall clock, for time stamps and file names only.
  `bench` and the bench scene time themselves.
  `sim`, `protocol`, `ai`, `session`, `camera`, `settings` and `ui` never read a clock or a random source of their own.
  Only `game` touches the window and the clipboard.
- **R5.4** No crate uses `unsafe`; each sets `#![forbid(unsafe_code)]`.
- **R5.5** No code path that handles bytes from the network, a file or the clipboard may panic: no `unwrap`, `expect` or unchecked indexing on such input (CQ9).
- **R5.6** Each crate is the marked region of one feature area (CQ14); a pull request for one area changes other crates only through their public interface.

### 5.2 The `Transport` interface

Reliable, ordered delivery of whole messages (byte strings up to 65,548 bytes) between this client and each peer it is connected to.
Operations: start hosting (returns the invite's contents); connect to an invite; send a message to a connection; close a connection with a close code (R7.3); and poll for events: connected, message received, closed (with the peer's close code if it gave one, or the transport's reason), and path changed (direct or relayed, for the log).
It gives no other guarantee: no timing, no ordering between different connections.

The network transport does this as follows.
Starting to host waits only for the local sockets to be bound (at most 5 s), so the invite is known at once; `game` makes that call on a thread of its own, so the window is not held up meanwhile and the main menu shows the session starting (section 10.2; Q298).
Connecting returns at once: its sockets are bound on the runtime's threads, and a bind that fails or takes more than 5 s is reported as the connection closed with the reason failed (Q298).
Each hosted session and each connect has an endpoint of its own, set up from the invite alone.
The transport cuts the stream into messages by the header's first four bytes, its zero byte and its length alone, and reads at most 65,548 bytes for one message; the version and the type are left to `session`.
A header it cannot cut by is passed on alone, as its 12 bytes, so that `session` closes the connection with code 1 (R7.3), and the rest of that stream is discarded; a message cut short by the end of the stream is passed on short.
At most 256 events wait to be polled.
A close ends this side's stream after what it has sent and waits for the peer to end its own, at most 5 s, before the connection is closed with the code, so the messages sent before a close arrive first.
A closed event carries the peer's code when the peer closed with one; otherwise its reason is timed out (the library's idle limit, a handshake that times out included) or failed (anything else).
The library's own keep-alive runs every 5 s.
Dropping the transport closes every connection with code 0, waiting at most 3 s for that.

### 5.3 Threads

- The main thread runs the window's event loop, the interface, `session` (including the battle ticks) and rendering.
- `net` owns the async runtime's threads; it exchanges messages with the main thread through channels.
- `gamelog` writes files on a background thread.
- `game` has one worker thread for the re-run that a mismatch report needs (section 13.4), which also reads the match files the Replays screen lists (section 10.16).
  It works on its own copy of the round's inputs and hands the finished report data to `gamelog`.
  It also gathers a feedback file's contents (section 10.14) and packs and makes the feedback upload (R18.15), one job at a time, so a job that arrives during an upload waits for it, at most the packing and the upload's 30 seconds.
  Closing the game waits for the job that is running, so the process may stay up to the packing and the upload's 30 seconds after the window is gone, and a start in that time runs as a second instance, under the next instance name (section 13.2).
  `reqwest`'s blocking client runs a thread of its own for as long as the client lives.
- `game` sends a finished match, where the player shares them, on a short-lived thread of its own, `match-upload`, which nothing waits for, closing the game included (R22.6).
- `game` starts hosting on a short-lived thread, which makes the network transport, waits for its sockets and hands the transport and its answer back to the main thread; the answer reaches `session` at the first update after it is in (section 5.2; Q298).
- A battle state is only ever touched by one thread, and no battle is computed in parallel.

### 5.4 One frame

1. **Input.** `game` collects the window's events and hands them on in this order.
   First, unless a text field has focus or a menu or dialog is open, a key pressed together with Ctrl or Alt that matches the binding of an action that is active in the current state (section 12.10) is taken as that action and goes no further.
   Then the interface (egui) sees the rest.
   What the interface does not use is translated through the input-action table into actions: camera actions go to `camera`; build actions go to `session` as edits of the local player's draft plan.
   While a text field has focus no action at all is produced, so every key, Ctrl+V included, belongs to the field.
   An open menu or dialog swallows everything (W6), with one exception: `display.toggle_fullscreen` still works under it, except under the dialog "Keep these settings?" (section 10.9; Q215).
2. **Update.** `game` calls `session.update(now)`: time passes from one update to the next, so the first update only sets the clock (Q94).
   It takes the messages that arrived, advances the state machine and its timers, runs the battle ticks that are due, and returns transport requests (start hosting, connect, send, close: `game` passes them to `net`), game events and match-file contents (handed to `gamelog`), a request for a mismatch report when one is due (handed to the worker thread) and presentation events.
   `session` never calls the transport itself: `game` polls it and passes its events in with the update, and a test does the same with the in-memory transport.
3. **Battle pacing.** During a battle `session` keeps an accumulator of real time.
   Each update it runs one tick for every 1/30 s accumulated (times the battle speed in use, R7.18), at most 8 ticks per frame; time beyond that, the fraction of a tick included, is dropped, so a slow frame never causes a burst (Q91).
   After a speed change, time already accumulated counts at the new speed (Q94).
4. **Camera.** `camera` advances by the real time since the last frame.
5. **Draw.** `game` hands `render` the battle state and the draft plan from the session's view (both are `sim` types; `render` does not know `session`), and `render` draws the arena, blending each unit between its last two tick positions (section 6.8); `ui` draws the screen on top; the frame is presented.

**Commands.** A command from the interface is applied at once and is either accepted or refused, with no reason given back: the view tells the interface beforehand whether and why a command would be refused.
What a command causes comes out of the next update.
The Join command carries the text of the Join panel's field, which `session` reads as an invite; the display name travels with Host match, Join match and Play against the AI.
One leave command serves the lobby's Leave, the escape menu's Leave match and Game over's Main menu.

**The local player.** Game rules, network messages, the match state and every file are the same on every client and never say which player is "me" (legacy lesson 1).
Only the presentation does, and it asks one place: `session` knows the local slot.
The interface uses it to decide whose draft plan the build controls edit, whose deploy zone is outlined, whose gold and pack count are shown, the camera's starting direction, the order of players on the heads-up display, and the win or lose wording.

### 5.5 Where data lives

- Game numbers: `sim` data tables only (the timers and limits of the match flow and the network, which are not game numbers, are one table in `session`; section 12.4).
  The interface shows numbers by reading those tables; a test compares the tables with section 12.
- Player-facing text: the `ui` text table only.
- Client settings: the `settings` crate and its file.
  Match settings: the lobby, owned by the host (legacy lesson 15).
- Unit looks and team colours: the two tables in `render` (sections 12.9 and 12.6), the only place that says how a kind or a team is drawn (UI9).
  `ui` reads them for its icons and swatches, so a changed row changes both.

## 6. Simulation and determinism

The simulation is the crate `sim` (section 5).
Given the same match inputs it must produce the same state, bit for bit, on every supported platform and compiler version (HR1, HR2).
Everything in this section is a rule of that crate, except the BLAKE3 hashing of the canonical bytes into a digest, which `protocol` does (section 5.1).

### 6.1 Ground rules

- **R6.1 No floats.** `sim` contains no `f32` or `f64`, in any type, constant or intermediate value.
  The crate denies the clippy lint `float_arithmetic`.
- **R6.2 No hidden inputs.** `sim` reads no clock, file, network, environment variable or global.
  It has no `static mut`, no thread-local and no interior mutability (CQ8).
  Every function works only on its arguments.
  It starts no threads.
- **R6.3 No unordered containers.** `sim` uses no `HashMap` or `HashSet`.
  State lives in vectors kept sorted by ID; lookups by ID use binary search or an index table.
- **R6.4 Fixed rate.** The battle advances in ticks.
  There are 30 ticks per second.
  Every duration in the rules is a whole number of ticks (1 second = 30 ticks).
  The simulation never sees real time.
- **R6.5 One order.** "For each unit" always means ascending unit ID; "for each projectile" ascending projectile ID; "for each player" ascending slot; "for each team" ascending team ID.
  Whenever two candidates are equally good ("nearest", "smallest"), the one with the lower ID wins.
- **R6.6 Events out, nothing else.** `sim` returns a list of presentation events from each tick, in the order they happened: `Attacked` (attacker ID, target ID); `ProjectileCreated` (projectile ID, attacker ID, kind, position); `Hit` (victim ID, attacker ID, HP removed as raw `Fx`, position); `Dodged` (unit ID, projectile ID, none for an instant shot and for a melee blow); `Died` (victim ID, killer ID, position); `BarrierHit` (barrier unit ID, amount absorbed, position); `BarrierBroken` (barrier unit ID), when a barrier reaches 0; `Spawned` (unit ID, position); `Splash` (position, radius); `RocketIntercepted` (interceptor ID, projectile ID, position); `Shot` (attacker ID, end position); `InterceptionMissed` (interceptor ID, projectile ID, position), for an Interceptor's shot at a rocket that missed (A186).
  Rendering, logging and (later) sound read them.
  When each is produced: `Attacked` in R8.11 for every attack made, also for a melee attack whose target died earlier in the same step (Q79); `ProjectileCreated` in R8.8; `Hit` every time R8.12 is applied to a living unit, also when nothing is removed; `Dodged` when a Scout dodges (R21.8); `Died` when R8.12 kills; `BarrierHit` and `BarrierBroken` in R8.9; `Spawned` in R8.10 and R21.14; `Splash` for every area effect, at its centre and radius, also when no unit is inside it (Q79) (a splashing shot or melee blow, a shot that bursts at the end of its flight, a delayed blast going off (R8.8), Flak Burst, Death Throes, Acidic Retort); `RocketIntercepted` for a rocket shot down and `InterceptionMissed` for a miss, both in R8.7 with the rocket's position; `Shot` for every instant shot of R8.11 that is made, before the events of what it did (A146).
  The events of one hit come in the order: the `Hit` (and `Died`) of the unit hit, then `Splash`, then the splash hits in ID order.
  `BarrierHit` is placed at the point of the segment nearest the barrier unit's centre, and `BarrierBroken` follows it, before the `Hit` of a reflected shot.
  Events never feed back into the state and are not part of the digest.

### 6.2 Numbers: the `Fx` type

Every position, distance, speed, HP value, damage value and cooldown is an `Fx`: a signed 32-bit integer holding the value times 65,536 (16 fraction bits).
"Raw" means that integer.
`Fx` is our own type in `sim`; no fixed-point crate is used.

- **R6.7 Conversion from data.** A whole number n becomes raw n x 65,536.
  A decimal in a data table becomes floor(value x 65,536 + 1/2), computed without a float: a decimal n / d becomes floor((2 x n x 65,536 + d) / (2 x d)).
  Every table value is zero or positive.
  Examples: 0.8 becomes 52,429; 0.55 becomes 36,045; 2.5 becomes 163,840.
- **R6.8 Add and subtract** are integer operations on the raw values and saturate at the `i32` limits (the same in debug and release builds).
- **R6.9 Multiply.** `a * b` = (raw a x raw b, computed in `i64`) shifted right by 16 bits (an arithmetic shift, which rounds towards negative infinity), saturated to `i32`.
- **R6.10 Multiply by a fraction.** `a.ratio(n, d)` = (raw a x n) / d in `i64`, with Rust's integer division (truncating towards zero); d is positive and n is zero or positive; each is a whole number or, where a rule says so, a raw value.
  The product is computed in 128 bits, which gives the same result wherever it fits in `i64`.
  The result is saturated to `i32`.
  Every percentage in the rules is applied this way with the exact fraction given in the rule, never as a decimal: x1.2 is 6/5, x1.15 is 23/20, x0.5 is 1/2, 30% is 3/10, 15% is 3/20, 12% is 3/25, 10% more is 11/10, 7.5% more is 43/40.
- **R6.11 Divide.** `a / b` = (raw a shifted left by 16, in `i64`) / raw b, truncating towards zero and saturated to `i32`.
  Each rule that divides says why the divisor cannot be zero.
  Dividing an `Fx` by a whole number n is raw a / n, truncating.
- **R6.12 Squared distance.** For points p and q, `dist_sq(p, q)` = dx x dx + dy x dy on the raw differences, in `i64`.
  "Within distance r" means `dist_sq <= (raw r) x (raw r)` in `i64`; "closer than r" uses `<`.
  No rule compares distances any other way.
- **R6.13 Length.** `len(dx, dy)` = the integer square root (rounded down) of dx x dx + dy x dy on raw values in `i64`; the result is a raw `Fx`.
- **R6.30 Whole numbers.** `a.floor()` is the largest whole number at or below a: raw a shifted right by 16 bits (an arithmetic shift, which rounds towards negative infinity, so -2.5 gives -3).
  `a.ceil()` is the smallest whole number at or above a: `a.floor()`, plus 1 when any of a's 16 fraction bits is set (so -2.5 gives -2).
  Both give an `i32`, are exact for every `Fx`, leave a whole number as it is, and never round towards zero.
  No step of the tick uses them: they serve the code around a battle (placing packs, laying out the fixed scenarios, writing a number on a screen), and they were added in place of the same arithmetic written out by hand, so no battle changes (A178, Q394).
- **R6.14 Step along a direction.** To move a distance s from p towards q: let (dx, dy) = q - p (the saturating subtraction of R6.8) and l = `len(dx, dy)`.
  If l = 0 the step is (0, 0).
  Otherwise the step is (dx x s / l, dy x s / l), each computed in `i64` on raw values and truncated towards zero.
- **R6.15 No angles.** `sim` has no sine, cosine or other transcendental function.
  Directions are vectors.
- **R6.16 Ranges.** Unit coordinates stay inside the arena (at most 4,000); a projectile can fly past its edge, by at most a tenth of the distance it was fired over (R8.8), which the number type holds with room to spare.
  HP, barrier HP and damage stay below 32,767.
  Sums that can exceed that (the damage statistics of rule R8.12) are `i64` raw values.
  Outside these ranges no operation panics or differs between debug and release builds: converting a whole number (R6.7), negating and dividing by a whole number (R6.11) saturate at the `i32` limits, the squares and sums of R6.12 and R6.13 saturate at the `i64` limits, and a length too large for an `Fx` gives the largest `Fx`.

### 6.3 Identifiers

- **R6.17 Player slot.** Each player in a match has a slot, a whole number from 0 to 7, given by the host: the host is slot 0 and a joiner gets the lowest empty slot (R7.6).
  It is fixed for the match.
  Every message and every record refers to a player by slot (TC9; domain rule 1).
  Rules, messages and stored state never ask which player is the local one; only the presentation does (section 5.4).
- **R6.18 Team.** Each player has a team ID from 0 to 7.
  In the duel layout team = slot.
  Two units are enemies when their teams differ, and allies when their teams are equal.
- **R6.19 Unit ID.** A unit ID is a `u32`: the owner's slot in the top 8 bits and a counter in the low 24 bits.
  ID 0 means "no unit".
  - Units that come from a bought pack use counter values 1 to 8,388,607 (`0x000001` to `0x7FFFFF`).
    The owning client chooses them when it buys the pack (rule R8.25) and they travel in its plan (TC10).
    No two packs of a match hold the same counter value at the same time, and a value is not used twice within one build phase, also after a refund, a sale or an undo.
    A value of a pack that was bought and then refunded or sold in one earlier build phase can be given out again, because the next free counter follows from the locked plan alone (R8.22 step 2); no unit ever carried it into a battle (Q81).
    A pack sold in a later round than it was bought in (R20.24) has fought, and its values are never given out again.
  - Units created during a battle (rule R8.10, Scavenge and Chaff Bay; rule R21.14, a Summoner's Thralls; rule R21.16, Necromancy's copies) use counter values from 8,388,609 (`0x800001`) upward: the n-th unit spawned for that owner in that battle gets `0x800000 + n`.
    These units exist only until the battle ends.
    The counter `0x800000` itself belongs to neither range, and a unit with it does not count as spawned.
    When an ID is built the counter is masked to its 24 bits, so it can never change the slot; a spawn count above `0x7FFFFF`, which no battle reaches, wraps within the counter.
- **R6.20 Pack ID.** A placed pack's ID is the ID of its first unit.
- **R6.21 Projectile ID.** A `u32` counter that starts at 1 in every battle and increases by 1 for each projectile created, in creation order.

### 6.4 Randomness

- **R6.22 One generator.** The battle state holds one generator: xoshiro256++, four `u64` words `s0..s3`.
  Every random number that affects the outcome comes from it (HR10).
  In the first milestone the only use is the Evasion roll (rule R8.8).
  The third milestone adds the rolls of Toxin and Incendiary Rounds (R8.8; A152) and the Seeder's pick of the unit its canister is fired at (R17.17 in section 8.5; A159).
  The Seeder's pick uses a next value whole, not a chance roll: index = (next value) % (the number of units to pick from).
  The fading interception adds the roll of an Interceptor's shot at a rocket (R8.7; A186).
  The techs of section 21 add the rolls of Retribution (R21.5) and of Toxic Skin (R21.9), both in section 8.5; a battle in which nobody owns either draws exactly as before.
  The hits of a Skirmisher whose owner holds Corrosive Darts add another (R20.26), and only those.
  Elusive adds to the Evasion roll, which becomes the Scout's dodge (R21.8; A216), and draws in one new place: when a melee blow is aimed at a Scout whose owner has it and that has a stack and no shroud.
  All arithmetic below wraps at 64 bits.
- **R6.23 Seeding.** The generator is seeded from the 64-bit round seed (rule R7.9) with SplitMix64: set z to the seed; four times, do `z += 0x9E3779B97F4A7C15`, then `x = z`, `x = (x ^ (x >> 30)) * 0xBF58476D1CE4E5B9`, `x = (x ^ (x >> 27)) * 0x94D049BB133111EB`, and output `x ^ (x >> 31)`.
  The four outputs are `s0`, `s1`, `s2`, `s3`.
- **R6.24 Next value.** `result = rotl(s0 + s3, 23) + s0`; then `t = s1 << 17; s2 ^= s0; s3 ^= s1; s1 ^= s2; s0 ^= s3; s2 ^= t; s3 = rotl(s3, 45)`.
- **R6.25 Chance roll.** A roll with probability n / 16,777,216 succeeds when `(next value >> 40) < n`.
  A 25% roll uses n = 4,194,304.
  Toxin's roll uses n = 8,388,608 (50%) and Incendiary Rounds' n = 5,033,165 (30%: 16,777,216 x 3/10, rounded to the nearest whole number).
  An Interceptor's roll (R8.7) uses, rounded the same way, n = 13,421,773 (80%), 10,066,330 (60%), 6,710,886 (40%) or 3,355,443 (20%).
  Retribution's roll uses n = 5,033,165 (30%) and Toxic Skin's n = 8,388,608 (50%).
  The Scout's dodge (R21.8) uses, for a chance of p points of 100, n = 16,777,216 x p / 100, rounded the same way: 335,544 (2%) to 2,013,266 (12%) with Elusive alone, 4,194,304 (25%) with Evasion alone, and up to 6,207,570 (37%) with both.
- **Test vectors** (computed by hand from R6.23 and R6.24, not from game code).
  Seed 1 gives the state `0x910A2DEC89025CC1`, `0xBEEB8DA1658EEC67`, `0xF893A2EEFB32555E`, `0x71C18690EE42C90B`; the first three values are `0xCFC5D07F6F03C29B`, `0xBF424132963FE08D`, `0x19A37D5757AAF520`; their top 24 bits are 13,616,592, 12,534,337 and 1,680,253, so three 25% rolls give fail, fail, succeed.
  Seed 0 gives first value `0x53175D61490B23DF`.
  Seed 2's first five values have the top 24 bits 12,838,517, 9,012,094, 10,926,859, 4,927,973 and 8,236,445: the fourth passes a 50% and a 30% roll and fails a 25% roll, and the fifth passes a 50% roll and fails a 30% roll.

### 6.5 The battle state

The battle state is everything that determines the outcome.
It is created by rule R8.14 from the players' placed packs and techs, and then changed only by the tick procedure.
Its fields, in digest order:

**Header**

| # | Field | Type | Meaning |
| --- | --- | --- | --- |
| 1 | `tick` | `u32` | Ticks completed so far; 0 before the first tick |
| 2 | `rng` | 4 x `u64` | The generator words `s0..s3` |
| 3 | `next_projectile_id` | `u32` | The ID the next projectile gets; starts at 1 |
| 4 | `spawn_count` | 8 x `u32` | Per slot, how many units were spawned in this battle |
| 5 | `arena_width`, `arena_height` | 2 x `Fx` | From the layout (section 12.5) |
| 6 | `walls` | list | Each wall: centre x, centre y, half width, half height (`Fx` each), in layout order |
| 7 | `players` | list | Per player in the battle (every player who is not out, R8.14), in slot order: `slot` (`u8`), `team` (`u8`), then the effective stats of each of the 17 kinds in table order (rule R8.1; the Thrall's, kind 16, by R21.13), then the tech levels of each of the 16 kinds that can be bought, then the cards held (R20.7): a list, in the order taken, of `card` (`u8`), `kind` (`u8`) and `tech` (`u8`) each, then the player's beacon (R20.25): a list of at most one, the circle's centre, the bend and the end (x, y as `Fx` each), then `salvage` (`u32`): 0 at the start, the summed unit values of the enemy units this player's units have killed (R20.11) |
| 8 | `spawns` | 8 x `u16` | Per slot, the number of living spawns its player owns (R21.19); 0 for a slot with no player |

Effective stats of one kind, in this order, all `Fx`: maximum HP, damage, attack range, minimum range, attacks per second, projectile speed per tick, move speed per tick, radius, armour, splash radius, barrier radius, barrier HP.
The tech levels of a kind are 53 `u8`, one per tech number of section 12.3 from 1 to 53, stat techs and behaviour techs alike: how many times the player owns that tech for that kind, which is its level (R8.1), and 0 for a tech not owned (A150).
The Thrall has no tech levels: no tech is bought for it (R21.13).
A tech without levels is at 0 or 1, and a behaviour tech applies when its level is 1.
The header keeps each player's effective stats per kind at level 1; a unit's maximum HP, damage and armour are those of its `level` (R17.7).
Of a card held, `card` is its number of section 12.17, `kind` the kind it is held with and `tech` the tech chosen with it, as R20.7 has them, 255 for none; every card the player holds is in the list, one without an effect in battle too.
The battle also holds the match's longest battle in ticks (R8.15), which is not one of its fields above: it is in no canonical bytes and no digest, as every client takes it from the same lobby settings; a battle stopped at another limit ends on another tick, which its `last` digest shows (A142).

**Units**, a list in ascending ID order.
Dead units stay in the list until the battle ends.

| # | Field | Type | Meaning |
| --- | --- | --- | --- |
| 1 | `id` | `u32` | Rule R6.19 |
| 2 | `owner` | `u8` | Slot |
| 3 | `team` | `u8` | |
| 4 | `kind` | `u8` | 0 to 16 in the order of section 12.1 |
| 5 | `pack_id` | `u32` | The placed pack it came from; for a spawned unit, the pack of the unit that spawned it |
| 6 | `alive` | `u8` | 1 or 0 |
| 7 | `pos` | 2 x `Fx` | x, y |
| 8 | `start_pos` | 2 x `Fx` | Where it was when the battle began or when it was spawned |
| 9 | `hp` | `Fx` | 0 to maximum HP |
| 10 | `barrier_hp` | `Fx` | Remaining barrier HP; 0 if it has no barrier |
| 11 | `target` | `u32` | Unit ID or 0 |
| 12 | `cooldown` | `Fx` | Ticks until it may attack; it may attack when this is zero or below |
| 13 | `slow_ticks` | `u16` | Remaining slow |
| 14 | `still_ticks` | `u16` | Consecutive ticks spent near `anchor`, capped at 120 |
| 15 | `anchor` | 2 x `Fx` | The spot the unit settled at (R8.6) |
| 16 | `expendable_stacks` | `u8` | 0 to 3 |
| 17 | `expendable_ticks` | `u16` | Remaining time of those stacks |
| 18 | `charge_used` | `u8` | 1 once Charge has been spent |
| 19 | `damage_dealt` | `i64` | Raw `Fx` total |
| 20 | `damage_soaked` | `i64` | Raw `Fx` total |
| 21 | `kills` | `u32` | |
| 22 | `level` | `u8` | Its pack's level when the battle was created; 1 for a unit spawned by Scavenge or by Chaff Bay, its Summoner's for a Thrall, and the dead unit's for a copy (R17.7) |
| 23 | `xp_earned` | `u32` | The experience it has earned in this battle (R17.8) |
| 24 | `damagers` | list of `u32` | IDs of the units that have damaged it, in ascending order (R17.8) |
| 25 | `poison_stacks` | `u8` | 0 to 5 (R8.11; A152) |
| 26 | `poison_ticks` | `u16` | Remaining time of those stacks |
| 27 | `poison_by` | `u32` | ID of the unit whose shot gave the newest stack, or 0 |
| 28 | `burn_ticks` | `u16` | Remaining time of its burn |
| 29 | `burn_by` | `u32` | ID of the unit whose shot set it burning last, or 0 |
| 30 | `fire_ticks` | `u16` | Ticks it has stood on burning ground since that ground last damaged it, 0 to 14 (R17.19; A159) |
| 31 | `frost_ticks` | `u16` | Ticks it has stood on freezing ground towards the next freeze, 0 to 44 (R17.19) |
| 32 | `frozen_ticks` | `u16` | Remaining ticks of being frozen (R17.20) |
| 33 | `intercepts` | `u16` | Rockets it has shot down in this battle (R8.7; A186); 0 for a kind that is not an Interceptor |
| 34 | `intangible_ticks` | `u16` | Remaining ticks of being intangible (R21.1 in section 8.5) |
| 35 | `final_stand_used` | `u8` | 1 once Final Stand has fired for it (R21.4) |
| 36 | `undying_used` | `u8` | 1 once it has fallen under Undying (R21.6) |
| 37 | `revive_ticks` | `u16` | Remaining ticks of reviving (R21.6) |
| 38 | `haste_ticks` | `u16` | Remaining ticks of doubled move speed (R21.6) |
| 39 | `bulk_used` | `u8` | 1 once Bulk Up has fired for it (R21.10) |
| 40 | `bulk_ticks` | `u16` | Remaining ticks of being bulked up (R21.10) |
| 41 | `elusive` | `u8` | Stacks of Elusive, 0 to 6 (R21.7; A216); 0 for a unit that is not a Scout |
| 42 | `shrouded` | `u8` | 1 while the unit is shrouded, else 0 (R21.7) |
| 43 | `attacked` | `u8` | 1 once it has made an attack in step 6 (R20.21) |
| 44 | `shield_hp` | `Fx` | What is left of its shield (R20.21) |
| 45 | `unhit_ticks` | `u16` | Ticks since damage last reached it (R20.21) |
| 46 | `armour_lost` | `Fx` | Armour it has lost to hits in this battle (R20.26 in section 8.5) |
| 47 | `mark_ticks` | `u16` | Remaining ticks of its mark (R20.27) |
| 48 | `mark_pct` | `u8` | How much more damage the mark makes it take, in points of 100; it means nothing while `mark_ticks` is 0 |
| 49 | `chill` | `u8` | Points of chill, 0 to 14 (R20.28) |
| 50 | `chill_ticks` | `u16` | Remaining ticks of those points |
| 51 | `chill_immune` | `u16` | Remaining ticks in which it gains no chill |
| 52 | `toxic_stand` | `u16` | Ticks it has stood on toxic ground towards the next stack of poison, 0 to 29 (R20.29 in section 8.6) |
| 53 | `blows` | `u8` | For a Bruiser whose owner holds Shock Hammer: which attack of two its last one was, 1 or 2, and 0 before its first (R20.30); 0 for every other unit |
| 54 | `route_left` | `u8` | The points of its beacon's path it has still to reach: 2, 1 or 0 (R20.25); 0 for a unit that follows no beacon |
| 55 | `route_offset` | 2 x `Fx` | Where it started less the centre of its beacon's circle (R20.25); 0 for a unit that follows no beacon |
| 56 | `summon_ticks` | `u16` | Ticks until a Summoner summons its next Thralls (R21.14); 0 for a kind that is not a Summoner |
| 57 | `summoned` | `u16` | The place of a Summoner's next Thrall in the Chaff Bay table, 0 to 19: the Thralls it has summoned in this battle, 0 again after 19 (R21.14) |
| 58 | `essence` | `u8` | Soul essence, 0 to 15 (R21.16); 0 for a unit that is not a Summoner whose owner has Necromancy |
| 59 | `acid_ticks` | `u16` | Remaining ticks of being on acid (R21.17 in section 8.6) |
| 60 | `copied` | `u8` | 1 for a copy made by Necromancy (R21.16), 0 for every other unit (R21.19) |

The pending counters of R21.5 are no field of the state: the list is empty at the end of every tick and is in no canonical bytes.
A unit with `revive_ticks` above 0 is alive with 0 HP or more (R21.6).

**Projectiles**, a list in ascending ID order.
A projectile is removed from the list when it dies.

| # | Field | Type | Meaning |
| --- | --- | --- | --- |
| 1 | `id` | `u32` | Rule R6.21 |
| 2 | `team` | `u8` | The team of the unit that fired it |
| 3 | `attacker` | `u32` | Unit ID of the unit that fired it (its top 8 bits are the owner's slot) |
| 4 | `kind` | `u8` | 1 bullet, 2 laser, 3 rocket, 4 pulse |
| 5 | `pos` | 2 x `Fx` | |
| 6 | `step` | 2 x `Fx` | Movement per tick |
| 7 | `travel_left` | `Fx` | Distance it may still travel |
| 8 | `damage` | `Fx` | |
| 9 | `splash_radius` | `Fx` | 0 for none |
| 10 | `armour_pierce` | `u8` | 1 or 0 |
| 11 | `slows` | `u8` | 1 or 0 |
| 12 | `pierce_left` | `u8` | How many more units it can pass through after a hit |
| 13 | `tested` | list of `u32` | IDs of the units it has already been tested against, in the order tested |
| 14 | `poisons` | `u8` | 1 or 0: a hit may add a stack of poison (R8.8) |
| 15 | `burns` | `u8` | 1 or 0: a hit may set the unit burning |
| 16 | `missed` | `u8` | 1 or 0: an Interceptor has shot at it and missed, and no Interceptor shoots at it again (R8.7; A186) |

**Delayed blasts**, a list in the order they were created (R8.8; A148).
A delayed blast is removed from the list when it goes off.

| # | Field | Type | Meaning |
| --- | --- | --- | --- |
| 1 | `team` | `u8` | The team of the unit whose pulse made it |
| 2 | `attacker` | `u32` | Unit ID of that unit |
| 3 | `pos` | 2 x `Fx` | The point the pulse's splash was centred on |
| 4 | `ticks_left` | `u16` | Ticks until it goes off; 30 when created |
| 5 | `damage` | `Fx` | |
| 6 | `splash_radius` | `Fx` | |
| 7 | `slows` | `u8` | 1 or 0 |

**Grounds**, a list in the order they were created (R17.18; A159).
A ground is a Seeder's canister from the moment it is fired, or a ground a card creates (R20.29, R20.30): it flies while its `delay` is above 0 and lies after that, and it is removed from the list when its time is over.

| # | Field | Type | Meaning |
| --- | --- | --- | --- |
| 1 | `team` | `u8` | The team of the Seeder that fired the canister, or of the unit whose death, pulse or shell made the ground (R20.29, R20.30, R21.17) |
| 2 | `attacker` | `u32` | Unit ID of that unit |
| 3 | `pos` | 2 x `Fx` | Where the canister lands: the position of the unit picked, as it was when the canister was created; the centre of a card's ground |
| 4 | `radius` | `Fx` | The Seeder's splash radius, or the radius the card's rule gives |
| 5 | `delay` | `u16` | Ticks until the canister lands; the ground lies when this is 0 |
| 6 | `ticks_left` | `u16` | Ticks the ground lies, or has left to lie |
| 7 | `burns` | `u8` | 1 or 0: Incendiary Canisters, and the ground of Incendiary Shells |
| 8 | `freezes` | `u8` | 1 or 0: Cryo Canisters |
| 9 | `toxic` | `u8` | 1 or 0: Toxic Canisters, and the grounds of Toxic Swarm and Toxic Pulse (R20.29) |
| 10 | `slows` | `u8` | 1 for a Seeder's ground, 0 for a ground a card creates (R20.29) and for acid |
| 11 | `acid` | `u8` | 1 or 0: the ground of Acidic Retort (R21.17) |

**Distance fields**, a list with one item per team that has a player in the match, in ascending team order (rule R8.2).
Each item is the team ID (`u8`) and the list of that field's cells in row order (row 0 first, each row from column 0; the count is rows x columns), each cell being `dist` (`u16`) then `label` (`u32`).
The distance fields are part of the state and are in no canonical bytes and no digest (A264): a field follows from the walls and from where its team's enemies stood at its last rebuild, at most 5 ticks before, and those positions were in the digest; two clients whose fields differ differ in a unit's position as soon as a unit follows the field.

A test fails if a field is added to the other structures without being added to the digest (HR9).

### 6.6 The tick procedure

`step(state)` advances the battle by one tick.
Let T be `state.tick` when it is called.
The steps run in this order; the rule for each is in section 8.

1. **Fields.** For each team: if `T % 6 == team % 6`, rebuild that team's distance field (R8.2).
2. **Targets.** Every living unit chooses its target (R8.3).
3. **Movement.** Every living unit's new position is computed from one snapshot of all positions: its own move, the pushes of separation, then walls and bounds.
   Then the holding counter is updated (R8.4 to R8.6).
4. **Timers.** Every living unit's cooldown and Expendable timer count down; then its poison and its burn count down and do their damage (R8.11); then the grounds it stands on slow, burn, freeze and poison it (R17.19, R20.29); then a Static Barrier it stands in slows it and, each third tick, chills it, and its mark and its chill count down (R20.22, R20.30); then Field Repairs counts and heals (R20.21); then its timers of section 21 count down: intangible, reviving with its HP, haste, Bulk Up with its healing (R21.1, R21.6, R21.10); then Regeneration heals it (R21.11); then its time on acid counts down, and an acid ground it stands on starts it again (R21.17).
5. **Interception.** Interceptors shoot at rockets, and shoot them down or miss (R8.7).
   Then the pending counters are made (R21.5).
6. **Attacks.** Units attack: melee damage lands now, ranged attacks create projectiles (R8.11), and a Seeder's launch creates grounds (R17.17).
   Then the pending counters are made (R21.5).
7. **Projectiles.** Every projectile, including those created in step 6, moves and is tested for hits (R8.8, R8.9).
   Then every delayed blast that existed before this step counts down, and goes off at 0 (R8.8).
   Then every ground counts down: its `delay` while its canister flies, its `ticks_left` once it lies (R17.18).
   Then the pending counters are made (R21.5).
8. **Kill effects.** The deaths of this tick, and the falls of R21.6, are processed in the order they happened (R8.10).
   Then every living Summoner that is not frozen, and was not itself created in this step, counts its `summon_ticks` down, and summons 4 Thralls at 0 (R21.14).
9. **End.** `state.tick` becomes T + 1.
   The battle is over if rule R8.15 says so.
   This is the only place the end is tested, so every battle runs at least one tick, also when one side has no units.

A unit that dies in steps 4 to 8 has `alive = 0` from that moment: it can no longer be damaged, targeted or healed.
The exception is step 6, where the list of attackers is fixed before the first attack, so that two units that kill each other in the same tick both land their blow whatever their IDs (R8.11).
A Berserker that falls under Undying (R21.6) does not die: it stays alive, reviving, and its fall joins the death list.

**The hook (Q293).** `step_with(state, frame, after)` is the same procedure, and calls `after` with the name of a part of the tick each time that part has finished: step 1 (with the emptying of the tick's working memory before it), the rebuild of the uniform grid before step 2 (R8.4), step 2, step 3, the rebuild of the grid after step 3, and steps 4 to 9, each on its own: eleven calls, in that order, in every tick.
`after` is given the part's name and nothing else, so it can neither read nor change the state.
`step` is `step_with` with an `after` that does nothing, so there is one procedure, and a caller that passes nothing pays nothing for the hook.
`sim` still reads no clock (R6.2): a tool that wants to know where a tick's time goes reads its own clock in `after` (section 9.3).

### 6.7 The state digest

- **R6.26 Canonical bytes.** The digest input is the ASCII text `mgd/state/1` followed by the state fields in the order of section 6.5, without the distance fields (A264).
  Integers are written little-endian at their stated width; an `Fx` is its raw `i32`; a list is a `u32` count followed by its items, and every list in section 6.5 that is written is written this way; a group whose size is fixed by the rules (the generator's four words, a value per kind, a value per tech, a value per slot) is written as its items with no count; nothing else (no padding, no type tags) is written.
- **R6.27 Digest.** The digest is the first 16 bytes of the BLAKE3 hash (plain hashing mode) of those bytes.
  It is shown and logged as 32 lower-case hexadecimal digits.
  The "result code" of a round is the first 8 of those digits, written as two groups of four separated by a hyphen; it appears in the log and in the debug overlay (section 13.7), not on the result screens.
- **R6.28 When.** Every client computes the digest of the starting state (tick 0), then after every tick whose new `tick` value is a multiple of 30, and of the final state when the battle is over.
  When the battle ends on a tick that is a multiple of 30, only one digest is computed for that tick, and it is the final one.
  Each is sent to the other players (section 7.5).
  The tick-0 digest proves that every client built the same armies from the same plans.
- **R6.29 Confirmation.** A round result is **verified** when every digest another player sent for that round and attempt, the final one included, equals the local one for the same tick; section 7.5 has the exact rule (HR3).
  Because the digest covers the whole state, equal digests mean equal survivors, equal HP and equal statistics, which is "the same result for the same reasons" (HR2).
  What happens when digests differ is rule R7.12.

### 6.8 Smoothing for display

Rendering draws units between ticks: `session` keeps each unit's position at the previous tick and the current tick and hands both to `render` with the fraction of a tick that has passed in real time, and `render` blends them by that fraction (Q84).
Projectiles are blended the same way: each is drawn between where it was at the previous tick (its position less its last step) and where it is now, by the same fraction (Q210).
This happens outside `sim`, in floats, and never changes the state (CA4, ST5).

## 7. Networking

### 7.1 Model

No client ever sends game state.
Players exchange their plans before each battle, every client runs the battle itself, and clients compare digests of their states to prove they agree (HR1 to HR3).
During a battle the network carries only digests, chat, speed choices and keep-alives (and, rarely, a surrender, the news that a player is gone or a changed choice on sharing, R22.12), so latency and loss cannot change or stall a fight (NE3).

- **R7.1 Topology.** A match is a star: every client has one connection, to the host's client.
  The host relays the messages marked "relayed" below, unchanged, to every other client; its own messages of those types go to every client.
  The host has no authority over results: it paces the match (it starts phases), runs the lobby and puts match-ending messages in one order, and nothing else.
  Up to 8 players can be in one match; the duel layout seats 2.
- **Transport.** Connections use the iroh library behind the `Transport` interface (section 5.2): clients connect by the host's public endpoint ID, directly where the networks allow and through a relay otherwise, encrypted end to end.
  The application protocol name is `mgd/1` and does not change with the protocol version of R7.2.
  The joiner opens one two-way stream; every message travels on it.
  The relay address is a client setting: empty (after trimming) means the library's public relays and address lookup; otherwise only the given relay server is used, with no address lookup, and its address is included in the invite in the form the library writes it (with a trailing `/`).
  An address is refused if the library cannot read it, if it has no `http` or `https` scheme and host, or, when hosting, if that written form is over 255 bytes.
  Before writing code against the library, read the source of the pinned version: its interface changes between releases.

### 7.2 Messages on the wire

- **R7.2 Envelope.** Every message is 12 header bytes followed by a payload: the four bytes `4D 47 44 31`; the protocol version as `u16` little-endian (1 in the first milestone, 4 since the third, 5 since `SetName`, 6 since the AI's levels, 7 since the reinforcement cards, 8 since the lobby's sharing agreement: section 4.4); the message type as one byte; one zero byte; the payload length as `u32` little-endian.
  The payload is the message's fields in the listed order, encoded with postcard 1 (`serde` derive on a struct with exactly those fields).
  The payload is at most 65,536 bytes.
  On the stream, envelopes follow each other with nothing between them: a reader takes 12 bytes, checks them, then takes the payload.
- **Field encodings** (postcard's, stated so that nothing is left to a guess).
  `u8`: one byte.
  `u16`, `u32`, `u64`: a variable-length integer.
  `i32`: a zigzag variable-length integer.
  Yes/no: one byte, 0 or 1.
  Text: its length in bytes as a variable-length integer, then UTF-8.
  A byte string: its length, then the bytes.
  A field given as "N bytes" (`match_id`, `commitment`, `nonce`, `digest`): a fixed array `[u8; N]`, written as exactly N bytes with no length.
  A list: its count as a variable-length integer, then the items.
  A group of fields: the fields in order, nothing between them. (The canonical bytes of the state digest, R6.26, and the hash inputs below do not use postcard; they are fixed-width as stated there.)
- **R7.3 Bad input.** A wrong first four bytes, a different protocol version, a reserved byte that is not zero, an unknown type, a length over the limit, a payload that does not decode, bytes left over after decoding, or a value outside the range its field allows (a `name` of more than 24 characters and a `Chat` text of more than 200 are such values, Q74): the receiver closes that connection with the close code 1, "protocol error" (for a version difference, code 2, "version"), logs it, and does not panic (CQ9).
  The range check covers the fields for which this section gives a range or a list of choices: `from` (R7.4), slots, colours, `walls`, the layout, the `phase` of `Commit` and `Reveal`, and `seats` (in slot order, at most 8, an empty seat with colour 0 and no name, a `level` of 1 to 3 on an AI seat and 0 on any other).
  Attempt numbers, ticks and whether a round fits the match are left to R7.19, and the number of seats is not checked against the layout.
  Bytes beyond the length the header gives count as bytes left over, and fewer as a payload that does not decode.
  A reserved byte that is not zero is found before the version is compared, so it is a protocol error (code 1) even from another version.
  A normal close has code 0.
  A property test feeds random bytes to the decoder.
- **R7.4 Sender.** Every payload starts with `from`: the sender's slot as `u8` (255 in `Hello`, before a slot exists).
  The host checks that `from` on every message from a client is that client's slot, and treats anything else as a protocol error.
  A relayed message, and a `Surrender` the host passes on, keeps the `from` of the player it came from; the host's own messages carry `from` 0.
  Receivers look players up by `from`, never by connection or position (TC9).
- **Text.** A "character" is a Unicode scalar value (a Rust `char`).
  "Trimmed" means leading and trailing Unicode white space removed.
  "Control characters" are those of the Unicode category Cc.
  The sender applies the limits; a receiver that gets a `name` or a chat `text` over its limit, counted in characters as it arrives, treats it as bad input (R7.3; Q74).
  `game_version` and `host_version` are the version of the `game` package as Cargo knows it, ASCII, at most 32 bytes (longer is a protocol error), compared byte for byte.

| Type | Name | Route | Fields after `from` |
| --- | --- | --- | --- |
| 1 | `Hello` | joiner to host | `game_version`: text; `name`: text, at most 24 characters; `shares`: yes/no, whether the joiner shares their matches (R22.12) |
| 2 | `Welcome` | host to joiner | `your_slot`: `u8`; `lobby`: the `Lobby` fields below |
| 3 | `Refuse` | host to joiner | `reason`: `u8` (1 version differs, 2 match is full, 3 match already started, 4 lobby closed); `host_version`: text |
| 4 | `Lobby` | host to all | `layout`: `u8` (section 12.5); `settings`: `walls` (`u8`: 0 off, 1 to 5 that wall layout of section 12.5, 6 random), `draft_ban` (yes/no), then the settings of section 4.4 (A142): `build_timer_s` (`u16`: 30, 60, 90, 120 or 180, or 0 for No limit), `last_player_timer` (yes/no), `starting_lp` (`u16`: 1 to 10,000), `points_to_win` (`u16`: 2,000, 3,000 or 5,000), `bans_per_player` (`u8`: 1 to 3), `gold_per_round` (`u16`: 150, 200 or 300), `packs_per_round` (`u8`: 2 to 5), `longest_battle_s` (`u16`: 180, 240 or 360), `starting_gold` (`u16`: 0, 100 or 200; R17.13), `cards` (yes/no; R20.1), `card_ruleset` (`u8`: 0, the random draw of R20.4, the only one there is); a value outside its list is a protocol error; `seats`: a list with one item per seat of the layout, in slot order: `slot` (`u8`), `kind` (`u8`: 0 person, 1 AI, 2 empty), `level` (`u8`: the level of an AI seat, 1 Easy, 2 Medium or 3 Hard, and 0 for a person or an empty seat; any other value, 4 included, is a protocol error; R19.1, R19.3), `name` (text; empty for an empty seat), `colour` (`u8`: the entry number 1 to 8 of section 12.6; 0 for an empty seat), `ready` (yes/no), `shares` (yes/no: whether the seat's player shares their matches, R22.12; no for an AI's seat and an empty one) |
| 5 | `SetColour` | client to host | `colour`: `u8`, 1 to 8 |
| 6 | `SetReady` | client to host | `ready`: yes/no |
| 7 | `Start` | host to all | `match_id`: 16 bytes; then the `Lobby` fields as they stand |
| 8 | `Phase` | host to all | `round`: `u32`; `attempt`: `u8`; `phase`: `u8` (1 ban, 2 build, 3 replay the battle) |
| 9 | `Commit` | relayed | `round`: `u32`; `attempt`: `u8`; `phase`: `u8` (1 ban or 2 build, never 3); `commitment`: 32 bytes |
| 10 | `Reveal` | relayed | `round`; `attempt`; `phase` (as in `Commit`); `nonce`: 32 bytes; `plan`: byte string |
| 11 | `Digest` | relayed | `round`; `attempt`; `tick`: `u32`; `last`: yes/no; `digest`: 16 bytes |
| 12 | `Continue` | relayed | `round`: `u32`; `attempt`: `u8` |
| 13 | `Surrender` | client to host, then host to all, the sender included | none |
| 14 | `Chat` | relayed | `text`: at most 200 characters |
| 15 | `Rematch` | relayed | `wanted`: yes/no |
| 16 | `Leave` | client to host | none |
| 17 | `Gone` | host to all, the named player included | `slot`: `u8`; `reason`: `u8` (1 left, 2 connection lost, 3 overdue, 4 protocol error) |
| 18 | `Ping` | client to host and host to client | `n`: `u32` |
| 19 | `Pong` | the reply | `n`: `u32`, the value of the `Ping` it answers |
| 20 | `Speed` | relayed | `speed`: `u8` (1, 2 or 4) |
| 21 | `SetName` | client to host | `name`: text, at most 24 characters (A190) |
| 22 | `SetShare` | client to host in the lobby; relayed from `Start` | `shares`: yes/no (R22.12; A274) |

The `plan` of a `Reveal` is the postcard encoding of a `RoundPlan` (R8.21: `packs` as a list of `kind` `u8`, `x` `i32`, `y` `i32`, `rotated` yes/no, `first_unit_id` `u32`; then `techs` as a list of `kind` `u8`, `tech` `u8` with the tech's number from section 12.3; then `levels` as a list of `u32`, each a pack's `first_unit_id`; then the fields of R20.8: `card` `u8`, `card_kind` `u8`, `card_tech` `u8`, `card_pack` `u32`, `drops` as a list of packs like `packs`, each followed by its `level` `u8`, `moves` as a list of `first_unit_id` `u32`, `x` `i32`, `y` `i32`, `rotated` yes/no, `sells` as a list of `u32`, and `beacon` as a list of six `i32`, the x and y of the circle's centre, of the bend and of the end) in a build phase, or of a ban list (a list of kind numbers as `u8`) in the ban phase.
`x` and `y` are the raw `Fx` values of the pack's centre, and so is every coordinate of a move and of a beacon.
An empty plan is 11 bytes: three empty lists, `card` 0, `card_kind` 255, `card_tech` 255, `card_pack` 0 and four empty lists.
Kind numbers are 0 to 15 in the order of section 12.1, the 16 kinds that can be bought, and tech numbers 1 to 53 (section 12.3).
Kind 16, the Thrall, is a kind of the battle state only (section 6.5): a plan or a ban list that names it is rejected as one that names an unknown kind (R8.22, R8.29).
The widening of these two ranges for the Summoner did not raise the protocol version: the game version tells the builds apart (R7.6), as it did for the Seeder and for Chaff Bay.
Bytes left over after decoding a `plan` make it an invalid plan (R7.11).

The ban phase uses `round` 0 and `attempt` 0 in `Phase`, `Commit` and `Reveal`.
Build phases use the round's number and `attempt` 0.
A replay is announced with `Phase` (the round, `attempt` 1, `phase` 3) and has no `Commit` or `Reveal`.

A change to any message, field or order is a new protocol version (NE5).
Two things never change, so that clients of different versions can still tell each other why they cannot play: the envelope, and the layout of `Refuse`.

- **R7.19 A message the receiver's state does not expect.** Decoding errors and out-of-range values are R7.3.
  For a well-formed message:

  | Case | What the receiver does |
  | --- | --- |
  | A host-only type (`Welcome`, `Refuse`, `Lobby`, `Start`, `Phase`, `Gone`) arriving at the host; `Hello` a second time; a second `Commit` or `Reveal` from the same player for the same round and phase; a second `Digest` from the same player for the same round, attempt and tick; a `Digest` whose tick is not a multiple of 30 and that is not `last`, or whose tick is over the match's longest battle in ticks (section 4.4); a `Phase` that does not follow from the receiver's match state (R7.7); a client-only type (`Hello`, `SetColour`, `SetReady`, `SetName`, `Leave`) arriving at a client; a second `Welcome`; `Lobby` or `Start` arriving during a match before Game over; a first message to the host that is not `Hello`; `Start` arriving anywhere but in the lobby; `Lobby` before `Welcome`; `Refuse` after `Welcome`; a `Commit`, `Reveal`, `Digest` or `Continue` for a round or attempt that has not started yet, or a `Commit` or `Reveal` whose `attempt` is not 0; a host-only type whose `from` is not the host's slot 0 | Protocol error |
  | Anything about a round, attempt or phase that is already over (`Commit`, `Reveal`, `Digest`, `Continue`); `SetColour`, `SetReady` or `SetName` after `Start`; a match message (`Phase`, `Commit`, `Reveal`, `Digest`, `Continue`, `Surrender`, `Speed`) in the lobby or after the receiver reached Game over; `SetColour` for an entry another seat holds; a second `Continue` for the same round and attempt; a `Rematch` that arrives when the receiver is back in the lobby; a `SetShare` arriving at a client in the lobby, where the host's `Lobby` says a seat's choice | Ignored |
  | `Reveal` before the receiver has every `Commit`; `Digest` for the current round and attempt at a tick the receiver's battle has not reached (handled when it gets there, or as a difference if its battle ends first, section 7.5); `Continue` before the receiver's Result screen; `Rematch` before the receiver reached Game over | Kept, and handled when the receiver gets there |
  | `Chat`, `Ping`, `Pong`, `Speed` during a match; `SetShare` at the host in the lobby, and everywhere from `Start`, Game over included (R22.12) | Handled in every state |

  Where more than one row fits: a message of a type its sender may never send is a protocol error whatever else holds; otherwise a message about something already over, or one arriving in the lobby or after Game over, is ignored, but for a `SetShare`, which the last row takes; otherwise a message for the current round and attempt that fits the "kept" row is kept.
  "Already over" and "not started yet" are judged against the receiver's own match state: the round and attempt it is in.

  Readings that stand (Q180): before `Welcome` a joiner expects only `Welcome` or `Refuse`; it ignores `Ping` and `Pong`, and anything else is a protocol error, shown as an unreachable host (section 7.3).
  A relayed message that carries the receiver's own slot as `from` is ignored, except `Surrender` (R7.21).
  A `Commit` or `Reveal` whose `phase` does not fit its round (ban with a round other than 0, build with round 0) is ignored, not an offence.
  A match message that arrives after the receiver reached Game over is ignored before a `Digest`'s tick is checked.
  A `Digest` for the current round and attempt is kept from the Build state on; a second `last` digest from the same player at another tick counts as a difference (section 7.5), not as an offence.

- **R7.20 The host checks before it relays.** The host applies R7.3, R7.4 and R7.19 to every message from a client before relaying it.
  A client that commits a protocol error is disconnected by the host, which sends `Gone` (reason 4) to everyone: that player forfeits.
  A client that receives a malformed message from the host treats it as a protocol error by the host and closes the connection, which makes the host gone for it.
  A message that passes these checks is relayed at once, whatever the host's own state then does with it (handles it, keeps it or ignores it), because clients need not be in the same state.
  Whether a revealed plan follows the game's rules is not the host's business: every client judges that for itself (R7.11).
  A match message (`Phase`, `Commit`, `Reveal`, `Digest`, `Continue`, `Surrender`, `Speed`) that reaches the host while it is in the lobby is neither used nor relayed (Q176).
  A `SetShare` is used in the lobby and relayed from `Start`, Game over included (R22.12).

### 7.3 Hosting and joining

- **R7.5 Invite.** The invite is the text `MG1` followed by the base32 encoding (RFC 4648 alphabet in lower case, no padding) of: the host's 32-byte endpoint ID, then, only if the host uses its own relay, that relay's address as UTF-8 text (a URL with its scheme, as the network library writes relay addresses, at most 255 bytes).
  Without a relay address it is 55 characters.
  From a pasted invite every white-space character is removed, wherever it is, and the whole text, `MG1` included, is read without regard to case.
  It is valid if it starts with `MG1`, decodes, holds at least 32 bytes, and any further bytes are at most 255 bytes of UTF-8 (this much `protocol` checks).
  It does not decode if its length is one that no byte string encodes to, or if its unused final bits are not zero.
  An empty relay address is encoded as no relay address.
  A relay address the network library then refuses when connecting is shown with the same message as an invalid code, and so is an invite whose 32 bytes are not a key the network library accepts (Q72).
  A joiner uses the invite's relay for that connection whatever its own relay setting is.
- **Hosting (NE1).** Main menu, Host match: the client starts a session, opens the lobby with the host in seat 0 and shows the invite.
  One action.
  Nothing is put on the clipboard until the host presses Copy (Q113).
  If the session cannot start, the main menu shows "Could not start a session. Check your connection." with Retry.
- **Joining (NE1).** Main menu, Join match: a panel with one field, filled in already if the clipboard holds a valid invite; Connect.
  Two actions when the invite was copied.
  The client connects, sends `Hello`, and on `Welcome` opens the lobby.
  A Join with a text that is not a valid invite is accepted as a command and fails on screen like the other join failures below (Q180).
- **R7.6 The host's answer to `Hello`.** `Refuse` 1 if `game_version` differs from its own; `Refuse` 3 from `Start` until the players are back in the lobby (Game over included); `Refuse` 4 while the host is leaving (after it pressed Leave and before its connections are closed), to every connection not yet seated and to any that arrives meanwhile (Q180); `Refuse` 2 if no seat is empty; otherwise `Welcome` with the lowest empty slot and the lowest free colour entry, then `Lobby` to every other client.
  After a `Refuse` the host closes the connection (code 0).
  A connection that has not sent `Hello` within 10 s of the moment the host learns of it is closed.
  On the network transport the host learns of a connection only with its first message, so a connection that never sends anything is never seen by the game and holds no seat; the network library's own idle limit drops it (Q83).
  The name is trimmed and stripped of control characters (a name of more than 24 characters is refused on arrival, R7.3); an empty name becomes "Player" and the slot number plus 1.
  The joiner's seat takes the `shares` of its `Hello` (R22.12).
- **A different protocol version.** A host whose first message from a joiner has another protocol version in its envelope answers with `Refuse` 1 and closes with code 2.
  A joiner that receives a message with another protocol version reads it as a `Refuse` if its type is 3 (that layout never changes) and closes with code 2 otherwise.
  In both cases, and when it sees the connection closed with code 2, it shows the version message below, with "another version" in place of X when it has no `host_version`, or when the `host_version` of that `Refuse` is not at most 32 bytes of printable ASCII (space to `~`; Q118).
- **Failures (NE2).** Each leaves the player on a usable screen:

  | Situation | Message | Where the player lands |
  | --- | --- | --- |
  | The text is not a valid invite | "That code is not valid. Check that you copied all of it." | Join panel, text kept |
  | No connection or no `Welcome` within 20 s | "Could not reach the host. They may have closed the game." | Join panel; Connect reads "Retry" |
  | `Refuse` 1, or a protocol version difference | "The host is on version X and you are on version Y. Both players need the same version." | Join panel |
  | `Refuse` 2 | "That match is full." | Join panel |
  | `Refuse` 3 | "That match has already started." | Join panel |
  | `Refuse` 4, or `Gone` naming the host with reason 1 while in the lobby | "The host closed the lobby." | Main menu |
  | The connection closes in the lobby without such a message | "Connection lost." | Main menu; the Join panel keeps the invite |

- **Lobby.** The host's client owns the lobby: it applies `SetColour` (only an entry no other seat holds), `SetReady`, `SetName` and `SetShare`, and sends `Lobby` after every change, including its own edits of the match settings.
  A `SetName` gives the sender's seat that name, treated as the name of a `Hello` is (R7.6): trimmed, stripped of control characters, and an empty one becomes "Player" and the slot number plus 1; the host changes its own name the same way, with no message (A190).
  A changed name leaves every `ready` as it is, and two seats may hold the same name, as two joiners with one name always could.
  A `SetShare` gives the sender's seat that `shares` and leaves every `ready` as it is; the host changes its own seat's the same way, with no message (R22.12).
  The name of a seat stays as it is from `Start` until the players are back in the lobby.
  Changing a setting clears every `ready`.
  Start is possible when every seat of the layout is filled and ready, the host's own included.
  `Start` carries a fresh `match_id` of 16 random bytes and is followed at once by the first `Phase`: (0, 0, ban) with draft/ban on, otherwise (1, 0, build).
  Every player's battle speed is 1 at `Start`.
  A joiner stays in the lobby after `Start`; its match begins, on screen and in the log, when the first `Phase` arrives, so that no match exists without a phase, and a joiner whose host is gone in between is still in the lobby and returns to the main menu (Q87).
- **Leaving.** A client that leaves the lobby sends `Leave` and closes; the host empties the seat and sends `Lobby`.
  A host that leaves, in the lobby or in a match, first sends `Gone` naming its own slot with reason 1 to every client, then closes.
  In a match, see R7.21.
- **R7.10 Wall layout.** The host picks the `walls` setting in the lobby: off, one of the five layouts, or random.
  With random, the match uses wall layout number 1 + (v % 5), where v is the first 8 bytes, as a little-endian `u64`, of BLAKE3(`mgd/walls/1`, `match_id`); every client computes it.
  The layout stays the same for the whole match and is visible from the first build phase.
  A `walls` value above 6, which no decoder produces, gives no walls.

### 7.4 Planning: commit, then reveal

- **R7.7 Phases.** The host sends `Phase` to start the ban phase, each build phase, and a replay.
  A client starts that phase's timer when the message arrives, with its full time from that moment (Q94).
  The only `Phase` messages that follow from a client's match state are: the first one after `Start`, which is (0, 0, ban) with draft/ban on and (1, 0, build) without; (1, 0, build) after the ban phase's plans were applied; (n + 1, 0, build) while the client is on, or has finished, the Result screen of a round n that was verified and did not decide the match; and (n, 1, replay) while it is on, or has finished, the Result screen of round n, attempt 0, not verified.
  Any other is a protocol error (R7.19).
  A client whose local player is out while the match goes on (three or more players) no longer moves through the phases itself: for it, every `Phase` for a later round, attempt or phase than the one it is in follows, and it keeps watching to the end of the match (Q174).
- **R7.8 Commit.** When a player locks in (or their timer ends), the client encodes the plan to bytes P, draws a 32-byte nonce N from the random source, and sends `Commit` with commitment = BLAKE3(`mgd/plan/1`, `match_id`, `round` as `u32` little-endian, `attempt` as one byte, `phase` as one byte, the player's slot as one byte, N, P).
  After this the plan cannot change.
- **R7.9 Reveal and the round seed.** When a client holds a `Commit` from every player still in the match, it sends its `Reveal` with N and P. When it holds every `Reveal`, it goes through the players in slot order: it recomputes the commitment from the received N and P and compares, decodes P, and validates and applies it (R8.22, or R8.29 for bans).
  A `Commit` or `Reveal` that arrives from a player who is out by then is ignored, and the client of a player who is out sends neither (Q316).
  A plan revealed before its player went out stays and is applied with the others.
  If any plan fails, R7.11 applies.
  Otherwise, after a build phase, the round seed is the first 8 bytes, as a little-endian `u64`, of BLAKE3(`mgd/seed/1`, `match_id`, `round` as `u32` little-endian, `attempt` as one byte, then the N of every player whose plan was applied this round, in slot order), and the client creates the battle (R8.14) and starts it at once.
  No start signal is needed, because clients do not have to run in step.
  After the ban phase, the host waits 2 s (while every client shows the bans, section 10.4) and then sends `Phase` (1, 0, build).
- For a replay (attempt 1) nothing is exchanged again: the plans and nonces are those of attempt 0, and the seed differs because `attempt` is part of it.
- The hash inputs in this section are plain concatenations of the listed byte strings, with BLAKE3 in its plain hashing mode; the text labels are ASCII without a terminator; `match_id` is its 16 bytes and a nonce its 32 bytes.
- **R7.11 A plan that breaks the rules.** A revealed plan is invalid if it does not match its commitment, does not decode, leaves bytes over, or fails validation.
  Every client reaches the same verdict from the same bytes: every player whose plan is invalid forfeits, with the reason "sent a plan that breaks the rules", and the failing entry is logged.
  If that leaves one team in the match, as in a duel, that team wins; if it leaves none (both plans of a duel were invalid), the match is a draw; either way the battle is not run.
  If it leaves two or more teams (only possible with three or more players), the plans that passed stay applied and the round goes on without the players who forfeited (Q86, A176; treemom: "remove offending player"): after a build phase Battle n follows as after any reveal, with no units of a player who forfeited (R8.14) and its seeds made from the nonces of the plans that passed (R7.9, R16.6), and the round counts like any other; after the ban phase the bans that passed are shown and the host sends `Phase` (1, 0, build) as usual.

### 7.5 Confirming the outcome

- **Digests.** During a battle each client sends `Digest` for tick 0, for every 30th tick, and for the final state with `last` set (R6.28).
  When the battle ends on a 30th tick, one `Digest` is sent for that tick, with `last` set.
  A client compares each digest it receives with its own digest for the same round, attempt and tick as soon as it has both.
- **The sync line**, shown only while the debug tools are on (section 10.1; Q203), on the Battle screen and on the Result screen, shows: "In sync (tick N)", N being the latest tick at which every player's digest matched; "Waiting for the other player's check" when another player's digests are more than 90 ticks behind the local battle; "Results differ" from the first mismatch on.
  It is empty until a first digest matched (Q180).
  The battle never pauses for any of these.
- **Verified.** The round result is verified when, for every other player, the client holds their `last` digest, that digest is for the tick on which the client's own battle ended and equals the client's own final digest, and every other digest received from them equals the client's own digest for the same tick.
  A received digest that has no counterpart on this client (a `last` digest for another tick than the client's own final tick, or any digest for a tick after it) is a difference like any other: the two battles did not end on the same tick.
  It counts as differing at the lower of its own tick and the client's final tick, and is judged once the client's own battle has ended.
  The Result screen shows nothing more for a verified round; the status goes to the log (`round_result`, section 13.2; the result code is the start of the digest in `battle_ended`, R6.27), and both are shown in the debug overlay.
  Only then are the LP changes of R8.16 applied.
- **R7.12 Mismatch.** If any digest of the round differs (at tick 0, at a 30th tick, or the last) or has no counterpart, the round is **not verified**, also when the last digests agree: the battle still plays to its end; no LP changes and its statistics are discarded; every client shows that the round does not count and will be replayed (section 10.7, which gives the words with and without the debug tools) and writes a mismatch report (section 13.4) and a `mismatch` event.
  After the Result screen the host sends `Phase` (n, 1, replay) and every client runs the battle again as attempt 1.
  If attempt 1 is also not verified, its Result screen says that the match cannot be completed instead, a second report is written, and the match ends with "Match ended: results could not be verified" and no winner.
  With more than two players the same rule holds: a majority never overrules a minority.
  With three or more players, a round in which one player's digest differed and another player is gone before their `last` digest arrived is not verified on every client and is replayed (Q175); the player who is gone has forfeited by then (R7.13).
- **R7.13 Not confirmed.** In a duel, if the other player is gone (R7.14) before their `last` digest arrived, the round is **not confirmed**: the Result screen shows the result this client computed, saying that the other player disconnected and the round does not count (section 10.7), no LP changes are applied, its statistics are discarded as for a round that is not verified, and that player forfeits when the Result screen ends, which ends the match with the remaining player as winner.
  This also holds if that player's earlier digests had differed (there is nobody left to replay with; the mismatch report and the `mismatch` event are still written, Q180).
  With three or more players no round is "not confirmed" (A177; treemom: "it's best to just continue play and cause a loss for them"): a player who is gone in Battle before their `last` digest arrived, in a round robin before the one of every board, forfeits at once, as a player who surrenders in Battle is out at once (R7.21).
  The battle goes on with their units in it, their digests are no longer compared, and the round is verified or not by the digests of the players still in the match (R7.12); with no other person left in it, the round counts when the battle has ended, as against the AI.
  If a digest of theirs had differed before they were gone, the mismatch report and the `mismatch` event are still written for that board (Q180), and the round is judged without them all the same.
  If the forfeit leaves one team in the match, the match is over at once, as after a surrender.
  An AI seat is gone only on a client that lost the host (section 7.6); it sends no digest, so in Battle it forfeits at once there, with the other players.
  A player who is gone after their `last` digest arrived changes nothing about the round: it is verified or not as usual, and the rule for a player gone in Result applies (section 7.6).
- LP changes are applied in exactly one case: the round is verified (or, against the AI, the battle has ended).
  A round that is not verified or not confirmed never decides a match by life points.
- **R7.22 The Result screen's clock, and what follows.** While a client is still waiting for a `last` digest from a player who is not gone, Continue is disabled and the screen's 10 s timer has not started; with the debug tools on, its Result screen also shows "Checking with the other player..." and the LP changes as pending (section 10.7; Q203).
  The timer starts when the status is final: verified, not verified (with every `last` digest in), or not confirmed.
  The screen is done when the timer ends, or earlier when the local player and every other player who is not gone have sent `Continue` for this round and attempt; a `Continue` that arrives while the local battle still runs is kept for the Result screen (Q94).
  Then:
  - if the status is verified and the round decided the match (R8.30), or it is not verified on attempt 1, or it is not confirmed, where the absent player's forfeit ends the duel (R7.13): Game over, on every client by itself;
  - otherwise the host sends the next `Phase` (R7.7) when its own screen is done.
    A client whose screen is done before that message arrives shows "Waiting for the host..." on the Result screen; a `Phase` that arrives while the Result screen is still counting ends the screen at once.
- A client never adopts another client's result, winner or state (HR3).

### 7.6 Connections that fail, waiting, and the end of a match

- **Keep-alive.** From `Welcome` on, each side of a connection sends `Ping` every 2 s, with `n` counting up from 0; the other answers `Pong` with the same `n`.
  The round trip is shown in the debug overlay.
- **R7.14 The waiting allowance.** From `Start` until Game over, every player still in the match has an allowance of 60 s for the whole match.
  It only runs down, and only while the match is waiting on that player.
  A player is **late** while any of these holds, by the observer's own clock:
  1. nothing has arrived from them for more than 5 s;
  2. their `Commit` is missing and the phase's timer ended more than 5 s ago, the phase's timer being the build timer or, for the last player, the last player timer (R4.2); with no timer this never holds;
  3. their `Reveal` is missing and every commitment has been in for more than 5 s;
  4. their `last` digest is missing and the observer's own battle ended more than 5 s ago (more than the match's longest battle plus 5 s ago, 185 s to start, if one of their digests already differed in this attempt: the two battles are then no longer the same length, and the other may honestly run a whole battle longer);
  5. they are the host, and a `Phase` it owes is missing more than 5 s after it was due: the one after the bans (due 2 s after the observer applied them, R7.9) or the one after a Result screen (due when the observer's screen was done, R7.22).
     While a player is late their allowance decreases in real time (once, however many of the five hold).
     When it reaches 0 the player is **gone**: they forfeit.
     The host observes every other player and announces it with `Gone` (reason 3), sent to everyone, the overdue player included, before closing that connection; every client observes the host in the same way, decides by itself, and closes its connection.
     After a player has been late for 2 s, every client that observes it shows the banner "Waiting for NAME" with the seconds of allowance left.
     The allowance and the 5 s are data (section 12.4).
     There is no allowance in a match against the AI.
     A player who is out while the match goes on (three or more players) is never late, and nobody waits for them: the host keeps their connection, as a spectator's, and closes it only after 30 s in which nothing arrived from them, as outside a match; closing it changes nothing about the match (Q173).
- **Outside a match** (in the lobby and on Game over) there is no allowance: a connection on which nothing has arrived for 30 s is closed, and counts as a lost connection.
  The same 30 s limit applies in a match to a player who is out (R7.14).
- **Closed connections.** A player is also gone, at once, when their connection closes: they left, their game quit, or the transport gave up (its idle limit is set to 90 s so that the rules above decide first).
  In a match the host tells the others with `Gone` (reason 1 after a `Leave`, otherwise 2); in the lobby the new `Lobby` message says it and no `Gone` is sent.
  A client whose connection to the host closes treats every other player as gone, unless it was just told why: a client that receives `Gone` naming itself goes to Game over as the player who forfeited, with that reason, writes `connection_lost`, and expects the close that follows.
  `Gone` is not sent to a player who left or whose connection closed; it is sent to an offender or an overdue player before their connection is closed; a `Gone` naming the host shows "NAME disconnected", not "Connection lost" (Q180).
  There is no reconnecting in the first milestone.
  [Later: reconnect.]
- **Outcome (NE4).** When a player is gone: in the lobby, the seat is emptied (or, if the host is gone, the joiner returns to the main menu).
  In Ban, Build or Reveal, they forfeit at once.
  In Battle, R7.13: in a duel the battle finishes and the round is not confirmed; with three or more players they forfeit at once unless their `last` digest has arrived, and then the rule for Result applies.
  In Result: if the round already settled the match (it is verified and decided it, or it is not verified on attempt 1), nothing changes; otherwise they forfeit when the screen ends.
  In Game over, the rematch button is disabled.
  Every case shows a banner naming what happened and writes a `connection_lost` or `player_late` event and, where they forfeit, a `forfeit` event.
- **R7.21 Surrender, leaving, and one order for the end.**
  - A player can surrender in Ban, Build, Reveal and Battle.
    On the Result screen the escape menu's Surrender is disabled, because the round is being confirmed.
  - The surrendering client sends `Surrender` to the host.
    The host takes `Surrender` messages one at a time, in the order it receives or makes them, and sends each to every client (the sender included), unless the match is already over or that player is already out: those it ignores.
    In a duel the first one ends the match, so later ones are ignored.
    A surrender takes effect on a client when the message arrives from the host (on the host: when it sends it): that player is out (R8.30) and, in a duel, the match is over with the other player as winner.
  - Once the other player of a duel is gone, the match is settled (that player forfeits, R7.13): the escape menu's Surrender is disabled with the note "The other player has left", and "Leave match" sends `Leave` only and goes to the main menu.
  - "Leave match" in the escape menu is otherwise a surrender followed by leaving: the client sends `Surrender`, waits for it to come back (at most 2 s), then sends `Leave` and closes.
    On the Result screen, where there is no surrender, it sends `Leave` only and the rules for a gone player apply.
    Against the AI the same holds: Leave on the Result screen is a forfeit with the reason "left", unless the round already settled the match (Q89).
  - A client ends the match on the first match-ending event it handles (a surrender, a gone player, an invalid plan, the decision of R8.30, a second mismatch) and ignores later ones.
    Because surrenders and `Gone` come from the host in one order and the other events follow from data every client holds, clients agree on it.
    The one exception is two events crossing within the network delay, or two players losing each other: then each client keeps what it saw first, and each client's log records it.
- Because there is no server, two players who lose each other each see the other forfeit.

### 7.7 Battle speed

- **R7.18** Every player has a chosen battle speed: 1, 2 or 4.
  It is 1 at `Start` and is kept from round to round within a match.
  A player changes it with the speed control on the Battle screen, and their client sends `Speed`; a change is accepted only while the battle runs, not on the Result screen, and the choice is kept for the next round (Q91).
  Every client paces its battle at the lowest speed chosen by the players (people, not the AI) who are still in the match and not gone, so a battle runs faster only when everyone has asked for it, and any player can bring it back to 1x at once.
  With no person in the match (two AIs) the speed is 1x (Q91).
  A change applies on each client when the message arrives (on the sender: when it is sent); clients do not have to run in step, so nothing else is needed.
  The battle screen shows the player's own choice, the speed in use, and, when the two differ, who has chosen the slower speed.
  Speed changes how many ticks run per second of real time (section 5.4) and nothing in the simulation.

### 7.8 Latency and loss

The transport delivers every message, in order, or reports the connection closed; nothing in the rules depends on how long delivery takes, except the waiting allowance.
The automated two-client test (DV2) must finish a whole match with every round verified under: a one-way delay drawn evenly from 20 to 150 ms per message; 2% of messages delayed by a further 200 to 1,000 ms (a lost and resent packet); and, in a second run, a fixed one-way delay of 500 ms.
Order is kept in all of them: a delayed message delays those behind it.
The delays come from a seeded generator and a fake clock.

### 7.9 Chat

- **R7.15** Chat works in the lobby and in every match state (NE7).
  A message is at most 200 characters after trimming, and a longer one arriving from the network is bad input (R7.3); control characters are removed; an empty message is not sent.
  The host relays it to the players of that match and nobody else.
  The host drops a sender's messages beyond 5 in any 10 s, and every client, the host included, holds its own player's messages to the same limit before sending (Q180).
  `/gg`, `/gl`, `/nice` and `/wow` typed alone are sent as "GG", "Good Luck!", "Nice!" and "Wow!".
  Each player can mute any other player; a muted player's messages are dropped on arrival on the muting client only.
  There is no word filter.
  Chat text is never written to a log, a match file or a mismatch report.

### 7.10 Rematch

- **R7.16** On Game over each player may send `Rematch` with `wanted` yes (and take it back with no).
  A `Rematch` that arrives before the receiver reached Game over is kept (R7.19), at most one from each sender (Q180).
  When every player has asked, the host sends `Lobby` with the same seats, colours and settings and every `ready` cleared, and all clients return to the lobby.
  A new `Start` gives a new `match_id`.
  Rematch is available after every kind of ending, a match that could not be verified included, but not once a player is gone.

### 7.11 What leaves the machine

- **R7.17** The only things a client sends in a match are the messages above.
  Of personal information they carry the display name the player typed, and nothing else (HR7): no account, no machine or user name, no path.
  A direct connection lets the other player's machine see this machine's network address, and the relay and the network library's address lookup see it too; with the relay setting empty these are the library's public services.
  The network library also asks the router of the player's own network to open a port (port mapping), which lets more matches connect directly; the request does not leave that network, and where the router does not answer the connection is made as before (Q71).
  The game never displays or logs an address unless the player turns on network diagnostics (section 13.2).
  A feedback file (section 13.10) is sent by the game only when the player presses Send on the Feedback screen, to the game's own service and nowhere else; otherwise the player sends it, by attaching it to a GitHub issue the form opens in the browser or another way (Q226).
- **R18.19 What leaves the machine with feedback (A200).** The upload (R18.15) is the only connection the game opens besides a match's.
  For it the operating system looks up the service's name, and on Windows the system's certificate check may ask the certificate's issuer whether the certificate was withdrawn; the game sends neither of these itself (P60.7).
  What a feedback file may contain is unchanged (HR7, LG6; section 13.10): no display name, chat, relay address, log folder or path, and network addresses only in a diagnostics log the player ticked although the form marked it.
  The service sees the sending machine's network address, as any server does, and does not keep it (R18.17).
- **R22.11 What leaves the machine with a shared match** is in section 22.4: while the player has turned on Share matches, and never before, the game sends each finished match's file, with the display names of its players who share and no other person's, to the same service, the one thing it sends without a press.

### 7.12 Reaching eight players

Nothing in the messages, the lobby, the plan exchange or the digests assumes two players (TC4, NE6): slots run from 0 to 7; `seats` is a list; commitments, reveals and digests are collected from "every player still in the match", and those of a player who is out are ignored and never waited for (Q180); results are computed per team (R8.16, R8.30); a surrender or a forfeit puts one player out and ends the match only when one team is left; the seat count and the deploy zones come from the layout (section 12.5).
The first milestone ships the duel layout only, and proves the rest with an automated test: 8 simulated clients on the in-memory transport join a lobby on the test layout `test-8`, play two rounds with scripted plans, and verify every round.
[Later, with larger modes: the host passing on who is late, so that every client can show it.]

## 8. Entities and combat

The numbers these rules use are in section 12.
The rules are numbered R8.1 onward; a rule number never changes meaning once the spec is merged.
The numbers are labels, not a reading order: the rules appear in the order that explains them best, and R8.18 and R8.19 are not used.
Geometry follows section 6.2 exactly.
"Distance between two units" always means between their centres.

### 8.1 Units and their stats

- **R8.1 Effective stats.** A unit's stats are its kind's row in section 12.1 with its owner's techs for that kind applied, in the order the player bought them (domain rule 9), and then its owner's held cards (R20.19).
  Nothing else changes stats.
  Twelve of the stat techs and two behaviour techs, Lingering Ground and Swift Summoning, have **levels**: a player can own each up to three times for a kind, and the second and the third purchase are its levels 2 and 3 (Q349, A150).
  Every other tech, stat or behaviour, has one level.
  Each purchase is applied at its place in the purchase order: the first purchase of a tech for a kind makes the change of its "Level 1" column, each later one the change of its "Levels 2 and 3, each" column.
  The stat techs do exactly this:

  | Tech | Level 1 | Levels 2 and 3, each |
  | --- | --- | --- |
  | Range | attack range + 40 | attack range + 20 |
  | Armour | armour + 30 | armour + 15 |
  | Splash | Sentinel and Bruiser: splash radius + 10; Berserker: splash radius = 12; Artillery: splash radius + 15 (A145) | Sentinel, Bruiser and Berserker: splash radius + 5; Artillery: splash radius + 7.5 |
  | Hardened Frame | maximum HP x 6/5 | maximum HP x 11/10 |
  | Overdrive | move speed x 6/5 | move speed x 11/10 |
  | High-Caliber | damage x 23/20 | damage x 43/40 |
  | Rapid Fire | attacks per second + 0.2 | attacks per second + 0.1 |
  | Frenzy | attacks per second + 0.25 | attacks per second + 0.125 |
  | Stabilizer | minimum range = 75 | none: one level |
  | Barrier | barrier radius = 40, barrier HP = 1,500 | none: one level |
  | Expand Barrier | barrier radius + 30 | barrier radius + 15 |
  | Blast Radius | splash radius + 25 | splash radius + 12.5 |
  | Fortify | maximum HP + 250, armour + 15 | maximum HP + 125, armour + 7.5 |
  | Fortress Mode | barrier HP + 1,500, move speed = 0 | none: one level |
  | Wide Canisters | splash radius + 10 | splash radius + 5 |
  | Ranged Spawns | the Thrall's row for the owner (R21.13): attack range = 140, projectile = bullet, projectile speed = 175; nothing of the Summoner's | none: one level |

  Lingering Ground is a behaviour tech with levels, the one exception to the rule that only the techs that change a stat have them: the time a ground lasts is not a stat of section 12.1 (A159).
  Its first level adds 60 ticks to the time a ground of its owner's Seeders lies and each later level 30, read from its level when a canister is created (R17.18).
  Swift Summoning is the second such tech (A281): the time between a Summoner's groups is not a stat of section 12.1 either.
  Each of its three levels takes 30 ticks off that time, read from its level when the Summoner's timer starts again (R21.14).
  The decimals of this table are converted by R6.7 and the fractions applied by R6.10, each level on the result of the purchases before it: a Striker's Hardened Frame gives 600 x 6/5 = 720, then 720 x 11/10 = 792, then 792 x 11/10 = 871.2.
  After the techs and the cards: move speed per tick = move speed / 30 and projectile speed per tick = projectile speed / 30 (R6.11, dividing by the whole number 30).
  A unit starts a battle with HP = maximum HP and barrier HP = its barrier HP stat.
  Techs are applied as owned, without checking again that each applies to the kind or has that many levels: R8.22 step 4 has refused any other plan.
- **R20.19 Card changes to stats.** After the level (R17.7) and the techs (R8.1), and before the speeds are divided by 30, a unit's stats are changed by its owner's held cards (R20.7), in the order taken, with the fractions of R6.10, each on the result of the one before:

  | Card | Change |
  | --- | --- |
  | Reinforced | maximum HP x 23/20 |
  | Hardened Army | maximum HP x 6/5 |
  | Swift | move speed x 3/2 |
  | Forced March | move speed x 5/4 |
  | Sharpened, Munitions | damage x 6/5 |
  | Extended | attack range + 60 |
  | Rapid | attacks per second x 13/10 |
  | Improved | maximum HP x 6/5, damage x 11/10 |
  | Plated | armour + 20 |
  | Mass-Produced | maximum HP x 3/4, damage x 3/4 |
  | Combined Arms | maximum HP x (100 + 3 x k) / 100, damage x (100 + 3 x k) / 100, k being the different kinds among the player's placed packs, at most 6 |
  | Spearhead | maximum HP x 5/4, damage x 5/4, for the kind the player has the most placed packs of (the first in the order of section 12.1 on a tie) |

  A kind card changes the units of its kind; an army-wide card every unit of the player; a unit spawned in battle is changed as its kind is, a Thrall as the Summoner is (R21.13).
  Mass-Produced changes every unit of the kind the player owns, those of packs bought before the card too.
  The placed packs that Combined Arms and Spearhead count are those the battle is created from (R8.14), from every round so far, each pack once whatever its size or level; a unit that dies or appears during the battle changes neither.
  So a level 1 Striker with Hardened Frame whose owner holds Reinforced and then Hardened Army has 600 x 6/5 = 720, then 720 x 23/20 = 828, then 828 x 6/5 = 993.6 HP; a level 2 Striker with neither tech nor other card than Improved has 1,200 x 6/5 = 1,440 HP and 420 x 11/10 = 462 damage.
  Every other card changes no stat; the army-wide rules that act during a battle are in R8.11, R8.12 and R8.14.
- A kind is **melee** when its projectile is "none" (domain rule 10); otherwise it is **ranged**.
  A ranged kind whose projectile is "instant" (the Sniper) creates no projectile: its attack lands at once (R8.11 sub-step 4; A146).
  A ranged kind whose projectile is "canister" (the Seeder) creates no projectile either: its launch creates grounds (R17.17, R17.18; A159).
  A ranged kind whose projectile is "summon" (the Summoner) attacks nothing: it summons (R21.12, R21.14).
  A Thrall is melee, and ranged while its owner has Ranged Spawns for the Summoner (R21.15).
- A unit **has a barrier** while it is alive and its `barrier_hp` is above 0.
  Shields have one from the start; Sentinels have one with the Barrier tech.
- **R21.12 The Summoner (A216, Q462).** Its projectile is "summon", a word of that column that is not a projectile kind of the battle state: the Summoner is ranged by domain rule 10, attacks nothing and damages nothing.
  It is never in the list of attackers of R8.11, its `cooldown` is not used, and its attacks per second of 0 is never divided by.
  It chooses a target and moves by R8.3 and R8.4 as every unit does, so it walks towards the enemy and holds at its range of 200.
  The pack is one Summoner for 300 gold (tier 3), named "Summoner"; a surviving one takes 300 life points, and its death gives its pack's whole experience, 1,080 (section 12.4).
  It has the techs Armour, Hardened Frame and High-Caliber with their three levels, and Ranged Spawns, Necromancy, Acidic Retort, Healing Spawns and Soul Link (section 12.3).
  Armour and Hardened Frame change both the Summoner and its Thralls; High-Caliber changes the Thralls only, 15% more of 0 being 0.
- **R21.13 The Thrall, a spawned kind (Q463).** A spawned kind has a row in section 12.1 and none in section 12.2: it is not in the shop, cannot be banned, placed or named by a plan (R8.22 and R8.29 reject its number as an unknown kind), and has no category or role.
  A Thrall's stats for a player are its row with that player's techs for the **Summoner** applied as R8.1 applies them, in the order the player bought them (treemom: "stat techs like damage, armor, and health apply to the spawns and the summoner"); no tech is bought for the Thrall, and a rule that asks whether a Thrall's owner has a tech for its kind is answered no.
  The owner's held cards then change the row as R20.19 has them: an army-wide card as it changes every unit, and a card held with the Summoner, or Spearhead while the Summoner is the kind it acts on, as it changes the Summoner.
  So a Thrall whose owner holds Hardened Army and Reinforced for the Summoner has 400 x 6/5 = 480, then 480 x 23/20 = 552 HP.
  Extended adds its 60 to whatever range the row has at that place: 200 with Ranged Spawns, and 60 more reach for a Thrall that strikes in melee, as Range does for the Summoner of a player who holds Cross-Training with it (P76.9).
  The battle state's header holds them as the stats of kind 16 (section 6.5).
  Its level is the level of the Summoner that summoned it, at that moment (R17.7), so the level bought for a Summoner's pack doubles its Thralls' HP and damage as it doubles the Summoner's HP.
  Its unit value is 15 wherever a rule reads a unit value (life points, a free-for-all's points), and its tier is 1 where a rule reads a tier, so Scavenge leaves one Chaff for it; when it dies it gives 30 experience x its level (R17.8), a Skirmisher's.
  These three numbers are in section 12.4.
  Its damage, kills and experience count for the pack of its Summoner (`pack_id`).
- **R21.15 Ranged Spawns (treemom: "turn spawned units into ranged units, with range 140"; Q466).** A stat tech of one level, bought for the Summoner, that changes the Thrall's row for its owner and nothing of the Summoner's: attack range = 140, projectile = bullet, projectile speed = 175, a Skirmisher's (350 until A253 halved every speed).
  Its damage, attacks per second and HP stay.
  It is applied at its place in the purchase order, as R8.1 applies every tech; a Thrall whose owner has it creates a bullet by R8.8 where a melee Thrall strikes its blow, with no pass-through, no splash and none of the techs a kind's own shots can have.
- **R21.19 Soul Link (treemom: "for each spawned unit (spawned by any summoner), give other spawns +5% hp, armor, and damage"; Q469).** A **spawn** is a Thrall, summoned or copied, or a copy of any kind made by Necromancy (R21.16; her answer: "Copies count too").
  Each unit has the field `copied` (`u8`), 1 for a copy of R21.16 and 0 for every other unit; a unit spawned by Scavenge or by Chaff Bay is not a spawn in this sense.
  The battle state's header has `spawns` (8 x `u16`), per slot the number of living spawns its player owns, raised when one is created and lowered when one dies.
  For a spawn whose owner has Soul Link for the Summoner let n be the number of the owner's other living spawns: `spawns` less 1 while the spawn lives.
  Its maximum HP, its armour and its damage are each its value of R17.7 x (20 + n) / 20 (one R6.10 ratio), read whenever a rule reads them: the armour of R8.12, the damage of R8.11 sub-step 2, and the maximum HP of rage, Lifesteal, Unstoppable, poison, Chaff Bay, the shares of Final Stand and Bulk Up (R21.3), Bulk Up's healing and Undying's rise.
  When n rises by one, the spawn's HP rises by what its maximum HP rose by; when n falls, its HP is brought down to its new maximum HP if it is above it.
  A Berserker copy that falls under Undying is still a living spawn: it counts, and while it revives its HP is that of the line of R21.6 at its maximum HP of the moment (A240; P76.7).
  So when n changes its HP changes at once, to maximum HP x 3/10 x (60 - `revive_ticks`) / 60, and not by what its maximum HP rose by.
  A new spawn is created with full HP at the count that includes it.
  The spawns of all of a player's Summoners count together ("any summoner" is any Summoner of the same player); another player's never do, an ally's neither; there is no upper limit, so twelve living spawns have +55% each.
  A copy has the bonus on its kind's stats with its owner's techs, so a copied Sentinel beside eleven Thralls has 3,410 HP and armour 93, and a copied Summoner, which counts and gains, has more HP and summons as before.
  A Thrall's armour is 0 before techs, so the armour part does something for it only with the Armour tech.
  A barrier's HP and radius, a unit's speed, range and attack rate are not changed.

### 8.2 Finding the way: one distance field per team

- **R8.2 Distance field.** The arena is divided into square cells of side 10: `cols = arena width / 10`, `rows = arena height / 10` (200 x 350 in the duel layout).
  The cell of a point (x, y) is column `min(cols - 1, floor(x / 10))`, row `min(rows - 1, floor(y / 10))`; a coordinate below 0 counts as 0.
  Row 0 is at y = 0, the top (section 12.5: y grows downward), so "top" and "north" both mean the smaller y.
  A neighbour that would lie outside the grid does not exist: it is skipped in the search and when following the field.
  - A cell is **blocked** when its centre lies inside (edges included) a wall rectangle grown by 15 on every side.
    The cells one wall blocks form a rectangle of cells, the wall's **blocked rectangle**: its corners are (xl, yt) and (xr, yb), where xl and yt are the left edge of its leftmost blocked column and the top edge of its first blocked row, and xr and yb are the right edge of its rightmost blocked column and the bottom edge of its last blocked row, each less raw 1 (the largest `Fx` value below that edge).
    A point lies in it, edges included, exactly when the point's cell is blocked by that wall.
    No living unit's centre is ever in a blocked cell: a pack cannot be placed there (R8.24), a unit that appears during a battle is moved out (R8.10), and the movement step moves out any unit that a step or a push would carry in (R8.4 step 4).
  - The field of team t holds, for every cell, `dist` (a `u16`) and `label` (a unit ID).
    Its **sources** are the cells that contain at least one living enemy of team t.
    A source cell has `dist` 0 and `label` = the lowest ID among those enemies; it is never a blocked cell, because no unit stands in one (a blocked cell is not a source even if a unit stood in it).
  - A step from a cell to one of its 8 neighbours costs 10 straight and 14 diagonally.
    A step may not enter a blocked cell.
    A diagonal step is allowed only if both cells it passes between (the two straight neighbours shared by the two cells) are not blocked.
  - For every cell that is not blocked, `dist` is the smallest total cost of a path of such steps from any source, and `label` is the lowest label among the sources that give that cost.
    A cell no path reaches, and every blocked cell, has `dist` 65,535 and `label` 0; a path cost of 65,535 or more counts as no path.
  - Any algorithm that produces exactly these values is acceptable.
    The game lowers the cells in passes down and up the grid until none changes, which on the arenas of A253 costs less than the Dijkstra search with a bucket queue it used before; a test compares its values with the rule written out.
    The cost of one rebuild must not depend on the number of units beyond marking the sources.
    A rebuild may note only the walls and the cell and ID of each source at that moment, and the cells be worked out from them when a unit first reads the field (A260): most rebuilt fields are never read, because a unit with a target and a clear line does not look at its field.
    When they are worked out changes no value, so it is not part of the state, its digest or the match file, and `sim` does it without interior mutability (R6.2): the step that reads the field works it out first.
  - Fields are built for every team when the battle is created, and rebuilt on the schedule of section 6.6 step 1 from the positions at that moment.
- **Following the field.** A unit "follows the field" like this.
  Let c be its cell in its own team's field.
  If `dist(c)` is 0 or 65,535, it does not move.
  Otherwise look at the 8 neighbours of c in the order north (row - 1), east (column + 1), south, west, north-east, south-east, south-west, north-west.
  Skip a neighbour that is blocked and a diagonal neighbour whose step from c is not allowed.
  Pick the first one with the smallest `dist`, provided that `dist` is smaller than `dist(c)`.
  The unit steps towards the centre of that cell by its speed for this tick (R6.14).
  If no neighbour qualifies it does not move.

### 8.3 Line of sight and targeting

- **R8.13 Line of sight.** Unit u has line of sight to unit v when the segment between their centres does not touch any wall rectangle grown by 3 on every side.
  With walls off, every unit has line of sight to every other.
- **Segment against rectangle.** A segment from a to b touches a rectangle (edges included) unless (1) both ends are strictly left of its left edge, both strictly right of its right edge, both strictly above its top edge or both strictly below its bottom edge, or (2) the four corners of the rectangle are all strictly on the same side of the line through a and b, tested by the sign of the cross product (b - a) x (corner - a) in `i64` on raw values (computed in 128 bits, which gives the same value wherever it fits in `i64`).
- **R8.3 Choosing a target.** Each living unit u, every tick, reading positions as they are at the start of step 2:
  1. **Taunt.** Let S be the living enemy Sentinels whose owner has Taunt Aura and that are within 120 of u.
     If S is not empty, u's target is the nearest unit in S, and nothing else below applies.
  2. **Keep.** If u's target is a living unit and `(T + u.id) % 6 != 0`, u keeps it.
  3. **Search.** Otherwise u searches: the candidates are the living enemies within (attack range + 50) of u.
     If any candidate has line of sight from u, u targets the nearest candidate that has line of sight; else if there are candidates, the nearest candidate.
     If there are no candidates and u's old target is still alive, u keeps it.
  4. **Fall back to the field.** If u still has no living target, its target is the `label` of its cell in its team's field if that unit is alive, and otherwise 0.
- The search in step 3 must use the uniform grid of R8.4, so its cost depends on the units nearby, not on all units (HR4).
- A Seeder chooses and holds a target by R8.3 as every unit does, and walks by it (R8.4); the unit its canister is fired at is picked at random from the enemies in its range when it launches, and need not be its target (R17.17 in section 8.5; A159).
  A frozen unit (R17.20) chooses its target as any other.
- **Intangible units (R21.1).** An intangible unit is no unit of S in step 1 and no candidate in step 3; a target that is intangible counts as not alive in steps 2 and 3, and so does a `label` that names one in step 4.
  An intangible unit chooses its own target as any other, and so does a reviving one (R21.6), which is frozen.
  It stays a living unit for everything else: it counts for the end of the battle (R8.15), the separation of R8.4 moves it and others round it, it can be healed, and its own barrier still absorbs; but while a unit is reviving nothing changes its HP except the rise of R21.6, which follows its maximum HP (R21.19).
- **R17.16 First targets (A153).** `sim` gives a function that takes what R8.14 takes and returns, for every unit, the target it holds after step 2 of the first tick (R8.3), without advancing the battle; it draws no random number.
  The Build screen calls it with the packs it shows: every player's packs of earlier rounds, with the techs and levels they had in the last battle, and the local player's draft plan with their techs and levels as they stand (section 10.5).
  It is worked out again after an edit of the draft plan, at most once a frame.
  In a round robin the battle is the player's own board as R16.6 creates it: the pair's two players, or the player and the copy, with the army of board seat 1 turned unit by unit, so the targets are those of the board's first tick for either seat.

### 8.4 Movement, separation and walls

- **R8.4 Movement.** Positions are read from a snapshot taken at the start of step 3 and written to a new set, so the order in which units move cannot matter.
  For each living unit u with snapshot position p:
  1. **Speed.** v = u's move speed per tick.
     If u is frozen (`frozen_ticks` above 0, R17.20, or reviving, R21.6), v = 0 for this tick, also for a Berserker with Unstoppable; the rest of this sub-step still runs, so its `slow_ticks` count down.
     If u's `haste_ticks` is above 0 (R21.6), v = v x 2, before the two lines below.
     If u is a Berserker whose owner has Unstoppable and `hp x 2 < maximum HP`, then v = v x 6/5 and slow is ignored.
     Otherwise, if `slow_ticks > 0`, v = v x 1/2.
     Then, if `slow_ticks > 0`, it decreases by 1.
  2. **Wish.** Let t be u's target.
     Distances are compared as R6.12 says, squared: "closer than r" and "further than r" compare `dist_sq` with (raw r) x (raw r).
     - No target (a target that is dead or names no unit counts as none): u follows the field (R8.2).
     - u has a minimum range above 0 and t is closer than `minimum range.ratio(4, 5)`: u steps directly away from t by v (the step of R6.14 from t's position towards p, added to p).
       If the two positions are equal, u does not move.
     - Otherwise, if t is further than `attack range.ratio(9, 10)`, or u has no line of sight to t: if the walking line to t is clear, u steps towards t by v; otherwise u follows the field.
       The walking line is clear when the segment between the two centres does not touch any wall's blocked rectangle (R8.2; the segment test of section 8.3); with walls off it always is.
       A clear walking line implies line of sight, because a wall's blocked rectangle contains the wall grown by 3.
       So a unit whose straight way to its target crosses the blocked cells walks around them.
     - Otherwise u holds its position.
     - A step towards a target or a cell centre is always the full v, also when the goal is nearer than that: there is no shorter last step.
     - A unit with `route_left` above 0 walks its beacon's path in place of all of these but holding and stepping away (R20.25, "In battle", below).
  3. **Separation.** For every other living unit o (of any team) whose snapshot position is closer to p than m = (radius of u + radius of o) x 21/20: let e be the distance between them. u is pushed away from o by (m - e) / 2 (the step of R6.14 from o's position towards p, of that length).
     If e = 0, the push is (m / 2, 0) for the unit with the lower ID and (-m / 2, 0) for the other.
     The pushes from all such units are added together.
  4. **New position** = p + wish + pushes. **No unit enters the blocked cells:** if that point lies in a blocked cell, it is moved straight out of that wall's blocked rectangle (R8.2) through its nearest side.
     Compare the four distances x - xl, xr - x, y - yt and yb - y and take the smallest (on a tie prefer left, then right, then top, then bottom); the position gets, for that side, x = xl less raw 1, x = xr plus raw 1, y = yt less raw 1, or y = yb plus raw 1, and keeps its other coordinate.
     So neither a push nor a unit's own step leaves it in a blocked cell: it stops at their edge or slides along it.
     In every wall layout the blocked rectangles are at least 40 apart (section 12.5), so this never lands in another one.
  5. **Walls.** For each wall in layout order: let n be the point of the wall rectangle nearest to u's centre; if the centre is closer to n than u's radius, move the centre away from n along the line from n to the centre until its distance is the radius (R6.14).
     After step 4 the centre is never inside a wall, and this step matters only for a unit whose radius is larger than the blocked cells are wide.
  6. **Bounds.** Clamp x to [radius, arena width - radius] and y to [radius, arena height - radius].
     Where the limits would cross (a radius wider than half the arena, which no kind has), the upper limit wins.
- A unit whose speed v after step 1 is 0 (Fortress Mode, or a frozen unit) has no wish but is still pushed by steps 3 to 6.
- **R20.25 Beacons, in battle (A209, A223).** The rest of the rule, who may draw a beacon and where, is in section 8.9.
  A unit that starts the battle within 80 of the centre of its player's beacon follows it: its `route_left` is 2 at the start, and its `route_offset` is where it starts less that centre (R8.14).
  A unit that appears during the battle follows none.
  - **Its own path.** Each follower has a path of its own, the beacon's path moved to where the unit starts, with the same directions and lengths (treemom, P71.7: "they should all follow identical shape relative to their starting position, defined by the shape of the core line").
    Its next point is the beacon's bend while `route_left` is 2 and the beacon's end while it is 1, plus its `route_offset`, with x clamped to [radius, arena width - radius] and y to [radius, arena height - radius]; where that place lies in a wall's blocked rectangle (R8.2), it is the beacon's own bend or end, clamped the same way.
    The clamp also holds for the beacon's own point, so that a wide unit can come within 20 of a point in a corner of the arena.
  - **Walking it.** In sub-step 2 of R8.4 a follower whose wish is to hold its position or to step away from its target does so.
    Any other wish, that of a unit without a target included, is replaced: when the walking line from p to its next point is clear, the unit steps towards that point by v; otherwise it follows the field for that tick.
    So a follower fights whatever comes within its range on the way, and walks on when nothing there is left to fight.
  - **Reaching a point.** After sub-step 6 of R8.4, a living follower whose new position is within 20 of its next point has its `route_left` lowered by 1, by 1 a tick at most.
    A route ends only so (treemom, Q446: "route ends when units reach its end"); from then on the unit moves as any other.
- **Uniform grid.** Neighbour lookups (separation, target search, splash, auras) use a uniform grid rebuilt each tick by a counting sort of the units in ID order.
  The cell size is an implementation value (50 to start with) and must not change any result: every rule above is defined by distances, not by cells, so when and how often it is rebuilt within a tick (step 2 reads positions from before the move, steps 5 to 8 from after it, and step 8 adds units) is the implementation's choice.
  No step of the tick may compare every unit with every other unit (HR4).
  The grid holds living units only, answers for the positions at its last rebuild and leaves out a unit that has died since; a lookup with a negative radius finds nothing, and a position outside the arena counts in the nearest edge cell.
- **R8.5 Slow.** Slow Shells sets the `slow_ticks` of every unit the shell or the pulse hits, directly or by splash, and of every unit a delayed blast of such a pulse damages, to 60 (R8.8; it does not add up).
  A ground slows too: each tick a unit stands on a ground that lies, its `slow_ticks` becomes at least 2 (R17.19; A159).
  A ground that a card creates does not slow (`slows` is no, R20.29).
  Frost Bolts (R20.28) and Concussive Blows (R20.30) set `slow_ticks` to 60 as Slow Shells does, and an enemy's Static Barrier raises it to at least 2 as a ground does (R20.30).
  A slowed unit moves at half speed (R8.4 step 1).
  Slow changes nothing else.
- **R8.6 Holding position and Entrench.** Every unit has an `anchor`, the spot where it settled; at the start of a battle it is the unit's position.
  At the end of the movement step (tick step 3, after sub-step 6 of R8.4), for every living unit: if its new position is within 10 of its `anchor`, `still_ticks` increases by 1 up to 120; otherwise `still_ticks` becomes 0 and `anchor` becomes the new position.
  So being nudged or shuffling a little costs nothing, and walking away loses the stacks (a unit that keeps walking never holds a stack, because 30 ticks of walking at any speed above 10 per second takes it out of its anchor's range).
  The Entrench stack count is `min(still_ticks / 30, 4)` (whole-number division).
  The distance 10 is data (section 12.4).

### 8.5 Attacks and damage

- **R8.12 Damage.** "Unit v takes x damage from unit k" means: if v is not alive, or is intangible (R21.1), nothing happens, and no `Hit` event is produced for an intangible v.
  **Marked (R20.27).** While v's `mark_ticks` is above 0, x is first multiplied by (100 + `mark_pct`) / 100 (R6.10), also when armour is ignored.
  **On acid (R21.17).** Then, while v's `acid_ticks` is above 0, x is multiplied by 6/5 (R6.10), also when armour is ignored.
  Then the amount is x - v's armour, but at least the least damage of a hit after armour, 1 (section 12.4; A127), and never more than x; or x itself when the rule says armour is ignored.
  v's armour here is its armour stat less its `armour_lost`, never below 0 (R20.26), and half of that (R6.10) while v is on acid (R21.17).
  In raw values: max(x - armour, min(1, x)), which is x - armour or 1 for every hit the data of section 12 can make.
  **Last Stand (R20.21).** If v's owner holds the card and v's HP when the damage arrives is below 2/5 of its maximum HP (HP x 5 < maximum HP x 2), the amount, after armour or with armour ignored, becomes amount x 13/20 (R6.10), at least 1 and never more than it was: max(amount x 13/20, min(1, amount)) (P67.5; the numbers are A255's).
  **Bulked up (R21.10).** Then, while v's `bulk_ticks` is above 0 the amount becomes amount x 7/10 (R6.10), at least 1 and never more than it was: max(amount x 7/10, min(1, amount)).
  **The shield (Deployment Shields, R20.21).** Then v's `shield_hp` takes min(amount, `shield_hp`): it falls by that and the amount with it, whatever the source of the damage; a shield never comes back.
  What the shield takes is added to v's `damage_soaked` and counts for nothing else: not for k's `damage_dealt`, v's `damagers` (R17.8), Lifesteal or a share of HP (R21.3).
  A hit the shield takes whole is a hit all the same: it strikes (R21.2), what the hit does beside its damage follows (R8.8), and its `Hit` event has 0 removed.
  This is the order of R21.2.
  If the damage v took, shield included, is above 0, v's `unhit_ticks` becomes 0 (Field Repairs, R8.11).
  `removed` = min(the amount left, v's HP). v's HP decreases by `removed`; v's `damage_soaked` and k's `damage_dealt` increase by `removed`.
  If v's HP is now 0, v dies: `alive` becomes 0 at once, k's `kills` increases by 1, and the death (victim v, killer k) is appended to this tick's death list.
  Dead units stay in the unit list, so a dead k still receives the credit.
  If k's team is not v's, the `salvage` (section 6.5) of k's owner increases by the unit value of v's kind (section 12.2; R20.11), whether or not they hold a card.
  **Undying (R21.6).** If v's HP is now 0, v is a Berserker whose owner has Undying and v's `undying_used` is 0, v falls and does not die: `alive` stays 1, k's `kills` increases by 1, the fall (victim v, killer k) is appended to this tick's death list, marked as a fall, no experience is shared (R17.8) and no `Died` event is produced; `undying_used` becomes 1, `revive_ticks` 60, and v's `poison_stacks`, `poison_ticks` and `burn_ticks` become 0.
  **Reaching a share of HP (R21.3).** If `removed` is above 0 and v's HP is now above 0: a Berserker whose owner has Final Stand, with `final_stand_used` 0 and HP x 10 <= maximum HP x 3, gets `final_stand_used` = 1 and `intangible_ticks` = 60 (R21.4); a Bruiser whose owner has Bulk Up, with `bulk_used` 0 and HP x 2 <= maximum HP, gets `bulk_used` = 1 and `bulk_ticks` = 300 (R21.10).
  **Struck (R21.2).** Each source of damage says whether it strikes: a melee blow and its splash, a projectile's hit, splash and burst, an instant shot, a delayed blast and a Flak Burst do; poison, burn, a ground, Death Throes, Acidic Retort, Reflective Barrier and a counterattack do not.
  v is struck by k when a source that strikes damages a living v that is not intangible, k being of another team.
  A Berserker v whose owner has Retribution and that is alive after being struck, fallen or not, adds the pair (v, k) to the pending counters (R21.5).
  A Bruiser v whose owner has Toxic Skin makes its roll for k (R21.9), whether or not the blow killed v.
  The fire of a ground on its own side (R17.21) follows this rule for the amount, the fall and the shares of HP, with nothing for k.
- **Attack rate.** A unit's attacks per second at the moment it attacks, starting from its stat a (R8.1):
  1. Berserker (always): a = raw a x (2 x maximum HP + 3 x (maximum HP - HP)) / (2 x maximum HP), in `i64` on raw values.
     This is x1 at full HP rising in a straight line to x2.5 at 0 HP.
  2. Entrench (owner has the tech for this kind): a = a x (25 + 3 x stacks) / 25, stacks from R8.6.
  3. Expendable (unit has stacks): a = a x (20 + 3 x `expendable_stacks`) / 20.
  4. Adrenaline (R20.21; owner holds the card), while the battle's `tick` is below 150: a = a x 5/4.
     The first 150 ticks of a battle are ticks 0 to 149, 5 seconds; an attack made in them pays the shorter interval whole, also where it ends after them, and launches and interceptions pay it as attacks do.
     The **attack interval** is then `interval = (30 << 32) / raw a` in `i64`, truncated; the result is a raw `Fx` number of ticks (30 ticks divided by the rate, by R6.11).
     `raw a` is never 0 because every kind that attacks has a rate above 0, and the Summoner, whose rate is 0, never attacks (R21.12) (a rate of 0 or below would give the largest interval the type holds).
- **R8.11 Timers and attacks.**
  - Step 4 of the tick: for every living unit, if `cooldown > 0` then `cooldown` decreases by 1 (one whole tick).
    If `expendable_ticks > 0` it decreases by 1, and when it reaches 0 `expendable_stacks` becomes 0.
    **Damage over time (A152, Q356).** Then, for the same unit, before the next unit in ID order:
    if `poison_ticks` is above 0 it decreases by 1; if it is then a multiple of 15 (0 included), the unit takes (its maximum HP x `poison_stacks` / 100, one R6.10 ratio) from the unit `poison_by`, ignoring armour (R8.12); when it has reached 0, `poison_stacks` becomes 0, after that damage.
    Then, if the unit is still alive and `burn_ticks` is above 0, it decreases by 1; if it is then a multiple of 15, the unit takes 15 from the unit `burn_by`, ignoring armour (A256; 10 until then).
    So a stack of poison removes 2% of maximum HP a second for 4 seconds from the newest stack, in eight parts (a Sentinel of 2,200 HP with five stacks loses 110 each 15 ticks, 220 a second), and a burn 30 a second for 3 seconds, in six parts of 15; a new burn starts the time again and does not stack.
    The damage is R8.12's: it counts for the statistics of the unit named, alive or not, and a death goes to this tick's death list with that unit as the killer, for step 8.
    A unit that dies of poison keeps its `burn_ticks` as they were; `poison_by` and `burn_by` stay as they were when the time has run out.
    A poison whose `poison_by` is a unit of v's own team, as a toxic ground can give it (R20.29), does its damage as R17.21 has it: nothing for that unit's `damage_dealt` and `kills`, no entry in `damagers`, and no experience for anyone.
    **Grounds (A159).** Then, for the same unit if it is still alive, the grounds it stands on act on it (R17.19).
    **The variants (R20.22).** Then, for the same unit if it is still alive: Static Barrier slows and, each third tick, chills it (R20.30); `mark_ticks` decreases by 1 if it is above 0 (R20.27); `chill_ticks` decreases by 1 if it is above 0, and when it has reached 0 `chill` becomes 0; `chill_immune` decreases by 1 if it is above 0 (R20.28).
    **Field Repairs (R20.21).** Then, for the same unit if it is still alive, `unhit_ticks` rises by 1 (it stops at 65,535), unless damage reached the unit earlier in this step, which left it at 0.
    If its owner holds the card and `unhit_ticks` is now 60 or more and a multiple of 15, the unit's HP rises by maximum HP x 1/25 (R6.10), up to maximum HP (A255).
    So a unit damaged in tick T, in whichever step, heals first in step 4 of tick T + 60 and then every 15 ticks, 8% of its maximum HP a second, until damage reaches it again (P67.1).
    Damage reaches a unit when R8.12 takes some from its HP or its shield, whatever the source; a shot that a barrier absorbs or that is dodged does not reach it, the barrier's own unit included (P67.2).
    `unhit_ticks` is counted for every unit, with the card or without; the shield is not healed.
    **The timers of section 21.** Then, for the same unit if it is still alive, in this order, each only if it is above 0 and was not set earlier in this step for this unit (Timers, section 21):
    `intangible_ticks` decreases by 1 (R21.1);
    `revive_ticks` decreases by 1, the unit's HP becomes maximum HP x 3/10 x (60 - `revive_ticks`) / 60 (two R6.10 ratios in that order), and when it has reached 0 `haste_ticks` becomes 180 (R21.6);
    `haste_ticks` decreases by 1, but not in the tick that set it;
    `bulk_ticks` decreases by 1, and when it is then a multiple of 15, 0 included, the unit's HP rises by 10, up to maximum HP (R21.10).
    **Regeneration (A216).** Then, for the same unit if it is still alive, Regeneration heals it (R21.11).
    **Acid (A216).** Last, for the same unit if it is still alive: `acid_ticks` decreases by 1 if it is above 0, and then becomes at least 2 if an acid ground holds the unit (R21.17).
  - Step 6 of the tick: first make the list of attackers: every living unit u, in ID order, with `cooldown <= 0`, a living target t, distance d to t with minimum range <= d <= attack range (R6.12), and line of sight to t (R8.13), both taken from the positions after this tick's movement; an Interceptor that shot at a rocket in step 5 of this tick, whether it shot it down or missed (R8.7), is not in the list.
    A Summoner is never in it (R21.12).
    A frozen unit (R17.20) is not in the list, and a Seeder is in it by the test of R17.17, not by this one.
    A reviving unit (R21.6) is frozen, and a unit whose target is intangible (R21.1) has no living target for this test.
    Dual Weapon is the exception: a living Interceptor whose owner has it and that shot at a rocket in step 5, a miss included (A186), is in the list if it has a living target at such a distance and in line of sight, whatever its cooldown, and sub-step 1 is skipped for it, because the interception already spent its cooldown.
    An attack needs both: a unit in range of a target it cannot see does not attack, melee included, and keeps its cooldown; the movement rule (R8.4) walks it round the wall instead.
    A wall can still stop a shot whose target moved behind it after it was fired (R8.8).
    Then, for each attacker in that order, even if it has died since the list was made; but a Berserker that has fallen since (R21.6) makes no attack, and its cooldown is not spent:
    1. `cooldown = cooldown + interval`. (The cooldown was between -1 and 0, so the fraction of a tick carries over and the long-run rate is exact.)
       Shock Hammer counts the attack here (R20.30).
       A Scout whose owner has Elusive gains a stack or its shroud (R21.7).
    2. The damage x = u's damage stat.
       Overwhelm (Chaff whose owner has it): x increases by 3 for each other living Chaff of the same owner within 50 of u, counting at most 6 (A167).
       Bulk Up (u's `bulk_ticks` is above 0, R21.10): x increases by 30, before Charge doubles it.
       Charge (Bruiser whose owner has it, `charge_used` = 0, and u is at least 100 from its `start_pos`): x = x x 2 and `charge_used` becomes 1.
       Opening Volley (R20.21; u's owner holds the card and u's `attacked` is 0): x = x x 3/2.
       Then `attacked` becomes 1, for every unit, with the card or without.
       Attrition Doctrine (R20.21; u's owner holds the card and the battle's `tick` is 600 or more; A255): x = x x 5/4.
       Splash, pass-through, a burst and Aftershock's blast are parts of x, so both change them too; a launch of canisters (R17.17), an interception (R8.7) and a counterattack (R21.5) are not attacks of this step: they neither set `attacked` nor gain from either card.
       Nor does Attrition Doctrine change poison, burn, a ground or Death Throes, and an Interceptor's cards add nothing to its Flak Burst, which deals the damage the rocket was fired with, the cards of the rocket's own side included (P67.6).
    3. **Melee:** if t is a Scout whose owner has Elusive, it may dodge the blow (R21.8); on a dodge nothing more happens.
       Otherwise let h be u's HP before this attack. t takes x from u (R8.12).
       If u's splash radius is above 0: every living enemy of u other than t that is within the splash radius of t's position takes x x 7/10 (R6.10) from u, in ID order; with Cleave these splash hits ignore armour (the hit on t never does), and otherwise armour applies to that amount (A145, Q353).
       So a Bruiser's swing of 160 removes 160 from the Chaff it is aimed at and 112 from each Chaff around it.
       Lifesteal (Berserker whose owner has it, and u is still alive): u's HP increases by (the total `removed` of this attack) x 3/10 x (maximum HP - h) / maximum HP, computed as two R6.10 ratios in that order on raw HP values, up to maximum HP.
    4. **Ranged:** a projectile is created at u's position (R8.8) aimed at t's position as it is now.
       If t has died earlier in this step, the projectile is still created.
       **Instant shot** (u's projectile is "instant"; A146, Q339): no projectile is created.
       If t died earlier in this step, nothing more happens (the cooldown is spent).
       Otherwise let S be the segment from u's position to t's position:
       1. **Barrier.** If S touches the barrier disc (R8.8) of any enemy unit of u that has a barrier, t's own included, the barrier whose unit is nearest to u (lower ID on a tie) absorbs x as R8.9 says, Reflective Barrier included, and nothing more happens.
       2. **Dodge.** Otherwise, if t is a Scout, it may dodge the shot (R21.8); on a dodge nothing more happens.
       3. **Hit.** Otherwise t takes x from u (R8.12), ignoring armour if u's owner has Armour Pierce for u's kind.
       Units between u and t are not touched, and no wall test is made: the attack already needed line of sight to t.
       The `Shot` event (R6.6) ends at t's position, or at the centre of the barrier unit that absorbed it.
  - If t died earlier in this step, a melee attack does nothing further after sub-step 2 (the cooldown is still spent, and so are a Charge and the first attack of Opening Volley that sub-step 2 used; P67.3).
    A target that became intangible earlier in this step (R21.1) is treated as one that died: a melee blow and an instant shot do nothing more, and a projectile is still created.
  - **Counters (R21.5).** At the end of step 5, of step 6 and of step 7, after everything else the step does, the pending counters are gone through in the order they were added, and the list is then emptied.
    For a pair (b, k): if b and k are alive, b is not frozen (a reviving b is), k is not intangible, k is within b's attack range of b (R6.12) and b has line of sight to k (R8.13), a roll of 5,033,165 in 16,777,216 is made (R6.25), and on success b counterattacks k: an `Attacked` event (b, k), then the melee blow of sub-step 3 with b's damage stat, its splash and Lifesteal included.
    The counter's damage does not strike (R8.12), and b's `cooldown` and `target` do not change.
    The roll is made only for a pair that passes every test.
  - **Toxic Skin (R21.9).** When a Bruiser v whose owner has it is struck by k (R8.12) and k is alive and not intangible, a roll of 8,388,608 in 16,777,216 is made, straight after the damage and after the hit's own rolls of R8.8 (Toxin, Incendiary Rounds); on success k gains a stack of poison as Toxin gives one: `poison_stacks` = min(5, stacks + 1), `poison_ticks` = 120, `poison_by` = v's ID.
- **What a variant card does to a unit (section 20.9).** A variant card changes what the units of its one kind do, for the player who holds it (R20.7; the held cards are in the battle state's header), and stacks with the kind's techs.
  "A hit" of the rules below is the hit itself: a projectile's hit on a unit its segment reaches (R8.8 step 3), each unit a passing shot hits among them, an instant shot that lands (R8.11 sub-step 4), and a melee blow on its target (sub-step 3), a counterattack's too (R21.5).
  A splash, a burst, a delayed blast and a Flak Burst (P68.1) are not hits, and give a status only where a rule below names the splash; a shot that a barrier absorbs is not a hit, nor is a shot or a melee blow that is dodged (R21.8).
  What a hit gives is given straight after its damage, its slow and its rolls (Toxin, Incendiary Rounds, Toxic Skin), and only if the unit is then alive and not intangible (R21.1); so a hit is never made stronger by its own mark or its own armour loss.
  The card is read when the hit lands, from the slot in the attacker's ID, and counts also when the attacker has died.
  A status a variant gives counts for the statistics and the experience of the unit that gave it, as R17.15 has it: `poison_by` and `burn_by` name that unit.
- **R20.26 Armour loss.** Each unit has `armour_lost`, 0 at the start of a battle; its armour in R8.12 is its stat less `armour_lost`, never below 0.
  A hit by a Skirmisher with Corrosive Darts adds 2 to it by chance (A249, treemom: "change it from being guaranteed to being a percent chance"): a roll of 3,355,443 in 16,777,216, which is 20% (R6.25), made when the card's status would be given, so only for a unit that is then alive and not intangible.
  A blow by a Berserker with Rending Blades adds 5 for its target, not for the units its splash reaches (treemom: "should have armor shred instead, 5 per hit").
  It lasts for the battle and is counted also for a unit that has no armour left.
- **R20.27 Mark.** Each unit has `mark_ticks` and `mark_pct`, 0 at the start.
  A hit by a Scout with Tracer Rounds sets them to 90 and 15, and a Sniper's shot with Hunter's Mark to 150 and 100 (A255); a mark is not replaced by a weaker one (a lower `mark_pct`) while it lasts, and one as strong starts its time again.
  `mark_ticks` falls by 1 in step 4; while it is above 0 every amount of damage the unit takes, from any source, is multiplied by (100 + `mark_pct`) / 100 before armour (R8.12).
  A barrier absorbs what it would without the mark (R8.9).
- **R20.28 Chill.** Each unit has `chill`, `chill_ticks` and `chill_immune`, 0 at the start.
  A chill, while `chill_immune` is 0, adds points to `chill` and raises `chill_ticks` to at least its number: a Striker's hit with Cryo Rounds 8 points and 90 ticks, a Ranger's with Frost Bolts 5 points and 120 ticks, for every unit the shot hits (treemom: "should be able to trigger freeze"), a Sentinel's blow with Concussive Blows 5 points and 120 ticks, and standing in a Static Barrier 1 point and 60 ticks (R20.30).
  At 15 points the unit's `frozen_ticks` becomes at least 60 (R17.20), `chill` 0 and `chill_immune` 90.
  So the second hit of Cryo Rounds freezes, and the third of Frost Bolts or of Concussive Blows (A255; until then Cryo Rounds gave 3 points and a freeze lasted 22 ticks).
  In step 4 `chill_ticks` and `chill_immune` fall by 1, and `chill` becomes 0 when `chill_ticks` reaches 0.
  Frost Bolts also sets the `slow_ticks` of each unit hit to 60 (R8.5), whether or not the unit can be chilled.
- **R20.30 The other variants.**
  - **Scorch Flak, Flame Lance:** a hit on a unit by an Interceptor whose owner holds Scorch Flak, or by a Dragoon whose owner holds Flame Lance, sets its burn as Incendiary Rounds does on a success (`burn_ticks` 90, `burn_by` the attacker; R8.8), without a roll.
  - **Concussive Blows:** a Sentinel's blow chills its target and every unit its splash damages (R20.28; A255), then sets the `slow_ticks` of each to 60, whether or not it can be chilled.
  - **Shock Hammer:** each attack a Bruiser makes in step 6 raises its `blows` by 1, and the attack after the second makes it 1 again; the blow of an attack that has made it 2 sets the `frozen_ticks` of its target and of every unit its splash damages to at least 30 (A255; until then every third attack, the target alone, 15).
    An attack whose target died earlier in the step counts too, as it spends the cooldown and a Charge (P68.2), and so does one whose blow is dodged.
  - **Static Barrier:** in step 4 (R20.22), a unit whose centre is within the barrier radius of an enemy Shield that has a barrier and whose owner holds the card has `slow_ticks` of at least 2, as on a ground (R17.19).
    In a tick whose number (the battle's `tick`) is a multiple of 3 it is chilled as well, by 1 point and 60 ticks (R20.28; A255), straight after the slow: a unit that stays inside is frozen after 45 ticks at most, and then gains no chill while its `chill_immune` lasts (R20.28).
    Which units those are is read once, at the start of step 4, as the grounds of R17.19 are; no intangible unit is one of them.
  - **Incendiary Shells:** when an Artillery's shell lands its splash, by a hit or at the end of its flight, a burning ground (R17.19) of the shell's splash radius is created at the splash's centre with `slows` no and `delay` 1, so it lies its full 120 ticks from the next tick.
    Every unit the shell's hit, its splash or its burst damages is set burning as by Flame Lance, without a roll (A255).
    A shell that is shot down, absorbed or stopped by a wall leaves none.
- **R17.17 The launch (A159, Q358).** A Seeder moves and holds a target as every unit does (R8.3, R8.4).
  It is in the list of attackers of R8.11 when its `cooldown` is 0 or below and the list C is not empty: C is every living enemy that is not intangible (R21.1), at a distance from it of at least its minimum range and at most its attack range, to which it has line of sight (R8.13), in ID order; its own target need not be in C.
  Its attack spends the cooldown as sub-step 1 says, then picks one unit of C at random: index (next value of the battle's generator, R6.24) % (the length of C) (treemom: "a random enemy in range, rather than just specifically the closest one").
  A canister is created for that unit (R17.18).
  With Twin Launch, if C holds another unit, a second is picked the same way from C without the first, and a second canister is created for it.
  A Seeder's attack damages nothing, so sub-steps 2 to 4 of R8.11 do not apply to it.
  This is the second use of the generator after the Scout's dodge (R6.22), and the status rolls of R8.8 are the third.
  C is made when the list of attackers is made, with the rest of that list, so a unit of C that has died earlier in the step can still be picked, and its canister lands where it lies, as a projectile is still created for a target that has died (sub-step 4).
  An `Attacked` event (R6.6) is emitted for each canister, with the unit picked as its target.
- **R21.7 Elusive's stacks (A216; treemom: "each attack gain a stack of *elusive*. *elusive* stacks grant 2% increased dodge chance. at 7 stacks, become *shrouded*", "cannot gain elusive while shrouded").** Each unit has `elusive` and `shrouded` (`u8` each), 0 at the start of a battle.
  When a Scout whose owner has Elusive makes an attack (sub-step 1 of R8.11) and `shrouded` is 0, `elusive` rises by 1; when it reaches 7, `shrouded` becomes 1 and `elusive` 0.
- **R21.8 The Scout's dodge (A216; treemom: "when shrouded, gain 100% chance to dodge the next hit recieved").** It is asked for a Scout t when a projectile would hit it directly (R8.8), when an instant shot would hit it, and, only if t's owner has Elusive, when a melee blow is aimed at it (sub-step 3, before the damage).
  If `shrouded` is 1: t dodges, without a roll, and `shrouded` becomes 0.
  Otherwise let p = 25 if t's owner has Evasion and the hit is a shot, plus 2 x `elusive` if t's owner has Elusive.
  If p is 0 there is no roll and no dodge; otherwise make a roll of n in 16,777,216 (R6.25), n being 16,777,216 x p / 100 rounded to the nearest whole number, and on success t dodges.
  A dodge produces `Dodged` (R6.6) and is not a hit: a dodged projectile does what R8.8 says of a dodge, and a dodged instant shot or blow does nothing more, no splash and no Lifesteal, its cooldown spent.
  Splash, bursts, damage over time and grounds are never dodged.
  So a Scout with Elusive alone dodges 2% to 12% between its attacks, one with Evasion too 27% to 37% of shots, and at 0.75 attacks per second it is shrouded every 9.3 seconds of firing.
  A dodged blow lands no splash on the units beside the Scout either, a blow can be dodged by Elusive though Evasion's own 25% stays for shots, the chances add, and the stacks start again from 0 when the shroud forms (Q458).
- **R21.11 Regeneration (A216; treemom: "regenerate (4%?) max hp/s").** In step 4 of a tick T with T % 15 = 0 (T as in section 6.6), every living unit whose owner has Regeneration for its kind gains maximum HP x 2/100, a Sentinel maximum HP x 1/100 (A234) (one R6.10 ratio; its own maximum HP, at its level, R17.7), up to maximum HP.
  It heals at all times, in a fight and while frozen too.
  So a Bruiser regains 60 HP a second, and it cancels two stacks of poison; a Sentinel regains 44, and it cancels one.
  The 4% is treemom's number, kept in her answer to Q461; the Sentinel's 2% is her answer to P75.6, after package 75 measured that at 4% it gained more from this tech than any kind gains from any other.
- **R8.7 Interception** (step 5; A186, Q407).
  For each living Interceptor i in ID order with `cooldown <= 0` that is not frozen (R17.20): find the nearest rocket of another team whose `missed` is 0, whose position is within i's attack range of i and in i's line of sight, which means that the segment from i's centre to the rocket's position does not touch any wall rectangle grown by 3 (the test of R8.13); lower projectile ID on a tie.
  If there is one, i shoots at it: `i.cooldown = i.cooldown + interval`, and i is marked as having intercepted this tick (a note that lives only until the end of step 6 and is not part of the state), whether the shot succeeds or misses.
  **The chance (treemom: "interceptor efficiency should decrease with continued interception, gaining a chance to fail interception and allow artillery through"; on a card she chose "-20 per kill, floor 20%, miss is final").** The shot succeeds with a chance of p points of 100, p = max(20, 100 - 20 x `i.intercepts`): 100 for i's first rocket of the battle, then 80, 60 and 40, and 20 for every rocket after its fourth.
  When p is 100 the shot succeeds and no value is drawn from the generator.
  Otherwise make a roll of n in 16,777,216 (R6.25), n being 16,777,216 x p / 100 rounded to the nearest whole number: 13,421,773, 10,066,330, 6,710,886 or 3,355,443.
  The roll is made when i shoots, before the next Interceptor in ID order looks for its rocket, one value of the generator for each shot.
  **Success.** The rocket is removed at once, and `i.intercepts` increases by 1 (it stops at 65,535).
  Flak Burst (i's owner has it): every living enemy of i within the rocket's splash radius of the rocket's position takes the rocket's damage from i, in ID order, with armour applying; the credit goes to i, and the rocket's Slow Shells and Armour Pierce do not apply.
  **Miss.** The rocket's `missed` becomes 1 and nothing else of it changes: it flies on and lands as any rocket does (R8.8), and no Interceptor, i included, shoots at it again, in this tick or a later one.
  `i.intercepts` does not change, and Flak Burst does nothing.
  `intercepts` is 0 for every unit when a battle is created (R8.14) and never decreases, so an Interceptor's chance only falls within a battle and is 100 again in the next.
  Each Interceptor has its own count: one that has shot down four rockets shoots at 20 beside one that has shot down none and shoots at 100.
  The events (R6.6): `RocketIntercepted` on a success, before the events of a Flak Burst, and `InterceptionMissed` on a miss.
  Readings beyond her words, for treemom to confirm:
  - A miss spends the cooldown as a success does: the Interceptor fired and missed.
  - With Dual Weapon a miss counts as the tick's interception, so the Interceptor may also attack a unit in that tick (R8.11), and the tech's text in section 12.3 says "shoots at a rocket" where it said "shoots down a rocket".
  - Flak Burst happens only for a rocket shot down.
  - The count does not recover within a battle.
  - At 100 no value is drawn, so a battle in which no Interceptor shoots at a second rocket uses the generator as it did before this rule.
  - What a player sees is small: the line "Interception N%" on the unit card in battle (section 10.6), a sentence in the Units guide (section 10.15) and the event of a miss in the game event log (section 13.2); no mark is drawn on the unit, and the missed shot is not drawn, as the shot that brings a rocket down is not drawn either.
  Only a projectile whose kind is the rocket is shot down: the Echo's pulse (projectile kind 4) is not a rocket, so Interceptors leave it alone (A148).

### 8.6 Projectiles and barriers

- **R8.8 Projectiles.**
  - **Creation.** For attacker u and target position q: `id` = the state's `next_projectile_id`, which then increases by 1; `team` = u's team; `attacker` = u's ID; `pos` = u's position; `step` = the R6.14 step from `pos` towards q of length (u's projectile speed per tick), or (that length, 0) if q equals `pos`; `travel_left` = (distance from `pos` to q) x 11/10; `damage` = x from R8.11; `splash_radius` = u's splash radius; `armour_pierce` = 1 if u's owner has Armour Pierce for u's kind; `slows` = 1 if u's owner has Slow Shells for u's kind; `pierce_left` = 1 for a Ranger and 3 for a Ranger whose owner has Pierce, else 0 (A147, Q344); `tested` is empty; `poisons` = 1 if u's owner has Toxin for u's kind and `burns` = 1 if u's owner has Incendiary Rounds for u's kind (A152); `kind` from the unit table.
  - **Each tick** (step 7), for each projectile in ID order.
    Let a = `pos`, s = the length of `step`, m = min(s, `travel_left`), and b = a + `step` if m = s, else the point at distance m from a towards a + `step`.
    1. **Wall.** If the segment a to b touches a wall rectangle grown by 3, the projectile is removed.
       Nothing is damaged.
    2. **Barrier.** Otherwise, if the segment touches the barrier disc (centre: the unit; radius: its barrier radius) of any enemy unit that has a barrier, the barrier whose unit is nearest to a absorbs it (R8.9) and the projectile is removed.
    3. **Units.** Otherwise collect every living enemy unit that is not intangible (R21.1), is not in `tested` and whose hit disc (centre: the unit; radius: its radius + 3) the segment touches.
       Handle them in ascending order of their key (below; the unit the segment reaches first comes first), lower ID first on a tie, stopping when the projectile is removed:
       - Add the unit to `tested`.
       - Dodge: if the unit is a Scout, it may dodge the projectile (R21.8: Evasion's 25%, Elusive's stacks and its shroud).
         On a dodge nothing more happens for this unit.
       - Otherwise it is a hit.
         Let c be the point of the segment nearest to the unit's centre.
         The unit takes `damage` from the attacker, ignoring armour if `armour_pierce`.
         If `slows`, its `slow_ticks` becomes 60 (even if armour brought the damage down to 1; not if it died, and not if the hit made it intangible, R21.1).
         **Poison and Burn (A152, Q350, Q356).** Then, only if the unit hit is still alive and not intangible: if `poisons`, make a roll of 8,388,608 in 16,777,216 (R6.25), and on success its `poison_stacks` becomes min(5, stacks + 1), its `poison_ticks` 120 and its `poison_by` the attacker's ID; then, if `burns`, make a roll of 5,033,165 in 16,777,216, and on success its `burn_ticks` becomes 90 and its `burn_by` the attacker's ID.
         The rolls are made in that order, after the roll of the dodge where there was one, and for each unit a passing shot hits; a unit that dodged, or that the hit killed, felled (R21.6) or made intangible (R21.4), gets no roll.
         Then Toxic Skin's roll, if the unit hit is a Bruiser whose owner has it (R21.9 in section 8.5).
         Then what the attacker's variant card gives the unit hit (R20.26 to R20.30).
         If `splash_radius` is above 0: every living enemy other than the hit unit within `splash_radius` of c takes `damage` in the same way (armour and slow as above), in ID order; splash makes no roll, so it applies neither Toxin nor Incendiary Rounds.
         A pulse of Toxic Pulse poisons those units too (R20.29), and a shell of Incendiary Shells sets them burning (R20.30); then such a pulse, and such a shell, leaves its ground at c (R20.29, R20.30).
         The unit that was hit is damaged once, not again by the splash.
         Then, if `pierce_left` is above 0 it decreases by 1, `damage` becomes `damage` x 7/10 (R6.10), and the projectile continues; otherwise the projectile is removed (A147).
         A dodge is not a hit: it uses no `pierce_left` and leaves `damage` as it is.
       - A unit that was collected and has become intangible before its turn is passed through: nothing happens for it, no roll is made and it is not added to `tested`.
       - **Intangible units (R21.1).** No splash, burst, delayed blast, Flak Burst (R8.7), melee splash (R8.11), Death Throes or Acidic Retort (R8.10) reaches an intangible unit: "every living enemy within" a radius leaves it out, in every rule.
    4. **Move on.** If it still exists: `pos` = b and `travel_left` decreases by m.
       If `travel_left` is now 0 or less, its flight is over.
       If `splash_radius` is above 0 (in the data of section 12.1 the Artillery's shell, whose projectile kind is the rocket, and the Echo's pulse) it bursts at b: every living enemy within `splash_radius` of b takes `damage` from the attacker, in ID order, with armour, `armour_pierce` and `slows` applying as for a hit, and no dodge (R21.8), no Toxin and no Incendiary Rounds; Toxic Pulse and Incendiary Shells act as at a hit, with their ground at b.
       Then the projectile is removed.
       A shot without splash that hits nothing does nothing.
       A projectile stopped by a wall (1) or absorbed by a barrier (2) does not burst.
       A projectile is not held inside the arena: it flies on until one of these rules removes it, and its position may lie outside the bounds.
  - **Disc test and key.** For a disc with centre c and radius r: let d = b - a and w = c - a on raw values, `dd` = d . d and `wd` = w . d in `i64` (computed in 128 bits, which gives the same values wherever they fit in `i64`).
    If `dd` = 0 or `wd` <= 0, the nearest point is a and the key is 0.
    If `wd` >= `dd`, the nearest point is b and the key is `dd`.
    Otherwise the nearest point is a + d x `wd` / `dd` (each coordinate computed in `i128` and truncated) and the key is `wd`.
    The segment touches the disc when the nearest point is within r of c (R6.12).
  - The attacker of a projectile is the unit that fired it, for statistics and kill credit, even if that unit has died.
  - **The pulse (A148, Q343).** The Echo's projectile, kind 4, follows the steps above as written: it hits the first enemy unit its path touches and its splash lands around c, the point of the hit; if its flight ends without a hit it bursts at b, as the Artillery's shell does.
  - **Delayed blasts (Aftershock; A148, Q355).** When a pulse whose attacker's owner has Aftershock for the Echo lands its splash, by a hit (step 3) or at the end of its flight (step 4), a delayed blast is added to the end of the state's list (section 6.5): `team` and `attacker` are the pulse's, `pos` is the point the splash was centred on (c or b), `ticks_left` = 30, `damage` = the pulse's `damage` x 1/2 (R6.10), `splash_radius` and `slows` are the pulse's.
    The owner is the slot in the attacker's ID, so a pulse whose Echo has died still makes one.
    A pulse removed by a wall (1) or absorbed by a barrier (2) creates none.
    At the end of step 7, after every projectile has been handled, for each delayed blast that existed before this tick's step 7, in list order: `ticks_left` decreases by 1; at 0, a `Splash` event is emitted, every living enemy of its team within `splash_radius` of `pos` takes `damage` from the attacker (R8.12), in ID order, with armour applying and, if `slows`, `slow_ticks` set to 60 as for a burst, and the blast is removed.
    A blast created in this tick's step 7 is counted down from the next tick, so it goes off in step 7 of the 30th tick after the one that created it.
    It hits whoever is within its radius when it goes off, whether or not the pulse hit them; its deaths join the tick's death list (R8.10), and its attacker has the credit even if that unit has died.
- **R8.9 Barriers.** When a barrier absorbs a projectile: the barrier unit's `barrier_hp` decreases by the projectile's `damage` (armour does not apply) and stops at 0; the amount actually removed is added to the barrier unit's `damage_soaked`, and nothing is added to the shooter's `damage_dealt`.
  Reflective Barrier (the barrier unit's owner has it): the projectile's attacker, if alive, takes `damage` x 3/20 from the barrier unit, ignoring armour.
  A barrier at 0 HP absorbs nothing more in that battle.
  Barriers stop projectiles and instant shots (R8.11) only; they do not affect melee attacks, splash from melee, or movement.
  An instant shot is absorbed in the same way, with its x as the projectile's `damage` and its attacker as the projectile's attacker.
  A projectile fired from inside an enemy barrier's disc is absorbed on its first tick.
- **R17.18 Canisters and grounds (A159, Q357, Q360).** A canister is not a projectile of R8.8: nothing stops it and it hits nothing on its way.
  It is created as a ground, an item of a list of the battle state after the delayed blasts (section 6.5), in the order created: `team` (`u8`), `attacker` (`u32`, the Seeder), `pos` (2 x `Fx`: the position of the unit picked, as it is when the canister is created), `radius` (`Fx`: the Seeder's splash radius), `delay` (`u16`: the distance from the Seeder to `pos` divided by its projectile speed per tick, rounded up, at least 1), `ticks_left` (`u16`: 60, plus 60 for the first level of Lingering Ground its owner has and 30 for each further level), `burns` and `freezes` (`u8` each: 1 when the Seeder's owner has Incendiary Canisters, or Cryo Canisters).
  At the end of step 7 of the tick, after the delayed blasts, for each ground in list order: if `delay` is above 0 it decreases by 1, and the ground lies from the tick after it reaches 0; otherwise `ticks_left` decreases by 1 and at 0 the ground is removed.
  A ground created in step 6 of a tick is counted in step 7 of that tick, as a projectile created in step 6 moves in it.
  A ground that lies acts on every living unit whose centre is within `radius` of `pos` (R6.12), whichever team it is on, its owner's units included (Q357; treemom: "anything standing on top of it").
  Every ground of a Seeder slows, with or without a tech, as the first effect of R17.19 says (Q360: treemom chose "Slowing ground from the start"); the two ground techs each add an effect to it, and so does a card (R20.29).
  A canister's ground has `slows` = 1, and `toxic` = 1 when the Seeder's owner holds Toxic Canisters.
  Grounds do not keep a battle from ending (R8.15).
- **R17.19 Standing on ground.** Each unit has `fire_ticks`, `frost_ticks` and `frozen_ticks` (`u16` each), 0 at the start of a battle.
  In step 4 of the tick, for every living unit u in ID order, after the damage over time of R8.11 and only if u is still alive, with G the grounds that lie and hold u, in list order:
  1. **Slow.** If a ground of G has `slows`, u's `slow_ticks` becomes at least 2, so u moves at half speed while it stands there and for a tick after (R8.5; Unstoppable ignores it as any slow).
  2. **Fire.** If a ground of G has `burns`: `fire_ticks` increases by 1, and when it reaches 15 it becomes 0 and u takes 20 from the `attacker` of the first such ground, ignoring armour (R8.12, with R17.21).
     Otherwise `fire_ticks` becomes 0.
     Standing in two burning grounds is the same as standing in one.
  3. **Frost.** If u is still alive: if `frozen_ticks` is above 0 it decreases by 1.
     Otherwise, if a ground of G has `freezes`: `frost_ticks` increases by 1, and when it reaches 45 it becomes 0 and `frozen_ticks` becomes 22 (treemom: "freeze can occur after 1.5 seconds, and lasts .75 seconds"; 0.75 seconds is 22.5 ticks, and treemom chose 22).
     Otherwise `frost_ticks` becomes 0.
  4. **Poison.** If u is still alive: the toxic grounds of G act on it (R20.29).
  The fire of a ground and the burn of Incendiary Rounds (R8.11) are two effects with a counter each: a burning unit that stands on burning ground takes both.
  The 20 of a burning ground is a number of section 12.4, not the Seeder's damage stat, so it is the same at every level of the Seeder's pack (R17.7).
  **Intangible units (R21.1).** No ground holds an intangible unit: G is empty for it, so it is not slowed, its `fire_ticks`, `frost_ticks` and `toxic_stand` become 0, and its `frozen_ticks` still counts down; a unit that the fire of sub-step 2 made intangible or felled is not held in sub-steps 3 and 4.
- **The last tick counts (treemom: "2s of ground time would cause the 1s freeze at the end, as the final tick should still reach the frozen status").** A ground with `ticks_left` = n is seen by step 4 in exactly n ticks, the last of them the tick at whose end it is removed, so a unit that stands on it for its whole time has its counters raised n times.
  A count that needs as many ticks as the ground lasts is therefore reached on the ground's last tick: a burning ground of 60 ticks deals its fourth 20 on that tick, and a freeze that needed 60 ticks of standing would begin on it.
  `frozen_ticks` and its count-down do not need the ground, so a freeze that begins on a ground's last tick runs its full time after the ground is gone.
- **R17.20 Frozen.** A unit whose `frozen_ticks` is above 0, and a reviving unit whatever its `frozen_ticks` (R21.6), does not move in step 3 (separation and walls still move it; R8.4), is not in the list of attackers of R8.11, launches no canister and intercepts no rocket (R8.7); its timers run, its barrier still absorbs, and it can be targeted and damaged unless it is intangible, as a reviving unit is (R21.1).
- **R17.21 Damage to one's own side.** When a unit takes ground damage from a unit of its own team, itself included, the amount removed counts for the victim's `damage_soaked` only: the Seeder's `damage_dealt` and `kills` do not change, it is not added to the victim's `damagers`, and a death by it gives no experience to anyone (R17.8, with w = 0) and is not an enemy's kill for Scavenge.
  Such a death still joins the tick's death list with the Seeder as its killer, so the victim's own Death Throes and Expendable follow (R8.10).
  Ground damage to an enemy counts as any damage does.
- **R20.29 Toxic ground (A208).** A ground has `toxic` and `slows` (yes or no each).
  A Seeder's ground has `slows` yes; a ground a card creates (Toxic Swarm, Toxic Pulse, Incendiary Shells) has `slows` no, and R17.19's slow reads the field.
  Each unit has `toxic_stand`: in step 4, while it stands on a toxic ground of any player it rises by 1, and each time it reaches 30 it becomes 0 and the unit gains a stack of poison as Toxin gives one (R8.8: `poison_stacks` = min(5, stacks + 1), `poison_ticks` = 120), its `poison_by` the `attacker` of the first toxic ground in list order that holds the unit; off such ground it is 0.
  Standing in two toxic grounds is the same as standing in one.
  Like every ground it acts on both sides, and R17.21 also covers poison damage whose `poison_by` is a unit of the victim's own team.
  - **Toxic Swarm:** treemom: "leave toxic pool on the ground, poisoning units that walk thru it. pool lasts 10 seconds and affects allies."
    When a Chaff whose owner holds the card dies, a spawned one included, a toxic ground of radius 10 is created where it was, with `delay` 0, lying 300 ticks (R8.10, effect 5).
  - **Toxic Pulse:** treemom: "let this leave a poison pool for 3 seconds".
    When the pulse of an Echo whose owner holds the card lands its splash, by a hit or at the end of its flight (as R8.8 has it for Aftershock), the unit hit and every unit the splash damages, if then alive and not intangible, gain a stack of poison, and a toxic ground of the pulse's splash radius is created at the splash's centre with `delay` 1, so it lies its full 90 ticks from the next tick; an Aftershock blast gives neither.
  - **Toxic Canisters:** the grounds of a Seeder whose owner holds the card are toxic, beside what their techs make them.
- **R21.17 Acid ground (A216, Q467; treemom: "leaving the effect *acid* on the ground, which shreds the armor of any unit by 50% and amplifies damage against units by 20%", and "leave the acid for 6 seconds").** A ground has `acid` (yes or no); only the ground that Acidic Retort leaves (R8.10, effect 6) has it, and that ground does nothing else: `burns`, `freezes`, `toxic` and `slows` are no.
  Each unit has `acid_ticks`, 0 at the start of a battle: at the end of its part of step 4, after Regeneration (R8.11), it falls by 1 while it is above 0, and then becomes at least 2 for a unit that an acid ground holds, whichever player's it is.
  While `acid_ticks` is above 0 the unit is **on acid**: its armour is halved and every amount it takes is x 6/5, also one that ignores armour, at the places R8.12 gives.
  So a unit that walks off the acid is on it for one tick more, as with a ground's slow.
  Standing on two acid grounds is the same as standing on one.
  Like every ground it acts on both sides, the Summoner's own units included.
  No ground holds an intangible unit (R21.1), so its `acid_ticks` only runs down; a unit whose intangible time ends in this step 4 is held again in it (P77.5).

### 8.7 Kill effects

- **R8.10 Kill effects** (step 8).
  Go through this tick's death list in order; effects that kill append to the same list, and the loop continues until the list is exhausted.
  A fall under Undying (R21.6 in section 8.5) is in the list and is handled as a death for every effect below, though v is alive: its Death Throes fires at its position, a Chaff with Scavenge that felled it leaves Chaff, a copied Berserker's explodes and heals (effects 6 and 7), and it gives essence and can be copied (effect 8) while it revives itself.
  Each entry of the list keeps v's maximum HP as it was when R8.12 killed or felled it, with the count of Soul Link (R21.19) before v left it; effects 4 and 7 read it (P77.4).
  When v later dies, the effects happen a second time.
  For each death (victim v, killer k):
  1. **Death Throes** (v is a Berserker whose owner has it, whatever killed it, another Berserker's Death Throes included; A242): every living enemy of v within 60 of v's position takes 250 from v, armour applying, in ID order.
     So explosions can follow one another in one step 8, from one side to the other, since each hurts enemies only; the chain ends, as a unit falls at most once and dies once.
  2. **Expendable** (v is a Chaff whose owner has it): every living Chaff of the same owner within 40 of v's position gets `expendable_stacks` = min(3, stacks + 1) and `expendable_ticks` = 90.
  3. **Scavenge** (k is a Chaff whose owner has Scavenge, whether or not k is still alive when the death is processed; v is an enemy of k): n new Chaff appear for k's owner, n being the tier of v's kind (1, 2 or 3; section 12.2), and 1 for a Thrall (R21.13).
     The i-th appears at v's position plus the i-th offset for n in section 12.7, then moved as steps 4 to 6 of R8.4 move a new position: out of a blocked cell, clear of every wall by a Chaff's radius, and inside the bounds.
     Each gets the next spawn ID of that owner (R6.19), k's `owner`, `team` and `pack_id`, the kind Chaff with the owner's effective Chaff stats, `alive` = 1, full HP, `start_pos` and `anchor` = its position, and zero in every other field (`barrier_hp`, `target`, `cooldown`, the timers, the stacks, `charge_used`, the statistics, the poison, burn and ground fields, and `shield_hp`: a shield is given when a battle is created, P67.4, and in a battle to a copy only, R21.16).
     They are inserted so the unit list stays in ID order, and act from the next tick.
     From the moment they appear they are living units like any other: a later death in the same step 8 can damage them (Death Throes) or give them a stack (Expendable).
  4. **Chaff Bay** (v is a Sentinel whose owner has Chaff Bay, whatever killed it: an attack, poison, a burn, burning ground or Death Throes; A194, and treemom's "Every death", A213): n new Chaff appear for v's owner, n being the whole part of 5 x (v's maximum HP) / 2,200.
     v's maximum HP is its own effective one, with its owner's techs and cards and its level (R8.1, R20.19, R17.7), and a copy's with its Soul Link (R21.19); 2,200 is the Sentinel's HP of section 12.1, read from that row, so a change to it changes this rule with it, and 5 is the count of section 12.4.
     So a Sentinel of level 1 leaves 5 Chaff, of level 2 (4,400 HP) 10, of level 3 (6,600 HP) 15, and a card that changes a Sentinel's maximum HP changes the count the same way: with Improved (2,640 HP) 6, with Mass-Produced (1,650 HP) 3.
     No tech raises a Sentinel's maximum HP today.
     In raw values n is (maximum HP as `Fx` x 5) divided by the raw value of the Sentinel's HP, the remainder dropped; no rounding rule of R6.10 is needed.
     The i-th Chaff, i from 1, appears at v's position plus offset number ((i - 1) mod 20) + 1 of the Chaff Bay table of section 12.7, then moved as Scavenge moves a new position; from the 21st on they start on places already used, and the separation of R8.4 moves them apart in the ticks that follow.
     Each is created as Scavenge creates a Chaff, with v's `owner`, `team` and `pack_id` in place of k's, the owner's effective Chaff stats, and level 1, whatever v's level (R17.7).
     They are living units from that moment: they count for R8.15, so a team whose last unit was that Sentinel is not yet destroyed; a survivor counts as a Chaff for life points and for a free-for-all's points (unit value 5); its damage and kills count for the Sentinel's pack, and so does the experience it earns.
     A Chaff spawned by Chaff Bay that makes a kill spawns more only if its owner has Scavenge, as any Chaff.
     The `Spawned` events draw as Scavenge's do.
  5. **Toxic Swarm** (v is a Chaff whose owner holds the card, whatever killed it): a toxic ground is created at v's position: `team` and `attacker` v's, `radius` 10, `delay` 0, `ticks_left` 300, `toxic` yes, and `burns`, `freezes` and `slows` no (R20.29).
     It is first seen by step 4 of the next tick.
  6. **Acidic Retort** (v is a spawn, R21.19: a Thrall or a copy of any kind, and its owner has the tech for the Summoner; whatever killed it, Death Throes and another spawn's explosion included): every living enemy of v within 60 of v's position takes 100 from v, armour applying, in ID order, with a `Splash` event of radius 60; the 100 does not change with v's level (R17.7).
     It is not Death Throes: a unit it kills is killed by v as by any attack, so that unit's own kill effects follow and v's pack has the kill.
     Then an acid ground (R21.17 in section 8.6) is created at v's position: `team` and `attacker` v's, `radius` 60, `delay` 0, `ticks_left` 180, `acid` yes and the other effects no.
     It is first seen by step 4 of the next tick.
  7. **Healing Spawns** (v is a spawn whose owner has the tech for the Summoner): every living unit of v's team other than v within 60 of v's position gains v's maximum HP, up to its own maximum HP, in ID order.
     A reviving unit gains nothing, since nothing but its revival changes its HP (R21.6); a shield and a barrier are not healed.
  8. **Necromancy** (R21.16): v's soul essence, and the copy.
  Effects 6 and 7 act for every spawn, not Thralls alone (A228; treemom: "most effects should apply to all of summoners summons, whether they are specifically thralls or not"): a copied Sentinel that dies explodes for 100, leaves acid and heals its allies within 60 by its own maximum HP, 2,200 at level 1 before Soul Link.
  Toxic Swarm stands before them, as the last of the effects of v's own kind (P77.2).
- **R21.16 Necromancy (A216, Q465; treemom: "whenever a unit (allied or enemy) dies within summoner's range, gain a stack of "soul essence". At 15 stacks, spawn a copy of the next unit to die in range").** Each unit has `essence` (`u8`), 0 at the start of a battle.
  Effect 8 of R8.10: for each death (victim v), for every Summoner s other than v that is alive when this effect begins for v and whose owner has Necromancy, in ID order, with v's position within s's attack range of s (R6.12): if s's `essence` is below 15 it rises by 1; otherwise, if no Summoner of the same owner has made a copy of v, it becomes 0 and a **copy** of v appears for s's owner; otherwise it stays 15.
  So one death gives each player at most one copy, made by that player's Summoner of lowest ID that stands at 15.
  Every death counts, of any team, s's own Thralls included, but for a copy's: **a raised unit rises only once** (A232; treemom chose it of the two on 2026-12-23).
  When v is a copy (`copied` = 1), whoever's it is, its death, and its fall under Undying, give no essence and leave no copy; effects 1 to 7 act for it as for any unit.
  So the copies are at most one a player for each unit that was placed, summoned or left by Scavenge or Chaff Bay, and the copies made in one step 8 come to an end.
  A frozen Summoner gathers essence and copies as any other.
  The copy is a unit of v's kind and v's level, with the effective stats and the techs of **s's owner** for that kind at that level, not those of v's owner; it appears at v's position, moved and created as Scavenge creates a unit, by the radius of its own kind, with s's `owner`, `team` and `pack_id`, `level` = v's, `copied` = 1, full HP at the count of R21.19 that includes it, `barrier_hp` = its barrier HP stat, `summon_ticks` as R21.14 has it, and zero in every other field, so its once-a-battle techs are unused.
  If its owner holds Deployment Shields it has a shield of 3/20 of the HP it appears with (R20.21; P77.3), which a summoned Thrall and a spawned Chaff do not have.
  A copy is a unit of its kind for every rule: its unit value and the experience it gives are those of a unit of its kind's pack at the copy's level (a Thrall's as R21.13 has them), a copied Summoner summons and gathers essence, and its damage, kills and experience count for s's pack.
  A copy has its own kind's row with its owner's techs and cards for that kind, so Ranged Spawns and the Summoner's stat techs change a copied Thrall and no copy of another kind but the Summoner's.
  Two players' Summoners at 15 each make a copy of the same death.
- **R21.14 Summoning (A216, Q464).** Each unit has the fields `summon_ticks` and `summoned` (`u16` each); a Summoner has `summon_ticks` = 1 when it is created, at the start of a battle (R8.14) or in it (R21.16), and every other unit 0.
  At the end of step 8 of the tick, after every kill effect, for each living Summoner s that is not frozen (R17.20), in ID order, the list being the Summoners alive at that moment but for the copies this step has made (R21.16): `summon_ticks` falls by 1, and at 0 it becomes s's **summoning time** and s summons a group of 4 Thralls, one after another.
  The summoning time is 300 ticks less 30 for each level of Swift Summoning that s's owner has for the Summoner, as the levels stand at that moment: 300, 270, 240 or 210 ticks, so 10, 9, 8 or 7 seconds (A281; treemom: "increase the base spawn time and add a tech with 3 levels that takes 1 second off the spawn time", "10s spawn instead of 7").
  A copied Summoner's time is read from the levels of the owner it fights for (R21.16).
  A frozen Summoner's timer stands still.
  It summons from the start of the battle, whether or not an enemy is near, the first group in the battle's first tick and the next in its 301st, and without a limit: a battle of 180 seconds is at most 18 groups, 72 Thralls, a Summoner, and 26 groups, 104 Thralls, with Swift Summoning at level 3.
  Until A281 the time was 210 ticks for every Summoner.
  A copied Summoner's timer is first lowered in the tick after the one it appeared in, so its first group comes in that tick (P79.5).
  Until package 79's measurement a Summoner summoned one Thrall at a time, the first in the 210th tick (A239).
  Each Thrall appears at s's position plus offset number `summoned` + 1 of the Chaff Bay table of section 12.7, then moved as Scavenge moves a new position (R8.10), by a Thrall's radius; `summoned` then rises by 1, and becomes 0 instead of 20, so it has no largest count to run into (A241; P76.5).
  It is created as Scavenge creates a unit: the next spawn ID of s's owner (R6.19), s's `owner`, `team` and `pack_id`, the kind Thrall, `level` = s's level, `alive` = 1, full HP at the count of R21.19 that includes it, `start_pos` and `anchor` = its position, and zero in every other field; `spawns` of its owner rises by 1 (R21.19); it is inserted so the unit list stays in ID order, a `Spawned` event is produced, and it acts from the next tick, as Scavenge's Chaff do.
  A Summoner that died in the tick, in any step, does not summon in it.
  4 Thralls, 1 tick, 300 ticks and the 30 ticks of a level of Swift Summoning are numbers of section 12.4.

### 8.8 Start and end of a battle, and the round result

- **R8.14 Creating the battle.** Input: the layout, the wall layout in use (or none), the slot, team, placed packs (from every round so far), techs, cards held (R20.7) and beacon of the round (R20.25) of every player who is not out, and the round seed.
  A player who is out has no units in any later battle (Q77); in a duel this never arises, because the match ends when a player is out.
  For every placed pack, its units are created at the positions of R8.23 with the IDs of R8.22, the pack's owner, team, kind and pack ID, `alive` = 1, full HP, their barrier HP, `start_pos` and `anchor` = their position, `level` = their pack's level (R17.7), a Summoner's `summon_ticks` = 1 (R21.14), `shield_hp` = maximum HP x 3/20 (R6.10) if their owner holds Deployment Shields (R20.21), and zero in every other field (`target`, `cooldown`, the timers, the stacks, `charge_used`, the statistics, `xp_earned`, the poison, burn and ground fields, `summoned` and `copied`), with `damagers` empty.
  A unit whose position is within 80 of the centre of its player's beacon then has `route_left` 2 and as `route_offset` its position less that centre (R20.25).
  `spawn_count` and `spawns` are zero for every slot and `next_projectile_id` is 1; there are no projectiles, delayed blasts or grounds.
  The unit list is sorted by ID.
  The generator is seeded (R6.23).
  Every team's distance field is built.
  `tick` = 0.
- **R17.7 A levelled unit's stats (A149).** A unit's level is its pack's level when the battle is created (R8.14); a unit spawned by Scavenge or by Chaff Bay has level 1, whatever the level of the pack it counts towards.
  A Thrall has the level of the Summoner that summoned it, as it was at that moment (R21.13).
  A copy made by Necromancy has the level of the unit it copies (R21.16).
  A unit's stats are those of R8.1 computed from its kind's row with HP, damage and armour each multiplied by its level, and every other value of the row as it is; the owner's techs are then applied as R8.1 says, and the owner's held cards as R20.19 says.
  So a level 2 Sentinel has 4,400 HP, 170 damage and armour 120 before techs, and with Armour 150; a level 3 one 6,600, 255 and 180 (Q347: "the base again per level").
  Flat amounts in rules and techs (Overwhelm's + 3, Death Throes' 250, Fortify's + 250, Plated's + 20, barrier HP) do not change with level.
  The battle state's header keeps each player's effective stats per kind at level 1; each unit has the field `level` (`u8`), and its maximum HP, damage and armour are those of this rule.
- **R17.8 Experience from a kill.** Each unit has the fields `xp_earned` (`u32`, 0 at the start of a battle) and `damagers` (a list of unit IDs in ascending order, empty at the start).
  Whenever unit v takes damage from unit k and `removed` is above 0 (R8.12; a barrier's absorbing is not damage to a unit), k's ID is added to v's `damagers` if it is not there.
  When v dies, killed by k, let w = (the experience v's pack gives in all at level 1, by its tier: section 12.4) x v's level / the size of v's pack (section 12.2); for a spawned Chaff the pack is the Chaff pack and the level 1.
  For a Thrall, which has no pack, w = 30 x its level (R21.13; section 12.4).
  Let A be v's `damagers` without k, and n its length.
  If n is 0, k's `xp_earned` increases by w.
  Otherwise each unit of A gains s = (w / 2) / n, both divisions rounded down, and k gains w - n x s (treemom: "killer gets 50% exp total, then other 50% is divided evenly amongst units that participated in the kill").
  Dead units earn as living ones do, and a unit that assists earns whichever player owns it, so in a free-for-all two players can share one kill.
  A death by Death Throes, by Poison or by Burn (section 17.8) has the killer those rules name.
- **R8.15 End of the battle.** After a tick, the battle is over when at most one team has a living unit and neither a projectile nor a delayed blast (R8.8) exists, or when `tick` reaches the match's longest battle (section 4.4), 5,400 ticks (3 minutes) to start, tested as that many or more.
  Grounds do not keep a battle from ending: one may still fly or lie when it is over (R17.18).
  A reviving unit (R21.6) is a living unit: a team whose only living units are reviving has not lost, and a fall is no death for the round result (R8.16).
- **R8.16 Round result.** Count the teams with a living unit in the final state.
  - **One:** that team wins the round.
    Every player on another team loses LP equal to the sum of the unit values (section 12.2; domain rules 6 and 14) of the winner's living units.
    Units spawned by Scavenge or by Chaff Bay count as Chaff.
    A Thrall counts 15 (R21.13).
    A copy counts as a unit of its kind (R21.16).
  - **None:** the round is a draw and nobody loses LP.
  - **Two or more** (the time ran out): the round is a draw, and every player loses 1 LP for each living enemy unit.
    A player who is out is not in the battle (R8.14) and loses no LP (Q77).
    The result is computed by every client from its own final state.
    No client takes it from another (section 7).
- **Statistics (UN15).** After a battle, each unit's `damage_dealt`, `damage_soaked` and `kills` are added to its pack's totals for the round and for the match; spawned units count towards the pack of the Chaff that spawned them (Scavenge), of the Sentinel that left them (Chaff Bay; R8.10 item 4) or of the Summoner that summoned or copied them (R21.14, R21.16).
  Starting a round's statistics first sets every pack's last-round totals to 0; a pack ID not seen before gets a row.
- **R17.9 Experience into the pack.** After a battle, with the statistics of R8.16, each unit's `xp_earned` is added to its pack's `xp` (R17.6); a spawned unit's goes to the pack it counts towards.
  For a player who holds Drilled Crews, what each pack receives in all is first multiplied by 5/4 and rounded down (R20.18).
  A round that is not verified or not confirmed adds nothing, as its statistics are discarded.
- **R17.11 What a level does not change (Q348).** A unit's value for the round result (R8.16) is its pack's unit value whatever its level.
  The army value (R8.26) counts placed packs only, as before.

### 8.9 Planning: economy, buying and placing

- **R8.17 The match state.** What the rules of this section and of section 8.11 read and change, kept by `session` with types from `sim`.
  Per player (by slot): `team`; `lp` (a whole number that may go below 0); `gold`; `out` (yes or no); the placed packs in purchase order, each with its kind, centre, rotation, first unit ID, the round it was bought in, its `level` and its `xp` (R17.6) and its `paid` (R20.9); the techs owned, per kind, in purchase order, a tech owned at level 2 or 3 standing in it once for each level; the next free unit counter; the cards held, in the order taken (R20.7); `bulk_count` (R20.17); the beacon of the round's plan, or none (R20.25); and the gold spent since the match began on units, techs, levels and cards, four sums over the plans applied (R18.12); and `gold_from_cards` (`u32`), the gold its skips and cards have given it since the match began (R20.6, R20.11).
  For the match: the layout, the wall layout in use, the banned kinds, the round number, each pack's statistics totals (R8.16), the match's own numbers and whether reinforcement cards are on (R4.3), and the offer of the round's build phase (R20.4), with each player's kind for Wild Drop when the offer holds it (R20.15).
  All of it follows from the match's inputs (the lobby settings, the ban lists and the plans), which is why a match file can reproduce it.
- **R17.6 What a pack holds (A149, from Q346 to Q348).** Each placed pack has a `level` (a whole number, 1 when it is bought unless R20.18 says more, and for a drop the level of R20.14) and `xp` (a whole number, 0 when it is bought), part of the match state (R8.17) and kept for the whole match.
  They follow from the match's inputs like the rest of that state.
- **R8.20 Match constants.** Each player starts with the match's starting life points (section 4.4), 3,000 to start, and the match's starting gold (R17.13), 100 to start.
  At the start of the build phase of round n (n = 1, 2, ...) each player receives the match's gold per round x n gold, 200 x n to start, (a player who is out also receives it, though they no longer plan: R7.9 collects plans only from the players still in the match), added to what they kept (domain rule 12).
  A player may buy at most their packs per round (R20.20): the match's, 3 to start, and more with cards.
  Their values to start are data (section 12.4); the match's are its settings (R4.3).
- **R20.11 Gold from cards.** At the start of a round, after the grant of R8.20, for each held card in the order taken:
  - **Supply Line:** +40, from the round after it was taken.
  - **War Chest:** +100, from the round after it was taken.
  - **Investment:** +300 once, at the start of the round three after the one it was taken in (A255; two until then).
  - **Interest:** a tenth, rounded down, of the gold the player held when the round before ended, after-battle gold included and before this round's grants, at most 50.

  When a round result is applied (R8.16), for a round that counts (R7.12):
  - **Salvage Rights:** each player gains `salvage` (`u32`) in the battle state's header, 0 at the start: when a unit dies and its killer (R8.12) belongs to another team, the killer's owner's `salvage` rises by the unit value of the dead unit's kind (section 12.2, whatever its level; a unit spawned by a tech counts as its kind does).
    The holder gains `salvage` / 10, rounded down, at most 75; in a round robin, from their own board.
  - **Consolation Fund:** +50 when the battle on the holder's board ended with living units of exactly one team, and not theirs.
    A draw, a timeout and a free-for-all give none.

  Life points are changed first, for every board of the round, and then this gold is given; a player who is out receives none of it.
  - **Readings made in building it (package 66).**
    "The gold the player held when the round before ended" is what they hold as the new build phase starts, before the grant of R8.20.
    A fall under Undying (R21.6) is no death for `salvage`; the death that follows is one.
    A copy in a round robin (R16.5) earns its player nothing.
- **R20.20 Packs per round.** A player's packs per round are the match's, plus 1 for each Extra Deployment held, plus 2 for each Rapid Deployment taken this round.
  treemom made Extra Deployment repeatable without a limit.
- **R20.2 When (A202).** At the start of the build phase of every round n from 2 on, each player who is not out is offered four cards.
  treemom: "offering players the ability to draft 1 of 4 randomly offered options".
  There is no offer in round 1.
- **R20.3 The pool.** The cards are the rows of section 12.17.
  The pool of round n holds every card whose first round is n or less, but:
  - a card that names one kind (Swarm Drop, a variant) is left out when that kind is banned;
  - a variant is in the pool whatever the armies hold (A208; treemom: "certain variant cards could be offered for unowned units, opening up new play strategies"; all fifteen, Q440);
  - a card that needs a kind of one tier (Heavy Drop tier 3; Surplus Stock and Bulk Order tier 1; the drops that ask for a tier 2 kind, and Wild Drop) is left out when every kind of that tier is banned;
  - a template card (R20.5) is left out when no kind is open to it;
  - Consolation Fund is left out in a free-for-all, where it gives nothing (R20.11; A243);
  - a card is left out when some player who is not out could not take it, gold aside: above all a card that is not repeatable, once any player holds it, is offered to nobody again (A210; treemom: "in order for a card to show, all players need to meet the requirements for its choosing").
- **R20.4 The draw (A203).** treemom: "default to truly random offers (of valid tiered cards for the round)".
  The offer of round n is drawn with a xoshiro256++ generator (R6.23, R6.24) seeded with the first 8 bytes, read as a little-endian `u64`, of BLAKE3(`mgd/cards/1`, the 16-byte match ID, n as `u32` little-endian, the round seed of round n - 1 as `u64` little-endian: that of its last attempt, R7.9).
  In a round robin, where each board has a seed of its own (R16.6), it is the value R7.9's formula gives over every player whose plan was applied, though no battle uses it.
  Four times, one card is picked at random (R8.31's "pick one of n at random") from the pool in the order of section 12.17, and leaves the pool; a pool of fewer than four cards is offered whole.
  The offer is the cards in the order drawn, positions 1 to 4.
  Every player of the match is offered the same four (A203), and every client works the offer out itself: nothing of it is sent.
  The offer is worked out once, when the build phase starts, and stands for the round whoever goes out during it, as R16.4's pairs do.
  Other ways of drawing (the proposal's "ruleset 1": at least one free card, at most two that name a kind, no two of one category) are later lobby settings, built and tested separately; the settings field `card_ruleset` (`u8`) is 0 for this draw and any other value is a protocol error until then.
- **R20.5 Template cards.** A template card (the kind upgrades of section 20.6 and Mass-Produced) is one card of the pool, and its kind is drawn with it: straight after the card is picked, one of the kinds open to it is picked at random, in the order of section 12.1.
  A kind is open to a template when it is not banned, the template applies to it (its row of section 12.17), at least one player who is not out has placed a pack of it, and every player who is not out could take the card with it (R20.3).
  The offer shows the card with that kind, as "Improved Rangers", and a player may take it without owning a pack of the kind.
- **R20.6 Taking one, or skipping (A202).** A player takes at most one card of the offer and pays its cost, or takes none: a skip, which gives 50 gold.
  treemom: "players should be given the option to "skip" all cards (taking none) for +50 gold".
  A plan that names no card is a skip, so a player who does nothing by the end of the build phase has skipped.
- **R20.7 Held cards.** The match state (R8.17) gains, per player, the cards held, in the order taken: each is `card` (`u8`, its number of section 12.17), `kind` (`u8`), `tech` (`u8`, the tech chosen with it, 255 for none), `round` (`u8`, the round it was taken in) and `used` (yes or no, for Field Research).
  `kind` is the kind a template was drawn with, the kind the player chose, or the kind Wild Drop drew; for every other card, a variant included, it is 255.
  A card that is not repeatable (section 12.17) is held by at most one player of a match, with the same kind for a template card: once taken it leaves the pool (R20.3, Q439).
  Two players may take the same card in the same round.
  A repeatable card is held once for each time it was taken.
  Unless its row says "this round", a card's effect holds from the round it is taken in to the end of the match: a price it changes holds for the other purchases of the same plan, and a change to units holds from that round's battle.
- **Readings made in building the offer (package 65), for treemom to confirm.**
  - **The seed's round seed.** The round seed R20.4 reads is the value of R7.9's formula over the nonces, in slot order, of every player whose plan of round n - 1 was applied, with the number of the last attempt of that round that was begun, in every mode; for a round whose plans were applied and that had no battle, it is that of attempt 0.
  - **A card that names a kind (P65.2).** Besides Swarm Drop and the variants, Skirmish Drop, Recon Drop and Marksman Drop name one kind (Skirmishers, Scouts, the Sniper) and are left out of the pool when it is banned.
  - **A template that is held (A235).** A template card that is not repeatable leaves the pool only with the kind it is held with: Improved is offered again, with another kind, after a player holds Improved Rangers, and a kind a player holds the template with is no longer open to it.
    treemom: "improved can come up again for other kinds. cards are unique, and even though we have categories that group them, they shouldn't influence one another."
  - **An empty pool.** The pool of a round with an offer is never empty: Rapid Deployment is free, repeatable, names no kind and has first round 2, so it is always in it.
    R8.22 all the same takes an offer that holds no card as an offer: a plan's `card` 0 is then still a skip.
  - **What "could take" reads in this package.** Gold aside, a player can take a card unless it is not repeatable and a player holds it, with the same kind for a template, from an earlier round.
    What a card needs beyond that is with the card's rule (for package 66's cards, the last reading of R20.18), and the packages that build the other cards (67 to 69) add theirs, in the same test, so the pool, a template's kinds and step 0a of R8.22 read it alike.
  - **Wild Drop's kind** (R20.15) is worked out with the offer, for every player who is not out, when the offer holds Wild Drop, so that the held card can record it (R20.7); the drop itself is R20.14's.
- **R8.21 The round plan.** What a player does in a build phase is recorded as one `RoundPlan`:
  - `packs`: the packs bought this round, in purchase order; each is `kind`, `centre` (x, y as `Fx`), `rotated` (yes or no), `first_unit_id`.
  - `techs`: the techs bought this round, in purchase order; each is `kind`, `tech`.
    A level of a tech (R8.1) is bought as one more entry with the same `kind` and `tech`.
  - `levels`: the packs levelled this round (R17.10), in purchase order, each named by its `first_unit_id`; a pack may appear more than once.
  - the card taken and what it brings (R20.8): `card`, `card_kind`, `card_tech`, `card_pack`, `drops`, `moves`, `sells` and `beacon`.

  Refunding a pack bought this round, moving it, rotating it and undoing are edits of the plan before it is locked in; they leave no trace in it.
  Packs from earlier rounds can be moved and rotated only as R20.23 says and sold only as R20.24 says (R8.27); techs for their kinds can still be bought.
- **R20.8 The choice is part of the plan (A204).** The `RoundPlan` (R8.21) holds, after `levels`:
  - `card`: `u8`, 0 for a skip, 1 to 4 for the offer's position;
  - `card_kind`: `u8`, the kind chosen for a card that asks for one, 255 otherwise;
  - `card_tech`: `u8`, the tech chosen for a card that asks for one (its number of section 12.3), 255 otherwise;
  - `card_pack`: `u32`, the `first_unit_id` of the pack chosen for a card that asks for one, 0 otherwise;
  - `drops`: the packs that arrive without a purchase this round (R20.14), each as an entry of `packs` followed by its `level` (`u8`), so that every drop is told apart (A231);
  - `moves`: packs of earlier rounds moved this round (R20.23), each `first_unit_id` (`u32`), `centre` (x, y as `Fx`), `rotated` (yes or no);
  - `sells`: packs of earlier rounds sold this round (R20.24), each a `first_unit_id`;
  - `beacon`: a list of at most one beacon (R20.25), each three points as x, y (`Fx`): the circle's centre, the bend and the end.
  It is exchanged, committed and revealed like the rest of the plan, so opponents learn a player's card when the plans are revealed and see every held card from then on.
  A card that asks for a choice enters the draft only when its choice is complete; until then the draft holds a skip.
  The draft also remembers whether the player clicked Skip, which is not part of the plan: until they did, the 50 gold of the skip is left out of the gold the Build screen shows and lets them spend (A223; treemom, P71.3).
  Locking in without having clicked it is a skip all the same (R20.6), and its 50 gold is then the player's.
  Marking and unmarking Skip are steps of Undo like taking a card, and choosing a card unmarks it at once, also while the card still waits for its choice.
  While Skip is not marked and no card is taken, an edit that would leave less than the 50 held back is refused with "Not enough gold" (P71.8).
  Prices and `paid` follow from the plan as it stands: taking, changing or dropping a card prices every pack, tech and level of the draft again (R20.16).
  Taking a card, changing it and going back to a skip are edits of R8.25: each is refused when it would leave the plan invalid (a card dropped while a fourth pack bought on its extra deployment stands), is explained when the player tries it, and is undone by Undo like any other.
  In a round with no offer, and with the setting off, every one of these fields but `sells` must be empty or hold its "none" value; `card` 0 is then not a skip and gives no gold.
  `sells` may hold entries in any round, because selling needs no card (R20.24, R20.1; our reading, P69.1).

- **R8.22 Validating and applying a plan.** Every client applies every player's plan with the same function, which checks, in this order, and rejects the plan at the first failure with the reason and the index of the failing entry:
  0. The card (step 0a of R20.10), with the reason `card` and no index.
     In a round with an offer (R20.2): `card` is 0 to 4 and no more than the offer's length.
     With `card` 0, a skip, `card_kind`, `card_tech` and `card_pack` hold their "none" values (255, 255 and 0), and 50 is added to the player's gold (R20.6).
     With a card: every player could take it, gold aside (R20.3), which holds for every card of an offer unless a later package's test says otherwise for this player; `card_kind` is a kind's number when the card asks for a kind and 255 otherwise, `card_tech` a tech's number when it asks for a tech and 255 otherwise, and `card_pack` the `first_unit_id` of a pack the player placed in an earlier round when it asks for a pack and 0 otherwise; the card is added to the player's held cards (R20.7) with the round, with `used` no, with the tech chosen, and with the kind the template was drawn with, the kind chosen, or the player's kind for Wild Drop.
     A card accepts the kinds, techs and packs of R20.14 and R20.18 and no others, and a card that acts when it is taken (Drill, Battlefield Promotion, War College, Veteran, Heavy Drop's tech, Prototype, Mastery) acts here, on packs placed in earlier rounds only.
     In a round with no offer, and with the setting off, `card` is 0 and the three choices hold their "none" values; nothing is added to the gold.
     Then the sells (step 0b of R20.10), each entry of `sells` in order: it is rejected with the reason `sell` and its index when the player has no sell left for it (R20.24) or when it names no pack the player placed in an earlier round, a pack sold by an entry before it included; otherwise the pack leaves the player's packs and its `paid` is added to the player's gold.

     Then the moves, each entry of `moves` in order: it is rejected with the reason `move` and its index when the player has no move left for it (R20.23), when it names no pack the player placed in an earlier round and still has, or when an entry before it names the same pack; otherwise the pack takes the new centre and rotation.
     When all of them are made, each moved pack, in the order of `moves`, is checked by R8.24 against the walls, the deploy zone and all the player's other packs as they now stand, so two packs can change places; the first that is not valid is rejected with the reason `move` and its index.
     The steps after this read the packs, the gold and the cards as they now are.
  1. At most the player's packs per round (R20.20).
     Each `kind` is one of the 16 that can be bought, 0 to 15, and is not banned in this match; 16, the Thrall, is no kind a plan can name (R21.13).
  2. For each pack in order: `first_unit_id` has the player's slot in its top 8 bits; its counter part is at least the player's next free counter (1 at the start of the match; after a pack, that pack's counter + its size) and counter + size - 1 is at most 8,388,607.
     The pack's units get the IDs `first_unit_id`, `first_unit_id + 1`, ... in the order of R8.23.

     This step and the next hold for `packs` and `drops` together, with the reason `drop` for an entry of `drops`: each list's unit IDs ascend, every one is at or above the player's next free counter at the start of the round, and no two entries of the two lists overlap; the next free counter becomes the highest used plus 1.
     The entries of `drops` are checked first against what the player's cards give this round (R20.14, R20.17): each entry is one of the drops given, with its `kind` and its `level`, and no drop is named twice.
     A drop given and not in the list was sold: it counts as one of the round's sells (R20.24), and its `paid` (R20.9) is added to the player's gold.
     More drops sold than the player has sells left fail with the reason `sell` and no index.
  3. Each pack's placement is valid (R8.24) against the walls, the deploy zone, the player's packs from earlier rounds and the earlier packs of this plan.
  4. For each tech in order: the tech applies to that kind (section 12.3) and the player owns fewer than its levels for that kind, earlier entries of this plan included: 3 for the techs with levels, 1 for the rest (R8.1; A150).
     A pack of that kind is not needed: a tech stays owned when the last pack of its kind is sold (R8.25; Q151).
     A tech the player holds Cross-Training with for that kind applies to it too (R20.18).
     Its cost is 200 + 200 x (techs and tech levels the player already owns for that kind, including earlier ones in this plan) (domain rule 8): each purchase, a first level or a later one, counts as one; the player's cards change it as R20.16 says.

     Then the levels (R17.10), a step between 4 and 5: each entry of `levels`, in order, must name a pack the player placed in an earlier round, and that pack must be able to level, counting the entries before it; applying an entry takes the threshold from the pack's `xp` and adds 1 to its `level`.
     A level costs the pack's cost (section 12.2), each time, or what R20.16 makes of it.
     A plan that fails this step is rejected with the reason `level` and the entry's index.

     Then the beacon (step 4b of R20.10): a plan whose `beacon` holds more than one entry, or one that R20.25 does not allow, is rejected with the reason `beacon` and no index.
  5. The cost of all packs plus all techs plus all levels, at the prices of R20.16, plus the cost of the card taken (section 12.17; Veteran's is that of R20.18, worked out from the packs the player placed in earlier rounds), is not more than the player's gold, the skip's 50 and what the sells and the sold drops return included.
     The remainder is the player's gold after the round.
     Each pack is placed with the price it was checked at as its `paid`, and each level adds its price to its pack's `paid` (R20.9).
     An empty plan is valid.
     When a placement fails more than one test, the fault named is the first in the order of R8.24: the deploy zone, the other packs, the walls.
     Cases no real plan reaches: a plan for a slot with no player fails as a `unit_id` fault with no index; a pack of a slot with no seat fails as outside the deploy zone; a plan whose cost does not fit 32 bits fails as a `gold` fault.
- **R17.10 Buying a level.** A pack can level while its `xp` is at least its threshold: (the base threshold of its tier, section 12.4) x `level` x `level`.
  The `RoundPlan` (R8.21) names the packs levelled this round in `levels`, and R8.22 checks them after the techs, as its step between 4 and 5.
  A level costs the pack's cost (section 12.2), each time, or what R20.16 makes of it; step 5 adds the levels' cost to the packs' and the techs'.
  A level does not count towards the packs per round.
  It takes effect in the battle of the round it was bought in.
  Buying a level is an edit of R8.25: it fails only without the gold, and Undo reverts it like any other.
  There is no highest level.
- **R20.9 What is paid is what is refunded (A205).** treemom: "undo/sell/refund should always refund based on the value truly paid for a unit. each pack should track its true cost, and only return that exactly when sold or undone."
  Each placed pack gains `paid` (`u32`), part of the match state: the price of the pack in the plan that bought it, as that plan was checked (R20.16), plus the gold paid for each level bought for it.
  A pack that arrived as a drop or a free copy has as `paid` the cost of section 12.2 for its kind times its level, whatever the player's cards (A210, A231; treemom: "it should come in believing it was purchased appropriately and be sellable for its normal cost"; "if a level 2 unit come from a drop, it should sell for normal value + level value"), so Recon Drop's Scouts at level 2 have 200; a level a card grants to a pack the player already has adds nothing to it.
  A pack bought before a card changed its kind's price keeps the `paid` it has.
  A refund and a sell (R20.24) both return a pack's `paid`, not the cost of section 12.2.
  This rule and R20.24 hold with the setting off as well, where `paid` is always the costs of sections 12.2 and R17.10.
- **R20.16 Prices.** A price is worked out in this order, each step on the result of the one before:
  - **A pack:** the cost of section 12.2; less 25 with Surplus Stock for a tier 1 pack; less 100 with Mass-Produced for its kind; then x 7/4 with Elite for its kind (A254), so an Elite pack of tier 2 costs 350, and 175 when it is Mass-Produced as well.
  - **A tech (R8.22 step 4):** 200 + 200 x (techs and tech levels owned for the kind), or 200 + 100 x that number with Standardized Manufacturing; less 75 with Research Grant; less 100 with an unused Field Research, which that purchase uses up (its `used` becomes yes): each tech of the plan, in the order bought, takes one unused card, the one taken first, and a tech that finds none pays the whole price (A243); never below 100.
    So two unused cards lower the plan's first two techs by 100 each, and with one tech bought the second card waits for a later round.
  - **A level (R17.10):** the pack's cost of section 12.2, halved with Field Academy.
  Each step is rounded down to whole gold: a tier 1 Elite pack with Surplus Stock costs 131.
  The price a pack or a level was bought at is what its `paid` gains (R20.9).
- **R20.14 A drop.** A drop is a pack the player places in the round its card is taken, as an entry of `drops`: it does not count towards the packs per round, it is placed and checked like a bought pack (R8.24), it cannot be refunded, but it can be sold (R20.24), in the round it arrives too, for the `paid` of R20.9 (treemom, 2026-12-22: "it is fine to sell the units that have been gifted"; "they just have to spend their sell on the drop"); a sold drop leaves the plan's `drops`, and the check credits its `paid` (R8.22); from the battle on it is a pack like any other.
  Every drop is a pack of its own, with its own ID and its own level (A231; treemom, P65.6: "each unit is independent and I should sell the one i want by clicking on it"): the one the player picks is the one that is sold, and the others stay as they are.
  Its level is the card's (1 unless the text says more), with `xp` 0.
  The cards that give drops, in the round they are taken: Swarm Drop a Chaff pack, Skirmish Drop a Skirmishers pack, Wild Drop a pack of the player's kind (R20.15), Recon Drop a Scouts pack at level 2, Marksman Drop a Sniper pack at level 2, Line Drop one pack of the kind chosen and Twin Drop two, Veteran Drop one at level 2 and Elite Drop one at level 3, Heavy Drop one; and Bulk Order its free copies (R20.17).
  A card that asks for a kind takes one of the tier it names (section 12.17) that is not banned; Twin Drop gives two entries of the one kind.
  Heavy Drop's tech is one tech of section 12.3 for the chosen kind, added to the player's techs at its first level without payment; it counts as owned for later costs (R8.22 step 4).
  Heavy Drop's tech is one the player does not own, whose price for the player (R20.16, an unused Field Research not counted and not used up) is 400 or less, as Prototype's is (R20.18; A243); a kind without such a tech cannot be chosen.
  Taking a drop card places each of its packs at once, at the spot R8.25 gives a bought pack, and the player moves them from there; with no room for all of them the edit is refused, so a draft never holds a drop that is not placed.
- **R20.15 Wild Drop (A206).** treemom: "random for each player seeded on their id or something, it's cool for variance to happen here".
  Its kind is picked for each player apart: one of the tier 2 kinds that are not banned, in the order of section 12.1, picked at random with a generator seeded as R20.4's with the player's slot as one more byte at the end.
  The offer shows each player their own kind.
- **R20.17 Bulk Order (A207).** treemom: "every third time a player purchases a tier 1 pack, a free copy of the last one arrives".
  The match state gains, per player, `bulk_count` (`u32`): the tier 1 packs bought since the card was taken, those of the plan that takes it included; selling one bought this round takes it off the count again.
  Each time the count reaches a multiple of 3, the pack that brought it there gives one drop of its kind (R20.14), placed at once as a drop card's is; with no room for it the purchase is refused.
  A free copy is not a purchase: it is not counted, and it does not count towards the packs per round.
  The copy is at level 1, also of a kind the player holds Elite for, as it is not bought (P66.3).
  Which pack brings the count to a multiple of 3 follows from the plan as it stands: when a refund or a change of card makes another pack the third, the copy of the old one leaves the draft and that of the new one is placed, and an edit that leaves no room for a copy is refused like a purchase.
- **R20.18 Experience and levels from cards.** Drill, War College, Battlefield Promotion and Veteran act on packs placed in earlier rounds only, before the plan's `levels` (R20.10), and a pack already at the highest level cannot be chosen for a level.
  Drill adds half of the chosen pack's next threshold (R17.10), rounded down, to its `xp`; War College adds 360 to every pack the player owns.
  Battlefield Promotion and Veteran add 1 to a pack's `level` without taking experience from it; Elite sets the `level` of a pack to 2 when it is bought.
  Veteran's cost is three quarters of the cost of section 12.2 (75, 150 or 225) for each pack of the kind the player has placed in earlier rounds; with none it costs nothing and does nothing (Q448).
  Drilled Crews multiplies the experience a pack receives after a battle (R17.9) by 5/4, rounded down.
  Mastery sets one tech the player owns for the chosen kind, one that has levels and is below level 3, to level 3: the levels it adds are applied at the end of the kind's purchase order and count as owned for later costs.
  Prototype adds one tech that section 12.3 lists for the chosen kind and the player does not own, at its first level, whose price for the player (R20.16, an unused Field Research not counted and not used up) is 400 or less, without payment; it counts as owned.
  Cross-Training lets the chosen kind buy the chosen tech, at the usual price, though section 12.3 does not list the kind for it; the held card's `tech` records it for the match: one of Range (ranged kinds only), Armour, Hardened Frame, Overdrive and High-Caliber.
  - **Readings made in building it (package 66), for treemom to confirm.**
    - **The highest level (P66.1).** R17.10 has no highest level, so no pack is ever at it: any pack may be chosen, but for the tier Battlefield Promotion names.
    - **Banned kinds (P66.2).** Prototype and Cross-Training take no banned kind, as a drop card takes none.
    - **Cross-Training and the Seeder (P66.4).** High-Caliber cannot be chosen for the Seeder, whose attack has no damage of its own to raise, as Sharpened and Improved are not open to it (section 12.17).
    - **What "could take" adds (R20.3).** Gold aside, a player can take Drill with a pack of an earlier round; Battlefield Promotion with one of tier 1 or 2; Heavy Drop with a tier 3 kind that is not banned and a tech the card accepts (R20.14); Prototype and Cross-Training with a kind and a tech the card accepts; Mastery with a tech that has levels, owned below level 3.
      War College and Veteran need no pack: with none they do nothing (Q448).
- **R8.23 Where a pack's units stand.** A pack has `rows` and `columns` from section 12.2 and `spacing` = 2.5 x the kind's radius.
  If the pack is rotated, swap `rows` and `columns` first.
  The unit in row r, column c (both from 0) stands at centre + ((c - (columns - 1) / 2) x spacing, (r - (rows - 1) / 2) x spacing), and is unit number r x columns + c of the pack.
  All of these values are exact in `Fx`.
- **R8.24 Valid placement.** The pack's box is the rectangle centred on `centre` with the width and height of section 12.2 (swapped when rotated).
  It must lie wholly inside the owner's deploy zone (touching the edge is allowed); it must not overlap the box of any other pack of the same owner; and it must not overlap any wall's blocked rectangle (R8.2), so that no unit starts on a wall or in the blocked cells around it.
  Two rectangles overlap when their interiors intersect; touching edges do not overlap.
- **R8.25 Editing a plan (the build screen's rules).** The draft plan must be valid after every edit; an edit that would make it invalid is not applied.
  In play only these edits can fail: a buy without the gold, after the player's packs per round (R20.20) or without room in the deploy zone, and a tech purchase without the gold, which the Build screen shows faded and explains when the player tries them; and a move or rotation onto a spot that is not valid, shown by the warning colour and a cross (section 10.5; Q126).
  So can a sale with no sell left (R20.24), a move with too few moves left (R20.23), a beacon that is not allowed (R20.25), and taking or dropping a card when the draft would then not be valid (R20.8), and a refund, a sale or a change of card that leaves no room for a drop (R20.14, R20.17).
  Buying appends a pack, takes the next free counter value as its ID, and drops the pack into the deploy zone, turned as section 10.5 says (A90), at the free spot nearest the zone's centre: of all centres in whole world units at which its box is validly placed (R8.24), the one at the smallest straight-line distance from the centre of the deploy zone; on a tie, the one with the smaller y, then the smaller x (Q147).
  The spot keeps a margin from the player's other packs so that the packs' labels stay apart (Q322): the search first takes only the centres at which the box, grown by 20 world units on every side, overlaps none of the boxes of the player's packs from earlier rounds and of this plan (the zone and the walls are judged as R8.24 says, without the margin); only when there is no such centre does it take the nearest validly placed one as above. A pack the player moves may go nearer than the margin.
  A buy is checked for the pack limit, then a banned kind, then gold, then room: a pack with no such spot cannot be bought; a buy for which the unit counters are used up is refused as the pack limit is.
  Refunding removes a pack bought this round and returns what the plan paid for it (R20.9), its full cost until a card changes a price (R20.16); the counter values it used are not given out again; the player keeps every tech they own, those bought this round included, also when the pack refunded was their last of its kind (Q151).
  Refunding a tech for a kind removes the last entry of the draft plan's `techs` that names that kind and that tech, so for a tech with levels the highest level bought this build phase; a level owned from an earlier round is never refunded (A195).
  The costs of the plan's remaining entries are worked out again as R8.22 step 4 does, each purchase for a kind costing 200 + 200 x (those before it) or what R20.16 makes of it, so the player's gold rises by the cost of the plan before the refund less its cost after it.
  Example: a player with no techs for Strikers buys High-Caliber (200) and then Range (400); refunding High-Caliber leaves Range as the first purchase at 200, and 400 gold comes back.
  Taking back a pack's level removes the last entry of the draft plan's `levels` that names that pack and gives back what it cost (Q428, R20.16).
  Neither can fail while the plan holds such an entry, and the plan it leaves is valid: a tech's later level is always removed before an earlier one.
  With no such entry there is nothing to refund, and the plan is unchanged.
  Undo reverts the most recent edit of this build phase that has not been undone, whatever it was: a buy, a move (of one pack or of a group moved together), a rotation, a refund or a sale of a pack, a tech purchase, a level, the refund of a tech, a level taken back, a card, a beacon drawn or removed.
  It retraces the player's own edits backwards, so each step returns the plan to a state it was in and an Undo is never refused; it reaches back to the first edit of the build phase and never into an earlier one (Q143).
  An undone refund or sale puts the pack back where it stood, with its ID and its place in the purchase order, takes its gold again, and gives the sell back.
  An undone refund of a tech, or an undone taking back of a level, puts the entry back at its place in the order, with the costs as they were.
  Moving and rotating act on the drops of this round (R20.14) as on the packs bought in it.
  Rotating one pack keeps the centre, moved the least distance needed to keep the box inside the deploy zone, and is not applied if the result would overlap.
  Rotating several packs together turns them as one block (treemom: "turn the group as a block"; brief B0.23, A230): with (ox, oy) the centre of the box around all their boxes, a pack at (ox + dx, oy + dy) goes to (ox - dy, oy + dx), a quarter turn clockwise on the screen, and its own `rotated` is reversed; then all of them move by one offset, the least that keeps every box inside the deploy zone.
  The rotation is not applied to any of them if the block does not fit in the zone or one of its boxes would overlap a pack outside the block or a wall.
  Four turns bring a block back to where it stood, unless the zone's edge moved it.
  Example: three rotated packs of Chaff (35 x 72.5) with centres (305, 1,260), (360, 1,260) and (415, 1,260) turn about (360, 1,260) into packs not rotated at (360, 1,205), (360, 1,260) and (360, 1,315).
  Moving and rotating also act on packs of earlier rounds while the player has moves (R20.23): the first move or rotation of such a pack adds its entry to `moves`, later ones change that entry, and a pack brought back to where it stood when the build phase began, turned as it was then, leaves `moves` and gives its move back.
  An edit that names more packs of earlier rounds not yet moved than the player has moves left changes nothing and is refused; with no move left, those packs are left alone and the edit acts on the others it names (our reading, P69.2).
  Packs of this round and of earlier ones that are rotated together turn as one block; a pack left alone is no part of it.
  Selling (R20.24) names one pack, and that pack is sold: one of an earlier round becomes an entry of `sells`, and its entry in `moves` and its levels bought this build phase leave the plan with it, so the gold returned is its `paid` and what those levels cost; one bought this round leaves `packs` as by a refund, and the draft remembers that a sell was spent on it; a drop of this round leaves `drops`, which tells of the sale by itself (R8.22), so with another card in place of the one that gave it the sell is free again.
  Drawing a beacon puts it in `beacon`, in place of the one there; removing it empties the list.
  An edit after which the player would have made more sells than they may, such as dropping Recycler after three sells, is refused like one that makes the plan invalid.
- **R8.26 Army value.** A player's army value is the summed cost of all their placed packs, this round's packs in the draft plan included (Q140).
  It is shown, not used by any rule.
- **R8.27 Armies persist.** Every pack a player has placed takes part in every later battle: at the start of each battle all its units are created again at full strength, with the player's current techs.
  Once a round's battle has started, that round's packs are locked: for the rest of the match they can be moved and rotated only with a card (R20.23) and sold only with a sell (R20.24).
  Locking concerns only where a pack stands and that it stays in the army: a locked pack can still be selected and inspected, and techs for its kind can be bought from its panel (Q130, Q150).
- **R20.23 Moving packs of earlier rounds.** With Redeploy taken this round a plan's `moves` may hold up to 2 entries, and with Mobile Command held 1 more.
  Each names a pack the player placed in an earlier round, no pack twice, and gives it a new centre and rotation; the moves are applied before the round's packs are checked, and the board after them must be valid (R8.24).
  The pack stands there from then on.
  R8.27's lock otherwise holds.
- **R20.24 Refunding and selling (A211).** treemom: "I wanted to rethink how sell worked, such that it was not just a mis-named targetted 'undo this specific action this turn' button"; "making the 'sell' a battlefield power that could be used 1-2 times per turn".
  What R8.25 and section 18 call selling, for a pack, a tech or a level bought in this build phase, is named a **refund**: it undoes that one purchase, returns what was paid, has no limit and leaves no trace in the plan.
  Refunding a card takes back what it gave, its drops with it.
  **Selling** is a power: a player may sell 1 pack a round (Q452), and 2 more with Recycler held.
  A sell removes a pack of the player's, placed in an earlier round (an entry of `sells`) or in this one, and returns its `paid` (R20.9).
  A pack bought this round can be sold, which spends a sell where a refund would not; a drop of this round can only be sold.
  The sells of a round are the entries of `sells` plus the drops sold (R20.10), and are not more than the player may make.
  A pack sold leaves the army with its level and experience, and its statistics stay in the match's totals; the player keeps the techs of its kind (R8.25).
  R8.27's lock holds for everything else.
  The number of sells is data (section 12.4), and it holds with the setting off and in every round (P69.1).
  A pack sold and a pack refunded look the same in the plan, so only the player's own client counts a sell spent on a pack bought this round: no other client can tell, and nothing in the match depends on it.
- **R20.25 Beacons (A209).** treemom: "draw a line with one angle allowed that governs the movement path of units contained within some area, either as a single-use card or a reusable power each round".
  With Mobile Beacon taken this round, or Command Beacon held, a plan may hold one beacon: a circle of radius 80 whose centre lies in the player's deploy zone, and a path of two straight legs, from the centre to the bend and from the bend to the end, both points inside the arena; the edges of the zone and of the arena count as inside.
  Neither leg may touch a wall's blocked rectangle (R8.2), by the segment test of section 8.3, with xr and yb each raw 1 larger here, so that a path that is allowed is also clear once a round robin has turned it (R16.6).
  The match state keeps the beacon for the battle of its round, and the next build phase starts without one.
  What the units inside the circle then do is in section 8.4 (R20.25, "In battle").
  A beacon is shown to every player from the reveal on, in its owner's colour.
- **R8.28 Lock-in.** A player ends their build phase by locking in; when the build timer ends, or the last player timer for the last player (R4.2), the draft plan as it stands is locked in automatically.
  With the build timer at No limit, which is where it starts against the AI (section 4.3), only locking in or the last player timer ends it.
  What happens next is section 7.4.

### 8.10 Draft and ban

- **R8.29** When the host turned draft/ban on, there is one ban phase before round 1.
  Each player picks up to the match's bans per player (section 4.4), 2 to start, different unit kinds.
  Picks are exchanged like plans (commit, then reveal).
  The banned set of the match is the union of all players' picks; a banned kind cannot be bought by anyone for the whole match (domain rule 16), and is absent from every shop.
  A pick list with more entries than the bans per player, a repeated kind or an unknown kind is an invalid plan (R7.11); the kinds a list can name are the 16 that can be bought, so the Thrall's number is an unknown kind.
  The length is checked first, with no index, then the entries in order.
  The AI's pick list is always empty.

### 8.11 Winning the match

- **R8.30** After each round that counts (R7.12), a player whose LP is 0 or less is out (domain rule 13).
  - If exactly one team still has a player who is not out, that team wins the match.
  - If no team has one (only possible after a round that timed out), the match is a draw with no winner.
  - Otherwise the next round begins.
  - A player who surrenders or forfeits (sections 4 and 7) is out at once, whatever their LP, and the two tests above are made at once; in a duel the other player wins.
  - Once a match is decided it stays decided: nothing that happens afterwards (a surrender, a closed connection) changes the winner.
    `session` keeps the first decision: the match state has no field for it, and putting a player out still works after a decision (R7.11 puts out both players of a duel for a draw).

### 8.12 The AI opponent

The AI is a player whose plans are produced by code instead of a person (UN12).
It follows every rule a player follows: its plan goes through R8.22 like any other, it may buy at most its packs per round (R20.20), and its unspent gold carries over.
Each AI seat plays at a level of its own: **Easy**, **Medium** or **Hard** (R19.1, R19.2).
It never bans a kind, never chats, never sells a pack (R20.24), locks in as soon as every human player has locked in, continues at once on the Result screen, and always agrees to a rematch.

The rules numbered R19 were written in section 19 and moved here by package 62 under their own numbers; where section 19 and this section differ, this section holds.
Every number of R19.7 to R19.21 (depths, gaps, steps, scores, shares, chances) is a first number from reasoning, not a measurement (section 19); the worths of section 12.19 and the counter table of section 12.16 are measured.

- **R19.1 The levels (Q413, Q415).** An AI seat plays at one of three levels, Easy, Medium or Hard.
  A fourth level above Hard is kept for a builder that fights its candidate boards: its number is reserved, it has no name yet and no lobby offers it.
  The **random builder** stays, for tests and the harness only: no lobby offers it.
  Numbers, wherever a level is stored: 0 the random builder, 1 Easy, 2 Medium, 3 Hard, 4 reserved.
  The counter-picking builder that the first milestone had is removed.
- **R19.4 What holds at every level (Q418).** The generator is R8.31's, and every random choice below is "pick one of n at random" of R8.31, drawn in the order the rules are written and only when a rule says so, so every client and every replay makes the same plans.
- **In order.** Before anything else of a round with an offer, the AI chooses its card and places what the card drops (R20.31 to R20.33).
  The random builder and Easy buy before the packs: levels (the next bullet but one), then techs (R8.32); then packs (R8.33 for the random builder, R19.18 and R19.19 for Easy), each placed as it is bought (R8.34, R19.12).
  Medium and Hard work out the anchor (R19.13; it draws nothing, so a drop is placed by it too), Hard then decides whether it saves (R19.19); then they buy packs (R19.18), each placed as it is bought (R19.15, R19.14); then levels and techs with the gold left (R19.21).
- **R8.31 Its own generator.** For each round the AI uses a separate xoshiro256++ generator (R6.23, R6.24) seeded with the first 8 bytes, read as a little-endian `u64`, of BLAKE3(`mgd/ai/1`, the 16-byte match ID, the round as `u32` little-endian, the AI's slot as one byte).
  "Pick one of n at random" means index `next value % n` into the list in the stated order; a value is drawn also when n is 1.
  Its plans are therefore the same on every replay of the match file.
- **Levels before techs (R17.10; R19.20, Q423), the random builder and Easy.** Before R8.32, for each of its placed packs in purchase order that can level and whose cost is not more than the gold it has left: it picks one of two at random (R8.31), and on the first it buys the level.
  The gold left is the G of R8.32.
- **R8.32 Techs first, the random builder and Easy (R19.20).** Let G be the AI's gold.
  Budget = G / 3 (whole-number division); spent = 0.
  Five times: if the AI has no placed pack, stop.
  Pick at random one of the kinds it has a placed pack of (listed in the order of section 12.1).
  List the techs for that kind it can still buy a level of (in the order of section 12.3; R8.22 step 4, counting the techs bought so far this round); if the list is empty, continue.
  Let the cost be that of R8.22 step 4; if the cost is more than its remaining gold (G less the techs bought so far this round), or spent + cost is more than the budget, continue.
  Otherwise pick one tech from the list at random and buy it.
- **R8.33 Packs of the random builder, and the categories.** While the random builder has bought fewer than its packs per round (R20.20): it lists the kinds that are not banned and cost no more than its remaining gold, in the order of section 12.1; if there is none, it stops; it picks one of them at random and places it (R8.34); if no position is found, it stops (techs already bought stay in the plan).
  No level checks the unit-counter limit of R8.22 step 2, which no match reaches.
  The kinds belong to four **categories** (a data table in `sim`, which the interface also reads): frontline (Sentinel, Bruiser, Dragoon), ranged (Striker, Ranger, Artillery, Sniper, Echo), support (Shield, Interceptor, Seeder, Summoner), swarm (Chaff, Skirmisher, Scout, Berserker).
  Their **shares** are frontline 35, ranged 35, support 15, swarm 15; Easy's choice (R19.18) and the need of a kind's score (R19.17) read them.
- **R8.34 Placement of the random builder, and of Easy (R19.12).** The random builder's pack is not rotated; Easy's is wide (R19.7).
  Let hw and hh be half the pack's width and half its height as it is turned, each rounded up to a whole number, and let the zone run from x0 to x1 and from y0 to y1, its edges rounded down to whole numbers.
  Up to 20 times, drawing x before y: x = (x0 + x1) / 2 (whole-number division) + (`next value % 101`) - 50, and y = y0 + hh + `next value % (y1 - y0 - 2 x hh + 1)`; the first position that is valid (R8.24) is used.
  If the zone is shorter along y than the pack (y1 - y0 - 2 x hh + 1 is 0 or less), no random tries are drawn.
  If none is valid, scan y from y0 + hh to y1 - hh in steps of 10, and for each y scan x from x0 + hw to x1 - hw in steps of 10, both ends included, and use the first valid position.
  If there is none, the pack is not bought.
  All of these positions are whole numbers.
  In a zone that is longer along x, "x" is read as the coordinate along the shorter side and "y" as the one along the longer side (section 16.2).

**What a level reads.**

- **R19.5 The opponent it is about to fight (Q417).** treemom: "it should match what the human would see, so the last round board of the upcoming opponent".
  In a duel the opponent is the other player.
  In a round robin it is the player this round's pairs give the AI (R16.4); an unpaired AI reads the player whose army it will fight a copy of (R16.5; treemom's answer of 2026-12-25).
  In a free-for-all it is every other player who is not out, for the kinds they field and for their positions (A250).
  treemom: "the ai should see the ffa board as it is, just like any player would".
  Until A250 it read the positions of the facing seat alone (section 16.1).
  In `test-8` it is every other player who is not out for the kinds, and nobody for positions (P62.9).
  What is read is the opponent's board as it stood in the last battle: every pack they placed in an earlier round, with its kind, centre, rotation and level, and the techs they own.
  Their plan for the round being built is never read, as a person never sees it.
  In round 1, and against an opponent with no pack, there is nothing to read.
- **R19.6 What each level reads (Q416).** Easy reads nothing of its opponent, and neither does the random builder.
  Medium reads the kinds and the positions.
  Hard reads those and the pack levels and the techs.

**The field as the AI measures it.**

- **R19.7 Across and depth.** In the AI's deploy zone, **across** is the coordinate along the zone's longer side, from a0 to a1, and **depth** is the distance from the zone's **front edge**, the end of its shorter side that is nearer the arena's centre.
  A zone as long one way as the other counts as longer along y.
  A pack is **wide** when the longer side of its box lies across, and **deep** when it lies along the depth; `rotated` is set to whichever gives that in the seat's zone, and a pack whose box is square is not rotated.
  ha and hd are half of the pack's box across and along the depth, as it is turned, each rounded up to a whole number.
  All positions the AI chooses are whole numbers, and a position is that of the pack's centre.
- **R19.8 Where an opponent's pack stands across.** For a duel and for a free-for-all, it is the coordinate of the pack's centre along the AI zone's longer side: the pack as it stands in the arena, seen from the AI's zone.
  In a free-for-all a neighbour's pack therefore stands past one end of the AI's zone, as that neighbour's zone does (section 16.1; A250).
  For a round robin it is 3,500 less that coordinate, because one of the two fights turned a half turn (R16.6).
  A coordinate that is not a whole number is rounded down first (P62.2).
  A pack's **lane** is the coordinate of its centre along the longer side of its owner's own zone, rounded down the same way; in a duel, in a round robin and for the facing seat of a free-for-all, two packs of one player are as far apart by their lanes as across.
- **R19.9 Mass.** The mass of a set of packs is the sum of (across x cost) over the packs divided by the sum of their costs, in whole-number division.
- **R19.10 Roles.** A data table in `sim`, beside the categories: each kind's role and each role's row depth, and the fast kinds, in section 12.15.
  A kind's **row depth** is its role's when the kind is melee.
  A kind that is not melee (its projectile in section 12.1 is not "none") has the row depth 110 + (r - 100) x 5/4, rounded down, whatever its role: it stands behind the Front row by its range past 100 and a quarter more, which leaves more room between the layers (A215, A226).
  The Summoner, whose "projectile" is its summoning, is not melee and stands by its range of 200 like any other (P79.1).
  There r is the **range the AI reads** for the kind: the range the kind has for the AI with the levels of Range it owns (R8.1) and the cards it holds (R20.34); where the kind can buy Range (section 12.3) and the AI owns no level of it, the first level is counted as if owned, so the kind already stands where it will after the AI buys its first level (R19.21; A226).
  It was the range of section 12.1 plus 10 from A215 until A226.
  A kind is **long-range** when its range of section 12.1 is 250 or more; this reads the row of section 12.1 alone, not a Range tech the opponent owns.
  The 5/4 and the 250 are readings (Q455, Q472).
- **R19.11 Clear.** A position is clear when it is valid (R8.24) and the pack's box, grown by 10 on every side, overlaps no box of the AI's other packs, placed or bought earlier this round.

**Placement.**

- **R19.12 Easy (Q419, Q420).** R8.34 as written, with the pack wide instead of not rotated.
- **R19.13 The anchor, Medium and Hard.** Worked out once per round, before any pack is bought.
  Let the target be the mass of the opponent's packs whose positions are read (R19.5), or the middle of the zone, (a0 + a1) / 2, when there are none; it is kept between a0 + 300 and a1 - 300.
  In a zone shorter than 600 across the target is the middle of the zone (P62.3).
  If the AI has packs from earlier rounds, the anchor is their mass moved towards the target by at most 150; otherwise it is the target.
  So the army starts opposite the opponent's mass, stays together, and drifts towards it over the rounds.
- **R19.14 A pack's place in its row (Q419, Q420).** The pack is wide.
  Its depth is drawn: it picks one of the 31 whole depths from its kind's row depth (R19.10) to 30 more at random (R8.31), so the packs of a layer stand in a band 30 deep and not on a line (A226).
  A drawn depth at which the box would leave the zone is replaced by the deepest at which it stays inside, when the box stays inside at the row depth itself.
  Its across positions are tried in the order anchor, anchor + 20, anchor - 20, anchor + 40, anchor - 40 and so on, leaving out those where the box would leave the zone, until both sides are used up; the first clear position is used.
  If the row has none, the same is tried 70 deeper than that depth, and again, while the box stays inside the zone.
  The value is drawn once for each pack this rule is to place, also when the box stays inside at no depth, and not again for a deeper try; a pack R19.15 has placed on a flank draws none.
  If that finds none, R19.12 places it; if that finds none either, the pack is not bought and no more packs are bought this round.
- **R19.15 Flanks (Q421).** Before R19.14, for a pack of a fast kind, when no pack was sent to a flank earlier this round.
  An opponent's pack is **exposed** when its kind is long-range and no pack of its owner with the role Screen or Front stands within 250 of it by their lanes (R19.8); only packs whose positions are read count (R19.5).
  The lanes make it a matter of that player's own formation, whichever side the AI sees it from (A250); until A250 it was measured across.
  If the opponent has an exposed pack: Hard flanks; Medium picks one of three at random and flanks on the first.
  The flank side is the half of the zone, split at its middle, opposite which the opponent's packs cost less, the lower half on a tie; the lower half holds the packs whose place across is less than (a0 + a1) / 2 (P62.4).
  In a free-for-all the packs of the neighbour past an end of the zone count for that end's half.
  The pack is deep, at depth hd + 20, and its across positions are tried from 60 + ha inside that end of the zone, moving 20 towards the middle each time, eleven positions in all; the first clear one is used.
  If none is clear, R19.14 places it, and the pack was not sent to a flank: a later fast pack of the round tries again, Medium drawing again (P62.8).
  Easy never flanks.

**Buying packs.**

- **R19.16 The counter table (Q422).** A data table in `sim` and in section 12.16: for each kind against each kind, a whole number from -2 to +2, and 0 against itself.
- **R19.17 A kind's score, Medium and Hard.**
  1. **Counter.** If there are opponent packs to read: the sum over them of (the table's number for this kind against the pack's kind x the pack's weight x 10), divided by the sum of the weights, truncated towards zero; otherwise 0.
     For Medium a pack's weight is its cost.
     For Hard it is cost x level x (2 + the tech levels the opponent owns for its kind) / 2.
  2. **Need.** Plus 6 if the kind's category (R8.33) is below its share: 100 x the cost of the AI's packs of that category is less than the share x (the cost of all the AI's packs + this kind's cost), counting packs placed and bought this round.
  3. **Repeat.** Less 4 for each pack of this kind bought earlier this round.
  4. **Cards.** Plus 4 for each card the AI holds that strengthens this kind (A247): a kind upgrade (section 12.17) it holds with this kind, and this kind's variant.
     The card taken this round counts when packs are bought (R20.34), and one from an earlier round also when a card asks for a kind (R20.32).
- **R19.18 Choosing (Q422).** While the AI has bought fewer than its packs per round (R20.20): list the kinds that are not banned and cost no more than its remaining gold, in the order of section 12.1; if there is none, stop.
  - **Easy:** the category with the largest value of (share x B - 100 x gold spent on packs of that category this round; techs do not count), B being its gold when the pack buying starts, preferring frontline, ranged, support, swarm in that order on a tie; then one of the affordable kinds of that category at random, or of all affordable kinds if it has none.
  - **Medium:** order the list by score, highest first, the dearer kind first on a tie and then the order of section 12.1; pick one of the first three at random (of all, if fewer).
  - **Hard:** the first of that order.
  Then place the pack (R19.12 for Easy; R19.15 and R19.14 for Medium and Hard); if no position is found, stop.
- **R19.19 Gold left unspent (Q424).** Easy buys packs while R19.18 lets it (A251; treemom: "easy should still spend its deploys").
  Until A251, before each pack after the round's first, it picked one of four at random, and on the first it bought no more packs that round.
  Medium buys every pack it can; what is left goes to levels and techs that are worth their price (R19.21).
  Hard may save: before buying, it scores every kind that is not banned and costs no more than its gold plus the next round's grant; if the best of them, by the order of R19.18, costs more than its gold, scores at least 8 above the best kind it can afford, the AI has a pack from an earlier round, and it bought a pack in the round before, it buys nothing this round.
  When it can afford no kind, it does not save (P62.6).
  At the settings a lobby starts at, every pack is affordable from round 1, so Hard saves only in matches with less gold.

**Levels and techs.**

- **R19.20 Easy (Q423).** Before the packs: the coin flip per pack (the bullet "Levels before techs" above), then R8.32.
- **R19.21 Medium and Hard (Q423, A252).** After the packs, with the gold left, they buy levels and techs one at a time, each the choice among what is worth most for its price.
  treemom: "medium could evaluate the top 5ev techs and purchase one randomly, while hard evaluates the top 3ev techs and purchases one randomly. then repeat for any tech purchase", and "techs dont need to infinitely repeat, the ai should still be making decisions about how to split its money between packs, levels, and techs".
  The packs come first because the packs per round (R20.20) are what a round cannot buy back; what a level or a tech is worth is our measure, hers to change.
  - **The options.** A **level** for each pack of the AI from an earlier round that can level and has not been given one this round: it is worth the pack's cost (section 12.2) and costs the level's price.
    A **tech** for each kind the AI has a pack of, placed or bought this round, and each tech of that kind it can still buy a level of (R8.22 step 4, counting those bought this round), while it has bought fewer than two techs this round: it costs the kind's next tech price and is worth W x G / 75 gold, rounded down.
    There W is the tech's worth for the kind in section 12.19, halved and rounded down for a second or third level of the tech, and G is the **kind's gold**: the sum over the AI's packs of the kind, placed and bought this round, of the pack's cost x its level, a level bought this round counted; a pack bought this round has the level it is placed at (R20.18).
  - **The rate** of an option is 100 x its worth / its price, rounded down; an option with a price of 0 has the rate 100 x its worth.
    An option that costs more than the gold left, or whose rate is below 50, is left out: the gold is worth more as next round's packs.
  - **The choice.** The options are ordered by rate, highest first; among equals the levels come first, in purchase order, then the techs in the order of their kinds in section 12.1 and then that of section 12.3.
    Medium picks one of the first five at random (of all, if fewer), Hard one of the first three (R8.31); a value is drawn also when there is one option.
    It buys it, and the options are worked out again, until there is none.
  A round in which Hard saves (R19.19) buys none.
  Until A252 they took the three kinds with the most gold in packs, gave each of their packs a level, and bought each kind's first two techs in the order of section 12.3 (P62.7).

**Reinforcement cards.** Written in section 20.11 and moved here by package 70; the readings it made, for treemom to confirm, are P70.1 to P70.6.

- **R20.31 The AI's card (Q441).** In a round with an offer (R20.2) the AI chooses with the generator of R8.31.
  A card is one it **can take** when the rules let it (R20.3), the card's cost (R20.12) leaves it at least 200 of the gold it has, and the card is not Redeploy, Recycler, Mobile Command, Mobile Beacon or Command Beacon, which it has no use for.
  - **The random builder** skips every offer and draws nothing for it (our reading, P70.1).
  - **Easy** (treemom: "easy should randomly select, with a 30% chance to skip"): it picks one of ten at random and skips on the first three; otherwise it picks one of the cards it can take at random, in the order of the offer; with none it skips.
  - **Medium and Hard** (A247, treemom: "make it smarter at being efficient with cards"; the same for both): of the cards they can take, they leave out a template or a variant for a kind they have placed no pack of, and work out for each of the others its **gain**, its worth in gold by section 12.18 less its cost.
    They take the card with the highest gain, the first in the offer on a tie, if its gain is more than the 50 gold a skip gives; otherwise they skip.
    Until then they took the card with the highest cost, which won 20% of the duels against this rule.

  No level reads the cards an opponent holds.
- **R20.32 What a card asks for.** Only choices the plan's check accepts (R20.14, R20.18) are considered.
  - **A kind.** Easy picks one at random, in the order of section 12.1.
    Medium and Hard take the first in the order of R19.18, by the score of R19.17 with nothing bought yet; Medium does not pick among three here (our reading, P70.2).
    With a card that asks for a tech as well, only kinds with a tech to choose are considered.
  - **A tech.** Every level picks one of those the card accepts for the kind at random, in the order of section 12.3.
  - **A pack.** Easy picks one at random, in purchase order; Medium and Hard take the one whose kind costs the most, as a level is worth the pack's cost, then the one with the highest level, then the first in purchase order (A247).
- **R20.33 Drops and free copies.** A drop (R20.14) is placed straight after the card is chosen, and a free copy of Bulk Order (R20.17) straight after the pack that brings it, each as the level places a bought pack: R19.12 for Easy; R19.15 and R19.14 for Medium and Hard, a drop sent to a flank being the round's one pack there.
  When a drop finds no place the card is not taken, and the AI skips; it tries no other card (our reading, P70.3).
  When a free copy finds none, the pack that brings it is not bought, and no more packs are bought this round.
  The values drawn for either stay drawn.
  Every drop stays in the plan, because one left out would count as sold.
- **R20.34 What the rules above read with cards.**
  - **The player.** They read the player as the card leaves them (step 0 of R8.22): with the card held, the levels, experience and techs it gives, and as gold what is left once its cost is paid or the skip's 50 is added.
  - **What it pays.** Where a rule of this section asks what a pack, a tech or a level costs the AI (what it can afford, the gold left, the budget of R8.32, the gold spent per category of R19.18, what Hard saves for), it reads the prices of R20.16.
    Where a cost stands for what a pack is worth (the mass of R19.9, the weights and the need of R19.17, "the dearer kind first", what a level is worth and the kind's gold of R19.21), it stays the cost of section 12.2 (our reading, P70.4).
  - **Drops among the packs.** A drop or a free copy of this round counts wherever these rules count the AI's packs placed or bought this round (R19.11, R19.17 step 2, R19.21).
    It is no purchase: it does not count towards the packs per round, the repeat of R19.17 or Easy's spending (our reading, P70.5).
    From the next round on nothing tells it from a bought pack, so for R19.19 a drop of the round before counts as a pack bought in it.
  - **Techs and range.** The techs for a kind are those that apply to it for the AI: one that Cross-Training opened stands in its place in the order of section 12.3.
    To Medium and Hard such a tech is worth 0, as it has no number in section 12.19, so they do not buy it (R19.21); Easy and the random builder may (R8.32).
    The range the AI reads for a kind (R19.10) includes what its cards add, which is Extended's 60 (our reading, P70.6).
  - **Hard saving (R19.19).** A round in which Hard saves keeps its card and its drops; it buys no pack, level or tech.

### 8.13 Worked examples

Each of these was computed by hand from the rules above and the tables in section 12.
Tests are written from them (CQ3).

1. **Armour.** A Striker (damage 210) hits a Sentinel (armour 60): 150 HP removed.
   A Chaff (45) hits the same Sentinel: 1, the least a hit removes after armour.
   A Sniper with Armour Pierce hits it: 800.
2. **Attack interval carries its remainder.** A Sentinel attacks 0.4 times per second: raw rate 26,214, interval = (30 << 32) / 26,214 = 4,915,275 raw ticks (just over 75).
   With a target in range from tick 0 it attacks on ticks 0, 76, 151, 226, 301 and 376.
   A Dragoon (0.275 per second, interval 7,149,540 raw) attacks on ticks 0, 110, 219, 328, 437 and 546.
3. **Berserker rage.** A Berserker at 500 of 1,000 HP: rate = 49,152 x (2,000 + 1,500) / 2,000 = 86,016 raw (1.3125 per second); interval = 1,497,965 raw ticks (about 22.86).
4. **Entrench.** A Ranger that has stayed within 10 of its anchor for 95 ticks has 3 stacks: rate = 24,576 x 34 / 25 = 33,423 raw; interval = 3,855,100 raw ticks (about 58.82, against 80 with no stacks).
   A Skirmisher with 4 stacks: rate 65,536 x 37 / 25 = 96,993 raw; interval 1,328,436 raw ticks (about 20.27, against 30).
5. **Expendable.** A Chaff with 3 stacks: rate = 49,152 x 29 / 20 = 71,270 raw; interval = 1,807,899 raw ticks (about 27.59, against 40).
6. **Stat techs.** A Striker with Hardened Frame has 720 HP; with Rapid Fire its rate is 40,960 + 13,107 = 54,067 raw and its interval 2,383,136 raw ticks (about 36.36).
   With High-Caliber a Striker deals 241.5 (raw 15,826,944) and a Ranger 212.75 (raw 13,942,784).
   A Sentinel with Overdrive moves 39 per second: 85,196 raw per tick (70,997 without).
   Levels: a Striker with Hardened Frame bought three times has 720, then 792, then raw 57,094,963 HP (about 871.2); with High-Caliber three times it deals 241.5, then raw 17,013,964 (about 259.61), then raw 18,290,011 (about 279.08); with Rapid Fire three times its rate is 54,067, then 60,621, then 67,175 raw (each level adds 0.1, raw 6,554).
   An Artillery with Splash three times has a splash radius of 60, 67.5 and 75; a Berserker 12, 17 and 22; a Dragoon with Fortify three times has 1,150, 1,275 and 1,400 HP and armour 50, 57.5 and 65.
7. **Overwhelm.** A Chaff with four other living Chaff of its owner within 50 deals 45 + 12 = 57; with fourteen, 45 + 18 = 63, as only 6 are counted.
8. **Lifesteal.** A Berserker at 400 of 1,000 HP hits another Berserker (armour 15) and removes 135 - 15 = 120 HP: it heals 120 x 3/10 x 600/1,000 = 21.6 (raw 1,415,577).
9. **Projectile.** A Striker fires at a target 150 away.
   The bullet moves 436,906 raw (about 6.67) per tick and may travel 165.
   If it meets nothing it is removed on its 25th tick, after 165.
10. **Shell splash.** An Artillery shell (450, splash 45) hits a Chaff with five other enemy Chaff within 45 of the impact point: all six take 450 and die; a projectile's splash is not cut to 7/10 as a melee blow's is.
    The Chaff that was hit takes 450 once.
    A shell that reaches the end of its flight without hitting a unit bursts there: every enemy within 45 of that point takes 450.
11. **Pass-through.** A Ranger's shot passes through the first enemy unit standing in its path into the second: the first takes 185 and the second 129.5 (raw 8,486,912).
    A third unit behind them is not touched.
    With Pierce it goes on through four: 185, 129.5, then raw 5,940,838 (about 90.65) and raw 4,158,586 (about 63.455), each R6.10 ratio truncated; a fifth is not touched.
    An evading Scout that dodges it in between uses none of the four and leaves the damage as it was.
12. **Evasion.** With round seed 1, the first three shots that would hit an evading Scout: hit, hit, dodged (the rolls of section 6.4).
13. **Pack positions.** A Strikers pack (1 row, 3 columns, spacing 25) with centre (400, 480) and first ID `0x00000001`: units 1, 2, 3 stand at (375, 480), (400, 480), (425, 480).
    Rotated, they stand at (400, 455), (400, 480), (400, 505).
14. **Tech prices.** A player's first tech for Strikers costs 200, the second 400, the third 600; their first tech for Rangers costs 200 whatever they own for Strikers.
    A level counts as a tech: Range bought three times for Strikers costs 200, 400 and 600, and Armour for Strikers after them 800; a fourth Range is refused, and so is a second Armour Pierce.
15. **Round damage.** The round's winner has 2 Strikers and 5 Chaff alive: 2 x 66 + 5 x 5 = 157.
    The loser goes from 3,000 to 2,843 LP.
16. **Time limit.** At tick 5,400 player 0 has 4 living units and player 1 has 7: the round is a draw, player 0 loses 7 LP and player 1 loses 4.
17. **Both players out.** Before a round player 0 has 5 LP and player 1 has 3.
    The round times out with 6 units alive on each side: they end at -1 and -3.
    The match is a draw.
18. **Dual Weapon.** An Interceptor (interval 3,276,766 raw, just under 50 ticks) with cooldown 0 shoots down a rocket in tick T. Without Dual Weapon it does not attack in tick T and next attacks or intercepts in tick T + 50.
    With Dual Weapon and a living target in range it also fires at that target in tick T, and its cooldown is the same as without the tech.
    The same holds in a tick in which its shot at the rocket misses (R8.7).
19. **A match ledger** is in section 12.8.
20. **Instant shot.** A Sniper (800) fires at a Sentinel (armour 60) 300 away: the Sentinel takes 740 in the same tick, and no projectile is created.
    With a Shield (barrier HP 3,500) of the Sentinel's owner standing between them, the barrier absorbs 800 and has 2,700 left; the Sentinel takes nothing.
    With Armour Pierce and no barrier in the way the Sentinel takes 800.
21. **Toxin and Incendiary Rounds.** With round seed 1, the first three hits of a Ranger with Toxin on units that have no Evasion: no stack, no stack, a stack (the rolls of section 6.4: 13,616,592 and 12,534,337 are not below 8,388,608; 1,680,253 is).
    The first three hits of a Skirmisher with Incendiary Rounds with that seed: nothing, nothing, burning (1,680,253 is below 5,033,165).
    With round seed 2, a Ranger with Toxin fires at an evading Scout: the first shot is not dodged (12,838,517) and adds no stack (9,012,094); the second is not dodged (10,926,859) and adds one (4,927,973).
    A shot that passes through two units makes its roll for the first, then for the second.
22. **Poison.** A Sentinel (2,200 HP, armour 60) that gains its third stack in tick T loses 2,200 x 3 / 100 = 66 in step 4 of ticks T + 15, T + 30 and so on to T + 120, eight times, 528 in all, armour ignored; after the eighth its stacks are 0.
    A fourth stack in tick T + 20 starts the time again: 66 in tick T + 15, then 88 in ticks T + 35 to T + 140.
    A sixth stack leaves the stacks at 5 and starts the time again.
    A Chaff (110 HP) with five stacks loses 5.5 (raw 360,448) each time.
    A unit that dies of it is the kill of the Ranger whose shot gave the newest stack, alive or dead.
23. **Burn.** A unit set burning in tick T loses 15 in step 4 of ticks T + 15, T + 30, T + 45, T + 60, T + 75 and T + 90: 90 in all, armour ignored.
    Set burning again in tick T + 40, it loses 15 in ticks T + 15 and T + 30, then in ticks T + 55 to T + 130: a new burn starts the time again and takes nothing more each time.
24. **A kill's experience and a level (A149).** A level 1 pack of Strikers (tier 2, threshold 1,440) with 1,200 `xp` fights a battle in which one Striker lands the kill on a level 2 Sentinel (w = 720 x 2 / 2 = 720) that four units of other packs had damaged: each of the four earns (720 / 2) / 4 = 90 and the Striker 720 - 360 = 360.
    The pack then holds 1,560, can level, and after buying the level for 200 gold holds 120 at level 2; its next threshold is 1,440 x 2 x 2 = 5,760, and each of its Strikers now gives 720 x 2 / 3 = 480.
    A level 2 Sentinel has 4,400 HP, 170 damage and armour 120 before techs, and with Armour 150; a level 3 one 6,600, 255 and 180 (R17.7).
25. **Cards in battle (R20.19, R20.21).** A Striker (210) whose owner holds Munitions and Opening Volley deals 210 x 6/5 = 252, and 378 with its first attack.
    It fires at a Sentinel (2,200 HP, armour 60) whose owner holds Deployment Shields and Last Stand, and whose shield is 2,200 x 3/20 = 330: the first hit is 378 - 60 = 318, all of which the shield takes; the second is 252 - 60 = 192, of which the shield takes its last 12 and its HP 180.
    At 880 HP, 2/5 of its maximum, a hit still takes 192; at 879 it takes 192 x 13/20 = 124.8.
    With Attrition Doctrine too, the Striker's attack in tick 599 is one of 252 and in tick 600 one of 252 x 5/4 = 315; were that its first attack, 378 x 5/4 = 472.5.
    With Adrenaline its rate in tick 149 is 40,960 x 5/4 = 51,200 raw, an interval of 2,516,582 raw (38.4 ticks), and in tick 150 again 3,145,728 (48 ticks).
    With Field Repairs the Sentinel, last damaged in tick T, gains 88 HP in step 4 of ticks T + 60, T + 75 and so on.

## 9. Performance budgets

### 9.1 The reference machine

"Average hardware" (TC7) means: a desktop processor with 4 cores from about 2018, integrated graphics, 8 GB of memory, a 1,920 x 1,080 display, running Windows 10 or a current Linux.
Budgets are judged on such a machine, or on one that is not faster in any respect that matters here (no more cores, no newer processor generation, integrated graphics); a report names the class of machine, never a personal machine (HR5).

### 9.2 Entity counts

- **Design target:** 5,000 living units and their projectiles, across 8 teams, in one battle.
  Every per-tick algorithm is chosen for this size: none grows with the square of the unit count (HR4).
- **First-milestone acceptance:** 2,000 living units in a two-team battle, with headroom.

A real duel reaches a few hundred units; the benchmark scenarios are built directly, not bought.

### 9.3 Budgets

| # | Budget | Limit | Scenario | Measured by | Milestone |
| --- | --- | --- | --- | --- | --- |
| 1 | Simulation tick, average | 8 ms | `duel-2000` | `mech-bench duel-2000` | first |
| 2 | Simulation tick, slowest single tick | 16 ms | `duel-2000` | the same run | first |
| 3 | Simulation tick, average | 20 ms | `ffa-5000` | `mech-bench ffa-5000`; reported in the first milestone, enforced later | reported first, enforced later |
| 4 | State digest | 2 ms | `duel-2000`, at tick 0 | the same run: the median of 100 digests | first |
| 5 | Frame time: the 95th percentile over the run | 16.7 ms at 1,920 x 1,080 | `duel-2000` drawn with the whole arena in view, battle running at 1x | `mech-game --bench-scene duel-2000` | first |
| 6 | Frame time while the camera pans, zooms and rotates continuously | as budget 5 | as budget 5, with scripted camera motion | the same command with `--bench-camera` | first |
| 7 | Memory in use by the game | 500 MB | as budget 5, during the last 10 s of its 60 s | read by hand from the operating system's own tools (the memory column of the task manager on Windows, the resident size on Linux) and recorded in the review | first |
| 8 | Network traffic during a battle, per client, sent | 1 KiB per second at 1x | a two-client match | byte counters in the two-client test | first |
| 9 | Any single message | 64 KiB (R7.2) | all | the decoder's limit; a round plan that buys no pack level is under 700 bytes with the five packs a host can allow and three drops, plus 16 for each further pack, 17 for each further drop and 5 for each level bought (Q371, A173; R20.8): the fields of R20.8 add 7 bytes for the card and its choices, 1 + 3 x 17 for three drops, 1 + 3 x 15 for three moves, 1 + 3 x 4 for three sells and 1 + 30 for a beacon, 149 in all | first |
| 10 | One distance-field rebuild | 3 ms | team 0's field on the tick-0 state of `duel-2000` | `mech-bench field`: the median of 100 rebuilds, the cells worked out each time (A260) | first |

Budget 9's round plan: the largest legal one names 222 tech purchases, every level of every tech of every kind (section 12.3; the Summoner's seventeen among them, three levels each of Armour, Hardened Frame, High-Caliber and Swift Summoning and its five single techs), and with the five packs a host can allow (section 4.4) it is at most 5 x 16 + 222 x 2 + 4 = 528 bytes, the three counts and one more byte for the count of the purchases included, when it buys no pack level.
The fields of R20.8 add at most the 149 bytes of the table's row, which makes it at most 671; a player who holds Cross-Training (R20.18) can name one more tech for one kind, at most three purchases and 6 bytes more, 677.

Scenarios.
They are built directly as battle states by a module of `sim`, so the benchmark, the harness and the game's bench scene all use the same ones.
The state is built exactly as written, without the checks of placement, with one limit: no scenario puts a unit in a blocked cell (R8.2).
A unit that starts closer to a wall than its radius, or outside the bounds of R8.4, is moved by the first tick's movement step like any other.

- **`duel-2000`:** the `duel` layout with wall layout 2.
  Each of the two players has 1,000 units, in this order: 400 Chaff, 150 Skirmisher, 100 Scout, 60 Striker, 60 Ranger, 50 Bruiser, 40 Sentinel, 40 Dragoon, 40 Berserker, 20 Interceptor, 20 Artillery, 10 Shield, 10 Sniper.
  Number a player's units p = 0 to 999 in that order.
  Unit p stands at x = 36 + 24 x (p / 64) (whole-number division) for slot 0 and at x = 1,964 - 24 x (p / 64) for slot 1, the mirror image, and at y = 84 + 24 x (p % 64) for both; that keeps every unit out of the blocked cells of both pillars.
  Unit p of slot s has the ID with slot s and counter p + 1, and is its own pack (`pack_id` = its ID).
  Both players own every tech of every kind, applied in the order of section 12.3, Chaff Bay among them, so each Sentinel that dies there leaves 5 Chaff (R8.10).
  Round seed 1.
  The run is 1,800 ticks, or until the battle ends (A272).
- **`ffa-5000`:** the `test-8` layout without walls.
  Each of the eight players has 625 units, in this order: 254 Chaff, 93 Skirmisher, 62 Scout, 37 Striker, 37 Ranger, 31 Bruiser, 25 Sentinel, 25 Dragoon, 25 Berserker, 12 Interceptor, 12 Artillery, 6 Shield, 6 Sniper.
  Unit p of slot s stands at x = (the zone's lowest x) + 18 + 16 x (p % 25), y = (the zone's lowest y) + 48 + 16 x (p / 25), with IDs as above.
  No techs.
  Round seed 1.
  1,800 ticks, or until the battle ends.

- **`summoners-200`** (section 21.12, AC144): the `duel` layout with wall layout 2.
  Each of the two players has 100 Summoners and nothing else, in the first 100 places of `duel-2000`, with IDs as there, and owns every tech of every kind, the Summoner's among them.
  Round seed 1.
  1,800 ticks, or until the battle ends.
  It is held to the limits of budgets 1, 2 and 4, which hold budget 3's of 20 ms with them; its digest is that of its last state and not of tick 0, as a Summoner battle starts small and its unit list grows (P79.3).

**`mech-bench`** first runs 30 ticks that are not timed and do not count towards the 1,800, then times every tick with the standard library's monotonic clock.
It prints one line per budget (the name, the measured value, the limit, and "ok" or "over") and exits with status 1 if a first-milestone limit, or one of the second-milestone limits of section 16.9, is exceeded (DV3, Q97, Q317).
The runs are 1,800 ticks, 60 seconds of battle (treemom, Q478, A272); they were 900 until version 0.7.0, half of a battle at the pace of A253.
`duel-2000`'s armies first hit in tick 142, its slowest tick is near tick 260, and 40 units still live when its run ends; `summoners-200`'s first hit in tick 400, its unit list grows to 7,361 units, of which at most 2,830 live at once, and its battle ends inside the run, in tick 1,390 (11,208 units, 3,400 and tick 1,811 until A281, whose Summoners there own Swift Summoning at its first level and summon each 270 ticks).
The second half of a run holds fewer units in every scenario but `summoners-200`, so the averages of budgets 1, 3 and 11 read lower than over 900 ticks and are not compared with the older ones; the slowest ticks of budgets 2 and 12 are.
The boards of `rr8-4000` are all over by tick 645, so budget 13 reads as before.
The third milestone leaves the scenarios and the limits of budgets 1 to 4 and 10 as they are: the armies stay the 13 kinds listed, and the budgets are measured on the state with its new fields (section 6.5), the levels, the status counters, the delayed blasts and the grounds.

**`mech-bench steps`** (Q293) reports where a tick's time goes and judges nothing.
For `duel-2000` and then `ffa-5000` it runs the same 30 untimed ticks and then times the scenario's run, reading the clock after each part of the tick through the hook of section 6.6.
For each scenario it prints a heading with the number of ticks timed, one line per part in the tick's order (the part's name, its average time per tick, and its share of the whole tick in percent with one decimal) and a line for the total, the average time of the whole tick: the parts are added up before the average is taken, so the total can differ from the sum of the printed lines in its last digits.
The shares are rounded so that they add up to 100.0.
It exits with status 0 whatever the times are.
`mech-bench` with no argument does not run it, so the ticks of the budgets are timed without the hook's clock reads.

**The bench scene.** `mech-game --bench-scene duel-2000` opens a borderless window on the primary monitor, with vertical sync and the frame-rate cap off whatever the settings say, shows the Battle screen with the whole arena in view, and runs the scenario's first 900 ticks at 1x for 60 s, starting it again whenever they or the battle end, so that the armies are in the fight for most of budgets 5 to 7 (A272).
With `--bench-camera` the camera also moves all the time: the focus circles the arena's centre at a radius of 200 once every 10 s, the rotation turns 36 degrees per second, and the view height swings between the arena fit and half of it every 5 s.
A frame's time is measured from the start of its input step to the end of presenting it.
The first 120 frames are not counted.
At the end it prints the window's size in pixels, the number of frames, the median and the 95th percentile of the frame time and the limit, then exits: status 0 if the 95th percentile is within the limit, 1 if not.
The budget is judged on a 1,920 x 1,080 display.
**The frame's phases (Q293).** The bench scene also times the phases of every counted frame, as the frame of section 5.4 runs them: `input` (step 1), `update` (steps 2 and 3, with the battle ticks), `camera` (step 4), `interface` (laying out the screen), `world` (starting the frame's drawing and drawing the arena), `interface-draw` (turning the interface's shapes into triangles and drawing them), `present`, and `other` (what of the frame's time is in none of these).
`game` reads its clock between its own calls; `session`, `camera`, `ui` and `render` are not timed from inside (R5.3).
Between the limit and the verdict the result has the line `average`, the mean frame time, taken as the phases and `other` added up; one line per phase, `phase NAME`, with its average time per frame and its share of the frame time in percent with one decimal, the shares rounded so that they add up to 100.0; and the line `view-build`, the average time of building the view that is shown, once.
A frame builds that view in several of its phases, so the scene builds it one more time after each frame's time has been taken, and times that.
None of these lines changes the exit status, and outside the bench scene no frame is timed this way.

### 9.4 What the design measurements showed

These are from the design phase's throwaway experiments, on a laptop; they are why the budgets are believed reachable, not acceptance results.
All-pairs separation and targeting cost 45.7 ms per tick at 5,000 units, against 5.0 ms with a uniform grid.
Per-unit path search cost 21.5 ms per tick at 5,000 units, against 0.33 ms for two distance fields (1.65 ms per rebuild).
Fixed-point arithmetic for 5,000 units cost 0.23 ms per tick and gave identical results on Windows and Linux; float sine, cosine, logarithm and power did not.
Drawing 5,000 units and their projectiles took 2.7 ms per frame on integrated graphics at 1,920 x 1,080.
With plans exchanged before the battle, every digest of an 8-player battle arrived within 846 ms under a 300 ms round trip and 2% loss.
A whole simulation tick and the reference machine itself were not measured; budgets 1 to 7 are first checked by the build.

## 10. Screens and interface

Built with egui, themed with the colours of section 12.12.
Every piece of player-facing text comes from the `ui` text table; the quoted texts below are that table's English entries.
The wireframes in `context/design/wireframes/` show the rough layout of each screen; where this section differs from them (the streamlined flow), this section wins.

### 10.1 Flow, and rules that hold on every screen

```
Main menu
  |-- Host match -----------> Lobby --+
  |-- Join match (panel) ---> Lobby --+--> [Ban] --> Build --> Battle --> Result --+
  |-- Play against the AI --> Lobby --+                ^                           |
  |-- Tutorial --> Build 1 of a match against the AI, with the coach (10.17)       |
  |-- Settings                                         +------- next round --------+
  |-- Replays --> Replays (10.16) --> a replay (13.3) --> back to Replays          |
  \-- Quit                                                                         |
                                                       Game over <-- decided ------+
                                                          |-- Rematch --> Lobby
                                                          \-- Main menu
Escape menu: over Ban, Build, Battle and Result (Resume, Settings, Send feedback, Surrender, Leave match).
Settings: from the Main menu, the Lobby, the Escape menu and Game over; Back returns to where it was opened.
Feedback: "Send feedback" on the Main menu, the Escape menu and Game over, and F8 on any screen; Cancel and Done return to where it was opened.
Replays: from the Main menu; a replay started there returns to it, a replay started with --replay to the Main menu.
Units: the Units icon on the Main menu, the Escape menu and the Build top bar; the same icon, or Escape, closes it.
```

Not drawn: a round that was not verified goes from Result back to Battle once (section 4.1); a surrender or a forfeit leads to Game over from any match screen; the wait for the other player's plan between Build and Battle (the Reveal state) keeps the Build screen up, whole, with no edit possible (section 10.5, "Locked in"; Q130, A192); with debug tools on, the main menu also offers the Sandbox (section 13.7).

Square brackets mark a screen that appears only when the host turned it on.
One lobby, one escape menu and one end screen serve every way of playing; a larger match later adds seats to the same screens.

- **Keyboard (W1).** Tab and Shift+Tab move focus from one stop to the next in reading order (left to right, top to bottom).
  A stop is a single control or a group (a list, a row of cards or swatches, the page list of the settings, a slider, the field of the Build screen): inside a group the arrow keys move between its items or change its value, stopping at its first and last items rather than wrapping round (Q110), and Tab leaves it.
  W, A, S and D do the same as Up, Left, Down and Right wherever the arrow keys do this, except in a text field and on the Build, Battle and Result screens, where they pan the camera (section 12.10; Q171).
  While a dialog or a panel that opened over the screen is showing, Tab stays inside it.
  Enter activates.
  Space activates too, except on the Build, Battle and Result screens while no menu or dialog is open over them: there Space activates nothing and its binding fires whatever has focus, so by default it recentres the camera, unless the setting "Arrow keys move packs" is on, when it activates there as everywhere else (section 12.10; Q216).
  Escape goes back, cancels, or opens the escape menu: on a screen the escape menu opens over, an Escape that the screen does not use opens it (Q110).
  Every screen can be used from start to finish without a mouse; on the Build screen the arrow keys move packs once the accessibility setting "Arrow keys move packs" is on (section 12.11; Q148).
- **Focus (W2).** The focused control has a 2-pixel ring in the focus colour, scaled with the interface, while the keyboard is in use (A155).
  The keyboard is in use from a press of Tab or Shift+Tab, or of an arrow key or Enter while a control has focus on a screen other than Build, Battle and Result (or with a menu, dialog or panel open over them), until the next press of a mouse button; with the setting "Arrow keys move packs" on it is always in use.
  Focus moves and keys act as this section says whether or not the ring shows: only the ring, the brighter outline a focused control otherwise shares with a hovered one, and the marks a chart draws on its focused item wait for it.
  A control that loses focus because it was pressed (Apply turns disabled, a line appears above Save match file) does not leave focus on nothing: focus goes to the control named for it (sections 10.8, 10.9 and 10.17; A155).
  When a screen opens, focus is on its first control unless stated; the Build screen opens with focus on the field (section 10.5; Q216).
- **Labels (W7).** Every control has a visible text label, or a tooltip that also appears when the control has keyboard focus.
- **Disabled controls.** A disabled control stays where it is and is drawn whole at 50% opacity, with no colour of its own; the contrast rules of section 11 do not apply to it (Q107).
- **Times.** A time left is shown as minutes and seconds, a part second counting as a whole one, so 42.2 s shows as 0:43 (Q110).
  A timer that ends a phase by itself, the ban timer (section 10.4) and the build timer (section 10.5), warns for its last 15 seconds: from the moment it shows 0:15 until it shows 0:00 it is drawn in the warning colour with the warning sign beside it, the sign being there so the warning does not rest on colour (W4).
  It warned from 0:10 before the fourth milestone (A198).
  Nothing else changes where the timer stands: no sound, no flashing, no words; the words are the timer alert's.
  A phase with no time limit shows no warning (Q300).
- **The timer alert (UI24; Q431, A198).** With the setting "Timer alert" on (Interface, section 12.11; it starts on), the Build screen and the Draft/ban screen also show the alert for those 15 seconds.
  It is the warning sign and the words "Time is running out" at heading size, and under them the time left at 64 points, both in the warning colour on a backing in the panel colour at 85% opacity that reaches 12 points beyond them, a pair the contrast rule of section 11 already covers.
  It is centred across the arena view (on Draft/ban, across the cards), with the top of the sign and the words a quarter of the view's height below the view's top edge.
  That is its place and size for its first 3 seconds, while the timer shows 0:15 to 0:13.
  Then, over half a second, it moves and shrinks to the upper right corner of the same view and stays there until the timer ends: one line, the sign, the words at normal size and after them the time at 28 points, on the same backing, whose top and right edges are 10 points from the view's (P54.3).
  The move is eased, slow at both ends; during it the sign, the words and the time each go from their first place and size to their last, text sizes in whole points (P54.3).
  With reduced motion on it is drawn in the corner at once, from 0:15, without the move.
  Its place goes by the time left alone: in the middle while more than 12 seconds are left, in the corner from 11.5 seconds, so an alert that first shows later, as under a menu that closes or for a timer shorter than 15 seconds, is where the timer puts it and does not start again (P54.4).
  It is drawn over the field and its marks and under every panel, the info box and a shop stat block included, and is cut at the view's edges.
  It takes no pointer and no focus: clicks, drags and the wheel reach what is under it.
  Apart from that one move it does not flash, grow or move; the sign and the words carry the meaning, not the colour.
  It is not shown to a player who has locked in, or has confirmed their bans, and not in a phase without a time limit.
  It runs for whichever timer runs for this player, the last player timer included.
  No sound; sound is Later.
- **Numbers.** Attacks per second is written with at least one decimal and at most three on every screen that shows it, as "1.0", "0.4" and "0.625" (three since A253, whose halved rates need them): the Draft/ban detail line, the Build screen's info box and shop stat block, and the Units guide (Q294).
  DPS is written the same way wherever it stands, as "120.0", "262.5", "131.25" and "69.375" (A258).
  Every other number keeps its form, so a whole number shows no decimals.
- **Not colour alone (W4).** A team is a colour and a pattern swatch plus the player's name.
  States (ready, banned, taken, invalid, not verified) always carry a word, an icon or a mark of their own.
  The tick, the mark of ready, of "yours" and "Copied to clipboard" in the lobby, of an owned tech, of the grid shown and of the chosen battle speed, has one shape on every screen (Q294).
- **Banner.** The top centre of every match screen is reserved for one line of waiting and connection news: "Waiting for the other player", "Waiting for NAME (0:43)" (which replaces the former while a player is late, from 2 s of lateness on, section 12.4), "NAME disconnected", "Connection lost".
  "Waiting for the other player" is the words of a match of two players. With three or more players the line names the people it waits for, the players still in the match whose `Commit`, or once every commitment is in whose `Reveal`, has not arrived, in slot order: "Waiting for Beta", "Waiting for Beta and Delta"; with three or more of them, "Waiting for 3 players" (Q321). Wherever this specification quotes "Waiting for the other player" as the waiting line, these are its words in a larger match.
  The top bar lays out its left group and its right group first and gives the banner the space between them, centred there and cut with an ellipsis where it does not fit, so it never covers the gold, the packs, the army value or the points (Q321). Where the bar is too narrow for all of them, the banner keeps up to 240 points and the screen's own items at the left are cut first.
  One line shows at a time; when several apply, the first of this order wins: "Connection lost", "Waiting for NAME", "NAME disconnected" (the player gone most recently), "Waiting for the other player" (Q179).
  On Draft/ban and Game over, which have no top bar, the line keeps its place at the top centre of the screen (Q194).
- **Bars.** The top bar of a match screen, and its bottom row (the Build toolbar, the Battle status row), are one line high: 40 points.
  The arena view takes everything between them that a docked panel does not (A99).
  Draft/ban and Game over have no top bar, as their mockups draw them (Q194).
- **Verification (Q203).** Whether the clients' results agree is shown on screen only while the debug tools are on (section 13.7): the sync line of the Battle and Result screens (section 7.5), "Checking with the other player..." and the pending marks of the Result screen, the sentences that say two games computed different results or that a player disconnected before confirming, the line about the saved report, and the escape menu's note "The round is being confirmed".
  Without the debug tools a player sees none of these: the Result screen shows the round's numbers as soon as the battle ends, and a round that does not count says so in plain words (section 10.7).
  The status of every round is always written to the log (section 13.2).
  Game over keeps its own wording (section 10.8).
- **Menus block input (W6).** While a menu or dialog is open, no key or click reaches the game or the camera.
  Escape closes it and returns focus to the control that opened it.
- **Dialogs (A179).** Every dialog, whatever its buttons, follows one rule.
  Each time it opens, keyboard focus is on its safe button, the one Escape answers (Cancel, Revert, "Keep editing"), also when the dialog before it went away with no answer, as "Keep these settings?" does when its countdown runs out.
  Its buttons stand on one line and wrap onto the next where the dialog is not wide enough for them.
- **Icon buttons (A181).** An icon button that stays pressed in (Mute while that player is muted, the Units icon while the guide is open) is drawn in the background colour with a full outline in the text colour, so the state does not rest on colour (W4).
- **The first frame (A180).** The theme of section 12.12 and the interface scale of the settings are in force from the first frame the game draws: no frame shows the interface library's own text sizes, spacing or colours, or the interface at another scale.
- **Names.** Another player's display name is shown as received, with control characters removed; it is never longer than 24 characters (R7.3).
  Before a name is known the seat shows "Player" and the slot number plus 1.

### 10.2 Main menu and the Join panel

**Contents.** The title; a message line under it, empty unless the player was just brought back here ("The host closed the lobby.", "Connection lost.", "That match file could not be read."), cleared by the next key press or click, which still does what it would otherwise do (Q118); or, at a start that found the game had not closed cleanly (section 13.1), "The game closed unexpectedly last time." followed by a "Send feedback" button, which stay until the player leaves the main menu (Q230); under those lines, until the tutorial has been finished or the line dismissed, the tutorial offer (below; UI26); the buttons Host match, Join match, Play against the AI, Tutorial, Replays, Settings, Send feedback, Quit, and Sandbox while the debug tools are on (section 13.7; Q116); the game version in a corner, reading "Version N" (Q118); a Display name field; the Units icon in the top right corner (section 10.15; Q232).

**The tutorial offer (UI26; Q438, A201).** While the setting `tutorial_seen` is off (section 12.11), as it is at the first start, the main menu shows, on a line of its own under the message line and the crash line, "New here? The tutorial takes about five minutes." with the buttons "Play the tutorial" and "Not now".
The line is not cleared by a key press or a click, and the message line and the crash line stand above it as before.
"Not now" sets `tutorial_seen` and the line goes; so do finishing the tutorial and leaving it (section 10.17).
The button Tutorial stays on the menu whatever the setting.

**The share prompt (R22.2; A268).** While the settings `share_matches` and `share_asked` are both off (section 12.11), as they are when the game opens for the first time, the main menu opens with a dialog over it that asks whether the player's finished matches may be sent to the game's developers.
Section 22.1 has its words, its two buttons and when it is not shown.

**States.**
- Default: focus on Host match.
- Share prompt showing: the dialog of R22.2 is over the menu, which takes no input, with focus on "No thanks".
  The message line, when one shows under it, is not cleared by the key or the click that answers it.
  Once it is answered, focus is back on the control the menu started it on: "Play the tutorial" while the tutorial is offered, otherwise the menu's first control.
- Tutorial offered: focus starts on "Play the tutorial", also when the crash line's "Send feedback" stands above it (P61.9).
  When "Not now" has removed the line, focus goes to Host match (section 10.1, "Focus").
- First run: the name field holds a generated name, "Player" and four digits, made once at the first start and saved; the game is fully usable without typing a name.
  A player who empties the field is shown to others as "Player" and their seat number (R7.6).
- Join panel open: a panel with the label "Invite code", one text field, Paste, Connect, Cancel and a message line.
  The field has no box: the code is drawn in the monospace font, in the accent colour, at heading size, on an underline in the accent colour, and wraps onto a second line where it does not fit (A99); a code that does not fit on two lines is shown on one line that scrolls sideways (Q117).
  If the clipboard holds a valid invite when the panel opens, the field is already filled, replacing any text it kept, and focus is on Connect; otherwise focus is in the field.
  Returning to the main menu from the lobby closes the panel, and its field keeps its text (Q118).
- Connecting: the panel shows "Connecting..." and Cancel.
- Failed: the panel's message line shows the text from section 7.3 and the field keeps its text.
  After "Could not reach the host" the Connect button reads "Retry" until the field is edited, and focus is on it; after any other failure focus is in the field (Q118).
- Hosting: Host match is disabled while the session starts (Q118).
- Hosting failed: a line under Host match reads "Could not start a session. Check your connection." with Retry.

**Controls.**

| Control | Keys | Leads to |
| --- | --- | --- |
| Host match | Enter | The lobby, as host, with the invite shown (section 7.3) |
| Join match | Enter | The Join panel |
| Connect (also Enter in the field) | Enter | Connecting; then the lobby, or a failure message |
| Paste | Enter | Fills the field from the clipboard, without control characters and cut to 512 characters (Q118) |
| Cancel | Escape | Closes the panel; cancels a connection attempt |
| Retry (under Host match, after hosting failed) | Enter | Tries to host again |
| Play against the AI | Enter | The lobby with the AI in the second seat |
| Tutorial, and "Play the tutorial" on the offer line | Enter | The tutorial: Build 1 of a match against the AI, with no lobby (section 10.17) |
| "Not now" on the offer line | Enter | Removes the offer line and sets `tutorial_seen` (section 12.11) |
| Replays | Enter | The Replays screen (section 10.16); Back returns here |
| Settings | Enter | Settings; Back returns here |
| Send feedback | Enter | The Feedback screen (section 10.14); Cancel or Done returns here |
| Send feedback (after the line "The game closed unexpectedly last time.") | Enter | The same screen, on the form "Report a problem" with About set to "Crash or freeze", and the files of that run offered (Q230) |
| Display name | type; Enter, or moving focus away, saves | Saved in the settings file at once; sent only to the players of a match and, in the copy of a match the player shares themselves, to the game's service (R22.4) |
| "Share matches" and "No thanks" on the share prompt | Enter; Escape answers "No thanks" | Closes the prompt and writes the answer to the settings file (R22.2) |
| Quit | Enter | Closes the game |
| Sandbox (only while the debug tools are on) | Enter | The sandbox (section 13.7; Q116) |
| Units icon | Enter | Opens the Units guide (section 10.15); pressed again, closes it |

The Units icon is the last stop of the Tab order.
Escape does nothing on the main menu when no panel is open.

### 10.3 Lobby

**Contents.** A Leave button; the invite code above its Copy button (host, online only; Q114) and the line "Copied to clipboard" after Copy was pressed, the code drawn as in the Join panel (monospace, accent colour, heading size, on an underline) with the line "Share this code" under it; the seat list: for each seat the team swatch, the name, which in the player's own seat is a text field of up to 24 characters that changes it (A190), "host" on seat 0 in an online lobby (Q115), on an AI seat "AI" and then the seat's level, "Easy", "Medium" or "Hard" (R19.2), and READY or "..."; the match settings of section 4.4 (the host edits them; others see the host's values, disabled), in a list of Mode, Build timer ("30 s", "60 s", "90 s", "2 min", "3 min", "No limit"), Terrain walls (Off, Random, Centre block, Two pillars, Three blocks, Offset pair, Two bars) and Draft/ban (on or off), and under a fold "More settings", closed when the lobby opens, the rest in this order: Last player timer ("Off", "60 s"), Starting life points ("1,500", "3,000", "5,000", "Custom"; with Custom, a number field beside it that takes 1 to 10,000; not in a free-for-all) or Points to win ("2,000", "3,000", "5,000"; free-for-all only), Bans per player (1, 2, 3; shown only with Draft/ban on), Gold per round ("150 x round", "200 x round", "300 x round"), Starting gold ("0", "100", "200"; R17.13), Packs per round (2 to 5), Longest battle ("3 min", "4 min", "6 min"), Reinforcement cards (on or off; R20.1) (A142); the fold's heading lists the settings in it that differ from where an online lobby starts, so a player who does not open it still sees them; the eight team entries of section 12.6 as a row of swatches; Ready; Start match (host only); Settings; in an online lobby, the chat panel, docked at the right beside everything else and always open (section 10.11; Q111).

**States.**
- Opened: focus is on Ready (Q112).
- Ready is always drawn as a button, with or without focus. It toggles: while the player is ready it is drawn selected (filled in the accent colour) and reads "✓ Ready" with the tick of section 10.1, and pressing it again makes the player not ready (Q324).
- Waiting for players: an empty seat reads "Waiting for a player..."; Start is disabled with the reason "Waiting for all seats to be filled".
- Not all ready: Start is disabled with "Waiting for all players to be ready".
- All ready: Start is enabled.
- Against the AI: seat 1 reads the AI's made-up name (section 16.4), "AI" and its level after it, and READY; there is no invite (A136).
  The settings start as section 4.3 says (Q90).
- Own name (A190): the field in the player's own seat holds the seat's name and follows it while the field has no focus.
  Enter, or moving focus away, sends what was typed if it differs from the seat's name: everyone in the lobby sees the new name in the seat list and beside the player's chat lines, the earlier ones included, and the settings file keeps it as the main menu's field would (section 10.2).
  The name is cleaned as section 7.3 says, so an empty field gives "Player" and the seat's number, and the field then shows that.
  Escape in the field puts the seat's name back and sends nothing; that press does not ask to leave the lobby.
  It is there against the AI too, and whether the player is ready or not.
  Against the AI an emptied name stays empty in the seat, as it does when that lobby opens with an empty name, and is shown as "Player" and the seat's number (section 10.1).
- An AI seat's level (R19.2): for whoever owns the lobby, the host or the player against the AI, the level is a value control like a match setting's, named "Level of" and the AI's name; everyone else reads it as text.
  A change is seen by everyone at once and clears no READY, as adding or removing an AI clears none (R16.9; P63.1).
  The control stands after the seat's "AI" and ends before the seat's READY and Remove; where the seat's line has less than 120 points for it, as in a lobby the player hosts online, it stands on a line of its own under the seat's, inside the seat's panel, and is then the seat's last stop in the Tab order (found in the review of 0.7.0, where it lay over READY).
- Entry taken: a swatch another player holds is marked "taken" and cannot be picked; the arrow keys still stop on it (Q115).
- Rematch: reached from Game over with the same seats, entries and settings, each AI seat at the level it had, nobody ready.
- A setting changed: every READY clears.

**Controls.**

| Control | Keys | Leads to |
| --- | --- | --- |
| Leave | Escape, then confirm ("Leave the lobby?", also against the AI; for the host of an online lobby: "Close the lobby? The other player returns to the main menu."; Q115) | The main menu; if the host leaves, the lobby closes for everyone |
| Copy | Enter | Copies the invite to the clipboard; nothing is copied before it is pressed (Q113) |
| Match settings | Tab to each; Left and Right or Space change it (Space opens a list on Mode and Terrain walls, below): Left and Right each flip Draft/ban, Last player timer and Reinforcement cards, and every other setting goes round its values, from the last back to the first (Q115); in the Custom number field, typing and Enter set the value, and a value outside 1 to 10,000 is clamped to it. On Mode and Terrain walls a click on the bar, Enter or Space opens a list of every value under it, the current one marked: Up and Down move in it, Enter, Space or a click chooses, Escape or a click outside closes it; their two arrows and Left and Right still go round the values (A224) | Sent to all players at once |
| An AI seat's level | Tab to each, in seat order, where the seat stands in the seat list; Left and Right or Space or a click go round Easy, Medium, Hard, from Hard back to Easy | Sent to all players at once; no READY clears; the settings file keeps the level as `ai_level` (section 12.11) |
| More settings | Enter or Space | Opens or closes the fold, for this player only |
| Own name | type; Enter, or moving focus away, saves; Escape puts the name back | Changes this player's name, for everyone; saved in the settings file (A190) |
| Team entry | arrow keys, Enter | Changes this player's colour and pattern, for everyone |
| Settings | Enter | Settings; Back returns here. The lobby keeps running underneath |
| Ready | Enter | Toggles ready |
| Start match | Enter | Ban if draft/ban is on, else Build 1 |
| Chat panel (online only) | `chat.open`, or Enter while no control has keyboard focus, puts focus in its field; Tab reaches its list, Mute buttons and field; Escape in the field gives focus back | Section 10.11 (Q111) |

### 10.4 Draft/ban

**Contents.** No match top bar (section 10.1; Q194).
The heading "Choose up to m kinds to ban", m being the bans per player (section 4.4), "Choose 1 kind to ban" when it is 1; the timer, with the warning of section 10.1 for its last 15 seconds (Q300, A198), and over the cards the timer alert of section 10.1 for the same seconds; 16 cards in the order of section 12.2, each with the kind's shape, name (the kind's, as "Bruiser", not the pack's; Q195) and tier; a detail line for the focused card (name, its role, HP, damage, range, attacks per second, written as "1.0 attacks per second" for one attack (section 10.1; Q294), pack size and cost; a kind whose damage is 0, the Seeder and the Summoner, shows a dash there, as "Damage -", as the info box does (section 10.5; A159), and the Summoner, which never attacks, "Summons 4 Thralls every 10 s" where its attacks per second would stand (R21.12), the time being the 300 ticks of section 12.4 in seconds, without a tech; the role is put together from data: the kind's category of R8.33, "Frontline", "Ranged", "Support" or "Swarm", then "melee" or its projectile's name ("instant" for the Sniper, "canister" for the Seeder, "summons" for the Summoner), then "splash" if it has a splash radius, "barrier" if it has one, and "shoots down rockets" for the Interceptor); "Your bans: n / m", m being the bans per player (section 4.4); Confirm bans.

**Layout (A238).** The cards, the detail line and the row under it share one block in the middle of the window, as wide as the nine cards of tier 2 side by side, or as the window has room for.
The cards stand in rows by tier, each tier's name in small muted text above its row; the name and the cards of a row are centred in the block.
Where a tier's cards do not fit side by side, they go on in a line below, centred too.
A card is 128 x 104 points with a shape 36 points high.
The detail line stands in a strip with the panel's background, as wide as the block; under it "Your bans" is at the block's left and Confirm bans at its right.
From the heading to Confirm bans, all of it stands in the middle of the window's height.
What is taller than the window scrolls.

**States.**
- Choosing: a card toggles between normal and banned (a cross and the word BANNED); a third pick is refused with "You can ban 2".
- Confirmed: the cards lock and are drawn as disabled controls (section 10.1), with their crosses; the banner reads "Waiting for the other player"; the timer alert is not shown.
- Timer ended: the current picks are confirmed.
- Revealed: every player's bans are shown on the cards for 2 s, each with the banning player's swatch, then Build 1 opens.
  The cards are still drawn as disabled controls, with the crosses and swatches on them (Q218).

**Controls.** Arrow keys move between cards; Space or Enter toggles a ban; Enter on Confirm bans confirms; Escape opens the escape menu.

### 10.5 Build

**Contents.**
- Top bar: "Round n", the build timer (not with No limit, section 4.4, unless the last player timer runs for this player), with the warning of section 10.1 for its last 15 seconds (Q300, A198), the player's gold, "Packs k / m", m being the packs per round (section 4.4), the army value (this round's packs included, R8.26; Q140), every player's LP with their swatch and name (the local player first), and at its right end the Units icon (section 10.15; Q233), the first stop of the Tab order.
- The shop, at the left: the packs that are not banned, grouped by tier, each with its shape, name, unit count and cost, and a stripe 4 points wide down its left edge in its tier's colour (section 12.12).
  Where the list scrolls it stays where the player left it from round to round, and a new match shows it from its top again, as does the same match started again, which the tutorial's is (section 10.17).
  The tier is named by the group's heading, so the stripe is not its only sign (A99); the heading carries no price, since each item shows its own (Q152).
  An item that cannot be bought is drawn faded, as a disabled control is (section 10.1), and shows no reason until the player tries to buy it (Q129).
- The shop's stat block (Q232).
  While the pointer rests on a shop item, faded or not, a small panel shows beside the pointer, below and to the right of it, moved inside the window where it would not fit; while a shop item has keyboard focus and the pointer is not on an item, it shows beside that item, at its right.
  It holds the kind's shape, the pack's name, its unit count and cost; the kind's one-line summary (section 10.15); and the pack's effective stats with the info box's icons, in its grid of three columns and in its order, DPS and projectile speed included (UI16; A171, A172), counting the local player's techs for that kind, those bought this round included, at level 1, as a pack is bought, with a changed stat's base value beside it in small muted text (Q138, Q139).
  Under the Summoner's stats, after a thin line, it holds the Thrall's shape, the words "Each Thrall" and the Thrall's effective stats in the same grid, with the local player's techs and cards for the Summoner counted (R21.13), at the level a Summoner's pack is bought at.
  The time between two groups of Thralls is in the one-line summary above and is not written a second time (A233).
  It never shows the gains of a level, and its stats show no cards (R18.9): it follows the pointer and takes none.
  It holds no control and takes no click; it goes as soon as the pointer leaves the item or focus leaves the shop.
  It shows after Lock in as it does while planning (A192).
  It serves as the item's tooltip for R11.7.
- The arena: the ground, walls, the centre line and the local player's deploy zone outlined; every player's packs from earlier rounds (other players' packs of this round are not known and not shown); this round's own packs, which the player can still move, each marked by an outline in the success colour around its box and a tint of that colour on the ground inside it (locked packs carry no mark at all, so the mark's presence, not its colour, tells them apart); the selection, as corner brackets around the pack's box, in the focus ring colour (section 12.12; Q212); a range circle around each unit of every selected pack and of the pack under the pointer: a dashed circle about the unit's centre whose radius is its attack range, with the techs the selected-pack panel counts for that pack, in the light marks colour (section 12.12), drawn over the units and following packs while they are dragged; where the circles of one pack overlap, only the parts of each circle outside the others are drawn, so the pack shows one outline; for a kind whose minimum range is above 0, the area within that distance of the pack's units, where they cannot fire, is filled with the minimum range colour at a quarter of full opacity and outlined in that colour by a solid line, again one outline per pack (section 12.12; A128); above each pack's box a label of up to two lines (below; A196): the level line, with the pack's name in small muted text where the name shows, as "Strikers" (A99), and over it the tech line; the label follows the pack while it is dragged (Q135); labels never overlap: they are placed one by one, those of the dragged, the selected and the hovered packs first, then the rest in the order the packs were bought, each just above its box or, where that would cover a label already placed, raised to stand 1 point above the label it covers, at most twice, and a label that still covers one is not drawn (A157; P57.1); the optional grid (lines every 10).
- Focus lines (UI17, A153): for each selected pack, any player's, one line from the centre of its box to the centre of the box of each enemy pack that at least one of its units targets, by the first targets of R17.16.
  A line is dashed, 8 points on and 5 off, in the focus ring colour; its width is 1 point plus 2 points x the share of the pack's units that target that pack; it ends at the edge of the target's box in a filled arrowhead 10 points long and 8 wide.
  Lines are drawn over the units and under the labels, follow packs that are dragged, and show while locked in.
  A target that is a unit of no placed pack does not occur on the Build screen.
  The Battle screen draws no focus lines.
  No health bars are drawn on the Build screen, whatever the Health bars setting, since every planned unit is at full health; they show in battle only (Q209).
- The level line (UI19, UI22; A188, A196), the label's lower line: the pack's name, when it shows (Pack names, below), then the pack's level, then the level-up arrow, for every player's packs.
  The round a pack was bought is not written in the label (A196): a pack of this round is told apart by its outline and tint.
  The line is centred over the box and as high as a line of small text, also where it holds no name; a line with nothing on it is not drawn.
  A pack of level 2 to 5 shows one small filled diamond for each level, in the text colour, as "Chaff" followed by three diamonds at level 3; these repeat the info box's diamonds (A171).
  From level 6 the line reads "Chaff · Lv 6", or "Lv 6" where the name does not show, and carries no diamonds, as the info box draws none; at level 1 it carries nothing.
  An own pack shows the level it has with the levels bought this round, as the info box does (Q139); another player's pack the level it had in the last battle.
  The label of an own pack of an earlier round that can level (R17.10), counting the levels bought this round, ends in the level-up arrow, while the player plans and after Lock in alike (A192).
  The level-up arrow points up and is 9 points wide and 10 high, in the success colour: its head is a triangle over its whole width and its upper half, and its shaft, below, is a third of its width.
  The arrow does not wait for the gold: it says that the experience is there, and Level up in the info box says whether the level can be paid.
  Another player's packs show no arrow.
  A diamond is 6 points wide and high, the diamonds a quarter of a diamond apart; the diamonds and the arrow each stand 4 points after what is before them on the line, and the first thing on a line stands at its start; they count in the label's width, so labels still never overlap (A157).
  The diamonds and the arrow differ by shape and by place, so neither relies on colour.
  The diamonds and the arrow stand once for a pack, in its label, never over each of its units (treemom, A188); in battle a levelled unit shows its level by its outline (section 10.6).
- The tech line (UI22, A196; Q429), the label's upper line: one tile for each tech the pack's owner has for the pack's kind, in the order of section 12.3.
  A tile is 14 points square, with an outline 1 point wide in the control outline colour and, inside it, the icon the tech's tile has in the info box, in the text colour: the stat's icon, 12 points square, or the two letters of a behaviour tech, 7 points high.
  A tech owned at level 2 or 3 shows two or three short bars under its tile, each 3 points wide and 1 high, 1 point apart, in the text colour, centred under the tile and 1 point below it; a tech at level 1, and a tech with one level, shows none.
  The tiles stand 2 points apart, centred over the box, and their lower edge is 3 points above the level line, or above the label's lower edge where no level line is drawn; the bars stand in those 3 points.
  For the local player's packs the line counts the techs and levels bought this build phase, as the info box does (Q139); for another player's packs, those they had in the last battle.
  Techs belong to a kind, so every pack of a kind shows the same line.
  A kind with no tech owned shows no tech line.
  The tiles take no pointer and no focus: a pack's techs are read in full in its info box.
  The tiles differ from the diamonds and the arrow by shape and by line, so nothing here relies on colour.
- Pack names (A196; Q430): the setting "Pack names" (Interface; section 12.11) says whether the level line starts with the pack's name.
  With it off, the name still shows for a pack while the pointer is on it, while it is selected and while it is dragged or grabbed.
- The two lines are one label for the rule that labels never overlap (A157): its width is that of its wider line and its height both lines' with the 3 points between them.
  A pack with neither line has no label.
  The label shows while planning and after Lock in, for every player's packs; the Battle screen draws none of it.
- The timer alert of section 10.1 (UI24), over the arena view and under the info box, while the build timer shows 0:15 or less, the setting "Timer alert" is on and the plan is not locked in.
- A toolbar across the full width of the window, under the shop and the arena (Q145): Undo, Grid, Rotate, Refund, each with its key in the tooltip; a hint line; Lock in, at the right end.
  While the grid is shown, Grid looks pressed in and carries the tick of section 10.1 (Q128, Q294).
  The hint line is one line of small muted text between Refund and Lock in that names the main controls with the keys bound at that moment; with the default keys it reads "Click twice or drag: move · R: rotate · Z: refund · X: sell · G: grid · Ctrl+Z: undo · Right drag: pan · Wheel: zoom" (Q159, Q241).
  An action with no key keeps its place, with "unbound" where the key would be, as "unbound: rotate", and so does its tooltip (Q125).
  It is cut at the end, never wrapped, where the toolbar is too narrow (A99).
- The info box (UI16, A153; the selected-pack panel of UI4 until package 50), shown only while a pack is selected.
  It floats over the arena and never changes the arena view (section 10.12): nothing on the field moves when it opens or closes, also during a drag, and what lies under it is reached by panning the camera (Q146).
  - **Place and size.** In the lower right corner of the arena view, 10 points from its right edge and from the toolbar, 300 points wide, as high as its contents.
  - **Contents, top to bottom.**
    1. The kind's shape and name and the unit count as "x3"; at the right "Lv N", the pack's level (R17.6), and after it a row of small diamonds, one filled diamond for each level, in the text colour (A171; Q378).
       A pack of level 6 or more shows no diamonds, only "Lv N": levels have no highest number, and a longer row cannot be counted at a glance.
       The diamonds repeat the number and carry no label of their own.
       The round the pack was bought is not written, here or in the list for several packs (A196).
    2. A bar showing `xp` against the threshold (R17.10), full when the pack can level, and under it "XP a / b"; for the local player's own packs, at the right, the button "Level up · COST", COST being the pack's cost, faded while the pack cannot level or the player lacks the gold, with the reason shown on a try as "Cannot buy" below says: "Not enough XP" or "Not enough gold".
       A pack of this round is at level 1 with no experience, and its Level up is faded.
       For a pack levelled this build phase, Level up has, while planning, the tooltip line "Right click to take the level back: +N gold", N being the pack's cost, and a right click on it takes the last such level back (R8.25; Q428); with no level to take back a right click does nothing.
       The line stands above the button, so that it does not cover the gains of a level, and a faded Level up takes the right click all the same (P56.2).
       Under them, for the local player's own packs, a row with "Refund · N" for a pack bought this round and "Sell · N" for any, side by side or the one alone across the box (section 20.10).
    3. The stats in a grid of three columns, each an icon and the value: damage, attacks per second and DPS in the first row, so that DPS stands next to both (A171); then HP, armour, move speed and range; then projectile speed for a kind that is not melee and not the Summoner, which has no projectile (A172, R21.12), and minimum range, splash radius, barrier radius and barrier HP each only when not 0 (Q138); attacks per second and its base value written with at least one decimal, as "1.0" (section 10.1; Q294), here and in the shop's stat block.
       A kind whose damage is 0, the Seeder and the Summoner, shows a dash, "-", where its damage would stand and where its DPS would, here and in the shop's stat block (A159); the Summoner, which never attacks (R21.12), shows one for its attacks per second too.
       A stat changed by techs or a level shows its base value, the kind's own at level 1, beside it in small muted text.
       Each icon has the stat's name as its label for R11.8.
       - **What a stat means (R18.9, A197).** Each stat's cell, its icon and its value together with the base value or the gain beside them, shows a card while the pointer is on it: the stat's name as a heading and its text from the table "What a stat means" below.
         The card takes the place of a tooltip on the icon, which has none.
         It shows for every pack the box shows, another player's too, and while locked in.
         A cell takes no click and is no stop of the keyboard: without a pointer the texts are read in the Units guide (section 10.15), which opens from this screen's top bar.
         - Our reading (P58.1): the card stands to the left of the box, as a tile's card does and as wide, its foot level with the foot of the stats, so it stays clear of a tile's card, which stands at the box's foot and can show with it; like a tile's card it opens at once and goes when the pointer leaves the cell.
           The cell is its whole share of the grid's row, the room beside the value too.
         - Our reading (P58.2): the heading is the name the table gives, so "Attacks per second" and "DPS", while the icon's label stays the short name of the text table, "Attacks/s", and DPS's stays "Damage per second".
       - **DPS.** The damage x the attacks per second of the stats the box shows, written with one decimal at least and three at most, rounded half up at the third, as "131.25" for the Striker, "69.375" for the Ranger and "120.0" for the Sniper (A258).
         The attacks per second count in it as the thousandths they are written with wherever the stored rate is within 2 raw units of them, and as stored otherwise: the Sentinel's 0.4 is stored as 26,214 raw, a little under it, and its DPS is 85 x 0.4 = 34, written "34.0", not "33.999"; a rate that is no number of thousandths, as a card's share of one may be, counts as it is stored.
         It was written with one decimal until treemom's answer to Q480, "add the true value, not the simplified value": the halved rates of A253 gave the Striker 131.25, which one decimal wrote as "131.3".
         It is what one unit's attacks deal to one target in a second before armour, for every kind by the same formula: no splash, pass-through or second blast, no behaviour tech (Overwhelm, Entrench, Charge), no rage, poison or burn.
         In place of an icon it carries the letters "DPS" in small muted text, with "Damage per second" as their label; its card is that of the other stats.
         Its base value is the kind's own damage x attacks per second at level 1.
       - **Projectile speed.** The kind's projectile speed of section 12.1, which no tech or level changes; for a kind whose projectile is "instant" (the Sniper) the word "instant" stands where the number would; a melee kind, whose projectile is "none", has no such stat.
       - **Summoning (section 21.12).** Under the Summoner's stats stands one line more: the Thrall's shape in the pack owner's team colour and the words "Summons 4 Thralls every 10 s", the 4 and the 10 being the group and the summoning time of section 12.4, the time in seconds.
         The time is the pack owner's summoning time (R21.14): "every 9 s", "every 8 s" or "every 7 s" with one, two or three levels of Swift Summoning, the levels bought in this round's plan counted, as the stats above it count the plan's techs (A281).
         While the pointer is on the line it shows a card, placed and framed as a stat's card is, headed "Thrall" with the pack's level as "Lv N", and under it the stats of the Thralls this pack summons in the box's grid: with the techs and cards its owner has for the Summoner and at the pack's level (R21.13), a changed stat's base value beside it.
         Our reading (P78.1): the Thrall's stats are in a card and not in the box, as the box must stay as high as it is at a scale of 150% (section 10.13); without a pointer the Thrall's stats before techs are read in the Units guide.
       - **The gains of a level (A171).** While the pointer is on Level up or Level up has the keyboard focus, each stat a level would raise shows that gain beside its value as "+N", in small text in the success colour: the stat at the next level with the same techs, less the stat now, written as the stat is, so HP, damage and armour (R17.7) and, with damage, DPS.
         The plus sign carries the meaning, so the colour is not its only sign (R11.4).
         DPS's gain is the DPS at the next level less the DPS now, taken before either is rounded and then written as DPS is (A258): a Striker's pack at level 1 shows "131.25" and the gain "+131.25", and at level 2 "262.5"; one with High-Caliber at level 2 shows "301.875" and the gain "+150.938", the 150.9375 it gains.
         The gain stands where the base value stands, which is not shown meanwhile.
         The gains show whether or not the level can be bought now, so a player can see what a level will give; they show while planning and after Lock in (A192).
         When a level is bought, the box shows the new totals without gains, until the pointer has left Level up and come back, or the focus has.
    4. A table of two rows, Damage and Kills, and two columns, "Last round" and "Match": the pack's damage dealt and kills (UN15).
       Damage soaked is not in the box; it stays in the statistics and the match file.
    5. "Techs", then one tile per tech of the kind in table order, 34 points square, in a row that wraps after seven.
       A tile shows the tech's icon and, in its lower right corner, the cost of its next level, or the level it is owned at as I, II or III once no further level can be bought.
       A tile of a tech the player owns has its outline in the success colour, and shows the level reached, in its lower left corner, beside the cost while another level can be bought.
       Hovering or focusing a tile opens a card to the left of the box with the tech's name and next level, as "High-Caliber II" (a tech with one level shows its name alone), that level's effect text and its cost, or, once no further level can be bought, the level reached, its effect text and "Owned" with the tick of section 10.1 (Q294).
       The effect text of a level 1 is the tech's text of section 12.3 for the pack's kind (A234); that of a level 2 or 3 is the change of the column "Levels 2 and 3, each" of R8.1 for that kind, in the same words, as "Attack range +20.".
       A click, or Enter, buys the next level; a tile the player cannot afford is faded and shows no reason until the player tries to buy it, as in the shop (Q129).
       - **Bought this round (A195).** A tile of an own pack with a level bought this build phase carries a small dot in the success colour in its upper right corner, and while planning its card ends with the line "Bought this round. Right click to refund: +N gold", N being what the refund gives back (R8.25).
         A right click on the tile refunds that level; with nothing to refund it does nothing.
         A tile faded for want of gold gives the refund all the same, and shows the dot unfaded and the line: fading speaks of buying only (P56.2).
         The tile of every own pack of the kind carries the dot and refunds, since a tech belongs to the kind; another player's pack shows neither (P56.3).
         After Lock in the dot stays and the line and the refund are gone (P56.1).
         The dot is a mark of its own shape on the tile, and while planning the card's line says it in words, so the colour is not its only sign (R11.4).
  - **Icons.** One per stat, drawn by `ui` in the text colour: HP a heart, damage a blade, range a dashed circle with a dot, attacks per second three bars of rising length, move speed an arrow, armour a shield, projectile speed a dot with two short lines trailing it, minimum range a dashed circle crossed out, splash radius a burst, barrier radius a ring, barrier HP a ring with a bar.
    DPS has letters in place of an icon, as item 3 says.
    A stat tech's tile shows the icon of the stat it changes, the first of them where it changes two (Fortify: HP; Barrier: barrier radius; Fortress Mode: barrier HP); a behaviour tech's tile shows two letters from the text table, as "Pi" for Pierce.
  - **Whose packs.** For any of the local player's own packs, of this round or an earlier one, the level, the stats and the costs count the techs and levels bought this round (Q139), and techs can be bought from its tiles (Q130); a level can be bought for a pack of an earlier round (R17.10).
- The chat panel.

**States.**
- Planning: as above.
- Buying: a click on a shop item, or Enter while it has focus, buys the pack at once (R8.25).
  It drops into the local player's deploy zone at the free spot nearest the zone's centre, keeping the margin of R8.25 from the player's other packs where it can (Q322), and becomes the selection, alone, ready to be dragged or grabbed from there (Q147).
  It starts turned so that the pack's width runs across the owner's screen at the seat's starting camera direction: for a seat whose direction (section 12.5) is along x, as both seats of `duel` are, it starts rotated (A90); `build.rotate` turns it as usual.
  Focus stays on the shop item.
  There is no placement ghost and no placing with Shift (Q136).
- Selection: one pack or several.
  Any pack on the field can be selected to inspect it, another player's included; only the local player's packs of this round can be moved and rotated, or one of an earlier round with a move (R20.23).
  A click on empty ground, or Escape, clears the selection.
- Waiting for plans (the Reveal state): as "Locked in".
- Cannot buy: a shop item is faded when the player lacks the gold, has bought 3 packs this round, or has no room for it in the deploy zone (R8.25); a tech tile is faded when the player lacks the gold, and Level up while the pack cannot level or the player lacks the gold.
  The arrow keys still reach a faded item.
  A click on it, or Enter, buys nothing and shows the reason in place of the hint line for 5 seconds or until the next edit: "Not enough gold", "3 packs already bought this round", "No room in the deploy zone" or, for a level, "Not enough XP" (Q129).
  A pack that cannot level says "Not enough XP" whatever the player's gold.
- Grabbed: the movable packs of the selection follow the cursor with no button held, as in a drag, and are placed by the next click (A123); see "Grabbing" below.
- Locked in (UI21, A192): from Lock in until the battle starts, the wait for plans included, nothing leaves the screen.
  It shows everything it shows while planning: the top bar, the shop with every item, the arena with every mark, circle and line, the toolbar, the info box and the chat panel.
  One mark goes: the outline and tint of this round's own packs, which say a pack can still be moved, since none can (P54.6).
  What changes is only that no edit can be made: no purchase, sale, move, rotation, undo, tech, level or lock; nothing is grabbed.
  - **What only shows** works as while planning: the shop's stat block for the item under the pointer or with focus; selecting any pack, by click, drag box or `build.next_pack` and `build.previous_pack`, and reading its info box; a tech tile's card; the gains of a level while Level up is hovered or focused; the range circles of the selected and the hovered pack; focus lines; the marks above a pack, the level-up arrow among them; the Units guide; the grid, by its button and by `build.toggle_grid`; the camera and chat (Q130).
  - **Controls that edit.** Each shop item, each tech tile that could buy a level, Level up, Refund and Sell in the info box, the Sell button over the field, and Undo, Rotate and Refund, is drawn as a control that cannot be used (section 10.1), keeps its place, its tooltip and its stop in the Tab order, and can be focused.
    That holds whatever the control would be while planning, so Undo with nothing to undo, and Rotate and Refund with no pack of this round selected, are stops too and say "Locked in" (P54.5).
    A click or Enter on one changes nothing and shows "Locked in" in place of the hint line for 5 seconds, with the warning sign, as "Cannot buy" shows its reasons.
    A tech tile's card shows its cost and effect as while planning, without a second reason.
    A tile that buys nothing while planning either, one of a tech with no further level or of another player's pack, is drawn as while planning, and a click on it shows nothing (P54.1).
    The keys of `build.rotate`, `build.refund`, `build.sell_pack`, `build.undo` and `build.lock_in` do nothing and show nothing (section 12.10; P54.2).
  - **Lock in** itself reads "Locked in" and is disabled, so it is no stop; the button is as wide as the longer of its two texts needs, so nothing in the toolbar moves when it changes.
  - **The banner.** In an online match the banner reads "Waiting for the other player" (section 10.1); against the AI no waiting line is shown (Q144).
  - A plan locked in cannot be reopened.
- Timer ended: locks in automatically.

**Controls.**

| Control | Mouse | Keys |
| --- | --- | --- |
| Buy a pack | click the shop item | Tab to the shop, arrow keys, Enter |
| Select one pack | left click it | `build.next_pack` and `build.previous_pack` step through the local player's packs in purchase order, then the other players' packs by slot and purchase order |
| Select several (UN16) | drag a box over them with the left button, as on a desktop: every own pack of this round whose centre is inside the box is selected, and the selection's movable packs are grabbed at once (A123); Shift adds to the selection | hold Shift while cycling to extend the selection |
| Move | drag a selected pack; all selected packs move together. Dragging a pack of this round that is not selected selects it first. Or grab them: click a pack that is already selected (so a double click on a pack that is not selected selects it, then grabs it), or select with the drag box; the grabbed packs follow the cursor and the next click places them (A123) | with the setting "Arrow keys move packs" on (section 12.11), arrow keys move the selection by 10 (by 1 with Shift; Q148) |
| Rotate | toolbar; a middle click while packs are grabbed, or dragged with the left button held, turns them (brief B0.23) | `build.rotate`: the selected packs, several as one block (A230) |
| Refund a pack bought this round (R20.24) | toolbar; Refund in the info box; drag it back onto the shop | `build.refund`: each selected pack bought this round |
| Sell a pack (R20.24) | Sell in the info box; or the Sell button over the field, then a click on the pack (section 20.10) | `build.sell_pack`: the selected pack; with none selected it presses or releases the button |
| Undo | toolbar | `build.undo` |
| Grid | toolbar | `build.toggle_grid`; while the grid is shown, dragging snaps to multiples of 10 |
| Buy a tech, or its next level | click its tile in the info box | Tab into the info box, arrow keys to the tile, Enter |
| Buy a level for a pack | click Level up in the info box | Tab into the info box, Enter on Level up |
| Refund a tech level bought this build phase | right click its tile in the info box | `build.refund`, with the tile focused |
| Take back a pack's level bought this build phase | right click Level up | `build.refund`, with Level up focused |
| Lock in | button | `build.lock_in` |
| Camera | section 10.12 | section 10.12 |
| Put grabbed packs back | right click, anywhere on the field (brief B0.23) | Escape |
| Clear the selection | click empty ground; or, with nothing grabbed, right click anywhere on the field, on a pack too (brief B0.23) | Escape |
| Escape menu | | Escape, when there is nothing to cancel or clear |

A move or rotation that would make the plan invalid (R8.25) is not applied; while a drag is over such a spot the dragged packs are drawn in the warning colour with a cross (A93).
With several packs selected, a move, a rotation or a sale applies to all of them or to none, and the whole action is one step for Undo (Q78).
Several packs turn together as one block about the centre of the group (R8.25, A230); packs that are grabbed or dragged turn where the plan has them, so there must be room there and not under the cursor; a refused rotation shows "No room to turn where they stand: try open ground, or fewer packs" in place of the hint line for 5 seconds, with the warning sign, as "Cannot buy" shows its reasons.
Move and rotate act only on the selected packs that are the local player's own packs of this round, and on those of earlier rounds while a move is left or that were moved already (R20.23); refund acts only on those bought this round; each leaves any other selected pack alone.
Selling the last pack of a kind keeps the kind's techs, those bought this round included (R8.25; Q151).
While a tile or Level up of the info box has the keyboard focus, `build.refund` acts on it and not on the selected packs: it refunds the tile's last level bought this build phase, or takes back the pack's last level bought in it, and with nothing there to refund it does nothing (A195).
The key is the tile's or Level up's only while the focus ring shows there (section 10.1): a mouse click that buys from a tile leaves `build.refund` with the selected packs, until a key moves or shows the focus (P56.4).
The toolbar's Refund button always refunds the selected packs.
A sale of a tech and a level taken back are each one step for Undo.
The right button over the info box never pans the camera (section 10.12).
Undo retraces the edits of this build phase and is never refused; it is disabled only while no edit of the phase is left to undo (R8.25; Q143).
Every edit asked for in one frame is carried out, in the order asked (Q133).
The grid toggle lasts until the game closes and is not saved.

**Grabbing (A123).** A left click (pressed and released without dragging, Shift not held) on a pack that is already selected grabs the selection's movable packs: the local player's own packs of this round, while planning.
A drag box grabs the movable packs of the selection it leaves, Shift held or not.
If none of them can be moved, nothing is grabbed and the click or the box only selects, as before.
Grabbed packs are centred on the cursor and keep their places relative to one another (A124, Q237): the origin is the centre of the box around all the grabbed packs, and each frame they are drawn moved by the offset from it to the ground point under the cursor, so they jump to the cursor when grabbed, in whole units, snapped to the grid while it is shown, exactly as in a drag, with the warning colour and cross over a spot where the move would be refused (A93).
They follow the cursor wherever it is, also while it is over the shop, the info box or the toolbar, and while the camera moves.
The next left click on the field, or the release that ends a left drag on it, places them: the move is sent as one edit and the grab ends; an offset of 0 sends nothing and ends the grab; a spot where the move would be refused sends nothing, ends the grab and leaves them where they were before they were grabbed, as a refused drag does.
Escape puts them back where they were and keeps the selection, and so does a right click on the field (treemom: "right click while \"grabbing\" a unit to return it to its most recent location"; brief B0.23).
A click on a toolbar button or the info box acts as usual and does not place them, so the grabbed packs can be rotated while they follow the cursor; buying a pack puts them back, since the new pack becomes the selection alone; an edit that removes a grabbed pack (selling it, undoing its purchase) drops it from the grab, and the grab ends when no grabbed pack is left or the plan is locked in.
While packs are grabbed, holding the middle or right button drags the camera and the packs stay under the cursor.

**The right and the middle click (brief B0.23).** A click of the right or the middle button is a press and a release on the field with no drag between them: the cursor moves less than 6 points and the button is held less than 0.8 seconds.
A drag of either button moves the camera (section 10.12) and is never a click; during a click the camera follows the cursor, which hardly moves.
- A right click while no pack is grabbed clears the selection, wherever on the field it lands, on a pack as on open ground, and also after Lock in (treemom: "right click anywhere in the battle zone to deselect a selected unit").
  While packs are dragged with the left button held, or a selection box is drawn, it does nothing.
- A right click while packs are grabbed puts them back, as Escape does.
- A middle click while packs are grabbed turns them as `build.rotate` does, and they stay grabbed; so does a middle click while packs are dragged with the left button held, and the drag goes on (treemom: "a grabbed or dragged unit can be rotated 90 degrees by pressing r or middle click").
  During a drag with the left button held it counts wherever the cursor is, as the drag itself does.
  `build.rotate` itself turns grabbed and dragged packs too, as it did before.
  With nothing grabbed or dragged a middle click does nothing.
- A right click over the info box keeps its meaning there: it refunds on a tile or on Level up, and does nothing to the selection.
  Over the shop, the toolbar and the tutorial's panel (section 10.17) neither click does anything.
- A drag of packs with the left button held ends when the left button is let go, whatever other button was pressed or let go meanwhile; so does a left drag that places grabbed packs.
  When the window loses the keyboard focus during a drag with the left button held, the drag is dropped and nothing moves, since the release may never be seen.

**Focus and the field.** The arena is one stop in the Tab order, called the field, between the shop and the toolbar.
While a pack is selected the info box is one stop too, after the field and before the toolbar: Tab enters it at Level up, or at the first tile where the box has no Level up, the arrow keys Left and Right move between Level up and the tiles in their order, and Enter buys (UI16); a box with neither is no stop.
In the tutorial the coach panel is one stop more, after the field and the info box and before the toolbar (section 10.17).
The screen opens with focus on the field (Q216), and a click on the arena also gives it focus.
The field has no tooltip; its label "Field" serves the check of R11.8 (Q142).
The field does not use the arrow keys itself: while it has focus the camera pans only through the bindings of the pan actions, whose second slots hold the arrow keys by default, so a player who rebinds or clears the arrow keys pans with the keys they chose (Q148, Q153, Q222).
With the setting "Arrow keys move packs" on (section 12.11) the arrow keys move the selected packs instead, whatever they are bound to, by 10 (by 1 with Shift), each key along the seat's world axis nearest its direction on the screen, so Up always moves packs away from the player (Q132); while no selected pack can be moved they act through their bindings, by default panning the camera (Q131).
Escape clears the selection, or else opens the escape menu; Tab moves on.
While focus is on a control outside the field that uses the arrow keys, such as the shop, they belong to that control, and elsewhere they act through their bindings, by default panning the camera (Q153); the letter keys of section 12.10 work wherever focus is, except in a text field.
Enter activates the focused control, such as a shop item or a toolbar button.
Space activates nothing on this screen, outside a menu or dialog open over it, while the setting "Arrow keys move packs" is off: its binding fires wherever focus is, so by default it recentres the camera; with the setting on, Space activates the focused control as Enter does and recentres only while no control it activates has focus (section 12.10; Q216).

**What a stat means (R18.9, A197).** The text of each stat's card in the info box, and of the Units guide's cards and its group "What the stats mean" (section 10.15), in the order the guide lists them:

| Stat | Text |
| --- | --- |
| HP | The damage a unit can take before it is destroyed. |
| Damage | What one attack takes from its target's HP, before armour. |
| Attacks per second | How often the unit attacks. |
| DPS | Damage per second: damage x attacks per second against one target, before armour. |
| Armour | Taken off every hit before it lands, so a hit of 100 on 30 armour removes 70. A hit always removes at least 1. Strong against many small hits, weak against a few large ones. |
| Move speed | How far the unit moves in a second. |
| Range | How far away the unit can attack. |
| Minimum range | The unit cannot attack an enemy nearer than this. |
| Projectile speed | How fast its shot travels. An instant shot lands at once. |
| Splash radius | Its attack also hits enemies within this distance of where it lands. A melee attack's splash deals 70%. |
| Barrier radius | The size of the barrier that stops enemy shots. |
| Barrier HP | The damage the barrier absorbs before it breaks. |

**The info box for other selections.** For another player's pack it is the same box with that player's level, experience and statistics, the stats with their techs and level as they were in the last battle, no Level up, and tiles only for the techs they own, with their levels; nothing can be bought, and a tile's card reads "Owned".
Techs and levels that player bought this round are not known and not shown.
With several packs selected the box, in the same corner, reads "N packs selected" and "Total cost N gold", then one line per pack with its name and cost, with no tiles (Q152; no round since A196).

### 10.6 Battle

**Contents.** Top bar: "Round n", the battle clock, labelled "Battle clock", counting down from the match's longest battle (3:00 to start; section 4.4) in battle time, each player's swatch, name and LP (Q202).
At the lower left of the arena view, above the chat lines: for each player the swatch, the name and the count of living units, as "8 units" (A99).
The arena: walls; units as their shapes with team colour and pattern; a health bar above a unit (by the Health bars setting: with Impaired, only above a unit that has lost HP or is poisoned, burning, frozen or on acid; A169), which is a bar whose length shows HP and which also changes from a full outline to a notched one below half, so it does not rely on colour, with a mark at its left end while the unit is poisoned, one at its right end while it burns and one under it while it is on acid (section 12.9); around a unit of level 2 or more, a level outline in silver, gold or ruby (section 12.9; A188); the marks of an intangible, a reviving, a shrouded, a bulked-up and a hasted unit (section 12.9; UI29); barriers as a ring at their radius with a second arc showing remaining barrier HP; projectiles; a brief line for an instant shot (section 12.9); a brief ring where a splash landed; a brief mark where a unit died; a hit flash (a unit's fill lightens for 100 ms when it is hit: each channel of its team colour moves halfway to white, and its pattern stays, drawn in the ink colour, so the team still shows; Q206); and, with the Damage numbers setting on, the HP each hit removed as a number above the unit for 0.6 s, rounded up, drawn by `ui` from the simulation's `Hit` events; a hit that removed no HP shows none (Q202).
A status row: the sync line (section 7.5; only with the debug tools on, section 10.1; not shown against the AI or in a replay); the speed control: three buttons 1x, 2x, 4x showing the player's choice, by a heavier frame and the tick of section 10.1 (Q294), the speed in use, and who has chosen slower (R7.18).
Each speed button has a tooltip naming the keys of `battle.speed_up` and `battle.speed_down` as bound at that moment, shown on hover and on keyboard focus as the Build toolbar's tooltips are (section 10.5); as the keys step the speed up and down rather than choose one speed each, all three buttons carry the same tooltip, "Faster: KEY · Slower: KEY", which with the default keys reads "Faster: ] · Slower: [".
The key follows a colon and is not in brackets, as the default keys are brackets themselves.
An action with no key shows "unbound" where its key would be (Q301).
The chat panel (not against the AI).
The debug overlay when on (section 13.7).

**States.** Fighting; waiting for the other player's check and results differ (both shown only with the debug tools on, section 10.1); other player disconnected (banner; the battle continues); a unit hovered or focused, or selected with a click, shows a card with its kind, its pack's level as "Lv N" (the unit's own `level`, so 1 for a spawned unit; R17.7), HP of maximum, barrier HP if any, a line naming its statuses when it has any, in this order and separated by " · ": "Poison xN" with N its `poison_stacks` when that is above 0, "Burning" when its `burn_ticks` is above 0, "Frozen" when its `frozen_ticks` is above 0 (A152, A159), "On acid" when its `acid_ticks` is above 0 (R21.17), "Intangible" when its `intangible_ticks` is above 0 and it is not reviving, "Reviving" when its `revive_ticks` is above 0, "Elusive xN" with N its `elusive` when that is above 0, "Shrouded" when its `shrouded` is 1, "Bulked up" when its `bulk_ticks` is above 0, "Haste" when its `haste_ticks` is above 0, and "Regenerating" when its owner has Regeneration for its kind (UI29), "Soul Link +N%" for a spawn whose owner has Soul Link, N being 5 for each other living spawn of its owner and the words left out while there is none (R21.19), for a Summoner whose owner has Necromancy the line "Soul essence N / 15" with N its `essence` and 15 the essence of a copy (R21.16), for an Interceptor the line "Interception N%" with N its chance to shoot down the next rocket it shoots at, max(20, 100 - 20 x `intercepts`) (R8.7; A186), so "Interception 100%" at the start of a battle and "Interception 60%" after two rockets, owner swatch and name, its damage dealt, soaked and kills this round, and a line with its pack's damage dealt and kills for this round so far and for the match, this round included, for any player's unit, so a player can see which of an opponent's packs do the most (UI16); such a unit also shows a range circle about it in the arena: a dashed circle at its attack range in its owner's effective stats (R8.1), in the light marks colour, and where its minimum range is above 0 a disc of that radius filled with the minimum range colour at a quarter of full opacity and outlined by a solid line in that colour (section 12.12; A128).
HP is shown rounded up, so a living unit never shows 0, and summed statistics rounded down (Q202).

**Controls.** Camera (section 10.12); hover a unit to see its card; click a unit to select it: its card stays beside it, also while the camera moves, until another unit is clicked, a click lands on the arena away from any unit, Escape is pressed or the unit dies, and hovering another unit meanwhile shows that unit's card too (A124); `battle.inspect_next` and `battle.inspect_previous`: the first press shows the card of the living unit nearest the centre of the view (lower ID on a tie), further presses step through the living units inside the view in the order of their IDs, going round from the last to the first, and Escape, any camera movement or the unit's death closes the card (Q202); the speed buttons or `battle.speed_up` and `battle.speed_down`, a focused button pressed with Enter; Space recentres the camera also while a button has focus, unless the setting "Arrow keys move packs" is on (section 12.10; Q216); Escape opens the escape menu.
When the battle ends the Result screen opens by itself.

With reduced motion on, splash rings, death marks and hit flashes are not drawn, and damage numbers appear and disappear without moving or fading; units, projectiles and health still are drawn.

### 10.7 Round result

**Contents.** A panel in the centre of the screen: "Round n result"; the headline: "NAME wins the round" with the swatch, or "Draw", or "Time ran out: draw"; for each player a line with name, LP before, the change ("-730"; "-0" when the round took no life points from that player, A182), LP after, and for the loser "survivors worth X"; on a timeout each line shows "N enemy units alive: -N"; under each player's line what the player spent in the round (below); the status line, empty for a verified round; "Damage this round", a bar chart (UI10) with its measure switch; Continue with the countdown.
The final state of the field stays visible around the panel, and the camera still works.
There is no status row and no speed control: nothing plays on this screen (Q196).

**Spent this round (R18.13).** Under each player's line, in small muted text: "Spent: units N · techs N · levels N", the costs of that player's plan of the round (R8.22): its packs, its techs, a level of a tech counting as a tech, and its pack levels.
In a match with reinforcement cards it ends " · reinforcements N", the cost of the card taken, and after it stands "From reinforcements: +N" for a player whom skips and cards gave gold for the round, left out at 0 (section 20.10; P71.15).
The line shows in every state of the status line, since the plan was bought whether or not the round counts.
A player who was out when the battle started made no plan and has no such line, and neither has a copy on a round robin's board (P59.2).
In a free-for-all and on each board of a round robin (section 16.8) the line stands under each player's line in the same way.

**Damage this round (UI10).** One row for each unit kind each player fielded in the battle, ranked by the damage that kind dealt in the round, highest first (on a tie the lower slot first, then the order of section 12.1).
A row holds the owner's swatch, the kind's shape and name, a horizontal bar and the number.
The longest bar belongs to the highest row and the others are in proportion.
A bar is divided into one segment per pack of that kind, in purchase order, each as long as its pack's share, with a gap of 2 points between segments; a segment that is hovered or focused shows "Pack k: N".
Bars are filled like a swatch, with the owner's colour and pattern and a one-pixel outline in the text colour; numbers stand beside the bars in normal text.
Up to 8 rows show and the list scrolls.
The chart is one stop in the Tab order: Up and Down move between rows, Left and Right between a row's segments.
It shows while the round is being checked, and is not shown once the round is not verified or not confirmed, because those statistics are discarded (Q203).

**The measure switch (R18.14; Q437).** Above the chart stands a row of three choices, "Dealt", "Soaked" and "Kills", one stop in the Tab order, before the chart's, whose Left and Right keys choose; a click chooses too.
It starts on "Dealt" each time the screen opens, and the choice is not kept.
The chart shows the chosen measure of the round's statistics (section 8.8): damage dealt, damage soaked or kills.
Rows are ranked by it with the same tie rule, bars and segments are as long as their share of it, and the number beside a bar and a segment's "Pack k: N" are its values, kills as whole numbers.
Every kind fielded keeps its row, also with a measure of 0.
The chart's heading names the measure: "Damage dealt", "Damage soaked" or "Kills", each followed by "this round" in small muted text (P59.1).
In a round robin the one choice holds for every board's chart (P59.3).

**States of the status line (HR3).** What a player sees depends on the debug tools (section 10.1; Q203).
- Checking: Continue disabled; the countdown has not started (R7.22).
  Each player's line shows the change and LP after as this client computed them, with no mark.
  With the debug tools on, the status line reads "Checking with the other player...", a change reads as "-730 (pending)" and LP after as "pending", and a pending change of 0 reads "-0" (A182).
- Verified, and against the AI: nothing is shown.
  The status and the result code are in the log and the debug overlay (A94).
- Not verified: the headline reads "Round not counted", each player's line shows the LP unchanged with "no change", and the status line shows a warning icon and "This round does not count and will be replayed."; on attempt 1, "The replay does not count either. The match cannot be completed." With the debug tools on, the sentences are those first written for R7.12: "The two games computed different results. This round does not count and will be replayed.", on attempt 1 "The two games computed different results again. This match cannot be completed.", each followed by "A report was saved in the reports folder."
- Not confirmed: a warning icon and "The other player disconnected. This round does not count."; with the debug tools on, "The other player disconnected before confirming." The headline shows the result this client computed; each player's line shows the LP unchanged with "no change" (R7.13).
- Counting down: the countdown reads "Next round in M:SS".
  Continue is disabled once pressed.
- Done, waiting for the host's next phase: "Waiting for the host..." in place of the countdown (R7.22).

**Controls.** Continue (Enter or a click; Space only with the setting "Arrow keys move packs" on, and otherwise recentres the camera; section 12.10; Q216); Escape opens the escape menu.
The next state follows section 4.1.

### 10.8 Game over

**Contents.** No match top bar (section 10.1; Q194).
At the top centre, where the banner goes, the line "NAME wants a rematch", shown only for players still in the match (Q199).
"Match over"; in the tutorial's match, once step 14 was reached or passed, the line "Tutorial complete" above the headline (section 10.17; UI26); the headline, the same on every client apart from wording: "You win" or "NAME wins the match" with the swatch; or "Draw"; or "Match ended: it could not be completed" (with the debug tools on: "Match ended: results could not be verified"; Q214); the reason: "NAME reached 0 LP in round n", "NAME surrendered", "NAME disconnected", "NAME ran out of waiting time", "NAME left the match", "NAME was disconnected: protocol error", "NAME sent a plan that breaks the rules", "Both players reached 0 LP in round n", "Both players sent a plan that breaks the rules"; only when some round was not verified or not confirmed, a line with a warning icon naming those rounds, as "Did not count: rounds 2, 4", and with the debug tools on as "Did not count: rounds 2 (not verified), 4 (not confirmed)" (in a replay: as the file records them); a table of rounds with each round's winner, where a round that did not count shows a warning sign and "Did not count", with the debug tools on followed by the same words in brackets (Q214), a timeout reads "Time ran out: draw" and a round that did not finish "Not finished"; the best packs of the match by damage dealt, damage soaked and kills, a tie going to the lower pack number and a value of 0 never best (it shows "None"); the match statistics (UI11, below); Rematch, Save match file, Send feedback, Settings, Main menu.
When no round reached a battle the screen says "No round reached a battle." and shows no charts (Q200, Q201).
Focus starts on the first control, as section 10.1 says (Q198).

**States.** Decided on LP; surrender; forfeit (Rematch disabled when a player is gone); not verified; rematch requested by some players.

**Match statistics (UI11).** Three charts over the rounds of the match, each with the round numbers along the bottom.
`session` keeps what they need for as long as the match lasts: every player's plans, and each counted round's statistics per pack (section 8.8).
A round that did not count has no statistics and shows as a gap in the army value chart and in the damage grid; in "Spending" it has its bar.
- **Army value:** one line per player, the player's army value (R8.26) at the start of each round's battle.
- **Spending (R18.12; Q436, A199):** where "Tech share" stood until the fourth milestone.
  A player's spending up to a round is three sums over the plans of the rounds so far, that round's included: **units**, the price of every pack bought, that of a pack sold in a later round included, so it is more than the army value once a pack was sold; **techs**, the cost of every tech purchase, a level of a tech counting as a purchase, each at the cost it had when bought (R8.22 step 4); **levels**, the cost of every pack level (R17.10).
  A pack or tech refunded in its build phase is in no plan and counts nowhere, and the gold a sell returns is no spending and takes none away.
  The chart has one row for each player, in slot order, the local player first, each headed by the player's swatch and name, and in each row one bar for each round.
  A bar's height is that player's total spending up to that round, on one scale for the whole chart, marked as the army value chart's is; it is stacked, from the bottom: units, techs, levels.
  The parts differ by fill, in the text colour, never by the player's colour: units filled, techs crossed by diagonal lines 2 points wide and 4 apart, levels an outline only; a legend names the three.
  The chart is one stop in the Tab order: Left and Right move from round to round, Up and Down between players, and the focused or hovered bar shows its values as text, as "Round 5 · NAME: units 1,000 (63%), techs 400 (25%), levels 200 (13%)", each share rounded to the nearest whole per cent of that bar's total; a bar of nothing reads "Round 1 · NAME: nothing spent".
  A round that did not count still has its bar, since its plans were bought.
  The legend's three names are "Units", "Techs" and "Levels".
  In a match with reinforcement cards a fourth part stands on top of the three, **reinforcements**, the cost of every card taken, an outline filled with dots, named "Reinforcements" in the legend and last in the values, as ", reinforcements 300 (10%)"; and beside a player's name stands, in small muted text, "From reinforcements: +N", the gold skips and cards gave them in the match, left out at 0 (section 20.10; P71.15).
  Where the rows of many players would not fit the window, each row is drawn lower, with the name in small text and only 0 and the top of the scale written beside it; the scale's lines stay (P59.4).
- **Damage by unit kind:** for one player at a time, chosen with a row of player buttons, one stop in the Tab order whose arrow keys move between players, starting on the local player (Q197): a grid with one row per kind that player fielded (in the order of section 12.1) and one column per round; each cell holds a bar whose height is that kind's damage dealt in that round, on one scale for the whole grid.
  Above the grid stands the measure switch of section 10.7 (R18.14), one stop in the Tab order after the player buttons: with "Soaked" or "Kills" chosen the cells hold that measure, scaled by it, and the focused round's text gives its values.
  The grid's heading names the measure, "Damage dealt", "Damage soaked" or "Kills", followed by "by unit kind" (P59.1); every kind fielded keeps its row, also with a measure of 0.
  In the army value chart a player's line is labelled with swatch and name, and lines differ by more than colour: each seat has its own marker shape at every point (circle, square, triangle, diamond, then again with hollow markers) and its own dash pattern.
  The army chart's scale is marked in steps of 1, 2 or 5 times a power of ten (Q201).
  Each chart is one stop in the Tab order; the arrow keys move from round to round, and the focused or hovered round shows its values as text.
  The charts scroll with the screen where they do not fit.

**Controls.**

| Control | Keys | Leads to |
| --- | --- | --- |
| Rematch | `gameover.rematch`, or Enter on the button | Sends the request; the lobby when everyone has asked. Once asked, the button reads "Cancel rematch" and takes the request back (R7.16; Q199) |
| Save match file | Enter | Keeps this match's file (section 13.3) and shows its file name, never its full path, on one line, cut with an ellipsis where it does not fit and whole in a tooltip (A236); focus stays on it (A155) |
| Send feedback | Enter | The Feedback screen with this match's files (section 10.14); Cancel or Done returns here |
| Settings | Enter | Settings; Back returns here |
| Main menu | Escape, or Enter on the button | The main menu, at once; leaves the session |

In a replay, Game over has one button: "Back to replays" for a replay started from the Replays screen, which returns there with that match chosen, and otherwise Main menu (section 13.3).

In the tutorial's match (section 10.17) "Play against the AI" stands where Rematch stands, whether or not the tutorial is complete (P61.5): Enter on it leaves the match and opens the lobby against the AI, as the main menu's button does (section 10.2).
No line "NAME wants a rematch" shows there, though the AI asks for one as after any match.
The key of `gameover.rematch` does nothing there, and no rematch line shows.

### 10.9 Settings and display modes

Opens from the main menu, the lobby, the escape menu and Game over, and shows the same client settings everywhere (ST1).
Match settings are not here; they belong to the host in the lobby.
Opened inside a match, the match keeps running underneath and nothing here can change it (ST5).

**Contents.** A page list at the left: Display, Controls, Interface, Network, Logging.
The settings of the chosen page, each with its label and current value (section 12.11).
A number setting (the frame-rate cap, the interface scale, pan speed, zoom speed, rotation speed and camera easing) is a slider: a track with a handle on it, and the value in words at the right, both inside the width the other controls have (A183).
The track is in the control outline colour, the part left of the handle and the handle itself in the text colour, and a slider with focus has the focus ring around the track and the value.
Every other setting keeps its box with the value between two arrows.
"Reset this page" on each page; "Reset everything"; Apply; Back.
Numbers read "N%", "N° per second", "N ms" and "N fps", and Settings opens on the page it was last left on (Q121).

**Pages.**
- **Display:** Mode; Monitor ("Primary monitor", then each monitor by name); Resolution and refresh rate ("Current mode", then the chosen monitor's modes, each as "1920 x 1080, 59.94 Hz", or "1920 x 1080" where the monitor reports no rate; shown for exclusive mode only); Vertical sync; Frame-rate cap; Interface scale.
- **Controls:** the key-binding list (every action of section 12.10, the debug actions included also while the debug tools are off (Q120), with its two key slots, each with Change and Clear; then the fixed keys, read-only; in a narrow window an action's key slots stack under its name, Q121); pan speed, zoom speed, rotation speed, edge scrolling, camera easing; "Arrow keys move packs", with the line "Accessibility: on the Build screen the arrow keys move the selected packs, not the camera" under its name (Q148).
- **Interface:** reduced motion; team patterns; health bars, with the choices "Never", "Impaired" and "Always" in that order (A169); damage numbers; "Pack names", with the line "On the Build screen, write each pack's name above it" under its name (A196).
  Then "Timer alert", with the line "A large countdown for the last 15 seconds of a timer" under its name (section 10.1; A198).
- **Network:** display name; "Share matches", with the line "Send each finished match to the game's developers, for improving and balancing the game" under its name (R22.1); under "Advanced", the relay address, a field of up to 255 characters that the screen does not check (Q121).
- **Logging:** game event level; diagnostics level; network diagnostics, named "Network diagnostics" with the line "Records network addresses in the diagnostics log" under its name (Q121); "Open data folder" (it opens the folder that holds `logs`, `matches`, `reports` and `feedback`); and a read-only line, "Log folder: default" or "Log folder: custom".
  The folder itself is set with `--log-dir` or the `log_dir` key of the settings file and is never shown, because its path contains the user name.
- **Audio** does not exist in the first milestone.
  [Later]

**Staging and Apply (ST4).** Changes on the pages are staged: nothing takes effect and nothing is written until Apply.
Apply puts every staged change into effect and writes the settings file.
Display, Controls, Interface and the logging levels take effect at once; the relay address at the next hosting or joining; the display name at the next hosting or joining, not in a lobby that is already open, where the player changes it in the lobby's own field (section 10.3; A190).
"Reset this page" and "Reset everything" stage the defaults (key bindings included, the display name not) and also need Apply.
The window's size in windowed mode is remembered by itself (written when the game closes and at every Apply) and is not a control; Apply keeps the window size and the log folder as they are in effect (Q121).
A setting changed from outside the screen while it is open shows its new value in each row the player has not changed (Q121).
Settings are read once at start.

**States.**
- Unchanged: Apply is disabled; when Apply turns disabled while it has focus, as after it is pressed, focus moves to Back (A155).
- Changed: each changed row is marked with a dot and the word "changed"; Apply is enabled; Back asks "Discard changes?", with the buttons Discard and "Keep editing" and focus on "Keep editing".
  The reset buttons ask "Reset this page to its defaults?" or "Reset every setting to its defaults?", with Reset and Cancel and focus on Cancel.
- Display change applied: when Apply changes Mode, Monitor or Resolution, the dialog "Keep these settings? The display changed. Reverting in 10 seconds." appears, with Keep and Revert; focus on Revert; the number counts down each second, the text always saying "seconds"; Escape is Revert, and no answer reverts (Q121).
  Those three values are written to the file only on Keep; the other changes of the same Apply are written at once.
- Exclusive mode unavailable (Wayland): the option is not offered, and a line says "Exclusive fullscreen is not available on this display system."
- Waiting for a key (rebinding): a dialog, "Press a key for ACTION. Escape cancels.", with Cancel (Q120); the rules are in section 12.10.

**Display modes (ST2).** Windowed: a resizable window that remembers its size and cannot be made smaller than 1,280 x 720; a change of Monitor moves the window to that monitor, centred.
Borderless: a borderless window covering the chosen monitor.
Exclusive: the chosen monitor switched to the chosen resolution and refresh rate.
Modes switch without restarting.
A saved exclusive mode on a system without it falls back to borderless.
If the saved monitor is gone, the primary monitor is used, or the first one the system lists when it names no primary.
`display.toggle_fullscreen` switches between windowed and borderless (from exclusive, to windowed) at once, without the keep-or-revert dialog, and saves the mode; it works on every screen, also while a menu is open, but not while a text field has focus, and it does nothing while the dialog "Keep these settings?" is showing, since the display is that dialog's to keep or revert (Q215).
The lists of monitors and modes are read again when monitors change.

**Controls.** Up and Down in the page list; Tab to a setting.
On a box with two arrows, Left and Right change the value, Space or Enter steps it forward, and it goes round at its ends.
On a slider, a press on the track or a drag along it sets the whole number whose place on the track is nearest to the pointer, the lowest number at the left end and the highest at the right; Left and Right change the number by 1, again and again while the key is held, and stop at the ends; Space and Enter do nothing there (A183).
The frame-rate cap's slider has "Off" as its left end, one place below 30.
No number setting has a step of its own: before A183 the percentages moved in steps of 1 and the other numbers in steps of 10 (Q119).
Enter on Reset (then confirm), Apply or Back; Escape is Back.

### 10.10 Escape menu

Opens over Ban, Build (also while waiting for plans), Battle and Result.
The game stays visible, dimmed, behind it.

**Contents.** The Units icon at the top right of the menu, beside its heading (section 10.15); Resume, Settings, Send feedback, Surrender, Leave match; and a status line.
In an online match: "Ban timer still running: 0:12", "Build timer still running: 0:31", "Waiting for the other player" (also on the Result screen while the countdown has not started or the host's phase is awaited, and while the revealed bans are shown), "The battle continues" or "Next round in 0:03".
Against the AI and in a replay: "Paused" (Q204).
In a replay the menu offers Resume, Settings, Send feedback and "Leave replay" (section 13.3); "Leave replay" returns at once to the Replays screen, with that match chosen, or to the main menu for a replay started with `--replay`, and asks nothing, since leaving a replay loses nothing (Q217; A133).

**States.** Confirming: Surrender asks "Surrender? You will lose this match." and Leave match asks "Leave? You will lose this match.", or only "Leave the match?" when leaving no longer costs the match (the other player is gone, or the round on the Result screen already settled it; R7.21); each has its action and Cancel, with focus on Cancel.
On the Result screen Surrender is disabled, with the note "Not available on the Result screen", or, with the debug tools on, "The round is being confirmed" (R7.21; Q203).
Wherever Surrender is disabled, a note says why, and a surrender confirmed just after it stopped being allowed is not sent (Q204).
If the match reaches Game over while the menu is open, the menu and any confirmation close; an open settings screen stays open, and its Back then leads to Game over.
In general, Back from the settings leads to whatever screen the session is on at that moment (the match after the host started it, the lobby after a rematch), through the escape menu only if the match screen it was opened over is still a match screen.

**Controls.** Resume (Escape, or Enter on the button) returns to the screen underneath with focus where it was.
Settings opens Settings; Back returns here.
Send feedback opens the Feedback screen with this match's files (section 10.14); Cancel or Done returns here, by the same rules as Back from Settings.
The Units icon, the last stop of the menu's Tab order, opens the Units guide over the menu; closing it returns here.
Surrender, after confirming, sends the surrender, and every player sees Game over (UN13).
Leave match, after confirming, surrenders where R7.21 says so and returns to the main menu.

### 10.11 Chat

In the lobby and on every screen of an online match (NE7); there is no chat against the AI.
On the screens of a match it has two states, closed and open; the lobby has neither, only a docked panel of its own (Q111).
Chat is hidden while the settings or the escape menu is open (Q110).

- **Closed** (match screens): new messages appear at the lower left of the arena view, on the Build screen to the right of the shop, clear of it (A158), each as swatch, name and text, at most the 5 newest at a time; each stays for 8 s and then fades out over 1 s (Q108; with reduced motion they disappear without fading).
- **Open** (match screens): a panel 480 points wide with the players of the match (swatch, name and, for every other player, a Mute button), the last 50 messages (8 lines show before the list scrolls, Q108; the Up and Down keys or the wheel scroll them) and the input field, named "Message" (Q110).
  `chat.open` (T by default, and rebindable like every action), the Enter key while no control of the interface has keyboard focus, or a click on the chat area, opens the panel with focus in the input field (Q75).
  Enter sends the text and closes the panel (with an empty field it only closes); Escape closes it without sending; Tab moves between the field, the list and the Mute buttons.
  The field accepts 200 characters and shows the count from 180 on.
- **In the lobby:** a panel with the same content as the open one, the same 480 points wide, is always shown, docked at the right of the lobby beside its other contents, as the lobby mockup draws it; it does not dim or cover the rest of the lobby, whose controls stay usable, and the lobby has no closed state, so no lines appear at its lower left.
  `chat.open`, or the Enter key while no control of the interface has keyboard focus, moves keyboard focus to the field instead of opening anything.
  In the field, Enter sends the text and the panel stays as it is, with focus in the field (with an empty field nothing is sent); Escape gives focus back to the control that had it before, or to none, and neither closes the panel nor leaves the lobby.
  The panel's list, Mute buttons and field are stops in the lobby's own Tab order (Q111).

The Mute button is an icon button showing a speaker, with the tooltip "Mute NAME" or "Unmute NAME".
While that player is muted it stays drawn pressed in (section 10.1), its speaker is drawn in the warning colour, and the speaker carries a slash, so the state does not rest on colour (W4).
A muted player's messages are not shown and their name is marked "muted".
A mute lasts as long as the session with that player (the lobby, the match and its rematches) and is not saved.
On the host it ends when that player leaves; the other clients know a seat only by its name, so on them it ends when the seat empties, when another name sits in it, or when the player is gone from the match; a rematch keeps it (Q177).
Rules of delivery: R7.15.

### 10.12 Camera

The camera is a small value in the `camera` crate, in floats, entirely outside the simulation (CA4).
It is modelled as an orbit about a **focus point** on the ground (CA5): the camera looks at the focus point from a distance, with a rotation about the vertical axis and a tilt.
In the first milestone the tilt is fixed at straight down.
[Later: tilt as a setting.]

- **The view.** The camera works in the arena view: the rectangle of the window that the screen's docked panels leave free, which `ui` reports each frame (the whole window when nothing is docked).
  A panel that floats over the arena, as the Build screen's pack panel does, leaves it unchanged (Q146).
  "The view" below means this rectangle.
  The focus point is drawn at its centre.
  A view of zero width or height (a minimised window) leaves the camera unchanged for that frame.
- **Value.** Focus (x, y in world units); view height (how many world units the height of the view shows); rotation (an angle; a positive angle turns the field counter-clockwise on the screen); each of these with a current value and a target value.
  And tilt, a field that is always 0 (straight down) in the first milestone.
- **Projection.** World to screen and screen to world are two pure functions of the value and the view rectangle, used by drawing, picking and the drag box alike.
  Pan directions are taken from this transform, never written by hand (legacy lesson 16).
- **Fit heights.** The arena fit is the smallest view height at which the whole arena, at the seat's starting rotation, fits in the view with a margin of 5% of the view's width at the left and right and 5% of its height at the top and bottom.
  The zone fit is the same for the local player's deploy zone.
  Both are computed again whenever the view rectangle changes (a resized window, a different screen); the view height itself is kept, and only clamped to the limits below.
  Each frame the limits are worked out from that frame's view and clamp both the current and the target view height; a view height clamped by a smaller view is not restored when the view grows back.
- **Start.** When a match starts (and when a replay starts): focus = the centre of the local player's deploy zone; rotation = the seat's starting direction (section 12.5), so the player's own half is at the bottom; view height = the zone fit.
  `session` reports the start of a match with a presentation event of its own.
  The camera is not reset between rounds.
  `camera.recentre` shows the whole field: focus = the centre of the arena, view height = the arena fit, rotation unchanged.
- **Whose the mouse is (A123).** The wheel and the middle and right buttons act on the camera only while the cursor is on the arena view and nothing of the interface covers that point: a floating panel, card, chart or dialog, or a panel of a screen drawn over the arena such as the Build screen's info box.
  Over those the wheel scrolls what is under the cursor, where it scrolls, and the buttons do nothing to the camera.
  On the Build screen a press and release of the right or the middle button without a drag is also a click, which acts on the selection or on grabbed packs (section 10.5, "The right and the middle click"; brief B0.23); the camera treats the press as the start of a drag all the same.
  A drag that started on open arena goes on when the cursor passes over the interface.
- **Zoom (CA2).** Each wheel notch or `camera.zoom_in` / `camera.zoom_out` press multiplies the target view height by 4/5 or 5/4 (raised to the zoom speed setting).
  A zoom key steps at once when pressed and, held, repeats 8 times a second; holding both zoom keys cancels out; on a touchpad, 40 pixels of scrolling count as one notch.
  The focus point does not move, so the ground at the centre of the view stays fixed while zooming; zoom is never towards the cursor.
  The target stays between the arena fit / 10 and 3 x the arena fit (A139), so a player can stand as far back as suits them, and a single unit fills more of the view.
- **Pan by keys (CA1).** While pan actions are held, the target focus moves along the screen's right or up direction (from the transform; two directions together are normalised to the same speed) at 0.8 x the current view height (as it is at the start of the frame) per second, times the pan speed setting, so the ground moves at the same apparent speed at every zoom and rotation.
  Edge scrolling, when on, does the same while the cursor is inside the window and within 8 logical pixels of its edge (8 included).
  A key and the edge pushing the same way pan at one speed, not two (Q76).
- **Pan by dragging (CA1).** While the middle button or the right button is held (A123), the two alike, the point of ground that was under the cursor when it was pressed stays under the cursor: both the current and the target focus are set directly, with no easing.
  The bounds below still hold: at a bound the focus stops, and the grabbed point slips from the cursor until the drag comes back.
  The focus is solved after rotation and view height have eased, so the point stays under the cursor even while the camera turns or zooms during a drag.
  Key and edge panning are ignored while dragging (Q76).
  With both buttons held, the drag lasts until both are released, and the grabbed point stays the one of the first press.
- **Rotation.** While `camera.rotate_left` is held the target rotation increases, and while `camera.rotate_right` is held it decreases, at the rotation speed setting, about the focus point.
  `camera.reset_rotation` sets the target back to the seat's starting direction, by the shorter way round, measured from the current rotation.
- **Easing.** Each frame, every current value moves towards its target by the fraction 1 - exp(-dt / tau), with dt the real time since the last frame (a negative time step counts as 0) and tau = (the easing setting) / 3; with easing 0, or with reduced motion on, current = target at once (W5).
  Because it uses real elapsed time, it is independent of the frame rate and of the simulation rate (CA3).
  Within a frame, held actions move the targets first and the current values ease afterwards.
  The test of this, with the default settings and a view height at the arena fit: a run advances in frames of 1/30 s or of 1/144 s, with one shorter last frame where a sample time is not a whole number of frames.
  After a single zoom-in notch, the current view height at 0.1 s, 0.2 s and 0.5 s differs by less than 0.1% of the view height between the two runs; after one second of a held pan, the focus differs by less than 1% of the view height.
- **Bounds.** The target focus is kept inside the arena rectangle grown by 20% of its size on each side.
- **Blocked by menus.** No camera action is processed while a menu, dialog or text field has the input (W6).

### 10.13 Scale and layout

The interface is laid out in points.
One point is one logical pixel (a physical pixel times the operating system's scale factor) times the interface scale setting, which runs from 75% to 150% (W10; A156).
Body text is 16 points, small text 13, headings 22; the interface uses the interface library's built-in fonts.
Buttons and fields are 32 points high, and everything that can be clicked is at least 24 points on each side (Q109).
Every screen keeps all controls visible and usable at every scale from 75% to 150% in a window of 1,280 x 720 logical pixels and larger; where a list does not fit (the shop, the tech cards, the key list, the settings) it scrolls, by wheel and by arrow keys, and panels may become narrower but never overlap.
The wheel belongs to what is under the cursor: a panel, list or chart that scrolls takes it, also where it floats over the arena, and the camera does not zoom there; nor does it over the Build screen's info box, which does not scroll (section 10.12; A123).
The arena view takes the space the docked panels leave.
Units are drawn at their true size, and never with a radius under 3 pixels: a unit whose radius would be drawn smaller is drawn with a radius of 3 pixels, on the Build screen and in battle, so a far zoom still shows each unit and its level outline (treemom, A189, which brings back the trial that A138 dropped).
Nothing else enlarges them, and the larger drawing changes nothing about where a unit is or what it hits.

### 10.14 Feedback

The Feedback screen (brief B0.4, B0.5, B0.19; decision A200).
It holds three forms: "Your experience", about enjoyment, feel and what the player would like changed; "Balance and units"; and "Report a problem" (Q434, Q435).
It saves one feedback file (section 13.10), and with Send the game uploads that file to its own service (R18.15), on that press and never otherwise (Q432, Q433; R18.19).
A player can instead save only and send the file another way: on a new issue of the game's public GitHub repository, which the form opens in the system's browser filled in with the form's codes, or by hand, the way the build's instructions say, for example attached to an email or a message (Q226, B0.5).
It opens from the main menu, the escape menu and Game over, with the button "Send feedback", and with `feedback.open` (F8 by default) on every screen while no text field has focus and no dialog is showing (Q229).
Like Settings, opened inside a match it leaves the match running underneath and nothing on it can change the match; chat is hidden while it is open; and Cancel or Done leads back where it was opened, by the rules of section 10.10 for Back from Settings.

**Contents.** The heading "Feedback" and under it the line "Send uploads your answers and the files you tick to the game's developers. Nothing is sent until you press Send."
Then the control "Form", a group of three choices and one stop: "Your experience", which the screen opens on, "Balance and units" and "Report a problem" (Q434).
From the crash offer of section 10.2 the screen opens on "Report a problem".
Each form keeps its own answers while the screen is open, and changing the form shows the other's.
Under it stand the chosen form's controls, each one stop in the Tab order, in the order of its table; then Send, "Save only" and Cancel, and a message line.

**Your experience (Q435).**

| Control | Contents | Written as |
| --- | --- | --- |
| Ratings | headed "How was it? (optional)": six rows, "Fun" `fun`, "Feel" `feel`, "Balance" `balance`, "Interface" `interface`, "Look" `look`, "Performance" `performance`, each a row of choices 1 to 5 (1 "Poor", 5 "Great", the number shown on each) and "Skip" (`null`), which every row starts on; each row is one stop | `ratings` |
| "What did you enjoy?" | a text field of several lines, up to 500 characters | `enjoyed` |
| "What frustrated or confused you?" | text, up to 500 characters | `frustrated` |
| "Anything specific about the game, the interface, balance or bugs?" | text, up to 1,000 characters | `details` |
| "What would you like added or changed?" | text, up to 500 characters | `wanted` |
| Attach | the boxes described under "Attach" below | `files`, `settings` |

Each text shows its count from 50 characters before its limit, and the line "Please write no names, addresses or other personal details." stands once, under the first.
The form's `kind` is `EXP`, its `screen` the screen it was opened over, by the rule of Where below, and `severity` and `repeats` are `null`.

**Balance and units (Q434).**

| Control | Contents | Written as |
| --- | --- | --- |
| "Which units felt too strong?" | one check box per kind, in the order of section 12.1, each with the kind's shape and name, in three columns | `too_strong` |
| "Which units felt too weak?" | the same boxes | `too_weak` |
| "Why? Which matchups?" | text, up to 1,000 characters | `details` |
| "What would you change?" | text, up to 500 characters | `wanted` |
| Attach | as on the experience form | `files`, `settings` |

A kind may be ticked in both groups.
A group of boxes is one stop: the arrow keys move between its boxes and Space or Enter ticks.
The texts show their counts and the line about personal details as on the experience form.
The form's `kind` is `BAL`, its `screen` the screen it was opened over, `severity` and `repeats` are `null`, and its ratings all `null`.

**Report a problem (Q228, B0.5).**

| Control | Choices, with the code written to the file | Default |
| --- | --- | --- |
| About | "Bug" `BUG`, "Crash or freeze" `CRASH`, "Connection or results" `NET`, "Slow or stuttering" `PERF` | none chosen; "Crash or freeze" from the crash offer |
| How bad | "Can't play" `sev1`, "Wrong, but I can play" `sev2`, "A problem with a way round" `sev3`, "Only looks wrong" `sev4`, "Not sure" (`null`) | "Not sure" |
| Where | "Main menu" `main_menu`, "Lobby" `lobby`, "Draft/ban" `draft_ban`, "Build" `build`, "Battle" `battle`, "Round result" `result`, "Game over" `game_over`, "Settings" `settings`, "Replay" `replay`, "Somewhere else" `other`, "The whole game" `all` | the screen it was opened over (under the escape menu, the screen beneath it; the Reveal wait is `build`); `other` from the crash offer |
| How often | "Every time" `always`, "Sometimes" `sometimes`, "Once" `once`, "Not tried again" `not_tried` | "Not tried again" |
| "What happened" | a text field of several lines, up to 1,000 characters, with the count shown from 900 on; under it, "Please write no names, addresses or other personal details."; written as `details` | empty |
| "What you expected" | up to 500 characters, the count from 450; written as `wanted` | empty |
| Attach | the boxes described under "Attach" below | below |

The form's `kind` is the About choice, its ratings are all `null`, and `enjoyed` and `frustrated` are `""`.
The five feedback choices About once held (`BAL`, `FEEL`, `UX`, `IDEA`, `GEN`) are no longer on the screen; `mech-harness feedback` still reads a file that holds them (section 13.10).

**Attach.** One check box per file offered (below), labelled with its kind ("Event log", "Diagnostics log", "Match file", "Mismatch report"), its file name and its size in KB rounded up; then "Settings (without your name)".
With no file to offer, the group shows only the settings box and the line "No logs to attach."
The ticks are one set, shared by the three forms.
On the problem form every box starts ticked, except a diagnostics log that holds network addresses (section 13.2), which is unticked and carries the words "Holds network addresses" on every form (Q227).
On the experience and balance forms the match file and the settings box start ticked, and every log and mismatch report unticked.
Until the player changes a tick, the ticks are those the form shown starts with; from the first change on they stay as they are, whichever form is shown (P60.4).

**Which files are offered.** The match is the one the form was opened in (from a match screen, its escape menu or its Game over) or the one being replayed; from the main menu it is the newest match file in `matches/`, `matches/kept/` and the player's folders in it (section 10.16) whose start time (section 13.3) is less than 24 hours old, and otherwise none.
A match's file is found by the match ID it holds, whatever its name.
Offered are: that match file as it stands; the mismatch reports in `reports/` whose names carry the match's 8 digits; and this instance's event and diagnostics files for each UTC day from the match's start to today, or with no match for today and the day before.
From the crash offer the instance and the first day are those of the run that did not close (section 13.1).
Files are listed in that order, logs by date.

**States.**
- Not ready: Send and "Save only" are disabled until the form shown can be sent.
  The experience form can be sent once one rating is given or one text is not empty, and the balance form once one box of its two groups is ticked or one text is not empty; until then the tooltip reads "Answer at least one question first".
  The problem form can be sent once About is chosen; until then the tooltip reads "Choose what this is about first".
- Sending: Send saves the feedback file, the files gathered and written on the worker thread (section 5.3), and then uploads it (R18.15); the message line reads "Sending...", and Send, "Save only" and Cancel are disabled.
- Sent: the message line reads "Sent. Thank you. A copy is saved as FILE.", where FILE is the file name only, and the buttons are replaced by Done, with focus on it.
- Not sent: the message line reads "Could not send it. It is saved as FILE."; the buttons are replaced by "Try again", "Send on GitHub", "Send it myself" and Done, with focus on "Try again".
  "Try again" uploads the same file again, through Sending.
- Too large: a saved file that is over the upload limit once packed (R18.15) is not uploaded.
  The message line reads "Saved as FILE, but it is too large to send. Send it yourself, or untick a log and send again."
  The buttons are Send, "Send on GitHub", "Send it myself" and Done; the form's answers stay and can be changed, and Send saves a new file and sends that (P60.5).
- Saving: "Save only" gathers and writes the file the same way and sends nothing; the message line reads "Saving..." and the three buttons are disabled.
- Saved: the message line reads "Saved as FILE (N KB). How do you want to send it?".
  The buttons are replaced by "Send on GitHub", "Send it myself" and Done, with focus on "Send on GitHub" (B0.5).
- In Not sent, Too large and Saved:
  - "Send on GitHub" carries the line "Opens a public page in your browser. Your GitHub name shows with what you post. Drag FILE into it."
    A file over 25 MB, the most an issue takes, has this button disabled with the note "Too large for a GitHub issue. Send it yourself." (Q226).
  - "Send it myself" carries the line "Shows the file. Send it the way your build's instructions say, for example attached to an email or a message."
  - Either can be pressed, and pressed again; outside Too large the form stays as it is until Done.
- Not saved: the message line reads "The file could not be saved."; nothing is uploaded, the answers stay, and a warn line goes to the diagnostics file (section 13.1).
- Leaving with answers: Cancel, or Escape, when a form holds a choice or some text asks "Discard this feedback?", with Discard and "Keep editing" and focus on "Keep editing", as Settings does.
- No service: a build whose service address is empty (R18.16) shows no Send, and its other button reads Save, as before the upload was built.
  The line under the heading then reads "The game sends nothing. It saves a file, and you choose how to send it." (P60.5).

**Controls.**

| Control | Keys | Leads to |
| --- | --- | --- |
| Form, About, How bad, Where, How often, each Ratings row | arrow keys inside the group (section 10.1) | Chooses |
| The two groups of kinds | arrow keys between the boxes; Space or Enter on a box | Ticks or unticks it |
| Each text | type; Tab leaves the field (Enter starts a new line) | |
| Attach | Space or Enter on a box | Ticks or unticks it |
| Send | Enter | Sending, then Sent, Not sent, Too large or Not saved |
| Save only | Enter | Saving, then Saved or Not saved |
| Try again | Enter | Sending, then Sent or Not sent |
| Cancel | Escape, or Enter on the button | Back to where the form was opened, after the question above when answers were given |
| Send on GitHub | Enter | The system's browser, on a new issue filled in from this file (R18.25). If the browser cannot be started, the message line reads "Could not open the browser." and a diagnostics line is written |
| Send it myself | Enter | The system's file manager, showing the file selected in `feedback/` (section 13.10); if that fails, a diagnostics line is written and nothing else happens, as for "Open data folder" (section 13.1) |
| Done | Escape, or Enter on the button | Back to where the form was opened |

### 10.15 Units

A short guide to every unit kind: its stats, its range against the other kinds and how it is played (Q232); and to every reinforcement card (section 20.10).
It is opened and closed by one icon button, the Units icon, an open book drawn by `ui`, whose tooltip reads "Units".
The icon is on the main menu, in its top right corner (section 10.2), on the escape menu (section 10.10) and at the right end of the Build screen's top bar (section 10.5; Q233).
It shows the same in every place: what it shows comes from the data tables of section 12 and from this section's texts, never from the match, and the stats are each kind's before techs (Q234).

**Contents.** A panel anchored to the window's top right corner, 16 points from each edge, as wide as 1,000 points or the window less 32 points, whichever is less, and as tall as the window less 32 points.
Its header holds two buttons, "Units" and "Cards", the page shown drawn chosen, beside them in small muted text the line "Every kind, before techs" or, on Cards, "Every reinforcement card; one is offered from its first round on", and at its top right the Units icon drawn pressed in (section 10.1), so on the main menu and the Build screen it lies over the icon that opened it.
Below, on the page Units, two columns:
- The list, at the left: the 16 kinds that can be bought in the order of section 12.2, under the headings "Tier 1", "Tier 2" and "Tier 3", each item the kind's shape in the local player's team colour (the first team entry outside a match) and the kind's name.
  A kind banned in the match is listed as any other.
  The chosen kind is drawn as a selected item.
- The chosen kind, at the right, scrolling where it does not fit: the kind's shape and name (as "Artillery"); the line "PACK pack · N units · N gold · tier N"; the kind's one-line summary in body text; its playstyle in small muted text; the heading "Stats" and the stats of the kind's row in section 12.1, one line per stat with its name and value, as the selected-pack panel laid them out before the info box (the guide keeps the names; the icons are the info box's and the shop's): HP, damage, attacks per second, DPS, range, minimum range, projectile speed, move speed, armour, splash radius, barrier radius and barrier HP, of which minimum range, splash radius, barrier radius and barrier HP show each only when not 0 (Q138) and projectile speed only for a kind that is not melee and not the Summoner, attacks per second written with at least one decimal, as "1.0" (section 10.1; Q294), and a damage of 0, the Seeder's and the Summoner's, and its DPS each written as a dash (A159), as are the Summoner's attacks per second; DPS and projectile speed are as the info box writes them (section 10.5; A171, A172), under the names "DPS" and "Projectile speed", so the Sniper's line reads "Projectile speed instant" (R8.11); the heading "Range" with the line "against every kind; the dashed part is too close to fire at", over a bar chart with one row per kind, sorted by range and then by the order of section 12.2, each row the kind's name, a bar as long as its range on one scale from 0 to the longest range, and the number; the chosen kind's bar and name are drawn in the accent colour and the others in the muted colour, and a kind with a minimum range has that part of its bar drawn as a dashed outline without fill, so the chart does not rely on colour (R11.4); then the heading "Techs" and each tech the kind can buy (section 12.3, in the order of its row there), its name followed by its effect text as the selected-pack panel words it.
  For the Summoner, a box with an outline, as wide as the column, stands between its own stats and the heading "Range": in it the Thrall's shape, the words "Each Thrall" and the Thrall's stats, laid out as those above it (R21.13, A238); the Thrall is not in the list and has no row in the chart.
  Last comes the heading "What the stats mean" and, under it, all twelve stats of the table "What a stat means" of section 10.5, in its order, each a line with the stat's name as that table gives it, followed by its text (R18.9, A197).
  The group is the same for every kind and holds all twelve, also those the chosen kind lacks, so every text can be read without a pointer: it scrolls with the right column.
  Each line of the stats under "Stats", its name and its value together, shows that stat's card while the pointer is on it, as a stat's cell does in the info box (section 10.5): the name as a heading and the text.
  A stat line is no stop of the keyboard.
  - Our reading (P58.1): the card stands to the right of the stats, its top level with the line the pointer is on, as wide as a tile's card of the info box, and opens at once.

| Kind | One-line summary (also in the shop's stat block) | Playstyle |
| --- | --- | --- |
| Chaff | A cheap melee swarm: bodies that soak the enemy's big hits. | Eighteen units for 100 gold. A heavy shot that kills one Chaff is mostly wasted, so Chaff in front protect your expensive units. Armour stops their small hits, and splash melts them. |
| Skirmisher | A ranged screen: cheap bodies with modest chip damage. | Twelve light gunners that stand just behind the frontline, adding bodies and damage. Their range is short for a ranged unit, so where you place them matters. Armour shrugs off their hits, and splash melts them. |
| Scout | The fastest unit: fragile, with hard-hitting but slow shots. | Scouts arrive before anything else and punish lone ranged units. They are fragile, so swarms, splash and steady fire take them apart quickly. |
| Sniper | One fragile unit with a huge single shot at extreme range. | A Sniper's shot lands the instant it fires and threatens even armoured targets from 500 away, but it cannot fire at anything closer than 150. Screen it with a frontline or Chaff; two or three behind a line add up fast. A barrier stops its shot, and fast melee and splash are its counters. |
| Striker | The main ranged damage: steady, hard-hitting shots and no armour. | The backbone of a ranged army. Strikers deal the most sustained damage of tier 2, and their large hits cut through armour better than most. With no armour of their own they need a frontline in front of them. |
| Bruiser | Sturdy melee whose splash clears swarms. | Bruisers hold a line, and their splash shreds groups of small units. They hit harder than Sentinels but take less punishment. Cleave makes their splash ignore armour; Charge doubles their first blow after a long run. |
| Sentinel | The wall: the most HP and armour, and little damage. | Put Sentinels in front so the enemy spends its fire on them. Small hits barely scratch them; heavy hits such as Strikers' and Snipers' wear them down. Taunt Aura pulls nearby enemies onto them, and Barrier shields the units behind. |
| Ranger | Long-range laser fire from behind the tanks. | Rangers outrange most units and add up damage over a long fight, best when they hold still (Entrench). Each shot passes through the first unit it hits into the one behind it, at 70% of its damage, and Pierce lets it pass through two more. Armour blunts their moderate hits, so pair them with heavier damage. Keep them behind a frontline. |
| Dragoon | An armoured frontline unit that shoots back. | Dragoons tank like a lighter Sentinel and still fire at medium range. Their armour makes them strong against moderate ranged fire such as Rangers'; heavy hits and Snipers are their problem. Fortify makes them tougher still. |
| Berserker | Melee that attacks faster the more it is hurt. | Berserkers grow more dangerous as they lose HP and are fastest close to death. Send them into the enemy's line: Lifesteal keeps them going, Unstoppable catches units that run, and Death Throes punishes enemies that kill them up close. |
| Interceptor | Shoots down rockets; otherwise a moderate ranged unit. | Interceptors are the answer to Artillery: they shoot its rockets out of the air. Against an army without rockets they are an ordinary ranged unit. Each rocket one shoots down makes its next shot at a rocket less sure, by 20 points down to 20%, and a rocket it misses flies on. Flak Burst turns a downed rocket against the units around where it fell. |
| Echo | A slow shot that bursts over an area. | Clears swarms from behind a front line. Fast units that reach it win. |
| Seeder | Lays ground that slows, burns or freezes; deals no damage itself. | It fights from the middle of your army, ahead of your long-range units and behind your front line. Its ground acts on everyone standing in it, your own units too, so mind where your melee fights. |
| Artillery | Slow rockets with a large splash: crushes clumps, helpless up close. | Artillery wrecks swarms and packed armies from far away, but cannot fire at anything closer than 150. Keep it well back behind a frontline. Fast melee that closes the gap, and Interceptors, are its counters. |
| Shield | Projects a barrier that stops shots aimed at the units inside it. | A Shield's barrier absorbs bullets, lasers, rockets and Sniper shots until its barrier HP runs out, which makes it the counter to ranged armies. Melee walks straight through the barrier, and steady fire drains it. Fortress Mode turns it into a huge anchor that never moves. |
| Summoner | Summons four fighters at once, and four more every seven seconds. | Stands behind the line and grows an army the longer the battle lasts. It cannot fight for itself, so anything that reaches it kills it. Its techs choose what its Thralls are for. |

**States.**
- Closed: only the icon shows.
- Open: the guide is over the screen that opened it, which is drawn as it is but takes no key, click or wheel while the guide is open (W6), and keeps running: a timer runs on, and in an online match a phase can end.
  The first time the guide opens in a run, the chosen kind is Chaff, the first of the list; after that it opens on the kind last chosen, until the game closes (Q232).
- Closed by the screen: the guide closes with what opened it, and focus goes where that screen puts it.
  Opened from the escape menu it closes when the escape menu closes; opened from the Build screen it closes when the session's place leaves Build (the battle starts) or the escape menu opens (Q233).

**Controls.**

| Control | Mouse | Keys |
| --- | --- | --- |
| Open | click the Units icon | Tab to the icon, Enter |
| Choose a page | click "Units" or "Cards" | Tab to the buttons, Left and Right |
| Choose a kind | click it in the list | arrow keys in the list (section 10.1) |
| Scroll the chosen kind | wheel over it, or its scroll bar | Up and Down while the right column has focus |
| Close | click the pressed icon at the panel's top right | Escape, or Enter on the pressed icon |

The panel's Tab order is the pressed icon, the page buttons, the list, then the right column; Tab stays inside it (section 10.1), and focus starts on the list, on the chosen kind.
Closing returns focus to the icon that opened the guide (R11.6).

### 10.16 Replays

The recorded matches, to watch in the game (A133).
Opened with Replays on the main menu.

**Contents.** The heading "Replays"; under it the line "Matches you saved stay until you delete them; the 20 newest of the others are kept."; a list in two groups, "Saved" (the match files in `matches/kept/`) and then "Recent" (those in `matches/`), each newest first by start time (section 13.3), equal ones by file name, each group with the column headings Played, Mode, Players, Rounds and Result, and in Saved the player's folders (below); a message line under the list, empty unless an action failed; the buttons Watch, Save, Open data folder and Back.
A group with no files shows "No saved matches yet." or "No recent matches yet." in place of its rows.
The files are read on `game`'s worker thread (section 5.3) when the screen opens and after Save; until they are read the list shows "Reading matches...".

Each row is one match file, whatever its name: a file the player renamed stays in the list as long as its name ends in `.mgm` (section 13.3; A236).
- **Played:** the match's start time (section 13.3), in the computer's local time, as "13 Dec 2026, 14:05" (English month abbreviation, 24-hour clock).
- **Mode:** "Duel", "Duel against the AI" (a duel with an AI seat), "Free-for-all" or "Round robin", from the file's `layout`.
- **Players:** in a duel the two seats' names in slot order, as "Kestrel vs Halcyon"; a seat whose name is empty reads "Player" and its slot number plus 1 (section 10.1).
  In a larger match, "4 players" or "8 players".
- **Rounds:** how many rounds the file holds, as "6 rounds" or "1 round".
  For a match that started from a situation in a later round (section 13.11) which rounds they are, as "Rounds 3 to 6" or "Round 3", so that it does not look like a match with rounds missing (Q482).
- **Result:** "NAME won" (in a duel the player of the winning team; in a larger match the player placed first), "Draw", "Not finished" (`outcome` 0) or "Could not be completed" (`outcome` 3, and also `outcome` 1 when no player of the winning team can be found).
- A file whose `game_version` is not this game's is a disabled row (section 10.1): Played as above, Result "Made by version N: cannot be watched" with the version it names, the other columns empty.
  A file that cannot be read at all is a disabled row with Played and the Result "Cannot be read".
  Disabled rows cannot be chosen.

**The player's folders (A246).** A player may sort saved matches into folders made inside `matches/kept/`.
Each folder there that holds a match file is a part of the group Saved, after the files that are in no folder: the folder's name in strong text, on one line, cut with an ellipsis where it does not fit, then its rows, ordered as in any group.
The folders are in the order of their names, letter case aside.
A folder inside such a folder is not looked into, nor is a link to a folder, nor a folder in `matches/` other than `kept/`; a folder whose name is not text is left out.
A row's name for assistive technology ends with its folder's name.
"No saved matches yet." shows only when no folder holds a match file either; when only folders do, they follow the column headings.
Watch works on these rows as on any; Save is disabled, as for every Saved match.

**States.**
- Default: the first row from the top that can be chosen is chosen, so Saved comes before Recent, and focus is on the list.
  With no row that can be chosen, Watch and Save are disabled and focus is on Back.
- Back from a replay started here: the match watched is chosen and focus is on the list.
- A Saved match chosen: Save is disabled.
- Watch failed (the file was moved or changed since the list was read): the message line reads "That match file could not be read." and the list is read again.
  A replay that stops on an unreadable part (section 13.3) returns here with the same line.
- Save failed, or a file of that name is already in `matches/kept/`: the message line reads "That match could not be saved." and nothing is overwritten.
- The message line is cleared when the screen is opened from the main menu, and by Watch and Save.
  The list is read again when the screen is opened from the main menu, after a Watch that failed and after Save, not on the way back from a replay; the chosen match is kept by its folder and file name, or by its file name alone when it is no longer in that folder.

**Controls.**

| Control | Keys | Leads to |
| --- | --- | --- |
| Choose a match | click a row; Up and Down in the list | The row is chosen |
| Watch (also Enter, or a double click, on a row) | Enter | The replay of the chosen file (section 13.3); after it, back here |
| Save (a Recent match chosen) | Enter | Moves the file to `matches/kept/` under the same name, as "Save match file" on Game over keeps a match, and writes `match_file_saved` (section 13.3); the match moves to Saved and stays chosen |
| Open data folder | Enter | The system's file manager on the data folder, as on the Logging page (section 10.9) |
| Back | Escape, or Enter on the button | The main menu, focus on Replays |

The Tab order is the list, Watch, Save, Open data folder, Back.
Nothing on this screen deletes a file: a player deletes one from the data folder.

### 10.17 The tutorial

A guided match against the AI (UI26; Q438, A201), started with Tutorial on the main menu or "Play the tutorial" on its offer line (section 10.2).
treemom: "about time for a simple tutorial in the next major build, i think".

**It is a real match.**
- The tutorial is a match against the AI on the duel layout, with the settings a lobby against the AI starts with (section 4.4) whatever the settings file remembers: no walls, no draft, the build timer at No limit.
  One setting differs: reinforcement cards are off (R20.1).
  No step explains them, and from round 2 their offer stood over the enemy's side that step 10 points at; a step about cards is left for a later build (our choice in the review of 0.7.0, not treemom's, and hers to change).
  It opens on Build 1; no lobby is shown, and the remembered match settings and the remembered AI level (section 12.11) are neither used nor written.
- The opponent is an AI at Easy (section 8.12), set by `game` and not by a lobby.
- Its `match_id` is fixed, a constant of `game`: the 16 bytes of the text `mgd-tutorial-001`.
  `session` draws a match ID from the random source it was handed (R5.3), and for this match `game` hands it those bytes.
  The AI's plan of round 1 is then the same every time on one game version (R8.31); later rounds differ with the battles, whose seeds take the player's nonce (R7.10), so no step's text or condition depends on what the opponent fields.
- Nothing in `sim`, `session` or the protocol knows the match is a tutorial: every rule holds, the escape menu pauses and leaves as in any match against the AI, the match file is written, and it replays as any match.
  Each run of the tutorial writes a match file of its own, named by its own start time, although every run has the same match ID (section 13.3; P61.10).
- The tutorial is not offered inside a replay, and a replay of the tutorial's match file shows no coach: the coach belongs to the match `game` started as the tutorial, not to the match ID.

**The coach.** A panel 320 points wide in the upper left corner of the arena view, 10 points from its edges, over the field and its marks and under the info box.
- **Contents.** "Tutorial · step k of 14" in small muted text; the step's text, at normal size, wrapped inside the panel, which is as high as its contents: at 100% the longest texts take four lines, not the three of R18.22 (P61.3); on a checklist step, its rows; the buttons "Skip step" and "Leave tutorial".
  On steps 1 and 14, which only the button ends, and on a checklist step once its rows are done, "Skip step" reads "Next" and is filled in the accent colour, as the primary button is.
- **Checklists (treemom, brief B0.23).** Steps 2, 4 and 5 list things to try, a row each, under the step's text: a box 14 points square, empty until the row is done and then holding a tick, and the row's text beside it, wrapped.
  A row is done when the player does what it names while the step shows, with no menu, dialog or guide over the screen, and what was done took effect; once done it stays done.
  The rows can be done in any order.
  A row whose text ends "(optional)" need not be done.
  To assistive technology a row is a check box, checked or not, that cannot be operated; it is no stop in the Tab order.
  A checklist step is never passed over as already met.
  When every row that is not optional is done the step does not end by itself: the button reads "Next", and the player presses it when ready, so the last tick is seen and the optional rows can still be tried (treemom: "allow the checklists to be done in any order, just show the player the checklist and check things off when they're completed. when all required actions are completed, propose a next step button."; brief B0.23; P61.16).
  A checklist that is done also ends with its screen: a player who locks in without pressing "Next" is not shown it again.
- **The highlight.** The control or area the step is about carries an outline 2 points wide in the focus ring colour (section 12.12), drawn 3 points outside it.
  With reduced motion off it fades between full and half opacity once a second; with reduced motion on it stays at full opacity.
  Where the bar or the view the target stands in ends less than 5 points from it, the outline is drawn at that edge, so it shows whole: an area of the field is cut at the arena view's edges.
  A target that is not on screen, such as the info box while no pack is selected, carries no highlight; no highlight is drawn while a menu, a dialog or the Units guide is open over the screen (P61.8).
- **How a step ends.** A step ends when its condition is met by what the player does, or by "Skip step"; nothing else is blocked, so a player may do anything the screen allows at any step.
  A step whose condition is already met when it is reached is passed over.
  A condition is read as a state of the build phase wherever it can be, as the table says; steps 2, 4, 5, 6, 8, 10 and 11 count only what happens while their step shows, and their seconds do not run while a menu, a dialog or the Units guide is open over the screen (P61.2).
- **The selection.** Buying a pack selects it; when step 4 first shows, whatever is selected is deselected and a grab or drag under way is dropped, so the step starts with no pack selected (treemom: "when the next tool tip comes up, automatically de-select the unit"; brief B0.23; P61.11).
  The same happens when step 6 first shows, whose text asks the player to select a pack: a box grab in step 5 leaves packs selected, and the step would end by itself (P61.15).
  And when step 10 first shows, which an enemy pack still selected from an earlier round would end at once.
  No other step changes the selection: a pack the player selected stays selected when step 11 comes up, and counts for it.
- **A step waits for its screen.** While the step reached belongs to another screen, or to a later round, neither the panel nor a highlight is shown, and the step stays as it is.
  A round in the table is the first round the step shows in, so a step never lapses: a player who locks in during step 6 sees step 6 again in the next build phase (P61.1).
  Only steps 4, 5, 7, 8, 9 and 13, and a checklist that is done, end with their screen, once they have shown: the build phase is over, the battle has ended, the Round result has closed.
  Steps 4 and 5 are among them because the packs of an earlier round cannot be moved (R8.27): shown again in a later round they could have no pack to grab, so the build phase after the one they showed in starts at the step after them (P61.12).
- **Leave tutorial** asks "Leave the tutorial?" with Leave and "Keep playing" (section 10.1, "Dialogs": focus on "Keep playing", which Escape answers), and Leave leads to the main menu as the escape menu's "Leave match" does.
  While the question is asked the match is paused, as it is under the escape menu against the AI (section 10.10); "Keep playing" resumes it (P61.14).
- **Keyboard.** The panel is one stop in the Tab order: Left and Right move between its two buttons and Enter presses.
  On the Build screen it comes after the field and the info box and before the toolbar (section 10.5); on the Battle and Round result screens it is the last stop (P61.6).
  When the panel goes away while one of its buttons has focus, as after "Skip step" on a step after which the coach waits or "Next" on step 14, focus is not left on nothing (section 10.1, "Focus"; A155): on the Build screen it goes to the field, on the Battle screen to the speed control, on the button of the player's own choice, and on the Round result to Continue (P61.13).
- **With the screen's own panels.** The info box is drawn over the coach where a small window makes them meet, and so is the Round result's panel (P61.6).
  In a round with an offer of reinforcement cards the coach stands below the offer or its tab (section 20.10).
- After step 14 the coach panel is gone and the match goes on as any other.
  Game over shows no coach (section 10.8).

**The steps.** The texts are in the text table; the wording is ours, for treemom to read.
Steps 2 to 5 and 11 are as treemom asked on 2026-12-22 (brief B0.23; our readings are in the decision note of that day on the tutorial).

| # | Screen | Text | Highlight | Ends when |
| --- | --- | --- | --- | --- |
| 1 | Build, from round 1 | "Two armies fight on their own. You choose what to field and where it stands. The first to run out of life points loses." | every player's life points in the top bar | "Next" is pressed |
| 2 | Build | "Try the camera.", and the rows of the camera checklist | none | "Next" is pressed, which the button reads once each row that can be done is done |
| 3 | Build | "Buy 3 packs of Chaff. You can deploy 3 packs each round, and a deployment you do not use is lost, so aim to use them all." | the shop's Chaff item and "Packs k / m" in the toolbar | the player can buy no pack: the round's packs are bought, or no kind is affordable, or none has room (R8.25) |
| 4 | Build | "Handle your packs.", and the rows of the packs checklist | the local player's deploy zone | "Next" is pressed, which the button reads once each row that is not optional is done, or the build phase the step showed in is over |
| 5 | Build | "Handle several, and turn them.", and the rows of the second packs checklist | the local player's deploy zone | "Next" is pressed, which the button reads once both rows are done, or the build phase the step showed in is over |
| 6 | Build | "Select a pack. The box shows its stats; point at one to see what it means. The dashed circle is its range." | the info box | while the step shows, a pack has been selected for 3 seconds, or a stat card of the info box was shown (section 10.5) |
| 7 | Build | "Lock in when you are ready. The battle starts when both sides have." | Lock in | the plan is locked in |
| 8 | Battle | "The battle runs by itself. The buttons at the lower right set its speed." | none | the step has shown for 10 seconds, or the battle ends |
| 9 | Round result | "The loser pays life points for the enemy units left standing, by their value. Units you bought stay for the whole match." | the players' life point lines | Continue is pressed, or the Round result closes |
| 10 | Build, from round 2 | "You can now see what the enemy fielded. Click one of their packs to inspect it. The book in the corner explains every unit." | the opponent's deploy zone | while the step shows, an enemy pack is selected, or the Units guide is opened |
| 11 | Build, from round 2 | "Select one of your packs. The arrow points at the enemy it will head for when the battle starts." | the local player's deploy zone | while the step shows, one of the player's own packs has been selected for 2 seconds while an enemy pack stands on the field |
| 12 | Build, from round 2 | "Techs improve every unit of one kind. Select one of your packs and buy a tech from its box." | the info box's tiles | the player owns a tech, this phase's purchases included |
| 13 | Build, from round 3 | "Units earn experience from kills. When a pack shows a green arrow, it can level up: its HP, damage and armour rise by the kind's own again." | the first of the player's packs, in purchase order, that can level, or else none | one of the player's packs is above level 1, this phase's levels included, or the plan is locked in |
| 14 | Build | "That is everything. Play the match out, or leave when you like." | none | "Next" is pressed |

The numbers of step 3 are the match's packs per round (section 4.4), 3 in the tutorial; three packs of Chaff cost the 300 gold of round 1.
treemom: "have the player buy chaff, as it will allow them to use all their deploys turn 1. it is important the player understands that deployments are a valuable resource, and they should strive to spend them all each turn."
The step counts packs of any kind, since nothing is blocked.

**The camera checklist (step 2).**

| Row | Done when |
| --- | --- |
| "Move: W A S D" | a pan action is held (`camera.pan_up`, `camera.pan_down`, `camera.pan_left`, `camera.pan_right`) and the camera takes it |
| "Move: drag with the right button" | a drag of the right or the middle button on the arena has moved the cursor 6 logical pixels or more from where it was pressed |
| "Zoom: mouse wheel" | the camera takes a wheel notch, or a press of `camera.zoom_in` or `camera.zoom_out` |
| "Turn: Q and E" | `camera.rotate_left` or `camera.rotate_right` is held and the camera takes it |
| "Whole field: Space" | `camera.recentre` is pressed |

What ticks a row is what `game` gave the camera that frame (section 10.12), so a key pressed while a text box has the keyboard, or a wheel turned over a panel, ticks nothing.
The keys named are the ones bound at that moment (section 12.10), the first binding of each action, in the order up, left, down, right and left, right; two keys read "Q and E".
A row whose actions have no key at all reads "unbound" in place of the keys, and does not hold the step: "Next" comes when every other row is done (P61.7).
The right button and the wheel cannot be rebound.

**The packs checklist (step 4).**

| Row | Done when |
| --- | --- |
| "Click a pack: select it" | a left click on a pack that was not selected selects it, Shift held or not |
| "Right click: deselect" | a right click clears a selection (section 10.5) |
| "Click a selected pack: grab it" | a click on a selected pack grabs packs |
| "Click again: place it" | the click or release that ends a grab places the packs, or leaves them where they were with an offset of 0; a spot where the move is refused does not count |
| "Right click while grabbing: put it back (optional)" | a right click or Escape puts grabbed packs back |
| "Hold and drag a pack: drop it elsewhere (optional)" | a drag with the left button held ends with the packs moved |

The rows are in the order a player can do them in: a pack is selected before it can be deselected.
A drag does not tick the first row, and Escape or a click on empty ground does not tick the second: each row teaches its own control.

**The second packs checklist (step 5).**

| Row | Done when |
| --- | --- |
| "While grabbing or dragging a pack, press R or middle click: turn it" | grabbed or dragged packs are turned, by `build.rotate`, by the toolbar or by a middle click, and the plan accepts it |
| "Drag a box around packs: grab them all" | a drag box grabs at least one pack |

The key named is the one bound to `build.rotate` at that moment; with none bound the row reads "While grabbing or dragging a pack, middle click: turn it" (P61.7).

**The arrow (step 11).** treemom: "a selected unit will draw an aggression arrow to its intended target during build phase, indicating where its units will head at the start of the round."
The arrow is the focus line of section 10.5 (UI17), from a selected pack to each enemy pack its units target first.
One is drawn only while an enemy pack is shown, which is from round 2 on; so the step stands after step 10, and its seconds run only while an enemy pack stands on the field.

**The setting.** `tutorial_seen` (section 12.11) is set by "Not now" on the offer line, when step 14 is reached, which is the tutorial finished, and when the player leaves the tutorial's match for the main menu by any way: "Leave tutorial", the escape menu's "Leave match", or a button of Game over (P61.4).
Step 14 can be reached while another screen shows, as when step 13 ends with its build phase and the battle starts: the setting is set at that moment, whatever screen shows, and not when the step's panel first shows.
Closing the game during the tutorial before step 14 is reached sets nothing.

## 11. Accessibility rules

These apply to every screen of section 10.
The first milestone has no screen-reader support (Q16) and no sound.
[Later: screen-reader support.]

- **R11.1 Keyboard (W1).** Every menu and control can be reached and used by keyboard alone, in the visual order: the main menu, hosting and joining, the lobby, settings and rebinding, bans, the shop (buying drops the pack into the deploy zone), selecting, moving (with the arrow keys, once the setting "Arrow keys move packs" of section 12.11 is on; Q148), rotating and selling packs, techs and pack levels and selling them again (the info box), locking in, the battle's speed and inspection controls, chat and mute, the escape menu, and the result screens.
  The keys are those of sections 10.1 and 12.10.
- **R11.2 Focus indicator (W2).** While the keyboard is in use (section 10.1; A155), the focused control shows a ring in the focus colour, at least 2 pixels wide at 100% scale, with at least 3 : 1 contrast against the surface the control sits on (the ring is drawn around the control, one pixel away from it; section 12.12).
- **R11.3 Text contrast (W3).** Text has a contrast of at least 4.5 : 1 against its background (3 : 1 for text of 24 pixels or more), on every screen; the text of a disabled control is exempt (section 10.1; Q107).
  Text is never drawn on a team colour (section 12.6).
- **R11.4 Not colour alone (W4).** Teams differ by colour and pattern and are named in text.
  Health is a bar length and a shape change.
  Alerts carry an icon and words.
  Selection is an outline shape; a pack that can still be moved carries an outline and a ground tint that a locked pack lacks; packs dragged onto an invalid spot carry a cross as well as the warning colour; a banned kind carries a cross and the word BANNED; an owned tech's tile carries its level as I, II or III as well as its outline in the success colour, a levelled unit's outline in battle grows wider from silver to gold to ruby (section 12.9), and a stat's icon has its name as tooltip and label; a muted player's button is pressed in and slashed; a round that does not count carries an icon and a sentence; the lines of a chart differ by marker and dash.
- **R11.5 Reduced motion (W5).** With the setting on: camera easing is off; there is no screen shake, flash, fading or animated transition; splash rings, death marks and hit flashes are not drawn.
  Units and projectiles still move, because that is the game itself.
- **R11.6 Escape and blocking (W6).** Escape closes the open menu, panel or dialog and returns focus to the control it came from.
  An open menu, dialog or text field blocks game and camera input.
- **R11.7 Labels (W7).** Every control has a visible text label or a tooltip naming it, also shown on keyboard focus.
  The key bindings are listed on the Controls page of the settings.
- **R11.8 Automated check (W8).** The tests include: (a) for every colour pair listed at the end of section 12.12, the contrast computed by the WCAG formula meets the ratio given there; (b) for every screen of section 10 in its default state, and for every dialog and panel that opens over one, driven through the interface library's test harness: pressing Tab from the first stop visits every enabled stop exactly once and returns to the first, without leaving an open dialog, and inside every group the arrow keys reach every item; (c) every control exposes a label or tooltip text; (d) on those screens, at every interface scale from 75% to 150%, everything that can be clicked is at least 24 points on each side (Q109).
  The debug screens of section 13.7 are outside these checks.
- **R11.9 Manual walkthrough (W9).** The final review walks every screen against R11.1 to R11.7 on Windows and Linux and records the result.
- **R11.10 Scale (W10).** Section 10.13.

## 12. Data

The complete tables.
They are the only source of the game's numbers: the `sim` data tables hold exactly these values, and a test compares them.

### 12.1 Unit kinds

Distances are arena units; speeds are arena units per second; "attacks/s" is attacks per second.
A kind whose projectile is "none" attacks in melee (domain rule 10).
A kind whose projectile is "instant" is ranged and creates no projectile (R8.11); its projectile speed is 0.
A kind whose projectile is "canister" is ranged and creates no projectile either: its launch creates grounds (R17.17, R17.18), its projectile speed is the canister's, which sets the time it flies, its splash radius is the radius of the ground a canister lays, and its damage is 0.
A kind whose projectile is "summon" is ranged, attacks nothing and creates no projectile: it summons (R21.12, R21.14); its damage, its attacks per second and its projectile speed are 0.
"Instant", "canister" and "summon" are not projectile kinds of the battle state (section 6.5), as no projectile has them.
The last row, the Thrall, is a spawned kind (R21.13): it has no pack, and the 16 rows before it are the kinds that can be bought.
All values are before techs.
The numbers changed for the third milestone (A145 to A147, A160 to A166) are recorded with their reasons in section 17.1, the Echo's row (A148) in section 17.4, and the Seeder's (A159) in section 17.9.
The Echo's attacks per second were 0.4 until treemom's answer to Q399 (A184), and 0.6 from then until the fourth milestone.
The Echo's HP, damage, attacks per second and splash radius of the fourth milestone, for a pack of one unit (A193), are recorded in section 18.2: they were 700, 160, 0.6 and 15.
Its HP, damage and splash radius were 1,600, 240 and 20 by A193 until treemom chose 1,800, 280 and 25 after package 55's measurement (A212).
The ranges of the Dragoon, the Echo and the Artillery were 150, 280 and 450 until treemom set them to 120, 200 and 400, in her words to "normalize ranges a bit" (A214).
The attacks per second, the projectile speed and the move speed of every row are half of what they were up to version 0.6.1 (A253): treemom chose that "all actions take 2x as long", so that a battle lasts more ticks and a player speeds it up at will with the battle speed (R7.18).
Nothing that is measured in ticks or seconds changed with them, the Summoner's 210 ticks between two groups among them (300 since A281): in treemom's words, "anything measured in seconds should gain here, that's intended".
The Chaff's damage and move speed were 30 and 75 at that pace until treemom set them to 45 and 100, in her words "let's try out 45 damage on chaff, with 100 speed" (A257): at 30 and 75 it had fallen out of its place, losing to Scouts alone and worth 3.3 points of win percentage less than the average kind for each 100 gold in `mech-harness balance mixes`; at 45 and 100 that is 1.7 less.

| Kind | HP | Damage | Range | Min range | Attacks/s | Projectile | Projectile speed | Move speed | Radius | Armour | Splash radius | Barrier radius | Barrier HP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Striker | 600 | 210 | 160 | 0 | 0.625 | bullet | 200 | 70 | 10 | 0 | 0 | 0 | 0 |
| Sentinel | 2,200 | 85 | 80 | 0 | 0.4 | none | 0 | 32.5 | 20 | 60 | 12 | 0 | 0 |
| Ranger | 850 | 185 | 300 | 0 | 0.375 | laser | 250 | 40 | 10 | 0 | 0 | 0 | 0 |
| Scout | 340 | 80 | 100 | 0 | 0.75 | bullet | 150 | 95 | 8 | 0 | 0 | 0 | 0 |
| Bruiser | 1,500 | 160 | 100 | 0 | 0.5 | none | 0 | 45 | 15 | 25 | 15 | 0 | 0 |
| Artillery | 850 | 450 | 400 | 150 | 0.2 | rocket | 150 | 25 | 15 | 0 | 45 | 0 | 0 |
| Chaff | 110 | 45 | 30 | 0 | 0.75 | none | 0 | 100 | 5 | 0 | 0 | 0 | 0 |
| Sniper | 650 | 800 | 500 | 150 | 0.15 | instant | 0 | 22.5 | 10 | 0 | 0 | 0 | 0 |
| Skirmisher | 90 | 30 | 160 | 0 | 1.0 | bullet | 175 | 75 | 5 | 0 | 0 | 0 | 0 |
| Dragoon | 900 | 180 | 120 | 0 | 0.275 | bullet | 175 | 42.5 | 15 | 35 | 0 | 0 | 0 |
| Berserker | 1,000 | 135 | 60 | 0 | 0.75 | none | 0 | 65 | 15 | 15 | 0 | 0 | 0 |
| Shield | 1,300 | 60 | 100 | 0 | 0.25 | none | 0 | 27.5 | 15 | 40 | 0 | 80 | 3,500 |
| Interceptor | 600 | 120 | 250 | 0 | 0.6 | bullet | 225 | 50 | 10 | 0 | 0 | 0 | 0 |
| Echo | 1,800 | 280 | 200 | 0 | 0.5 | pulse | 125 | 37.5 | 12 | 0 | 25 | 0 | 0 |
| Seeder | 900 | 0 | 220 | 0 | 0.125 | canister | 125 | 35 | 12 | 0 | 40 | 0 | 0 |
| Summoner | 1,200 | 0 | 200 | 0 | 0 | summon | 0 | 30 | 15 | 0 | 0 | 0 | 0 |
| Thrall | 400 | 120 | 30 | 0 | 0.5 | none | 0 | 65 | 6 | 0 | 0 | 0 | 0 |

The Summoner's and the Thrall's rows (A216) are recorded with their reasons in section 21.7; the Thrall's HP and damage were 300 and 45 until treemom set them after package 79's measurement (A239).

### 12.2 Packs

One pack per kind that can be bought (domain rule 3); the Thrall, a spawned kind, has none (R21.13).
Size = rows x columns (rule 4).
Tier = cost / 100 (rule 5).
Unit value = cost / size, rounded down (rule 6).
Spacing is the centre-to-centre distance between neighbouring units, 2.5 x radius.
Width and height are the pack's bounding box when not rotated: (columns - 1) x spacing + 2 x radius, and the same with rows; rotating swaps them.
The Echo's pack is one Echo, named "Echo" as the Sniper's pack is "Sniper", since the fourth milestone (A193, section 18.2); it was two, named "Echoes".

| Pack | Kind | Rows | Columns | Size | Cost | Tier | Unit value | Spacing | Width | Height |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Chaff | Chaff | 3 | 6 | 18 | 100 | 1 | 5 | 12.5 | 72.5 | 35 |
| Skirmishers | Skirmisher | 3 | 4 | 12 | 100 | 1 | 8 | 12.5 | 47.5 | 35 |
| Scouts | Scout | 2 | 3 | 6 | 100 | 1 | 16 | 20 | 56 | 36 |
| Sniper | Sniper | 1 | 1 | 1 | 100 | 1 | 100 | 25 | 20 | 20 |
| Strikers | Striker | 1 | 3 | 3 | 200 | 2 | 66 | 25 | 70 | 20 |
| Bruisers | Bruiser | 1 | 2 | 2 | 200 | 2 | 100 | 37.5 | 67.5 | 30 |
| Sentinels | Sentinel | 1 | 2 | 2 | 200 | 2 | 100 | 50 | 90 | 40 |
| Rangers | Ranger | 1 | 3 | 3 | 200 | 2 | 66 | 25 | 70 | 20 |
| Dragoons | Dragoon | 1 | 4 | 4 | 200 | 2 | 50 | 37.5 | 142.5 | 30 |
| Berserkers | Berserker | 1 | 3 | 3 | 200 | 2 | 66 | 37.5 | 105 | 30 |
| Interceptors | Interceptor | 1 | 3 | 3 | 200 | 2 | 66 | 25 | 70 | 20 |
| Echo | Echo | 1 | 1 | 1 | 200 | 2 | 200 | 30 | 24 | 24 |
| Seeders | Seeder | 1 | 2 | 2 | 200 | 2 | 100 | 30 | 54 | 24 |
| Artillery | Artillery | 1 | 2 | 2 | 300 | 3 | 150 | 37.5 | 67.5 | 30 |
| Shields | Shield | 1 | 2 | 2 | 300 | 3 | 150 | 37.5 | 67.5 | 30 |
| Summoner | Summoner | 1 | 1 | 1 | 300 | 3 | 300 | 37.5 | 30 | 30 |

### 12.3 Techs

53 techs, with the numbers 1 to 53.
A tech is bought for one unit kind and applies to every unit of that kind the player owns (domain rules 7 to 9).
"Stat" techs change the kind's stats when units are created; "behaviour" techs change rules in battle.
Multipliers are exact fractions (R6.10).
Twelve stat techs have three levels, bought one at a time (R8.1; A150): Range, Armour, Splash, Hardened Frame, Overdrive, High-Caliber, Rapid Fire, Frenzy, Expand Barrier, Blast Radius, Fortify and Wide Canisters.
One behaviour tech has three levels too, Lingering Ground (R8.1; A159): its first level adds 60 ticks to a ground's time and each later level 30, so a ground lasts 2, 4, 5 or 6 seconds.
So has a second, Swift Summoning (R8.1, R21.14; A281): each of its levels takes 30 ticks off the time between a Summoner's groups, so it summons every 10, 9, 8 or 7 seconds.
The "Effect" column is a tech's first level; the table of R8.1 has what each later level adds.
**A tech may differ by kind (A234).** Its values, and how it works, may be other for one kind than for another.
Where they are, the "Effect" cell gives the effect most of its kinds have, and then each other kind's, after the kind's name and a colon.
A player reads one kind's techs at a time, so what the game shows for a tech is the effect it has for that kind alone, without the kind's name before it: it never tells what the tech does for another kind.
Every other tech has one level.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 1 | `range_boost` | Range | stat | Striker, Ranger, Scout, Skirmisher, Dragoon, Interceptor, Echo, Seeder | Attack range +40. |
| 2 | `armour_boost` | Armour | stat | every kind that can be bought except Chaff | Armour +30. |
| 3 | `splash_boost` | Splash | stat | Sentinel, Bruiser, Artillery, Berserker | Splash radius +10. Artillery: Splash radius +15. Berserker: Splash radius becomes 12. |
| 4 | `hardened_frame` | Hardened Frame | stat | Chaff, Scout, Striker, Ranger, Interceptor, Sniper, Artillery, Echo, Seeder, Summoner | Maximum HP x 6/5. |
| 5 | `overdrive` | Overdrive | stat | Chaff, Sentinel, Bruiser, Dragoon, Artillery, Shield | Move speed x 6/5. |
| 6 | `high_caliber` | High-Caliber | stat | Striker, Ranger, Dragoon, Interceptor, Berserker, Bruiser, Echo, Summoner | Damage x 23/20. |
| 7 | `rapid_fire` | Rapid Fire | stat | Striker | Attacks per second +0.2. |
| 8 | `frenzy` | Frenzy | stat | Chaff | Attacks per second +0.25. |
| 9 | `stabilizer` | Stabilizer | stat | Sniper | Minimum range becomes 75. |
| 10 | `barrier` | Barrier | stat | Sentinel | The Sentinel projects a barrier (R8.9): barrier radius 40, barrier HP 1,500. |
| 11 | `expand_barrier` | Expand Barrier | stat | Shield | Barrier radius +30. |
| 12 | `blast_radius` | Blast Radius | stat | Artillery | Splash radius +25. |
| 13 | `fortify` | Fortify | stat | Dragoon | Maximum HP +250 and armour +15. |
| 14 | `fortress_mode` | Fortress Mode | stat | Shield | Barrier HP +1,500; move speed becomes 0. |
| 15 | `pierce` | Pierce | behaviour | Ranger | Each shot can pass through two more units (R8.8). |
| 16 | `evasion` | Evasion | behaviour | Scout | 25% chance to dodge each projectile that would hit it directly (R21.8). |
| 17 | `cleave` | Cleave | behaviour | Bruiser | Its splash damage ignores armour (the main target still uses armour). |
| 18 | `slow_shells` | Slow Shells | behaviour | Artillery, Echo | Every unit its shell hits, directly or by splash, is slowed for 60 ticks (R8.5). |
| 19 | `overwhelm` | Overwhelm | behaviour | Chaff | Damage +3 for each other living Chaff of the same owner within 50, counting at most 6. |
| 20 | `armour_pierce` | Armour Pierce | behaviour | Sniper, Striker | Its shots ignore armour. |
| 21 | `lifesteal` | Lifesteal | behaviour | Berserker | After each attack it heals 3/10 of the damage dealt x (1 - its HP fraction when it attacked), up to maximum HP. |
| 22 | `dual_weapon` | Dual Weapon | behaviour | Interceptor | In a tick in which it shoots at a rocket it may also attack a unit; the one cooldown covers both (R8.11). |
| 23 | `entrench` | Entrench | behaviour | Skirmisher, Ranger | Attacks per second x (1 + 3/25 per stack); one stack per 30 ticks spent holding position, at most 4 (R8.6). |
| 24 | `taunt_aura` | Taunt Aura | behaviour | Sentinel | Enemy units within 120 must target this Sentinel (R8.3). |
| 25 | `unstoppable` | Unstoppable | behaviour | Berserker | While below half of maximum HP: ignores slow, and move speed x 6/5. |
| 26 | `death_throes` | Death Throes | behaviour | Berserker | When it dies, enemy units within 60 take 250 damage, reduced by armour (R8.10). |
| 27 | `charge` | Charge | behaviour | Bruiser | Its first attack made at a straight-line distance of 100 or more from where it started the battle deals double damage; once per battle. |
| 28 | `expendable` | Expendable | behaviour | Chaff | When it dies, living Chaff of the same owner within 40 gain one stack (at most 3) for 90 ticks: attacks per second x (1 + 3/20 per stack) (R8.10). |
| 29 | `scavenge` | Scavenge | behaviour | Chaff | When it kills an enemy unit, 1, 2 or 3 new Chaff (the victim's tier) appear at the victim's position, even if the Chaff that made the kill has died (R8.10). |
| 30 | `reflective_barrier` | Reflective Barrier | behaviour | Shield | When its barrier absorbs a projectile, the unit that fired it takes 3/20 of the projectile's damage, ignoring armour. |
| 31 | `flak_burst` | Flak Burst | behaviour | Interceptor | A rocket it shoots down explodes there: enemy units inside the rocket's splash radius take the rocket's damage, reduced by armour (R8.7). |
| 32 | `aftershock` | Aftershock | behaviour | Echo | One second after its shot bursts, a second blast in the same area deals half the shot's damage (R8.8). |
| 33 | `toxin` | Toxin | behaviour | Ranger | Each unit its shot hits has a 50% chance to gain a stack of poison: 2% of its maximum HP a second for 4 s, up to 5 stacks (R8.8, R8.11). |
| 34 | `incendiary_rounds` | Incendiary Rounds | behaviour | Skirmisher | Each hit has a 30% chance to set the unit burning: 30 damage a second for 3 s (R8.8, R8.11). |
| 35 | `incendiary_canisters` | Incendiary Canisters | behaviour | Seeder | Its ground burns: a unit standing on it loses 40 HP a second, ignoring armour (R17.19). |
| 36 | `cryo_canisters` | Cryo Canisters | behaviour | Seeder | Its ground freezes: a unit that has stood on it for 1.5 seconds is frozen for 0.75 seconds (R17.19, R17.20). |
| 37 | `twin_launch` | Twin Launch | behaviour | Seeder | Each launch fires a second canister at a second enemy in range (R17.17). |
| 38 | `wide_canisters` | Wide Canisters | stat | Seeder | Splash radius +10, so its ground is wider. |
| 39 | `lingering_ground` | Lingering Ground | behaviour | Seeder | Its ground lasts 2 seconds longer (R17.18). |
| 40 | `chaff_bay` | Chaff Bay | behaviour | Sentinel | When it dies, Chaff appear where it stood: 5, and more the higher its maximum HP (R8.10). |
| 41 | `final_stand` | Final Stand | behaviour | Berserker | The first time it falls to 30% of its HP it becomes intangible for 2 seconds: it cannot be targeted or damaged, and shots pass through it (R21.4). |
| 42 | `undying` | Undying | behaviour | Berserker | The first time it would die it instead freezes, intangible, for 2 seconds while its HP rises to 30%, then fights on at double move speed for 6 seconds (R21.6). |
| 43 | `retribution` | Retribution | behaviour | Berserker | When an enemy within its reach strikes it, it has a 30% chance to strike back at once, without spending its cooldown (R21.5). |
| 44 | `elusive` | Elusive | behaviour | Scout | Each attack gives a stack: +2% chance to dodge a shot or a blow aimed at it. At 7 stacks it is shrouded: it dodges the next one for certain, and the stacks start again (R21.7, R21.8). |
| 45 | `toxic_skin` | Toxic Skin | behaviour | Bruiser | Each enemy that strikes it has a 50% chance to gain a stack of poison (R21.9). |
| 46 | `bulk_up` | Bulk Up | behaviour | Bruiser | The first time it falls to 50% of its HP, for 10 seconds it takes 30% less damage, heals 20 HP a second and deals 30 more damage (R21.10). |
| 47 | `regeneration` | Regeneration | behaviour | Bruiser, Sentinel, Dragoon, Seeder | It heals 4% of its maximum HP a second (R21.11). Sentinel: It heals 2% of its maximum HP a second. |
| 48 | `ranged_spawns` | Ranged Spawns | stat | Summoner | Its Thralls shoot: attack range 140. |
| 49 | `necromancy` | Necromancy | behaviour | Summoner | Each unit that dies within its range gives it soul essence. At 15, the next unit to die there rises again on its side. A risen unit rises only once. |
| 50 | `acidic_retort` | Acidic Retort | behaviour | Summoner | A Thrall or a Necromancy copy that dies explodes: 100 damage within 60, and acid on the ground there for 6 seconds that halves armour and adds 20% to damage taken. |
| 51 | `healing_spawns` | Healing Spawns | behaviour | Summoner | A Thrall or a Necromancy copy that dies heals allies within 60 by its maximum HP. |
| 52 | `soul_link` | Soul Link | behaviour | Summoner | Each of your Thralls and Necromancy copies has +5% HP, armour and damage for every other one of yours alive. |
| 53 | `swift_summoning` | Swift Summoning | behaviour | Summoner | It summons its Thralls 1 second sooner. |

"Chaff Bay" was a working name (section 18.3) until treemom kept it, with its effect text (A213).
Techs 41 to 47 came with section 21 (A216, A227); each package moves its techs' rules from there into section 8, under their own numbers.
The Summoner's techs for Armour, Hardened Frame and High-Caliber change its Thralls' stats too, and High-Caliber theirs only (R21.12, R21.13); Ranged Spawns changes the Thrall's row and nothing of the Summoner's (R21.15); Necromancy is R21.16, Acidic Retort and Healing Spawns are effects 6 and 7 of R8.10, and Soul Link is R21.19.
Swift Summoning came after section 21 (A281): it is R21.14's, its name is ours and treemom's to change (Q484), and each of its later levels reads as its first, "It summons its Thralls 1 second sooner."

Techs available to each kind, in table order:

| Kind | Count | Techs |
| --- | --- | --- |
| Striker | 6 | Range, Armour, Hardened Frame, High-Caliber, Rapid Fire, Armour Pierce |
| Sentinel | 7 | Armour, Splash, Overdrive, Barrier, Taunt Aura, Chaff Bay, Regeneration |
| Ranger | 7 | Range, Armour, Hardened Frame, High-Caliber, Pierce, Entrench, Toxin |
| Scout | 5 | Range, Armour, Hardened Frame, Evasion, Elusive |
| Bruiser | 9 | Armour, Splash, Overdrive, High-Caliber, Cleave, Charge, Toxic Skin, Bulk Up, Regeneration |
| Artillery | 6 | Armour, Splash, Hardened Frame, Overdrive, Blast Radius, Slow Shells |
| Chaff | 6 | Hardened Frame, Overdrive, Frenzy, Overwhelm, Expendable, Scavenge |
| Sniper | 4 | Armour, Hardened Frame, Stabilizer, Armour Pierce |
| Skirmisher | 4 | Range, Armour, Entrench, Incendiary Rounds |
| Dragoon | 6 | Range, Armour, Overdrive, High-Caliber, Fortify, Regeneration |
| Berserker | 9 | Armour, Splash, High-Caliber, Lifesteal, Unstoppable, Death Throes, Final Stand, Undying, Retribution |
| Shield | 5 | Armour, Overdrive, Expand Barrier, Fortress Mode, Reflective Barrier |
| Interceptor | 6 | Range, Armour, Hardened Frame, High-Caliber, Dual Weapon, Flak Burst |
| Echo | 6 | Range, Armour, Hardened Frame, High-Caliber, Slow Shells, Aftershock |
| Seeder | 9 | Range, Armour, Hardened Frame, Incendiary Canisters, Cryo Canisters, Twin Launch, Wide Canisters, Lingering Ground, Regeneration |
| Summoner | 9 | Armour, Hardened Frame, High-Caliber, Ranged Spawns, Necromancy, Acidic Retort, Healing Spawns, Soul Link, Swift Summoning |

### 12.4 Match, economy and rule constants

Every number below lives once and is read from there by rules and interface alike (CQ12): the game's own numbers, down to the least damage of a hit after armour, in the `sim` data tables; the timers and limits of the match flow and the network, from "Ban phase" on, which the simulation never reads, in one table in `session`.

| Constant | Value | Used by |
| --- | --- | --- |
| Starting life points | 3,000, the value a lobby starts at; the host's setting (section 4.4) | R8.20 |
| Gold granted at the start of round n | 200 x n, the value a lobby starts at; the host's setting | R8.20 |
| Starting gold | 100, the value a lobby starts at; the host's setting | R8.20, R17.13 (A151) |
| Packs a player may buy per round | 3, the value a lobby starts at; the host's setting | R8.22 |
| Packs per round from cards | + 1 for each Extra Deployment held, + 2 for each Rapid Deployment taken this round | R20.20 |
| Moves of packs of earlier rounds | 2 with Redeploy taken this round, + 1 with Mobile Command held | R20.23 |
| Sells per round | 1, + 2 with Recycler held | R20.24 (Q452) |
| Beacon | a circle of radius 80; a point of the path is reached within 20 | R20.25 |
| Tech cost | 200 + 200 x techs and tech levels already owned for that kind | R8.22 |
| Bans per player | 2, the value a lobby starts at; the host's setting | R8.29 |
| Ticks per second | 30 | R6.4 |
| Longest battle | 5,400 ticks, the value a lobby starts at; the host's setting (2,700 until A253) | R8.15 |
| Distance-field cell | 10 | R8.2 |
| Distance-field refresh | every 6 ticks, team t on ticks where T % 6 = t % 6 | section 6.6 |
| Wall growth for paths | 15 | R8.2 |
| Wall growth for line of sight and projectiles | 3 | R8.13, R8.8 |
| Projectile hit margin | unit radius + 3 | R8.8 |
| Projectile travel limit | 11/10 of the distance to the target when fired | R8.8 |
| Target search radius | attack range + 50 | R8.3 |
| Target re-search | on ticks where (T + unit ID) % 6 = 0 | R8.3 |
| Retreat below | 4/5 of minimum range | R8.4 |
| Advance beyond | 9/10 of attack range | R8.4 |
| Separation distance | 21/20 of the two radii added | R8.4 |
| Slow | half speed for 60 ticks | R8.5 |
| Entrench | hold within 10 of the anchor; 1 stack per 30 ticks, at most 4; + 3/25 rate per stack | R8.6 |
| Taunt Aura radius | 120 | R8.3 |
| Overwhelm | + 3 damage per Chaff within 50, at most 6 counted | R8.11 |
| Melee splash | 7/10 of the blow's damage to each unit other than the target | R8.11 (A145) |
| Pass-through | a Ranger's shot passes through 1 unit, 3 with Pierce; 7/10 of its damage each time it goes on | R8.8 (A147) |
| Charge | double damage at 100 or more from the start position, once | R8.11 |
| Lifesteal | 3/10 of HP removed x missing-HP fraction | R8.11 |
| Berserker rage | rate x (1 + 3/2 x missing-HP fraction) | R8.11 |
| Unstoppable | below half HP: no slow, speed x 6/5 | R8.4 |
| Evasion | 25 points of chance in 100, for a shot; rolled as 4,194,304 in 16,777,216 | R21.8 |
| Elusive | 2 points of chance in 100 per stack, for a shot or a melee blow; shrouded at 7 stacks; the roll is of the points of both techs together | R21.7, R21.8 (A216) |
| Reflective Barrier | 3/20 of the projectile's damage | R8.9 |
| Interception | 100 points of chance in 100, less 20 for each rocket the Interceptor has shot down in this battle, never under 20; rolled as 13,421,773 (80%), 10,066,330 (60%), 6,710,886 (40%) or 3,355,443 (20%) in 16,777,216, with no roll at 100 | R8.7 (A186) |
| Aftershock | a delayed blast 30 ticks after the pulse's splash, with 1/2 of the pulse's damage | R8.8 (A148) |
| Toxin | 8,388,608 in 16,777,216 (50%) for each unit the shot hits | R8.8 (A152) |
| Poison | at most 5 stacks; 120 ticks from the newest stack; each 15 ticks, maximum HP x stacks / 100, ignoring armour | R8.11 (A152) |
| Incendiary Rounds | 5,033,165 in 16,777,216 (30%) for each hit | R8.8 (A152) |
| Burn | 90 ticks from the newest; each 15 ticks, 15, ignoring armour | R8.11 (A152, A256) |
| Regeneration | in each tick T with T % 15 = 0, 2/100 of maximum HP; the Sentinel 1/100 | R21.11 (A216, A234) |
| Ground | lies 60 ticks; a unit standing on it has `slow_ticks` of at least 2 | R17.18, R17.19 (A159) |
| Lingering Ground | a ground lies 60 ticks longer at its first level and 30 more at each later level | R17.18 (A159) |
| Burning ground | each 15 ticks of standing on it, 20, ignoring armour | R17.19 (A159) |
| Freezing ground | after 45 ticks of standing on it, frozen for 22 ticks | R17.19, R17.20 (A159) |
| Corrosive Darts | 3,355,443 in 16,777,216 (20%) for each hit: 2 armour lost | R20.26 (section 8.5; A249) |
| Rending Blades | 5 armour lost with each hit | R20.26 (section 8.5) |
| Tracer Rounds, Hunter's Mark | a mark of + 15 in 100 for 90 ticks, and of + 100 in 100 for 150 ticks | R20.27 (A255) |
| Chill | Cryo Rounds 8 points and 90 ticks, Frost Bolts 5 points and 120 ticks, Concussive Blows 5 points and 120 ticks; at 15 points frozen for 60 ticks, then no chill for 90 ticks | R20.28, R20.30 (A255) |
| Shock Hammer | every 2nd attack freezes each unit its blow reaches for 30 ticks | R20.30 (A255) |
| Static Barrier | in each tick whose number is a multiple of 3, a chill of 1 point and 60 ticks | R20.30 (A255) |
| Toxic ground | a stack of poison after each 30 ticks of standing on it | R20.29 (section 8.6) |
| Toxic Swarm | a toxic ground of radius 10 for 300 ticks | R20.29 |
| Toxic Pulse | a toxic ground for 90 ticks | R20.29 |
| Incendiary Shells | a burning ground for 120 ticks | R20.30 (A255) |
| Death Throes | 250 damage within 60 | R8.10 (A131) |
| Expendable | within 40; at most 3 stacks; 90 ticks; + 3/20 rate per stack | R8.10 |
| Scavenge | 1, 2 or 3 Chaff by the victim's tier | R8.10 |
| Chaff Bay | 5 Chaff for a Sentinel with the maximum HP of its row of section 12.1 | R8.10 (A194, A213) |
| Final Stand | at or below 3/10 of maximum HP, once a battle: intangible for 60 ticks | R21.4, R8.12 |
| Undying | at 0 HP, once a battle: reviving for 60 ticks, to 3/10 of maximum HP; then move speed x 2 for 180 ticks | R21.6, R8.12, R8.4 |
| Retribution | 5,033,165 in 16,777,216 (30%) for each time it is struck from within its attack range | R21.5, R8.11 |
| Toxic Skin | 8,388,608 in 16,777,216 (50%) for each time it is struck: a stack of poison for the attacker | R21.9, R8.11 |
| Bulk Up | at or below 1/2 of maximum HP, once a battle: for 300 ticks, amounts taken x 7/10, + 30 damage, and 10 HP each 15 ticks | R21.10, R8.12, R8.11 |
| Opening Volley | the first attack x 3/2 | R8.11 (R20.21) |
| Attrition Doctrine | from tick 600 on, the damage of an attack x 5/4 | R8.11 (R20.21; A255) |
| Adrenaline | for the first 150 ticks of a battle, rate x 5/4 | section 8.5 (R20.21) |
| Deployment Shields | a shield of 3/20 of maximum HP | R8.14, R8.12, R21.16 (R20.21; A255) |
| Last Stand | below 2/5 of maximum HP, amounts taken x 13/20 | R8.12 (R20.21; A255) |
| Field Repairs | after 60 ticks without damage, each 15 ticks, maximum HP x 1/25 | R8.11 (R20.21; A255) |
| Summoning | a Summoner summons 4 Thralls at once, in the first tick it counts and then each 300 ticks | R21.14 (A216, A239, A281) |
| Swift Summoning | each level takes 30 ticks off the time between a Summoner's groups | R21.14 (A281) |
| A Thrall, where a rule reads a pack's numbers | unit value 15; tier 1; 30 experience x its level for its death | R21.13 (A216) |
| Necromancy | a copy at 15 essence | R21.16 (A216) |
| Acidic Retort | 100 damage within 60, and an acid ground of radius 60 for 180 ticks | R8.10 (A216, A228) |
| Acid | armour x 1/2 and amounts taken x 6/5; a unit standing on it has `acid_ticks` of at least 2 | R21.17, R8.12 (A216) |
| Healing Spawns | within 60 | R8.10 (A216, A228) |
| Soul Link | + 1/20 of maximum HP, armour and damage for each other living spawn of the owner | R21.19 (A216) |
| Least damage of a hit after armour | 1 | R8.12 (A127) |
| Experience a pack's units give in all, at level 1 | 360 x the pack's tier: 360, 720, 1,080 | R17.8 (A149) |
| Base experience threshold of a pack | 720 x the pack's tier: 720, 1,440, 2,160 | R17.10 (A149) |
| Share of a kill's experience divided among the units that assisted | 1/2 | R17.8 |
| Ban phase | 30 s; none when the build timer is No limit | section 4 |
| Showing the revealed bans | 2 s | R7.9 |
| Build phase | 60 s online and none against the AI, the values a lobby starts at; the host's setting | section 4 |
| Last player timer | 60 s | R4.2 |
| Result screen | 10 s | section 4 |
| Waiting allowance per player per match | 60 s | R7.14 |
| Grace before a player counts as late | 5 s | R7.14 |
| Lateness before the banner "Waiting for NAME" shows | 2 s | R7.14, section 10.1 (Q179) |
| Keep-alive interval | 2 s | section 7.6 |
| Joining gives up after | 20 s | section 7.3 |
| A new connection must send `Hello` within | 10 s | R7.6 |
| Silence that closes a connection outside a match | 30 s | section 7.6 |
| Leave match waits for its surrender to come back | 2 s | R7.21 |
| Battle speeds | 1, 2, 4 | R7.18 |
| Chat message length | 200 characters | R7.15 |
| Chat rate limit | 5 messages in 10 s per sender | R7.15 |
| Display name length | 24 characters | R7.6 |
| Step of the arrow keys moving packs (with the setting of section 12.11) | 10 (1 with Shift) | section 10.5 |

The experience numbers are first numbers by the tier of a pack (treemom: "come up with provisional numbers based on tier, and we can assess units in particular later").
360 divides by every pack size (18, 12, 6, 4, 3, 2 and 1), so the experience one unit gives is a whole number: a Chaff 20, a Skirmisher 30, a Scout 60, a Sniper 360, a Dragoon 180, a unit of a pack of three of tier 2 240, a unit of a pack of two of tier 2 360 and of tier 3 540.

### 12.5 Layouts, deploy zones and walls

A layout is a row of data: the arena size (its extent along x, then along y), the seats, and the wall layouts it allows (TC4).
Coordinates: x grows to the right and y grows downward in the layout's own frame; (0, 0) is one corner of the arena.

| Layout | Number | Arena | Seats | Walls allowed | Offered in the lobby |
| --- | --- | --- | --- | --- | --- |
| `duel` | 0 | 2,000 x 3,500 | 2 | layouts 1 to 5 | yes |
| `test-8` | 1 | 1,680 x 960 | 8 | none | no: automated tests only |

Seats of `duel`:

| Slot | Team | Deploy zone (x from, x to, y from, y to) | Camera start: the world direction that points up the screen |
| --- | --- | --- | --- |
| 0 | 0 | 0, 1,000, 0, 3,500 | (+1, 0) |
| 1 | 1 | 1,000, 2,000, 0, 3,500 | (-1, 0) |

Each player therefore starts with their own half at the bottom of the screen and the opponent's at the top, by rotating the camera; the world is never mirrored.
The duel arena is wider than it is deep (A98): seen this way it is 3,500 across the screen and 2,000 from the player's back edge to the opponent's, so the whole field fills a wide window.
The arenas of the duel, the free-for-all and the round robin, their deploy zones and their walls were 1.5 times the size they had up to version 0.4.0, the units and their ranges unchanged (A140), up to version 0.6.1.
Since A253 the three arenas and their deploy zones are 25/18 of that size, about 39% larger in both directions (treemom: "expand the default size of the board by about 40% in both dimensions"; a duel arena of 1,440 x 2,520 became 2,000 x 3,500), and each wall's centre and half extents are 25/18 of what they were, to the nearest 5; `test-8` keeps its size.
The two deploy zones of a duel still meet at the middle line, as treemom chose ("i dont want to implement a gap in the board"), so the larger arena gives room and not distance.

Seats of `test-8`: slot s (0 to 7) has team s and the deploy zone x from 420 x (s % 4) to 420 x (s % 4) + 420, y from 480 x (s / 4) to 480 x (s / 4) + 480 (whole-number division).
Camera start, the world direction that points up the screen: (0, +1) for slots 0 to 3 and (0, -1) for slots 4 to 7, so that each seat starts with its own zone at the bottom of the screen, as in `duel` (Q56).

Wall layouts.
Each wall is an axis-aligned rectangle given as centre x, centre y, half width, half height.
Walls block movement (R8.4), paths (R8.2), line of sight (R8.13) and projectiles (R8.8), and a pack cannot be placed on one or in the blocked cells around it (R8.24).
They cannot be damaged.
In every wall layout the blocked rectangles of the walls (R8.2) are at least 40 apart and at least 40 from the arena's edge.
A wall layout number outside 1 to 5, which no setting gives, means no walls.
[Later: destructible cover.]

| Number | Name in the lobby | Walls |
| --- | --- | --- |
| 1 | Centre block | (1,000, 1,750, 85, 165) |
| 2 | Two pillars | (1,000, 1,050, 65, 125), (1,000, 2,450, 65, 125) |
| 3 | Three blocks | (1,000, 875, 105, 85), (1,000, 1,750, 105, 85), (1,000, 2,625, 105, 85) |
| 4 | Offset pair | (940, 1,400, 40, 125), (1,060, 2,100, 40, 125) |
| 5 | Two bars | (1,000, 700, 125, 65), (1,000, 2,800, 125, 65) |

### 12.6 Team colours and patterns

Eight entries, one per possible seat.
A player picks one in the lobby; no two players in a match hold the same entry.
On joining, a player gets the lowest-numbered free entry.
Each entry is a colour and a pattern, so teams never differ by colour alone (W4, UN14).
The colours follow the Okabe-Ito colour-blind-safe set, with the blue lightened for contrast.

| Number | Name | Colour | Pattern | Contrast with the arena ground `#1B1E24` |
| --- | --- | --- | --- | --- |
| 1 | Orange | `#E69F00` | solid | 7.4 : 1 |
| 2 | Sky blue | `#56B4E9` | stripes | 7.2 : 1 |
| 3 | Green | `#009E73` | dots | 4.9 : 1 |
| 4 | Yellow | `#F0E442` | one band | 12.6 : 1 |
| 5 | Blue | `#3D7FE0` | cross-hatch | 4.2 : 1 |
| 6 | Vermilion | `#D55E00` | half | 4.3 : 1 |
| 7 | Purple | `#CC79A7` | quarters | 5.5 : 1 |
| 8 | Grey | `#BBBBBB` | rings | 8.7 : 1 |

How they are used:

- A unit is its kind's shape (section 12.9) filled with its team's colour, with the team's pattern drawn inside the shape in the ink colour `#14171C`.
  The pattern's lines are 1/5 of the unit's radius wide (2/5 with the Team patterns setting on "bold", which changes nothing else; Q100), so the pattern scales with the unit and never extends beyond it; a line that would be thinner than one pixel is drawn one pixel wide.
- The pattern is fixed to the unit and turns with it (A89).
  So that a pattern is known whichever way it is turned, the eight differ by what is drawn, with r the unit's radius: **solid**, nothing; **stripes**, parallel lines r / 2 apart, one through the centre; **dots**, discs of radius 4/25 r on a square grid r / 2 apart that runs along and across the facing, one at the centre; **one band**, a single band r / 2 wide through the centre; **cross-hatch**, two sets of parallel lines at right angles, 3/4 r apart, each set with a line through the centre; **half**, the half of the shape on one side of a line through the centre, in ink; **quarters**, the two opposite quarters of the shape that two lines at right angles through the centre cut off, in ink; **rings**, two circles about the centre with radii 7/20 r and 3/4 r.
  Lines and dots are spaced from centre to centre (Q104).
  When the unit faces up the screen, stripes, the band and the lines of cross-hatch and quarters run at 45 degrees, the stripes from lower left to upper right (Q104); the ink half is the left one and the ink quarters are the front and the back ones.
  In a swatch the same patterns are drawn in that position and fill the whole swatch, so a dot at its edge is cut off (Q104).
- A rim in the team's colour, r / 10 wide and never less than one pixel, runs just inside the shape's edge, and the pattern is not drawn on it, so the outline of a thin shape stays whole (A88).
- In the interface a team is always shown as a swatch (colour and pattern, with a one-pixel outline in the text colour) next to the player's name in normal text.
  Text is never placed on a team colour.
- In messages, `colour` is the entry's number, 1 to 8.
- In `render`'s team table an entry holds its number, colour and pattern; the name is player-facing text and lives in the text table, and the contrast is checked by a test.
- Projectiles are tinted with their team's colour; their team is also shown by where they come from and where they are heading.
- There is no separate team marker on top of units: explored in the mockups, a marker large enough to read hides the smallest units (A87).

### 12.7 Scavenge spawn offsets

**Scavenge.** Offsets from the victim's position for the n new Chaff of R8.10, as raw `Fx` pairs:

| n | Offsets |
| --- | --- |
| 1 | (655,360, 0) |
| 2 | (655,360, 0), (-655,360, 0) |
| 3 | (655,360, 0), (-327,680, 567,558), (-327,680, -567,558) |

These are the points at distance 10 at 0, 120 and 240 degrees (10 x 0.8660254 = 8.660254, raw 567,558).

**Chaff Bay.** Offsets from the Sentinel's position for the new Chaff of R8.10, as raw `Fx` pairs: a ring of 8 at distance 10 and then a ring of 12 at distance 20, each ordered so that the first few lie on opposite sides (A194).

| # | Offset | # | Offset | # | Offset | # | Offset |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | (655,360, 0) | 6 | (-463,410, -463,410) | 11 | (0, 1,310,720) | 16 | (655,360, -1,135,117) |
| 2 | (-655,360, 0) | 7 | (-463,410, 463,410) | 12 | (0, -1,310,720) | 17 | (655,360, 1,135,117) |
| 3 | (0, 655,360) | 8 | (463,410, -463,410) | 13 | (1,135,117, 655,360) | 18 | (-655,360, -1,135,117) |
| 4 | (0, -655,360) | 9 | (1,310,720, 0) | 14 | (-1,135,117, -655,360) | 19 | (-1,135,117, 655,360) |
| 5 | (463,410, 463,410) | 10 | (-1,310,720, 0) | 15 | (-655,360, 1,135,117) | 20 | (1,135,117, -655,360) |

463,410 is 10 / √2 = 7.07106781 as a raw value, and 1,135,117 is 20 x √3 / 2 = 17.3205081.

**Summoning.** A Summoner's Thralls appear at its position plus an offset of the Chaff Bay table: offset number `summoned` + 1 for each, `summoned` going from 0 to 19 and round again, so its first group of four takes offsets 1 to 4 and its 21st Thrall offset 1 again (R21.14).

### 12.8 A match ledger

A hand-computed example of the economy (UN7).
The survivors of each battle are given, not simulated; the point is the arithmetic.
It is worked with the Starting gold setting at 0 (R17.13); at 100 every "gold after" is 100 higher.

| Round | Gold granted | Player 0 buys | Player 0 gold after | Player 1 buys | Player 1 gold after | Battle | Player 0 LP | Player 1 LP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| start | | | 0 | | 0 | | 3,000 | 3,000 |
| 1 | 200 | Strikers (200) | 0 | Chaff (100), Scouts (100) | 0 | Player 0 wins with 2 Strikers alive: 2 x 66 = 132 | 3,000 | 2,868 |
| 2 | 400 | Sentinels (200); Range for Striker (first Striker tech, 200) | 0 | Artillery (300) | 100 | Player 1 wins with 2 Artillery, 10 Chaff and 3 Scouts alive: 300 + 50 + 48 = 398 | 2,602 | 2,868 |
| 3 | 600 | Rangers (200); Armour for Striker (second Striker tech, 400) | 0 | Shields (300), Dragoons (200), Sniper (100): the limit of 3 packs | 100 + 600 - 600 = 100 | Time runs out with 5 units of player 0 and 9 of player 1 alive: a draw; player 0 loses 9, player 1 loses 5 | 2,593 | 2,863 |

After round 3 the army values are 600 for player 0 (three packs of 200) and 1,100 for player 1.
Every one of player 0's packs fights again in round 4, at full strength.

### 12.9 The look table

The only place that says how a unit kind is drawn (UI8, UI9).
Each shape is drawn inside the circle of the unit's radius, no part of it outside (Q102), so size shows the radius.
Changing a row, for example to point at a model later, changes nothing outside `render`.

| Kind | Shape | Radius |
| --- | --- | --- |
| Striker | triangle, pointing the way the unit faces | 10 |
| Sentinel | square | 20 |
| Ranger | narrow diamond, its long axis the way the unit faces | 10 |
| Scout | ring (a circle with a hollow centre) | 8 |
| Bruiser | hexagon | 15 |
| Artillery | pentagon | 15 |
| Chaff | dot (a small filled circle) | 5 |
| Sniper | plus sign | 10 |
| Skirmisher | chevron (an arrowhead) | 5 |
| Dragoon | octagon | 15 |
| Berserker | five-pointed star | 15 |
| Shield | trapezoid, wide side at the base | 15 |
| Interceptor | three arms, 120 degrees apart, one pointing the way the unit faces | 10 |
| Echo | ring with a filled centre (a filled circle inside a ring) | 12 |
| Seeder | semicircle, its flat side at the back | 12 |
| Summoner | hollow square with a filled circle at its centre | 15 |
| Thrall | teardrop, its point the way the unit faces | 6 |

A unit faces its target, or its direction of movement when it has none, and before it has had either the way it faced on the Build screen, or the centre of the arena where no Build screen showed it; facing is display only and is not in the simulation state.
On the Build screen each unit faces its first target (R17.16, A153), the target it takes in the battle's first tick, so it does not turn when the battle starts (Q205).
On a round robin's Build screen each unit of the opponent's packs is drawn where R16.6 places it, seen in the local player's planning frame.
A planned unit with no first target, as in round 1 before any enemy pack is known, faces along its seat's starting camera direction (section 12.5), towards the enemy side; a unit standing beyond the arena's centre along that direction, as an opponent's packs turned onto the far half of a round robin's board do (section 16.8), faces the opposite way.
Every shape turns with the facing, and its pattern with it.
No two kinds are the same shape turned (A86).

Proportions and times, starting values that the mockups (section 15) may change through this table.
With r the kind's radius: each polygon is the regular one with its corners on the circle of radius r, the triangle, the pentagon and the hexagon with a corner at the front and the square and the octagon with a side at the front (Q101); the narrow diamond is 2 r long and 11/10 r wide; the ring's hole has radius r / 2; the Echo is a filled circle of radius r / 2 inside a ring of outer radius r and width r / 6, which has no front, as the Scout's ring has none, and differs from it by its filled centre (A148); the Seeder is the front half of the disc of radius r, its flat side a diameter across the unit's centre, at right angles to the way it faces (A159); the Summoner is the Sentinel's square, a side at the front and its corners on the circle of radius r, as a frame r / 6 wide, with a filled circle of radius r / 3 at its centre, so it differs from the Sentinel by its hollow and from the Echo by its corners; the Thrall is a filled circle of radius 3 r / 5 whose back touches the circle of radius r, drawn out to a point at the front on that circle by the two straight lines that touch it (A216); the arms of the plus sign and of the three-armed shape are r / 3 wide and reach from the centre to the circle, each ending in a straight edge whose two corners lie on the circle (Q102); the star's inner corners are at r / 2, with an outer corner at the front (Q101); the chevron is a triangle whose back is notched to its centre; the trapezoid's base has its corners at 120 and 240 degrees from the front, and its top is half as wide, all four corners on the circle (Q102).
The health bar is 2 r wide and r / 4 high, never less than 3 pixels high, and sits r / 2 above the shape.
A poisoned unit (`poison_stacks` above 0) shows a small filled triangle pointing down at the left end of its health bar, and a burning one (`burn_ticks` above 0) a small filled chevron pointing up, a triangle whose base is notched to its centre, at the right end, both in the light marks colour, so neither relies on colour (A152).
Each mark is twice as wide and twice as high as the bar is high, so never less than 6 pixels; it stands just outside the bar's outline at its end, touching it, with its middle at the bar's mid-height, so it hides none of the bar's length.
The marks are part of the health bar: they are drawn when the bar is, by the Health bars setting.
With the setting at Impaired the bar is drawn for a unit whose HP is below its maximum, whose `poison_stacks` is above 0 or whose `burn_ticks` is above 0, so a poisoned or burning unit always shows its bar and its mark, also at full HP, as a Berserker that Lifesteal healed to full can be (A169).
A frozen unit, whose `frozen_ticks` is above 0, shows its bar the same way: a reading of A169, "statuses should also reveal the health bar", made by package 53, for treemom to confirm.
A unit on acid (`acid_ticks` above 0; R21.17) shows a small zigzag under its health bar, in the light marks colour: a line of four strokes, down, up, down and up, 1.5 pixels thick, four times as wide as the bar is high and as high as the bar, so never less than 12 pixels wide and 3 high, its top a pixel under the bar's outline and its middle under the bar's.
It is part of the health bar as the other two marks are, and shows the bar the same way with the setting at Impaired.
A unit of level 2 or more is drawn with a level outline in battle (A188): its own shape, turned and sized as it is drawn, in a level colour of section 12.12 under it, eight times, each moved by the outline's width along one of the screen's two axes or two diagonals, so the colour shows as a border of one width all round the shape, on a thin shape such as the Sniper's cross too, and the unit's own look is unchanged inside.
Every level outline of a battle is drawn before any unit, so that in a close formation no outline covers a neighbour's team colour.
The outline is silver at level 2, gold at level 3 and ruby from level 4 on; no level is marked beyond ruby.
Its width is r / 4 in silver, 5 r / 16 in gold and 3 r / 8 in ruby, r being the radius the unit is drawn with (section 10.13), so the three also differ by their width and not by colour alone (R11.4), and never less than 2 pixels at 100% scale (treemom, A189: the first outline, half as wide and 1 pixel at least, was "still quite hard to see").
The least width is the same for all three.
A level outline is the one thing of a unit drawn outside the circle of its radius.
A unit of level 1 has no outline, and so a unit spawned by Scavenge or by Chaff Bay, whose level is 1 (R17.7).
The battle draws no level diamonds, which would crowd the view (treemom, A188); the Build screen draws no level outline: there a pack's level stands in its label (section 10.5).
A splash ring is drawn at the splash radius for 300 ms; a death mark, an X of the unit's size in the colour `#A9B4C2`, for 600 ms.
A damage number rises by 12 points during its 0.6 s and fades over the last 0.2 s.
Projectiles, in world units and never smaller than 2 pixels: a bullet is a dot of radius 2, a laser a line 12 long and 1.5 wide along its direction, a rocket a diamond 8 long and 4 wide.
A pulse is a ring of radius 4, never smaller than 3 pixels.
A delayed blast (R8.8) shows a thin ring at its splash radius that closes to its centre over the second it waits, its radius being the splash radius x `ticks_left` / 30 (with reduced motion: a still ring at the splash radius); when it goes off, the splash ring above is drawn (A148).
A canister in flight (a ground whose `delay` is above 0; R17.18) is a square 4 across, never smaller than 3 pixels, that travels from the Seeder to the ground's `pos` over its `delay`: it is drawn at the point `delay` x the Seeder's projectile speed per tick from `pos` towards the Seeder, and no nearer the Seeder than the Seeder itself (A159).
A ground that lies is a disc at its `radius` outlined in its team's colour: a plain outline when it only slows, crossed by diagonal lines when it burns, dotted when it freezes, both when both, so the kinds of ground do not rely on colour; its lines drift slowly across it, and with reduced motion they do not move.
An acid ground (`acid`; R21.17), which does none of these, is a disc whose outline is a zigzag: a closed line of straight strokes that goes in and out between the circle of its `radius` and one 5 pixels inside it, or a quarter of the radius inside it where that is less, each tooth about 8 pixels wide along the circle and never fewer than 8 teeth; it stands still.
A frozen unit (`frozen_ticks` above 0) is drawn with a ring around it, at 5/4 of its radius, in the light marks colour.
The states that techs 41 to 47 give (section 21.6; UI29) are read from the unit's fields and drawn with these marks, which differ by their shape and never by colour alone:
- An intangible unit (R21.1) is drawn as its outline only: every edge of its shape as a dashed line in its team's colour, 1.5 pixels wide, with no fill, no pattern and no level outline.
  Its health bar is hollow: the bar's outline with nothing inside but a line a pixel wide where its HP ends.
- A reviving unit (R21.6) is drawn the same, with its health bar filling: the bar's outline, and its HP in the light marks colour as it rises, over nothing.
  It has no ring of a frozen unit, unless its `frozen_ticks` is above 0 too.
- A shrouded unit (`shrouded` 1) has a dotted ring just outside its own shape, at 3/2 of its radius, in its team's colour.
- A bulked-up unit (`bulk_ticks` above 0) has a second outline of its own shape just outside its own, 3/2 as large, in its team's colour: for a Bruiser a second hexagon.
- A unit with haste (`haste_ticks` above 0) shows two small open chevrons behind it, one after the other, pointing the way it faces, in the light marks colour; they drift back from it, and with reduced motion they stand still.
  The first starts 5/4 of the unit's radius from its centre, never less than 4 pixels outside the shape, and each is 4/5 of the radius across, never less than 6 pixels.
- The dotted ring and the second outline are never less than 4 pixels outside the shape, so they stay clear of a level outline at a far zoom, and are 1.5 pixels wide.
- They are drawn whatever the Health bars setting is, and change nothing of when a health bar is drawn.
An instant shot (R8.11) is a line 2 pixels wide from the attacker to the point where the shot ended, in the attacker's team colour, drawn for 150 ms and fading out over that time; with reduced motion on it is drawn for the same time without fading (A146).

### 12.10 Input actions and default keys

Every rebindable control is a named action in one table in the `settings` crate (ST6).
The interface asks for actions, never for keys.
Each action has two key slots, a first and a second; either can be empty.
A slot holds one key, alone or with Ctrl, Alt or both.
Key names are the window library's physical key names.
On screen a key is shown by its name in the text table, such as "Page Down" or "Numpad 5", or by its physical name when the table has none (Q110).

| Action | Default keys (first; second) | Active when |
| --- | --- | --- |
| `camera.pan_up`, `camera.pan_down`, `camera.pan_left`, `camera.pan_right` | W, S, A, D; Up, Down, Left, Right (Q153) | Build, Battle, Result |
| `camera.rotate_left`, `camera.rotate_right` | Q, E; none | Build, Battle, Result |
| `camera.zoom_in`, `camera.zoom_out` | = and -; none | Build, Battle, Result |
| `camera.recentre` | Space; none (Q156) | Build, Battle, Result |
| `camera.reset_rotation` | End; none | Build, Battle, Result |
| `build.rotate` | R; none | Build |
| `build.refund` | Z; none (Q159) | Build; on a focused tile or Level up of the info box it refunds that purchase (section 10.5). A settings file that names it `build.sell`, as it was called until package 71, is read as naming it |
| `build.sell_pack` | X; none (P71.6) | Build: it sells the selected pack, or presses the Sell button over the field (section 20.10). It is newer than settings files players have: one that does not name it and gives its default key to another action leaves it unbound |
| `build.undo` | Ctrl+Z; none | Build |
| `build.toggle_grid` | G; none | Build, also after Lock in |
| `build.next_pack`, `build.previous_pack` | . and ,; none | Build, also after Lock in |
| `build.lock_in` | Ctrl+Enter; none | Build |
| `build.cards` | C; none | Build, also after Lock in: it folds and opens the offer of reinforcement cards (section 20.10) |
| `battle.speed_up`, `battle.speed_down` | ] and [; none | Battle |
| `battle.inspect_next`, `battle.inspect_previous` | . and ,; none | Battle |
| `battle.next_board`, `battle.previous_board` | Page Down and Page Up; none | Battle (section 16.8: a round robin's board tabs; nothing in another mode) |
| `chat.open` | T; none | Lobby and every state of an online match |
| `gameover.rematch` | R; none | Game over |
| `display.toggle_fullscreen` | F11; none | everywhere |
| `feedback.open` | F8; none | everywhere, while no text field has focus and no dialog is showing (section 10.14; Q229) |
| `debug.overlay` | F3; none | everywhere, when debug tools are on |
| `debug.panel` | F4; none | everywhere but in an online match, when debug tools are on |

For the camera actions "Build" includes the time after Lock in and the wait for plans.
For a build action "Build" ends when the local player locks in, unless its entry says "also after Lock in": `build.toggle_grid`, `build.next_pack`, `build.previous_pack` and `build.cards` stay active until the battle starts, and the build actions that edit do not (Q130, A192).

Fixed keys and buttons, shown in the list but not rebindable, because they are how the interface itself is operated (W1).
Space and the arrow keys also hold default bindings, and W, A, S and D also move through menus:

- Tab and Shift+Tab: the next and the previous stop.
  Enter: activate.
  Escape: back, cancel, clear the selection, or the escape menu.
  Space: activate, as Enter does, in menus, the lobby, dialogs and on every screen but Build, Battle and Result; a dialog or the escape menu open over one of those three screens counts as a menu.
  Space is also the default key of `camera.recentre`.
  Where Space activates, the interface sees it before the actions do (section 5.4), so it presses a focused button, or toggles or steps any other control it activates, and its binding fires only while no such control has focus (Q156).
  On the Build, Battle and Result screens Space activates nothing: it never presses, toggles or steps the focused control there, and its binding fires whatever has focus, so with the default keys Space always recentres the camera there; Enter still activates (Q216).
  With the setting "Arrow keys move packs" on (section 12.11), Space activates on those three screens too, as everywhere else.
  The rule belongs to the key Space, not to the action: `camera.recentre` stays rebindable, and whatever action Space is bound to fires on those screens.
- The arrow keys: inside a menu or a group they move between items or change a value.
  Elsewhere they are the second keys of the pan actions by default, so in Build, Battle and Result they pan the camera unless the focused control is a group that uses them (such as the shop or the chat panel's list); the field of the Build screen does not use them, so there they act only through their bindings, and a player who rebinds or clears them pans with the keys they chose (Q153, Q222).
  With the setting "Arrow keys move packs" on (section 12.11), the arrow keys in the field of the Build screen move the selected packs by 10 instead, whatever they are bound to, and act through their bindings while no selected pack can be moved (Q148); the camera pans with whatever keys the pan actions are bound to (Q222).
  The Build screen opens with focus on the field (Q216); the Battle screen opens with no control focused; the Result screen opens with focus on Continue, a button, which does not use them.
- W, A, S and D: inside a menu or a group they do what Up, Left, Down and Right do, on every screen but Build, Battle and Result (where they are the first keys of the pan actions) and in every menu and dialog open over those, never while a text field has focus (Q171).
  They are not fixed keys: they can be bound to actions like any key, and a binding of them fires where no focused control uses them.
- Shift is a modifier with fixed meanings and is never part of a binding: with the arrow keys moving packs it makes the step 1; with `build.next_pack` and `build.previous_pack` it adds to the selection; with a click or a drag box it adds to the selection.
  A binding fires whether or not Shift is held.
- Mouse: the left button buys from the shop, selects, drags and grabs; a left drag that starts on empty ground draws the selection box; a click on a selected pack grabs it, and the next click places what is grabbed (section 10.5; A123); in battle the left button selects a unit and keeps its card shown (section 10.6; A124); the middle button and the right button drag the camera (A123, in place of Q172's "the right button has no use"); on the Build field a right click, with no drag, clears the selection or puts grabbed packs back, and a middle click turns the packs that are grabbed or dragged (section 10.5; brief B0.23); a right click on a tile or on Level up of the Build screen's info box refunds what was bought there this build phase (section 10.5; A195); the wheel scrolls the panel, list or chart under the cursor and zooms the camera over open arena (section 10.12; A123).

How a key press is matched: a binding fires when its key goes down with exactly the Ctrl and Alt state the binding names.
Bindings with Ctrl or Alt whose action is active in the current state are matched before the interface sees the key (section 5.4), so Ctrl+Enter locks in and does not activate the focused control.
No action fires while a text field has focus, and none but `display.toggle_fullscreen` while a menu or dialog is open; that one does not fire either while the dialog "Keep these settings?" is showing (section 10.9; Q215).

Rebinding rules: on the Controls page each action shows its two slots, each with Change and Clear.
Change waits for a key (with or without Ctrl and Alt); Escape pressed alone cancels, and any other fixed key pressed alone shows a short note while the wait goes on (Q120).
Two actions conflict when they hold the same key with the same modifiers and their "Active when" entries share a state.
An action that is active only "when debug tools are on" takes part in conflicts only while the debug tools setting is on, so with the setting off its keys are free for other actions; if the setting is then switched on while another action holds such a key, that other action keeps the key and the debug action's slot is emptied (Q75).
On a conflict the page says "KEY is already used by ACTION." and offers Swap (the other action's slot gets the key this slot held before) or Cancel, with focus on Cancel (Q120).
Tab, Enter and Escape cannot be assigned alone: they are accepted only together with Ctrl or Alt.
Space and the arrow keys are accepted alone too, as the defaults use them; their fixed meanings keep the first claim wherever the focused control uses them (Q153, Q156), except Space on the Build, Battle and Result screens, where it has no fixed meaning while the setting "Arrow keys move packs" is off (Q216).
"Reset this page" restores the defaults.

### 12.11 Client settings

Stored in `settings.toml` (section 13.1).
The defaults form the file a first start writes:

```toml
version = 2

[display]
mode = "windowed"            # "windowed", "borderless", "exclusive"
window_width = 1280
window_height = 720
monitor = ""                 # the monitor's name as the system reports it; "" is the primary one
exclusive_width = 0          # 0 in all three: the monitor's current mode
exclusive_height = 0
exclusive_refresh_mhz = 0
vsync = true
frame_cap = 0                # 0 is off; otherwise 30 to 360 (1 to 29 are read as 30)
interface_scale = 100        # per cent, 75 to 150

[controls]
pan_speed = 100              # per cent, 25 to 300
zoom_speed = 100             # per cent, 25 to 300
rotation_speed = 90          # degrees per second, 30 to 180
edge_scrolling = false
camera_easing_ms = 100       # 0 to 300
arrows_move_packs = false    # accessibility: the arrow keys move the selected packs on the Build screen

[controls.bindings]          # one entry per action that differs from its default
# "build.rotate" = ["KeyR", ""]

[interface]
reduced_motion = false
team_patterns = "normal"     # "normal", "bold"
health_bars = "damaged"      # "always", "damaged", "never"
damage_numbers = false
pack_names = true            # the Build screen writes each pack's name above it
timer_alert = true           # the large countdown for a timer's last 15 seconds
tutorial_seen = false        # the main menu no longer offers the tutorial

[network]
display_name = ""            # the first start fills in "Player" and four digits
relay = ""                   # "" is the library's public relays; otherwise a relay URL
share_matches = false        # send each finished match to the game's developers
share_asked = false          # the main menu no longer asks about share_matches

[logging]
event_level = "normal"       # "normal", "detail"
diag_level = "warn"          # "error", "warn", "info", "debug"
log_dir = ""                 # "" is the default folder
network_diagnostics = false

[lobby]
ai_level = "medium"          # "easy", "medium", "hard": the level a new AI seat starts at
```

`tutorial_seen` (UI26) is written at once when it is set, as a changed display name is; nothing sets it back, and Apply on the Settings screen keeps it as it is.
A missing key takes its default, so `version` did not rise for it.

`share_asked` (R22.1) is written at once in the same way, with `share_matches` when the main menu's prompt is answered "Share matches" (R22.2); nothing sets it back, Apply keeps it as it is, and `version` did not rise for the two keys.

`ai_level` (R19.2) is the level the local player, as host or against the AI, last gave an AI seat; one key serves the online lobbies and those against the AI (P63.3).
The game writes it when the player changes an AI seat's level, at once, as it writes a changed display name.
It made `version` 2: a file of version 1 is read as before and its missing `ai_level` is `"medium"`; the game writes version 2, which a build from before this key sets aside as a newer file (section 13.1).

The file may also hold the host's remembered match settings (section 4.4, A142), which no first start writes: one table under `[lobby]` per kind of lobby and mode, `[lobby.online_duel]`, `[lobby.online_ffa]`, `[lobby.online_rr]`, `[lobby.ai_duel]`, `[lobby.ai_ffa]` and `[lobby.ai_rr]`.
The game writes a table when the local player, as host or against the AI, starts a match in that kind of lobby and mode, with the settings the match started with.
A lobby opens on the duel with the duel's table, and as section 4.4 says where there is none; when the Mode setting changes, the mode chosen takes its table, or else the lobby keeps the settings it has, a walls setting the mode does not allow becoming off.

```toml
[lobby.online_duel]
walls = 0                    # the walls setting of R16.1: 0 off, 6 random, or a wall layout the mode allows
draft_ban = false
build_timer_s = 60           # 30, 60, 90, 120, 180, or 0 for No limit
last_player_timer = false
starting_lp = 3000           # 1 to 10,000
points_to_win = 3000         # 2000, 3000, 5000
bans_per_player = 2          # 1 to 3
gold_per_round = 200         # 150, 200, 300
packs_per_round = 3          # 2 to 5
longest_battle_s = 180       # 180, 240, 360
starting_gold = 100          # 0, 100, 200
cards = true                 # reinforcement cards (R20.1)
```

In a `[lobby]` table a value that is not one of its setting's values, or a walls setting the mode does not allow, takes the value section 4.4 starts the setting at.
The key `ai_builder` of a `[lobby]` table went with the setting (R19.2): a file that still holds it is read as any file with an unknown key, and the key is not written again.

The value `damaged` of `health_bars` is the choice the Settings screen names Impaired: the file keeps the word it had when the choice was "When damaged", so a file an older build wrote reads as before and `version` did not rise for it (A169).

Loading: a value outside its range is clamped; a value of the wrong type, or a missing key, takes its default; unknown keys are ignored.
No number has a step when it is loaded: every number, the interface scale included, keeps any whole value in its range (Q119).
A negative number is read as 0 before it is clamped, and a `version` of the wrong type counts as 2.
The window size has no range and is not clamped.
In `[controls.bindings]`, an entry that is not two texts, or whose text is not a key, is ignored and the action keeps its defaults; a binding that conflicts with an action earlier in the table of section 12.10, or that puts Tab, Enter or Escape alone in a slot, leaves that slot empty, so the earlier action keeps a contested key.
A file that is not valid TOML, or whose `version` is higher than 2, is set aside as section 13.1 says.
A binding is the key's physical name with `Ctrl+` and `Alt+` in front where they apply.

| Group | Setting | Values | Default | On the settings screen |
| --- | --- | --- | --- | --- |
| Display | Mode | windowed, borderless, exclusive (not on Wayland) | windowed | yes |
| Display | Window size (windowed) | remembered | 1,280 x 720 | no: it follows the window |
| Display | Monitor | the monitors the system reports | the primary one | yes |
| Display | Resolution and refresh rate (exclusive only) | the modes the monitor reports | the monitor's current mode | yes |
| Display | Vertical sync | on, off | on | yes |
| Display | Frame-rate cap | off, or 30 to 360 | off | yes |
| Display | Interface scale | 75% to 150% (Q119; A156) | 100% | yes |
| Controls | Key bindings | section 12.10 | section 12.10 | yes |
| Controls | Pan speed | 25% to 300% | 100% | yes |
| Controls | Zoom speed | 25% to 300% | 100% | yes |
| Controls | Rotation speed | 30 to 180 degrees per second | 90 | yes |
| Controls | Edge scrolling | on, off | off | yes |
| Controls | Camera easing | 0 to 300 ms | 100 ms | yes |
| Controls | Arrow keys move packs (accessibility) | on, off: on, the arrow keys in the Build screen's field move the selected packs instead of panning the camera (section 10.5; Q148), and Space activates the focused control on the Build, Battle and Result screens as it does elsewhere; off, Space there only fires its binding, by default recentring the camera (section 12.10; Q216) | off | yes |
| Interface | Reduced motion | on, off | off | yes |
| Interface | Team patterns | normal, bold (pattern lines twice as wide, section 12.6) | normal | yes |
| Interface | Health bars | never, impaired (a unit that has lost HP, or is poisoned, burning, frozen or on acid; section 12.9), always (A169) | impaired | yes |
| Interface | Damage numbers (section 10.6) | on, off | off | yes |
| Interface | Pack names (section 10.5; A196) | on, off: off, a pack's label carries its name only while the pack is hovered, selected, dragged or grabbed | on | yes, with the line "On the Build screen, write each pack's name above it" |
| Interface | Timer alert (section 10.1) | on, off | on | yes, with the line "A large countdown for the last 15 seconds of a timer" |
| Interface | Tutorial offer (sections 10.2 and 10.17) | seen, not seen | not seen | no: the main menu and the tutorial set it |
| Network | Display name | up to 24 characters; a longer one found in the settings file is replaced by the default (Q74) | "Player" and four digits, made at the first start | yes |
| Network | Relay address (under Advanced) | empty, or a relay URL | empty | yes |
| Network | Share matches (section 22.1) | on, off | off | yes, with the line "Send each finished match to the game's developers, for improving and balancing the game" |
| Network | Share matches asked (section 22.1) | asked, not asked | not asked | no: the main menu's prompt sets it |
| Logging | Game event level | normal, detail | normal | yes |
| Logging | Diagnostics level (our own crates; other crates stay at warn) | error, warn, info, debug | warn | yes |
| Logging | Log folder | empty (the default folder), or a folder | empty | no: the file or `--log-dir` only; the screen shows "default" or "custom" |
| Logging | Network diagnostics | on, off | off | yes |
| Lobby | The host's last match settings, per kind of lobby and mode | section 4.4 | none: section 4.4's | no: kept when a match starts (A142) |

### 12.12 Interface colours

The theme's colours.
Every pair used for text or for a control passes the contrast rules of section 11; the automated check (W8) computes them from this table.

| Role | Colour | Contrast on the background `#14171C` | On a panel `#1E232B` | On a raised control `#2A313B` |
| --- | --- | --- | --- | --- |
| Text | `#E8ECF1` | 15.1 : 1 | 13.3 : 1 | 11.1 : 1 |
| Muted text | `#A9B4C2` | 8.5 : 1 | 7.5 : 1 | 6.2 : 1 |
| Accent (links, the primary button's fill) | `#5AB0FF` | 7.8 : 1 | 6.8 : 1 | 5.7 : 1 |
| Focus ring | `#FFD23F` | 12.4 : 1 | 10.9 : 1 | 9.1 : 1 |
| Warning and error | `#FF8A80` | 7.9 : 1 | 6.9 : 1 | 5.7 : 1 |
| Success | `#7BD88F` | 10.3 : 1 | 9.1 : 1 | 7.5 : 1 |
| Control outline (Q105) | `#6B7686` | 3.9 : 1 | 3.4 : 1 | 2.8 : 1 |
| Divider (Q106) | `#3A424E` | 1.8 : 1 | 1.6 : 1 | 1.3 : 1 |

Buttons, fields and check boxes have a 1-point outline in the control outline colour, the same grey as the walls; it needs 3 : 1 on the surfaces controls sit on, the background and a panel, and no rule asks it of a raised control (Q105).
Dividers are the thin lines between the rows and parts of a panel; they are decoration and need no contrast (Q106).

Text on the accent fill uses `#14171C` (7.8 : 1).
The tier stripes of the shop (section 10.5) are the muted text colour for tier 1, the accent colour for tier 2 and `#E8B84A` for tier 3 (7.1 : 1 on a raised control; a stripe needs 3 : 1).

The world colours are every colour `render` draws in the world with, apart from the team colours and the pattern ink of section 12.6 and the theme colours named below (Q212).
They are held in `render`'s look table, not in the `ui` theme.
The mockups (section 15) may change these colours through a change to this table.

| World colour | Colour | Where |
| --- | --- | --- |
| Arena ground | `#1B1E24` | the ground inside the arena |
| Outside the arena | `#14171C` | the view beyond the arena's edge, darker than the ground, as the mockups draw it (Q207) |
| Arena edge | `#3A424E` | a line one pixel wide along the arena's boundary (Q207) |
| Walls | `#6B7686` | a wall's fill (3.6 : 1 on the ground) |
| Deploy-zone line | `#8FA3B8` | the centre line and the outline of the local player's deploy zone (6.4 : 1 on the ground) |
| Grid | `#262B33` | the Build screen's optional grid (section 10.5) |
| Light marks | `#E8ECF1` | health bars, splash rings, the arc of a barrier's HP, the cross on packs dragged onto an invalid spot, the edge of a wall, range circles (sections 10.5 and 10.6), and the debug views' unit IDs and hit discs |
| Death mark | `#A9B4C2` | the X where a unit died (section 12.9) |
| Minimum range | `#FF4D4D` | the outline and see-through fill of the ground within a unit's minimum range, where it cannot fire (sections 10.5 and 10.6; A128) |
| Level: silver | `#B8C2CF` | the level outline of a unit of level 2 in battle (section 12.9; A188) |
| Level: gold | `#FFE680` | the level outline of a unit of level 3 |
| Level: ruby | `#E8274B` | the level outline of a unit of level 4 or more |
| Debug: reachable cell | `#5AB0FF` | a cell of the distance field view (section 13.7) that a path reaches, more opaque the nearer it is to a source |
| Debug: unreached cell | `#FF5C8A` | a cell of the distance field view that no path reaches, or a blocked one |
| Debug: uniform grid | `#E8B84A` | the uniform grid view (section 13.7) |

Three theme colours are drawn in the world, and `game` hands them to `render` with each frame of the Build screen, so each is said once, in the theme: the success colour and the warning colour of the packs (section 10.5), and the focus ring colour `#FFD23F` of the selection's corner brackets, as the mockups draw them (Q212).
A wall is drawn as the mockups draw it (Q208): filled in the wall colour, crossed by diagonal lines in the ground colour, 2 pixels wide and 12 pixels apart along the screen's x, and edged by a line one pixel wide in the light colour.
Outside the arena the view shows the colour of that row, with the arena's edge line along the boundary, on every screen that shows the arena (Q207).

The pairs the automated check computes (R11.8): each of the six roles from Text to Success on each of the three backgrounds, at 4.5 : 1; the text on the accent fill, at 4.5 : 1; the control outline on the background and on a panel, at 3 : 1 (Q105); the focus ring on each of the three backgrounds, at 3 : 1 (the ring is drawn around a control, on the surface the control sits on, with a gap of one pixel, so that surface is what is behind it); each team colour of section 12.6 on the arena ground and on each of the three backgrounds, at 3 : 1; walls and the deploy-zone line on the arena ground, at 3 : 1.

**The look files (VZ5; Q213).** The colours of this section, the team colours of section 12.6 and the tier stripe colours are also kept in a source file, `look/palette.toml`, under the names these tables use; the rules of the look that are not numbers (the patterns and what tells them apart, not colour alone, the contrast rules) are listed in `look/rules.md`, each in a few lines with the section of this document that is the rule.
This document stays the law: the rules file adds no rule, and a colour is changed here, in the palette file and in the crate's table in one pull request.
Tests in `render` and `ui` read the palette file and fail when a colour table of the crate differs from it.
In the first milestone the game does not read these files when it runs; loading the palettes at start from the data folder is later work.

### 12.13 Derived values

Computed from the tables above with the arithmetic of section 6; each was recomputed independently of any game code.
"Raw" is the fixed-point integer (value x 65,536).
The nominal interval is 30 divided by the rate; the game uses the raw interval of section 8.5, which differs from it in the last digits where the rate is not exact in binary (Sentinel, Artillery, Sniper, Dragoon, Interceptor).
The Summoner has no interval: its rate of 0 is never divided by (R21.12).
The Thrall has no pack, so its unit value is the 15 of R21.13 and it has no pack HP; with Ranged Spawns its projectile moves 382,293 raw per tick, a Skirmisher's.

| Kind | Attacks/s raw | Nominal interval, ticks | Interval raw | Move per tick raw | Projectile per tick raw | Damage per second | Unit value | Pack HP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Striker | 40,960 | 48 | 3,145,728 | 152,917 | 436,906 | 131.25 | 66 | 1,800 |
| Sentinel | 26,214 | 75 | 4,915,275 | 70,997 | - | 34 | 100 | 4,400 |
| Ranger | 24,576 | 80 | 5,242,880 | 87,381 | 546,133 | 69.375 | 66 | 2,550 |
| Scout | 49,152 | 40 | 2,621,440 | 207,530 | 327,680 | 60 | 16 | 2,040 |
| Bruiser | 32,768 | 60 | 3,932,160 | 98,304 | - | 80 | 100 | 3,000 |
| Artillery | 13,107 | 150 | 9,830,550 | 54,613 | 327,680 | 90 | 150 | 1,700 |
| Chaff | 49,152 | 40 | 2,621,440 | 218,453 | - | 33.75 | 5 | 1,980 |
| Sniper | 9,830 | 200 | 13,107,733 | 49,152 | - (instant) | 120 | 100 | 650 |
| Skirmisher | 65,536 | 30 | 1,966,080 | 163,840 | 382,293 | 30 | 8 | 1,080 |
| Dragoon | 18,022 | 109.0909 | 7,149,540 | 92,842 | 382,293 | 49.5 | 50 | 3,600 |
| Berserker | 49,152 | 40 | 2,621,440 | 141,994 | - | 101.25 | 66 | 3,000 |
| Shield | 16,384 | 120 | 7,864,320 | 60,074 | - | 15 | 150 | 2,600 |
| Interceptor | 39,322 | 50 | 3,276,766 | 109,226 | 491,520 | 72 | 66 | 1,800 |
| Echo | 32,768 | 60 | 3,932,160 | 81,920 | 273,066 | 140 | 200 | 1,800 |
| Seeder | 8,192 | 240 | 15,728,640 | 76,458 | 273,066 (canister) | 0 | 100 | 1,800 |
| Summoner | 0 | - | - | 65,536 | - (summon) | 0 | 300 | 1,200 |
| Thrall | 32,768 | 60 | 3,932,160 | 141,994 | - | 60 | 15 | - |

### 12.14 The data against the domain rules

Each consistency rule of `context/domain.md`, and how the data and rules of this document satisfy it.
The numbers were recomputed by hand for this check (S7).

| Rule | How it is met |
| --- | --- |
| 1. Player IDs are canonical | Slots 0 to 7 (R6.17); every message carries `from` (R7.4); the layouts key seats by slot (12.5) |
| 2. Unit IDs unique, assigned by the owner | R6.19, R8.22: the slot is in the ID, no two packs hold the same counter at the same time (Q81), spawned units use a separate range |
| 3. Sixteen kinds have a pack, and one, the Thrall, is spawned | 12.1 has 17 rows; 12.2 has 16 rows, one per kind that can be bought, and none for the Thrall (R21.13) |
| 4. Pack size = rows x columns | 12.2: 18, 12, 6, 1, 3, 2, 2, 3, 4, 3, 3, 1, 2, 2, 2, 1; R8.23 creates exactly that many units |
| 5. Tier = cost / 100, in 1 to 3 | 12.2: costs 100, 200, 300 only |
| 6. Unit value = cost / size, rounded down | 12.2: 100/18 = 5, 100/12 = 8, 100/6 = 16, 100/1 = 100, 200/3 = 66, 200/2 = 100, 200/4 = 50, 200/1 = 200, 300/2 = 150, 300/1 = 300 |
| 7. A tech lists its kinds; owned at most once per kind, or up to three times for a tech with levels | 12.3 "Applies to" and its list of the techs with levels; R8.22 step 4 |
| 8. Tech cost = 200 + 200 x owned for that kind, each level counted | R8.22 step 4; example 14 of 8.13 |
| 9. Stats = base stats with the owner's techs in purchase order, then the owner's held cards in the order taken | R8.1, R20.19 |
| 10. Melee means projectile "none", with projectile speed 0; minimum range < range | 12.1: the five kinds with projectile "none" have speed 0, and the only other kind with speed 0 is the Sniper, whose projectile is "instant" (ranged, R8.11); the Seeder's "canister" is ranged too, with speed 250 (R17.17); the Summoner's "summon" is ranged, attacks nothing and has speed 0 (R21.12); the Thrall, the sixth melee row, has speed 0, and 350 as a bullet's with Ranged Spawns (R21.15); Artillery 150 < 400, Sniper 150 < 500 (75 with Stabilizer) |
| 11. HP between 0 and maximum; dead units never act; a reviving unit is alive with 0 HP | R8.12 (HP never below 0; the fall of R21.6), R8.11 (Lifesteal capped; the reviving unit's HP, Bulk Up's healing and Field Repairs capped), section 6.6 |
| 12. Gold never negative; the match's gold per round x n, 200 x n to start, plus unspent | R8.20, R8.22 step 5; the ledger of 12.8 |
| 13. LP starts at the match's starting life points, 3,000 to start, and only falls; out at 0 or below; all out in the same round is a draw | R8.20, R8.16 (LP is only ever subtracted), R8.30; example 17 of 8.13 |
| 14. Round damage = value of the winner's survivors | R8.16; example 15 of 8.13 |
| 15. Packs inside the deploy zone, not overlapping | R8.24 |
| 16. A banned kind is absent from purchases | R8.29, R8.22 step 1 |
| 17. Same inputs, same state on every client | Section 6; confirmed by digests (R6.29) |
| 18. No real person in examples | Examples use slot numbers ("player 0", "player 1") and the placeholder NAME |

### 12.15 The AI's roles

What the AI's placement reads of each kind (R19.10, section 8.12); no battle reads it.
Every kind has one role, and a kind's row depth is the least depth of R19.7 at which Medium and Hard try a pack of it (R19.14).
A melee kind's row depth is its role's; a kind that is not melee has 110 + (r - 100) x 5/4, rounded down, whatever its role, where r is the range the AI reads for it (R19.10; A215, A226).
For an AI that owns no level of Range, which counts the first level's 40 for the eight kinds that can buy it, the row depths are: the Scout 160, the Dragoon 185, the Striker and the Skirmisher 235, the Summoner 235, the Echo 285, the Seeder 310, the Interceptor 347, the Ranger 410, the Artillery 485 and the Sniper 610.
A pack stands at a depth drawn from its row depth to 30 more (R19.14).
Until A215 the roles Line and Back had the depths 260 and 400, and the Dragoon and the Scout the Front row's 110; from A215 until A226 a kind that is not melee had its range of section 12.1 plus 10.

| Role | Kinds | Row depth |
| --- | --- | --- |
| Screen | Chaff | 40 |
| Front | Sentinel, Bruiser, Dragoon, Berserker, Scout | 110 |
| Support | Shield, Summoner | 180 |
| Line | Striker, Ranger, Skirmisher, Interceptor, Echo, Seeder | by range |
| Back | Artillery, Sniper | by range |

The **fast** kinds are Scout, Skirmisher and Berserker.
The **long-range** kinds are Ranger, Artillery, Sniper and Interceptor.
They are the kinds whose range is 250 or more (R19.10); the Echo was one of them until its range became 200 (A214, A215).

### 12.16 The AI's counter table

What the AI's buying reads of each kind against each kind (R19.16, R19.17); no battle reads it.
The number is the row kind's against the column kind, in the order of section 12.1: a whole number from -2 to +2, and 0 against itself.

It is filled from `mech-harness balance matrix --seeds 2`, by the row kind's win share W against the column kind: 75 or more gives +2, 60 to 74 gives +1, 41 to 59 gives 0, 26 to 40 gives -1, 25 or less gives -2.
Package 55 ran it on commit `9aee76cf`, with the Echo as one unit with the numbers of A212 and Chaff Bay (sections 12.1 to 12.3); the matrix it printed is kept with the project's files as `balance/ai-counter-table-2026-12-22/matrix-echo-1800.md`.
Six numbers changed with it from the table of the package's earlier run: the Echo's against the Sentinel and against the Chaff, from -2 to +2, and theirs against the Echo, from +2 to -2; the Echo's against the Skirmisher, from -2 to 0, and the Skirmisher's against the Echo, from +2 to 0.
The Interceptor won 75% (3 of 4 battles) against the Echo in that run where it had won every one, which was still +2 and -2.
Package 55's earlier run, on commit `2be67beb` with the Echo's numbers of A193, is `matrix.md` in the same folder; it changed two numbers, the Echo's against the Shield, from -2 to +2, and the Shield's against the Echo, from +2 to -2.
Package 62 first ran it on commit `927f5260`, whose simulation is that of version 0.6.1; that matrix is `balance/ai-counter-table-2026-12-21/matrix.md`.
The ranges of A214 (the Dragoon's 120, the Echo's 200, the Artillery's 400) were run on package 55's code with those three numbers changed; that matrix is `balance/ranges-2026-12-22/after/matrix.md`.
Six numbers changed with it: the Striker's against the Dragoon, from -2 to 0, and the Dragoon's against the Striker, from +2 to 0; the Sentinel's against the Echo, from -2 to 0, and the Echo's against the Sentinel, from +2 to 0; the Skirmisher's against the Echo, from 0 to -2, and the Echo's against the Skirmisher, from 0 to +2.
Package 79 ran it with the Summoner at the numbers of A239 (4 Thralls of 400 HP and 120 damage), which gave its row and its column; no other number changed, and that matrix is `balance/summoner-2026-12-23/matrix.md`.
Alone, without a front line, a Summoner's Thralls then beat the Sentinel, the Shield and the Seeder and lost to every other kind.
With every action taking twice as long (A253) the matrix was run again on the branch of that change; it is kept with the project's files as `balance/longer-battles-2026-12-25/matrix.md`.
Sixteen numbers changed with it.
A Summoner still summons every 210 ticks, so in a battle of twice the length it summons twice the groups: alone it now also beats the Ranger, the Dragoon, the Interceptor and the Echo, from -2 to +2 and theirs against it from +2 to -2, and draws with the Sniper, from -2 to 0 and from +2 to 0.
The Striker's against the Ranger went from 0 to +2 and the Ranger's against the Striker from 0 to -2; the Skirmisher's against the Scout from 0 to +2 and the Scout's against the Skirmisher from 0 to -2; the Chaff's against the Shield from +2 to 0 and the Shield's against the Chaff from -2 to 0.
With the Chaff at 45 damage and a move speed of 100 (A257) the matrix was run again; it is kept with the project's files as `balance/chaff-2026-12-26/s100d45-matrix.md`.
Ten numbers changed with it, all the Chaff's: alone it now beats the Scout, the Dragoon, the Berserker and the Echo, from -2 to +2 and theirs against it from +2 to -2, and the Shield, from 0 to +2 and from 0 to -2.
It still loses to the Sentinel and the Bruiser, whose armour and splash are what stops it.
With a Summoner summoning every 300 ticks (A281) the matrix was run again; it is kept with the project's files as `balance/summoner-2027-01-02/after/matrix.md`.
Six numbers changed with it, all the Summoner's: alone it now loses to the Sniper and the Echo, from 0 and from +2 to -2 and theirs against it from 0 and from -2 to +2, and draws with the Interceptor, from +2 to 0 and from -2 to 0.
The Thrall, a spawned kind, has no row and no column (R21.13).
A balance change runs the matrix again and changes the table with it (`context/balance/README.md`).

| | Str | Sen | Ran | Sco | Bru | Art | Cha | Sni | Ski | Dra | Ber | Shi | Int | Ech | See | Sum |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Striker | 0 | +2 | +2 | -2 | +2 | -2 | -2 | -2 | -2 | 0 | -2 | +2 | +2 | +2 | +2 | +2 |
| Sentinel | -2 | 0 | -2 | -2 | -2 | +2 | +2 | 0 | +2 | -2 | -2 | +2 | +2 | 0 | +2 | -2 |
| Ranger | -2 | +2 | 0 | -2 | +2 | -2 | -2 | +2 | -2 | -2 | -2 | +2 | +2 | +2 | +2 | -2 |
| Scout | +2 | +2 | +2 | 0 | +2 | +2 | -2 | +2 | -2 | +2 | +2 | +2 | +2 | +2 | +2 | +2 |
| Bruiser | -2 | +2 | -2 | -2 | 0 | +2 | +2 | +2 | +2 | -2 | -2 | +2 | +2 | +2 | +2 | +2 |
| Artillery | +2 | -2 | +2 | -2 | -2 | 0 | -2 | -2 | 0 | -2 | -2 | -2 | -2 | +2 | +2 | +2 |
| Chaff | +2 | -2 | +2 | +2 | -2 | +2 | 0 | +2 | +2 | +2 | +2 | +2 | +2 | +2 | +2 | +2 |
| Sniper | +2 | 0 | -2 | -2 | -2 | +2 | -2 | 0 | -2 | -2 | -2 | +2 | +2 | +2 | +2 | +2 |
| Skirmisher | +2 | -2 | +2 | +2 | -2 | 0 | -2 | +2 | 0 | -2 | -2 | +2 | +2 | -2 | +2 | +2 |
| Dragoon | 0 | +2 | +2 | -2 | +2 | +2 | -2 | +2 | +2 | 0 | -2 | +2 | +2 | +2 | +2 | -2 |
| Berserker | +2 | +2 | +2 | -2 | +2 | +2 | -2 | +2 | +2 | +2 | 0 | +2 | +2 | +2 | +2 | +2 |
| Shield | -2 | -2 | -2 | -2 | -2 | +2 | -2 | -2 | -2 | -2 | -2 | 0 | -2 | -2 | +2 | -2 |
| Interceptor | -2 | -2 | -2 | -2 | -2 | +2 | -2 | -2 | -2 | -2 | -2 | +2 | 0 | +2 | +2 | 0 |
| Echo | -2 | 0 | -2 | -2 | -2 | -2 | -2 | -2 | +2 | -2 | -2 | +2 | -2 | 0 | +2 | +2 |
| Seeder | -2 | -2 | -2 | -2 | -2 | -2 | -2 | -2 | -2 | -2 | -2 | -2 | -2 | -2 | 0 | -2 |
| Summoner | -2 | +2 | +2 | -2 | -2 | -2 | -2 | -2 | -2 | +2 | -2 | +2 | 0 | -2 | +2 | 0 |

### 12.17 Reinforcement cards

The cards of section 20 (moved here by package 65): what the offer draws from (R20.3) and what a plan pays for one (R8.22).
Every number is a first number (section 20, "First numbers").

- **R20.12 Cost steps (A202).** treemom: "Each card can have an associated cost to it based on its strength and impact, and stronger cards can be offered later in the game. some cards should be free".
  A card's cost is free, 50, 100, 200 or 300 gold, and its first round is 2 for a free card or one of 50, 3 for 100, 5 for 200 and 7 for 300, unless its row gives another.
  Standardized Manufacturing costs 400, treemom's number, with first round 5 (Q449, her answer).
  Elite costs 400 as well, treemom's number, and keeps first round 5 (A254).
  Wild Drop costs 50 and keeps first round 3 (A255).
- **R20.13 Cards that pay every round (A207).** treemom: "these cards shouldn't pay themselves off for 2-3 full rounds".
  A card that gives gold or lowers a price for the rest of the match costs about two and a half rounds of what it yields, is never free, and has first round 3 whatever its cost; Standardized Manufacturing is the exception (R20.12).
  A change to an economy card's numbers keeps to this.
  treemom (Q450): "as a rule of thumb, break even should occur after around 2.5 rounds, with gains occurring after that"; a card with a low yield may break even during its second round, one with a high yield in its third, "because it's more impactful".
  By that rule Surplus Stock keeps her number; Bulk Order came down from 300 to 200 and Field Academy went up from 200 to 300, her choices after package 72's measurement (A255).


72 cards in seven categories.
"Asks" is what the player chooses when taking the card: a kind (`card_kind`), a tech (`card_tech`) or a pack (`card_pack`).
"Again" marks a repeatable card.
A template's kind is drawn with it (R20.5).
The effects are specified in sections 20.5 to 20.11; the text here is what the card shows.

**Unit drops**

| # | Identifier | Name | Cost | First round | Again | Asks | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `swarm_drop` | Swarm Drop | free | 2 | yes | none | One Chaff pack. |
| 2 | `skirmish_drop` | Skirmish Drop | free | 2 | yes | none | One Skirmishers pack. |
| 3 | `wild_drop` | Wild Drop | 50 | 3 | no | none | One tier 2 pack of a kind picked at random for you. |
| 4 | `recon_drop` | Recon Drop | 50 | 2 | no | none | One Scouts pack at level 2. |
| 5 | `marksman_drop` | Marksman Drop | 50 | 2 | no | none | One Sniper at level 2. |
| 6 | `line_drop` | Line Drop | 100 | 3 | yes | kind | One tier 2 pack of your choice. |
| 7 | `twin_drop` | Twin Drop | 200 | 5 | no | kind | Two packs of one tier 2 kind of your choice. |
| 8 | `veteran_drop` | Veteran Drop | 200 | 5 | no | kind | One tier 2 pack of your choice at level 2. |
| 9 | `heavy_drop` | Heavy Drop | 200 | 5 | no | kind, tech | One tier 3 pack of your choice, with one free tech for its kind that would cost you 400 or less. |
| 10 | `elite_drop` | Elite Drop | 300 | 7 | no | kind | One tier 2 pack of your choice at level 3. |

**Kind upgrades** (templates)

| # | Identifier | Name | Cost | First round | Again | Open to | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 11 | `reinforced` | Reinforced | free | 2 | no | every kind | Maximum HP +15%. |
| 12 | `swift` | Swift | free | 2 | no | melee kinds | Move speed +50%. |
| 13 | `sharpened` | Sharpened | 50 | 2 | no | every kind but the Seeder | Damage +20%. |
| 14 | `extended` | Extended | 50 | 2 | no | ranged kinds but the Sniper, the Seeder, the Dragoon and the Artillery | Attack range +60. |
| 15 | `rapid` | Rapid | 100 | 3 | no | every kind | Attacks per second +30%. |
| 16 | `improved` | Improved | 100 | 3 | no | every kind but the Seeder | Maximum HP +20% and damage +10%. |
| 17 | `plated` | Plated | 100 | 3 | no | kinds whose row of section 12.1 has armour | Armour +20. |
| 18 | `elite` | Elite | 400 | 5 | no | every kind | Every pack of this kind you buy from now on starts at level 2 and costs 75% more. |
| 19 | `veteran` | Veteran | three quarters of the pack's cost for each pack of the kind you own | 7 | no | every kind | Every pack of this kind you own gains a level. |

**Economy**

| # | Identifier | Name | Cost | First round | Again | Asks | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 20 | `supply_line` | Supply Line | 100 | 3 | no | none | +40 gold at the start of every later round. |
| 21 | `salvage_rights` | Salvage Rights | 200 | 3 | no | none | After each battle, 1 gold for every 10 gold of enemy units your army destroyed, up to 75. |
| 22 | `consolation_fund` | Consolation Fund | 100 | 3 | no | none | +50 gold after each round you lose. |
| 23 | `surplus_stock` | Surplus Stock | 100 | 3 | no | none | Tier 1 packs cost 25 less. |
| 24 | `bulk_order` | Bulk Order | 200 | 3 | no | none | Every third tier 1 pack you buy brings a free copy of it. |
| 25 | `mass_produced` | Mass-Produced (template: tier 2 and tier 3 kinds) | 100 | 3 | no | none | Packs of this kind cost 100 less. Its units have 25% less damage and HP. |
| 26 | `research_grant` | Research Grant | 200 | 3 | no | none | Every tech costs 75 less, never below 100. |
| 27 | `field_academy` | Field Academy | 300 | 3 | no | none | A pack level costs half the pack's cost. |
| 28 | `interest` | Interest | 100 | 3 | no | none | Each round, +10% of the gold you kept, up to 50. |
| 29 | `investment` | Investment | 100 | 3 | no | none | +300 gold at the start of the third round from now. |
| 30 | `war_chest` | War Chest | 300 | 3 | no | none | +100 gold at the start of every later round. |

**Deployment**

| # | Identifier | Name | Cost | First round | Again | Asks | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 31 | `rapid_deployment` | Rapid Deployment | free | 2 | yes | none | This round you may buy 2 more packs. |
| 32 | `redeploy` | Redeploy | free | 2 | yes | none | This round you may move and turn up to 2 packs placed in earlier rounds. |
| 33 | `recycler` | Recycler | 200 | 5 | no | none | You may sell 2 more packs every round. |
| 34 | `extra_deployment` | Extra Deployment | 100 | 3 | yes | none | Packs per round +1. |
| 35 | `mobile_command` | Mobile Command | 200 | 5 | no | none | Every round you may move and turn one pack placed in an earlier round. |
| 36 | `mobile_beacon` | Mobile Beacon | 50 | 2 | no | none | This round, draw a path with one bend: the units that start inside its circle follow it. |
| 37 | `command_beacon` | Command Beacon | 200 | 5 | no | none | Every round, draw a path with one bend: the units that start inside its circle follow it. |

**Army-wide**

| # | Identifier | Name | Cost | First round | Again | Asks | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 38 | `forced_march` | Forced March | free | 2 | no | none | Move speed +25%. |
| 39 | `opening_volley` | Opening Volley | free | 2 | no | none | Each unit's first attack of a battle deals +50% damage. |
| 40 | `drilled_crews` | Drilled Crews | 50 | 2 | no | none | Your packs gain experience 25% faster. |
| 41 | `deployment_shields` | Deployment Shields | 100 | 3 | no | none | Each unit starts a battle with a shield of 15% of its maximum HP. |
| 42 | `adrenaline` | Adrenaline | 100 | 3 | no | none | Attacks per second +25% for the first 5 seconds of a battle. |
| 43 | `last_stand` | Last Stand | 100 | 3 | no | none | A unit below 40% of its maximum HP takes 35% less damage. |
| 44 | `hardened_army` | Hardened Army | 200 | 5 | no | none | Maximum HP +20%. |
| 45 | `munitions` | Munitions | 200 | 5 | no | none | Damage +20%. |
| 46 | `field_repairs` | Field Repairs | 200 | 5 | no | none | A unit that has not been hit for 2 seconds heals 8% of its maximum HP a second. |
| 47 | `attrition_doctrine` | Attrition Doctrine | 200 | 5 | no | none | From 20 seconds into a battle, damage +25%. |
| 48 | `combined_arms` | Combined Arms | 300 | 7 | no | none | +3% maximum HP and damage for each different kind in your army, up to +18%. |
| 49 | `spearhead` | Spearhead | 300 | 7 | no | none | The kind you own the most packs of gains +25% maximum HP and damage. |

**Variants** (each names one kind)

| # | Identifier | Name | Kind | Cost | First round | Text |
| --- | --- | --- | --- | --- | --- | --- |
| 50 | `corrosive_darts` | Corrosive Darts | Skirmisher | 200 | 5 | Each hit has a 20% chance to lower the target's armour by 2 for the battle. |
| 51 | `tracer_rounds` | Tracer Rounds | Scout | 50 | 2 | Each hit marks the target for 3 seconds: it takes +15% damage. |
| 52 | `scorch_flak` | Scorch Flak | Interceptor | 50 | 2 | Each hit on a unit sets it burning: 30 damage a second for 3 seconds. |
| 53 | `rending_blades` | Rending Blades | Berserker | 100 | 3 | Each hit lowers the target's armour by 5 for the battle. |
| 54 | `toxic_swarm` | Toxic Swarm | Chaff | 100 | 3 | A Chaff that dies leaves a toxic pool for 10 seconds. It poisons every unit in it, yours too. |
| 55 | `flame_lance` | Flame Lance | Dragoon | 100 | 3 | Each hit sets the target burning: 30 damage a second for 3 seconds. |
| 56 | `concussive_blows` | Concussive Blows | Sentinel | free | 2 | Each blow slows and chills its target and every unit its splash reaches. Three chills freeze a unit for 2 seconds. |
| 57 | `frost_bolts` | Frost Bolts | Ranger | 50 | 2 | Every unit the shot hits is slowed and chilled. Three chills freeze it for 2 seconds. |
| 58 | `shock_hammer` | Shock Hammer | Bruiser | free | 2 | Every second attack freezes each unit it hits for 1 second. |
| 59 | `cryo_rounds` | Cryo Rounds | Striker | free | 2 | Each hit chills the target. Two chills freeze it for 2 seconds. |
| 60 | `hunters_mark` | Hunter's Mark | Sniper | free | 2 | The shot marks its target for 5 seconds: it takes +100% damage. |
| 61 | `toxic_canisters` | Toxic Canisters | Seeder | 100 | 3 | Its ground poisons the units standing on it, yours too. |
| 62 | `static_barrier` | Static Barrier | Shield | 50 | 2 | Enemy units inside its barrier are slowed and chilled. After 1.5 seconds inside they freeze for 2 seconds. |
| 63 | `incendiary_shells` | Incendiary Shells | Artillery | 100 | 3 | Each shell sets the units it hits burning and leaves burning ground for 4 seconds. The ground burns every unit on it, yours too. |
| 64 | `toxic_pulse` | Toxic Pulse | Echo | 200 | 5 | Its burst poisons every unit it reaches and leaves a toxic pool for 3 seconds. The pool poisons your units too. |

No variant is repeatable and none asks for a choice.

**Tech and veterancy**

| # | Identifier | Name | Cost | First round | Again | Asks | Text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 65 | `field_research` | Field Research | free | 2 | yes | none | Your next tech costs 100 less. |
| 66 | `drill` | Drill | free | 2 | yes | pack | One pack gains experience: half of what its next level needs. |
| 67 | `prototype` | Prototype | 100 | 3 | no | kind, tech | One tech that would cost you 400 or less, free. |
| 68 | `battlefield_promotion` | Battlefield Promotion | 100 | 3 | no | pack | One tier 1 or tier 2 pack gains a level. |
| 69 | `war_college` | War College | 50 | 2 | no | none | Every pack you own gains 360 experience. |
| 70 | `standardized_manufacturing` | Standardized Manufacturing | 400 | 5 | no | none | Each tech you own for a kind raises its next tech's cost by 100, not 200. |
| 71 | `cross_training` | Cross-Training | 200 | 5 | no | kind, tech | One kind may buy one tech it cannot normally have. |
| 72 | `mastery` | Mastery | 300 | 7 | no | kind, tech | One tech with levels that you own goes to level 3. |


What the data holds of a row (AC124): its number, its identifier, its category, its cost, its first round, whether it is repeatable, what it asks, and for a template the kinds it is open to; for a card that names one kind, that kind, and for a card that needs a kind of one tier, that tier (R20.3).
"Ranged kinds" are those whose projectile in section 12.1 is not "none", and "melee kinds" those whose projectile is "none".
Names and texts are rows of the text table (section 5.5), which package 71 adds.

### 12.18 What a card is worth to the AI

What Medium and Hard take a card to be worth in gold when they choose from an offer (R20.31, A247); no battle reads it.
Every worth is a whole number, a division rounded down.

- **Gold N:** N.
- **Rounds N:** N for each round from the next one up to round 7, so N x (7 - the round's number), and 0 from round 7 on: most matches end about then.
- **Army P:** P in 100 of the **army's gold**: the sum over the AI's packs of the pack's cost (section 12.2) x its level, plus 100 x the round's number for the packs it is about to buy.
- **Army by kinds P:** Army P, rounded down, times the number of different kinds the AI has packs of, 6 at most.
- **Kind P:** P in 100 of the **kind's gold**: the same sum over its packs of the card's kind, plus 50 x the round's number.
- **Price:** four thirds of the card's cost.

| Worth | Cards |
| --- | --- |
| Gold 600 | Elite Drop |
| Gold 400 | Twin Drop, Veteran Drop, Heavy Drop |
| Gold 300 | Mastery |
| Gold 200 | Wild Drop, Recon Drop, Marksman Drop, Line Drop, Prototype, Battlefield Promotion |
| Gold 100 | Swarm Drop, Skirmish Drop, Field Research, War College |
| Gold 50 | Rapid Deployment |
| Gold 40 | Drilled Crews, Drill |
| Rounds 120 | Field Academy |
| Rounds 100 | War Chest, Standardized Manufacturing |
| Rounds 80 | Research Grant |
| Rounds 60 | Investment, Salvage Rights, Extra Deployment |
| Rounds 50 | Bulk Order |
| Rounds 40 | Supply Line |
| Rounds 35 | Surplus Stock |
| Rounds 25 | Consolation Fund |
| Army 7 | Spearhead, Hardened Army, Munitions |
| Army 5 | Adrenaline, Deployment Shields |
| Army 4 | Opening Volley, Last Stand, Field Repairs |
| Army 1 | Attrition Doctrine |
| Army by kinds 2 | Combined Arms |
| Kind 20 | Elite, Toxic Canisters |
| Kind 15 | Improved |
| Kind 14 | Rapid, Flame Lance |
| Kind 11 | Plated |
| Kind 10 | Sharpened, Extended, Toxic Pulse |
| Kind 9 | Rending Blades |
| Kind 8 | Tracer Rounds, Corrosive Darts |
| Kind 7 | Reinforced, Scorch Flak |
| Kind 6 | Cryo Rounds |
| Kind 5 | Swift, Incendiary Shells |
| Kind 4 | Shock Hammer |
| Kind 3 | Toxic Swarm |
| Kind 2 | Hunter's Mark, Static Barrier |
| Kind 1 | Frost Bolts, Concussive Blows |
| Price | Veteran |
| Gold 0 | every other card: Mass-Produced, Interest, Forced March, Cross-Training, and the five the AI never takes (R20.31) |

The worth of the kind upgrades but Elite and Veteran, the army-wide cards but Drilled Crews, and the variants is what package 72 measured in battles (`context/design/balance-testing.md`, "What a card is worth in gold"); that of a drop is what its packs cost; the others are from what the AI buys and keeps in its matches.
A change to what a card does measures it again and changes this table with it: the cards that A254 and A255 changed were measured again on 2026-12-25 with their new numbers, the three that burn with the burn of A256 (the same note, "After the balance pass"), and Investment, which now pays a round later, went from Rounds 75 to Rounds 60.
All of them were measured again on 2026-12-27 at the pace of A253 with the Chaff of A257, and the rows Army and Kind filled from that (A263; the same note, "At the longer pace"): a card's worth in round 5 divided by 33 for Army and by 15 for Kind, to the nearest whole number and 20 at most.
Elite was not measured and keeps Kind 20; Combined Arms, measured at 293 with armies of four or five kinds, keeps Army by kinds 2.

### 12.19 What a tech is worth to the AI

What Medium and Hard take a tech to be worth for a kind when they choose levels and techs (R19.21, A252); no battle reads it.
Each number is what the tech's first level added, in points of the margin, to an army with 600 gold of the kind in `mech-harness balance techs` (its "Mean" column, on the numbers of A253, at which every action takes twice as long), a number below 0 written as 0.
The Sentinel's army there holds 1,000 gold of Sentinels, so its numbers are three fifths of that column, rounded down.
A point is taken as 8 gold, which is where the 75 of R19.21 comes from (600 / 8): 200 gold of packs added 25 points to such an army, averaged over the kinds.
A tech for a kind that has no number here, as one Cross-Training opened, is worth 0.
The table was measured again with the Chaff of A257 and the burn of A256, 30 a second: the reference army of the swarm holds Chaff, so the Chaff's numbers move most rows, 60 of the 103 numbers, and Incendiary Rounds is worth 15 where the burn of A255 gave 39 at this pace; the run is kept with the project's files as `balance/chaff-2026-12-26/s100d45-techs.md`.
The Summoner's row was measured again with its 300 ticks and Swift Summoning (A281), no other row moving: its own techs add more to an army whose base is weaker, and Swift Summoning's first level adds 7; that run is `balance/summoner-2027-01-02/after/techs.md`.

| Kind | Worths |
| --- | --- |
| Striker | Range 7, Armour 2, Hardened Frame 2, High-Caliber 5, Rapid Fire 9, Armour Pierce 6 |
| Sentinel | Armour 17, Splash 4, Overdrive 0, Barrier 19, Taunt Aura 0, Chaff Bay 10, Regeneration 36 |
| Ranger | Range 6, Armour 8, Hardened Frame 1, High-Caliber 13, Pierce 6, Entrench 28, Toxin 13 |
| Scout | Range 19, Armour 18, Hardened Frame 11, Evasion 8, Elusive 6 |
| Bruiser | Armour 20, Splash 11, Overdrive 0, High-Caliber 10, Cleave 0, Charge 1, Toxic Skin 26, Bulk Up 17, Regeneration 35 |
| Artillery | Armour 2, Splash 18, Hardened Frame 0, Overdrive 0, Blast Radius 40, Slow Shells 1 |
| Chaff | Hardened Frame 11, Overdrive 0, Frenzy 6, Overwhelm 12, Expendable 7, Scavenge 22 |
| Sniper | Armour 0, Hardened Frame 0, Stabilizer 2, Armour Pierce 7 |
| Skirmisher | Range 8, Armour 8, Entrench 7, Incendiary Rounds 15 |
| Dragoon | Range 6, Armour 21, Overdrive 0, High-Caliber 10, Fortify 24, Regeneration 26 |
| Berserker | Armour 20, Splash 6, High-Caliber 3, Lifesteal 12, Unstoppable 0, Death Throes 14, Final Stand 14, Undying 24, Retribution 11 |
| Shield | Armour 2, Overdrive 1, Expand Barrier 0, Fortress Mode 0, Reflective Barrier 13 |
| Interceptor | Range 0, Armour 1, Hardened Frame 0, High-Caliber 5, Dual Weapon 0, Flak Burst 2 |
| Echo | Range 9, Armour 6, Hardened Frame 6, High-Caliber 10, Slow Shells 1, Aftershock 18 |
| Seeder | Range 0, Armour 0, Hardened Frame 0, Incendiary Canisters 9, Cryo Canisters 0, Twin Launch 0, Wide Canisters 0, Lingering Ground 0, Regeneration 0 |
| Summoner | Armour 23, Hardened Frame 36, High-Caliber 13, Ranged Spawns 22, Necromancy 18, Acidic Retort 72, Healing Spawns 69, Soul Link 54, Swift Summoning 7 |

## 13. Dev tools, logging and test environment

### 13.1 Files and folders

`gamelog` and `settings` locate their folders with the `directories` crate, for the application name `mech-game` with no organisation name: the settings file `settings.toml` in the per-user configuration folder; and, in the per-user data folder, `logs/`, `matches/`, `reports/` and `feedback/` (section 13.10).
The log folder alone can be moved, with the `log_dir` key of the settings file or with `--log-dir`, which wins.
These folders contain the operating system's user name, so a full path is never written to a log, sent over the network or shown on a screen; the interface shows file names only and offers "Open data folder" (HR7).

A settings file that cannot be used (section 12.11) is renamed `settings.toml.bad` (replacing an older one), defaults are used, and a `settings_reset` event is written.
The settings file is written to `settings.toml.tmp` beside it, which then replaces it; when the write or the replacing fails, the temporary file is removed and the settings file stays as it was (Q391).

**Did the last run close cleanly (Q230).** Once it holds its log lock (section 13.2), `game` writes `logs/INSTANCE.running`, holding the UTC start time in the format of section 13.2, and deletes it when the game closes through Quit or the window's close button.
If that file is already there for the instance name it got, the previous run of that instance ended some other way (a crash, or a freeze the system ended): `game` writes an `unclean_exit` event, offers a report on the main menu (section 10.2), and then writes the file afresh.
A replay, the bench scene and the harness write no such file.

Command-line options of `mech-game`: `--instance NAME` (letters, digits and hyphens; default `main`) names this running copy; `--log-dir DIR`; `--debug` turns the debug tools on in a release build; `--debug-corrupt TICK` (only while the debug tools are on: with `--debug`, or in a debug build; section 13.7); `--bench-scene NAME` and `--bench-camera` (section 9.3); `--replay FILE` (section 13.3).
The only scene name in the first milestone is `duel-2000`.
An option that is not understood, a name with other characters, an unknown scene, `--debug-corrupt` in a release build without `--debug`, or `--bench-camera` without `--bench-scene` prints a usage text and exits with status 2.

On Windows `mech-game` is built as a window program, so no console window opens beside the game (the `windows_subsystem` attribute; no `unsafe` is needed).
The usage text and the bench scene's result are written to standard output, which on Windows shows only when the program was started with its output sent to a file or a pipe; the README says so, and the bench scene's result, the frame's phases of section 9.3 included, is also written to the diagnostics file as one line, at level warn, with the graphics adapter's name, type and backend, so the default diagnostics level (warn) keeps it and the level "error" drops it (Q219).
`mech-harness` and `mech-bench` are console programs; both exit with status 0 on success, 1 when a check fails or a file cannot be read, and 2, after a usage text, for arguments they do not understand.
Their usage texts are written to the error stream (Q97).

**When the game cannot start (Q296).** If the window system cannot be reached, the window cannot be opened or no graphics device can be made for it, `game` writes its error line to the diagnostics file as before, then shows a message box, waits until it is closed and exits with status 1.
The box has the window's title, "Mech Game Dev", as its caption, an error icon and one button, OK, and reads "The game could not start: the window or the graphics could not be opened. Updating the graphics driver may help. The log is in FOLDER." FOLDER is the folder of the diagnostics file, with the home folder at its start written `%USERPROFILE%` on Windows and `~` on Linux, so that the box shows no user name (HR7); a log folder outside the home folder, moved there with `log_dir` or `--log-dir`, is written as it is.
When the log could not be started, the last sentence is left out.
The same text is written to standard error as one line, and never to the log.
On Windows the box is the system's message box, through `win-msgbox` (section 2.2).
On Linux `game` starts `zenity --error --no-markup --title=TITLE --text=TEXT` and, if that program cannot be started, `kdialog --error TEXT --title TITLE`, TITLE and TEXT each one argument with no shell between, and waits for it to end; if neither can be started, the line on standard error is all that is shown.
The bench scene shows no box, so that a script that runs it is never held up, and exits with status 1 as before.
A failure to draw after the window was opened, and an event loop that stops with an error, show no box either.

The game asks the graphics library for the high-performance adapter.
It honours two of the library's environment variables: `WGPU_POWER_PREF` (`low`, `high` or `none`) replaces that preference, for instance to measure budgets 5 to 7 on the integrated graphics of a machine that has both (section 9.1), and `WGPU_BACKEND` replaces the order of the graphics interfaces of section 2.3, for instance to try the OpenGL fallback.
There is no command-line option for either; the root `README.md` says how to use them (Q220).

"Open data folder" asks the system's file manager to show the data folder (`game` starts `explorer` on Windows and `xdg-open` on Linux with the folder as its argument); if that fails, a diagnostics line is written and nothing else happens.

### 13.2 Logging

Two files per running copy, both in release and debug builds (LG1), written by a background thread:

- **Game events:** `events-YYYYMMDD-INSTANCE.jsonl`, one JSON object per line.
  This is the record used for tracing a match.
- **Diagnostics:** `diag-YYYYMMDD-INSTANCE.log`, free-form lines from `tracing`, from our code and from dependencies.
  The diagnostics level applies to our own crates.
  Output from dependencies is held at warn, except the network library and the crates it brings in, whose output is dropped entirely unless "Network diagnostics" is on, because their lines can hold addresses at any level; with it on, they log at debug, and the setting's label says so.
  Which crates those are is a fixed list in `gamelog`, taken from the lock file and checked again whenever the network library's version changes.
  A diagnostics line reads `TIME LEVEL target: message name=value`; spans are not recorded, because their fields could hold what a log may not contain.
  If the program has installed another `tracing` subscriber first, the diagnostics file stays empty.
  When network diagnostics take effect (at start, or when Apply turns them on), `gamelog` first writes one line at warn level with the target `gamelog` and the message `network_diagnostics on`; a diagnostics file that holds that line is one that "holds network addresses" on the Feedback screen (section 10.14; Q227).

Two copies on one machine use different instance names and so write different files (LG4).
Each running copy holds a lock (the standard library's file lock) on `logs/INSTANCE.lock`; a copy that cannot get the lock tries `INSTANCE-2`, `INSTANCE-3`, and so on up to `INSTANCE-1000`, and the name it ends up with is the one in its file names and its events.
Files are named by the UTC date; a new file starts at the next UTC midnight; at start, files whose name carries a date more than 14 days old are deleted.
Only files named like the event and diagnostics files are touched, a file dated in the future stays, and nothing is deleted at midnight.
`gamelog` refuses an instance name that is empty or has other characters, because it goes into file names.
A change of level takes effect when it is applied.

**A crash (Q295).** Once the log runs, `game` installs a panic hook.
A panic on any thread writes one diagnostics line at level error with the message `panic` and three fields: `thread`, the thread's name (or `-`); `location`, the source file, line and column, the file given by its path from the folder `crates/` on (for instance `crates/session/src/online.rs:120:9`), or by its file name alone when its path holds no folder `crates/`, so that no home folder is written; and `cause`, the panic's message as text (or `-` when it is not text).
The hook then waits until the log has written the line, except on the log's own writing thread, and the default behaviour follows.
Our code never puts a path or a name in a panic's message.

**Connections (Q297).** A connection that fails or closes is written at level warn, as codes and never with an address: `net` writes `could not bind` when the sockets of a session cannot be bound, and `could not connect` when a connection cannot be made; `game` writes `connection closed` for every closed event it hands to `session`.
That is the one line of a close: `net` writes no line of its own for a connection that closes, so a connection that cannot be made writes `could not connect` and then `connection closed`, sockets that cannot be bound `could not bind` and then `connection closed`, and any other close that reaches `session` `connection closed` alone (Q392).
A close that `session` is never handed writes no line: one still waiting when the game drops its transport, as it does on leaving a session, starting another or quitting.
Each of these lines has the fields `connection` (the connection's number), `reason` (`peer`, `timed_out` or `failed`, the reasons of section 5.2) and `code` (the peer's close code, or `-`), except `could not bind`, which has `connection` alone for a connect and no field for hosting.
The `connection` of a line of `net` is the transport's own number for the connection; in `connection closed` it is the number `session` knows the connection by, and the line has one more field, `transport_connection`, the transport's own number, so that the two lines of a failed connect can be matched (Q392).

**What a log may never contain (HR7, Q12):** display names, chat text, network addresses (outside the diagnostics file with network diagnostics on), user or machine names, full paths.
Players appear only as their slot.

**Game event format (LG2).** The event type is defined in `protocol`; `session` produces most events, `game` the rest, and `gamelog` writes them.
Every line has `t` (UTC time, RFC 3339 with milliseconds), `ev` (the event name), and `instance`.
Events inside a match also have `match` (the match ID as 32 hexadecimal digits); events inside a round also have `round` and `attempt`; events inside a battle also have `tick`; events about a player also have `player` (the slot).
Fields are written in the order `t`, `ev`, `instance`, `match`, `round`, `attempt`, `tick`, `player`, then the event's own; a context field that does not apply is left out.
The events of the ban phase, `match_started`, `phase_started` for Game over, `match_ended` and `rematch` carry `match` and no round; `battle_started` carries `round` and `attempt` and no `tick`; the ban phase writes no `phase_started` for a reveal (Q94).
One match can therefore be followed across both clients' files by joining on `match`, `round`, `attempt` and `tick`.

How values are written: a digest is 32 hexadecimal digits, a commitment 64, a seed 16, most significant first (text, because a 64-bit number does not fit a JSON number).
A value per player is a list of objects that each carry `player`.
A unit kind is its name from section 12.1 in lower case, a tech its identifier from section 12.3; both are fixed in `sim` and are not player-facing text.
Positions are numbers in world units.
`speed` and `in_use` are the numbers 1, 2 or 4.
A value of an event's own field that does not apply is `null`, and so are a killer that is no unit, a kind or tech number with no name, and the reason of a forfeit that has none.
A status or outcome of an attempt or match that has not finished is written "not_finished", and the `kind` of an empty seat "empty".

| Event | Extra fields | Written when |
| --- | --- | --- |
| `app_started` | `version`, `protocol`, `os` ("windows" or "linux") | the game starts |
| `settings_reset` | `reason` ("unreadable", "newer_version") | the settings file could not be used |
| `display_changed` | `mode`, `width`, `height`, `outcome` ("applied", "kept", "reverted") | a display mode is applied, kept or reverted |
| `session_hosted` | | hosting starts |
| `join_attempt` | | Connect is pressed |
| `join_failed` | `reason` ("invalid_invite", "unreachable", "version", "full", "started", "closed", "lost") | a failure of section 7.3 |
| `connection_opened` | `player`, `path` ("direct" or "relay") | a connection is up |
| `connection_path_changed` | `player`, `path` | the transport reports a change |
| `connection_lost` | `player`, `reason` ("left", "closed", "timed_out", "silent", "overdue", "protocol_error", "version") | a connection closes ("silent": only the 30 s silence limit, outside a match or for a player who is out, R7.14; "timed_out": the transport gave up after its idle limit, section 7.6 (Q297); a connection the transport lost for another reason or that the peer closed, a refused join and a connection that never sent `Hello` are "closed"; "overdue": the waiting allowance ran out; Q178) |
| `player_late` | `player`, `late` (true when it starts, false when it stops), `allowance_ms` | a player becomes late, and when they stop being late |
| `protocol_error` | `player`, `detail` (a fixed phrase naming the check that failed, never the message's contents) | R7.3, R7.4 or R7.19 |
| `match_started` | `layout`, `walls` (the setting, 0 to 6), `walls_in_use` (0 to 5), `draft_ban`, the settings of section 4.4 as `Lobby` names them (`build_timer_s`, `last_player_timer`, `starting_lp`, `points_to_win`, `bans_per_player`, `gold_per_round`, `packs_per_round`, `longest_battle_s`; A142), `seats`: list of `player`, `team`, `kind` ("person" or "ai") | `Start`; on a joiner, the first `Phase` after it (Q87) |
| `phase_started` | `phase` ("ban", "build", "reveal", "battle", "result", "game_over") | a state of section 4 is entered |
| `plan_committed` | `player`, `commitment` | a `Commit` is sent or received |
| `plan_revealed` | `player`, `packs`: list of `kind`, `x`, `y`, `rotated`, `first_unit_id`; `techs`: list of `kind`, `tech`; `gold_after` | a plan is applied |
| `plan_invalid` | `player`, `reason` ("commitment", "decode", "leftover", "card", "sell", "move", "pack_count", "kind", "drop", "unit_id", "placement", "tech", "level", "beacon", "gold", "ban_list"), `index` (of the failing entry, or `null`) | R7.11 |
| `card_offered` | `cards`: list of `card` (its number of section 12.17) and `kind` (the kind a template was drawn with, or `null`) | the plans of a round with an offer are revealed, before the first plan is applied (R20.4, section 20.11) |
| `card_taken` | `player`, `card` (its number of section 12.17, or 0 for a skip), `kind` (the held card's kind, or `null`) | a plan is applied in a round with an offer, after its `plan_revealed` (R20.6) |
| `bans_revealed` | `banned`: list of kinds | the ban phase ends |
| `battle_started` | `seed`, `units`: list of `player`, `count`; `digest` (tick 0) | the battle is created |
| `digest_sent` | `tick`, `last`, `digest` | every digest of R6.28 |
| `digest_received` | `player`, `tick`, `last`, `digest`, `same` | every digest received, once compared; one with no counterpart (section 7.5) is written with `same` false once the local battle has ended |
| `battle_ended` | `tick`, `survivors`: list of `player`, `count`; `digest` | the battle is over |
| `round_result` | `outcome` ("win", "draw", "timeout"), `winner_team`, `lp`: list of `player`, `before`, `after`; `status` ("verified", "not_verified", "not_confirmed") | the result is final |
| `mismatch` | `tick` (the report's `first_bad_tick`), `report` (file name) | R7.12 |
| `speed_changed` | `player`, `speed`, `in_use` | R7.18 |
| `surrender` | `player` | a surrender takes effect |
| `forfeit` | `player`, `reason` ("left", "connection_lost", "overdue", "protocol_error", "invalid_plan") | section 4.1 |
| `rematch` | `player`, `wanted` | a `Rematch` is sent or received |
| `match_ended` | `outcome` ("win", "draw", "not_verified"), `winner_team`, `reason` ("lp", "surrender", "forfeit", "both_out", "both_invalid", "not_verified"), `rounds` (how many reached a battle, Q94) | Game over |
| `match_file_saved` | `kept` (`true` or `false`) | a match file is written (`false`, or `true` for a file already in `matches/kept/`) or moved to `matches/kept/` (`true`); written by `gamelog`, which writes the file (section 13.3) and writes this event after each write and each "Save match file" (Q92, Q221). The event's `match` says which file it is: the file's name holds display names, so no log holds it (A236) |
| `feedback_saved` | `file` (name only), `kind`, `severity`, `screen`, `attachments` (how many files it holds) | a feedback file is written (section 13.10) |
| `feedback_sent` | `file` (name only), `bytes` (the file's size), `ok` (`true` or `false`) | an upload of a feedback file has ended, sent or not, once for each attempt (R18.15) |
| `match_sent` | `bytes` (the size of the copy that was to be sent, unpacked), `ok` (`true` or `false`) | the game tried to send a finished match to its service, once for each such match (R22.5); the event's `match` says which |
| `unclean_exit` | `started` (the start time the file `INSTANCE.running` held) | the start finds that the previous run did not close cleanly (section 13.1) |

At the "detail" level these are added, each with `tick`: `unit_died` (`unit`, `kind`, `killer`), `unit_spawned` (`unit`, `kind`), `barrier_broken` (`unit`), `rocket_intercepted` (`unit`), `interception_missed` (`unit`, the Interceptor whose shot at a rocket missed; R8.7, A186).
They come from the simulation's event list (R6.6).
If a relay or other server of ours is ever run, it writes the same format (Q23).
Against the AI there is nobody to receive from, so digests appear as `digest_sent` only.
A replay, the bench scene and the sandbox write `app_started` and display events only: no match events and no match file.

### 13.3 The match file

Every match is recorded as it is played, in a file of `matches/` whose name says who played, what, when and in which version (A236, A245): `PLAYERS_MODE_DATE_vVERSION.mgm`, as `rikuriku-Zob_duel_2026-12-21_v0.7.0.mgm`.

- **PLAYERS:** the display names of the people in the match, in slot order, joined by `-`.
  AI seats are left out.
  A name is written as the match shows it, without the characters a file name cannot hold on Windows or Linux (control characters and `< > : " / \ | ? *`) and without spaces and full stops at its ends; a name with nothing left is "Player" and its slot number plus 1.
  This part is at most 100 bytes of UTF-8: when the names are longer, as many as fit are written, in order, and then `+` and the number left out, as `gromb-Zob+6`.
  A match with no person in it has `AI` here.
- **MODE:** `duel`, `duel-vs-ai` (a duel with an AI seat), `free-for-all` or `round-robin`, from the file's `layout`.
- **DATE:** the day the match started, `YYYY-MM-DD`, in the computer's local time, as the Replays screen shows it.
- **VERSION:** the version of the game that recorded the match, the file's `game_version`: a match is replayed only by that version (section 10.16).
- **A name that is taken.** When `matches/`, `matches/kept/` or a player's folder in it (section 10.16) already holds a file of that name, the local start time is added after the date, `_HHMM`, as `rikuriku-Zob_duel_2026-12-21_0448_v0.7.0.mgm`; when that is taken too, `-2`, `-3` and so on follow the time.
  The name is chosen at the match's first write and stays the same for its later ones.
  "Save match file" moves the file under its name, and under the next free name by the same rule should `matches/kept/` have gained a file of that name since.

**What is a match file.** A file in `matches/`, in `matches/kept/` or in a player's folder in it (section 10.16) is taken for a match file when its name ends in `.mgm`, in either letter case; what match it holds is read from its contents, never from its name.
The Replays screen (section 10.16), the files a feedback form offers (section 13.10) and "Save match file" all go by this, so a player may give a file any name.
Only of a file that cannot be read do the 8 digits in a name of the older form (below) still say which match it is of.
The clean-up of `matches/` alone looks at the rest of the name: it deletes only files named as the game names them, in the form above or in the older form, which builds up to 0.6.1 gave, `match-YYYYMMDD-HHMMSS-XXXXXXXX.mgm` (UTC start time and the first 8 hexadecimal digits of the match ID, in either letter case), so a file the player gave a name of their own is never deleted.

**When a match started** is the first of these that is there: the file's field `started` (below), when the file can be read and the field is neither 0 nor past the year 9999; the time in a name of the older form; the time the file was last changed.

`session` produces the file's contents and `gamelog` writes them: the whole file is written again (to a temporary file that then replaces it) after every Result screen and at Game over; a Result screen that ends in Game over gives one write, holding the outcome (Q92).
The 20 newest are kept, checked at start and after every write of a match file (Q85); "Save match file" on the Game over screen moves the file to `matches/kept/`, where it is never deleted automatically.
"Newest" is by start time, equal ones by file name, and the file just written is never deleted; the 20 are counted among the files the clean-up may delete.
The temporary file is `NAME.tmp` beside the real one, renamed over it (mismatch reports are written the same way); one left by a crash is not cleaned up.
A match kept and then saved again is written in `kept/`; a save for a match whose `match_started` this log never saw takes the time of the save as its start; keeping a match that is unknown or already kept writes no event.
Each `match_started` event the log is handed begins a new file name, from its own time, also for a match ID the log has met: every run of the tutorial has the same match ID (section 10.17), and a later run is never written over an earlier run's file, kept or not (P61.10).
A match file or report that cannot be written gives a warn line in the diagnostics file, with no path in it.

The file is the 12 header bytes of R7.2 with type 100 (a type that is never sent; on the wire it is an unknown type), followed by a payload that may be up to 16 MiB.
The payload has no `from`.
Its fields, in order, with the encodings of section 7.2:

1. `game_version`: text.
2. `match_id`: 16 bytes.
3. `layout`: `u8`.
4. `settings`: `walls` (`u8`), `draft_ban` (yes/no), then the settings of section 4.4, as in `Lobby` (A142), `starting_gold` (R17.13), `cards` and `card_ruleset` (R20.1, R20.4) included.
5. `walls_in_use`: `u8`, the wall layout 1 to 5, or 0 for none.
6. `seats`: a list of `slot` (`u8`), `team` (`u8`), `kind` (`u8`: 0 person, 1 AI), `colour` (`u8`), `builder` (`u8`: for an AI seat the level it played at by the numbers of R19.1, 0 the random builder, which only the harness writes, 1 Easy, 2 Medium or 3 Hard; 0 for a person), `name` (text: the name the match showed for the seat, at most 24 characters; A133).
7. `bans`: a list in slot order, empty when draft/ban is off or the match ended before the bans were revealed, of `slot` (`u8`), `nonce` (32 bytes), `plan` (byte string: the ban list as it was revealed).
8. `rounds`: a list of rounds, each: `round` (`u32`); `plans`: a list, in slot order, of `slot` (`u8`), `nonce` (32 bytes), `plan` (byte string, as it was revealed, valid or not; a build plan carries its `levels` and its card fields, R8.21 and R20.8), with one item per player who revealed; `attempts`: a list of `attempt` (`u8`), `final_tick` (`u32`), `digest` (16 bytes, the local final digest), `status` (`u8`: 1 verified, 2 not verified, 3 not confirmed, 4 not finished).
   A round gets its entry when every `Reveal` of it is in; a round that ended earlier has none.
   A round whose reveal ended the match, a plan having been invalid (R7.11), has its plans and an empty `attempts` list; one that was fought without the player of an invalid plan has its attempts like any other.
   An attempt whose status never became final on this client has `status` 4, the tick it had reached and 16 zero bytes as `digest`: the match ended first, through a surrender, through the forfeit of a player gone during the battle (R7.13, three or more players), or because this client was itself told it is gone. (When the other player of a duel is gone during a battle, the battle finishes here and the attempt is not confirmed, status 3; with three or more players no attempt has status 3, R7.13.)
   For such an attempt `battle_ended` is written if the battle had ended, and no `round_result`.
   Against the AI, and in a file written by `mech-harness play`, a finished battle has `status` 1.
9. `outcome`: `u8` (0 not finished, 1 won, 2 draw, 3 could not be verified); `winner_team`: `u8` (255 for none); `reason`: `u8` (0 none, 1 life points, 2 surrender, 3 forfeit, 4 both out, 5 both plans invalid); `out_slot`: `u8`, the player who surrendered or forfeited (255 for none); `out_reason`: `u8`, why that player forfeited (0 none or a surrender, 1 left, 2 connection lost, 3 overdue, 4 protocol error, 5 invalid plan).
   With `outcome` 0 or 3, `winner_team` is 255 and `reason` is 0.
   With `reason` 5 (both plans invalid), `out_slot` is 255 and `out_reason` 0.
10. `started`: `u64`, when the match started, in milliseconds since 1970-01-01 UTC, or 0 when that is not known (A236).
    `gamelog` fills it in as it writes the file, from the time it was handed `match_started`; `session`, which reads no clock, and `mech-harness play` write 0.
    It comes after `out_at_end` (section 16.9).
11. `situation`: yes/no, and after a yes the situation the match started from (section 13.11, A266).
    It is the last field.
    A match that began in round 1 as section 4.1 says has a no; every match a player plays has.
    With a yes, `bans` is empty and `rounds` begins with the situation's round.
    Its fields, in order: `banned`, a list of kinds (`u8`); `round` (`u32`); `offer` (`u8`: 0 drawn, 1 none, 2 given), `offer_cards`, a list of `card` and `kind` (`u8`), and `wild_kinds`, a list of `slot` and `kind` (`u8`), both empty unless `offer` is 2; `seed_before` (`u64`); `fought`, a list of rounds, each a list of two slots (`u8`); `unpaired` (`u8`, 255 for none); and `players`, in slot order.
    Each player is `slot` (`u8`), `lp` (`i32`), `gold` and `points` (`u32`), `out` (yes/no, then the round as `u32`), `packs`, a list of `kind` (`u8`), `x` and `y` (`i32`, raw), `rotated` (yes/no), `first_unit_id`, `round`, `level`, `xp` and `paid` (`u32`), `techs`, a list of `kind` and `tech` (`u8`), `cards`, a list of `card`, `kind` and `tech` (`u8`, 255 for none), `round` (`u32`) and `used` (yes/no), then `next_unit_counter`, `bulk_count`, the gold spent on units, techs, levels and cards, and the gold from cards (`u32` each).

A match file contains every input of the match, so replaying it reproduces every battle (DV4); section 16.9 adds each round's `pairs` and `out_at_build`, each attempt's `out` and `out_at_end`, which a file of any mode holds (A134).
The offers of a match are not stored: a replay works each round's offer out again from the match ID, the nonces and the attempts the file holds, and from the round's `out_at_build` (R20.4, section 16.9).
An AI seat's nonces and plans are stored like a person's; a replay also produces them again from R8.31, at the level of the seat's `builder` and with the opponent that level reads (R19.5), and compares.
Of personal information it holds only each seat's display name (A133): no chat and no addresses.
Its file name holds the names of the people who played, so the name is shown on the player's own screen and written in no log, mismatch report or feedback file (HR7, A236).
A copy of a match file inside a mismatch report (section 13.4) or a feedback file (section 13.10) has every seat's `name` emptied.
Reading a match file refuses one that breaks a range or a rule of the list above: an empty seat, a builder for a person, a builder of 4 or above, bans or plans out of slot order, an attempt above 1, a `card_ruleset` other than 0, a `digest` that is not zero with `status` 4, or a break of the rules of field 9; an `outcome` of 1 with `winner_team` 255 is not refused.

**Replaying in the game.** `mech-game --replay FILE` opens the file and shows its battles on the Battle screen, in order, one per round (the attempt that counted, or the last one).
A replay is started from the Replays screen (section 10.16) or with `--replay`.
The view is that of slot 0; players are named as the file names its seats, an empty name as "Player" and the slot number plus 1.
The battle controls work as in a match, and the speed buttons act at once.
After each battle the Result screen shows that round's result and status from the file, for 10 s or until Continue; after the last round a Game over screen shows the outcome, with one button: "Back to replays" for a replay started from the Replays screen, which returns there, and otherwise Main menu.
Both show the same charts as a live match: the Result screen its "Damage this round" chart (section 10.7) and Game over the match statistics (section 10.8), which the replay works out from the battles it plays; a round that did not count shows no chart and is a gap in the statistics, as in a match (Q223).
An attempt with status 4 (not finished: the match ended during that battle) is played to the tick the file records; then the replay moves on with no Result screen, to Game over if it was the last (Q224).
The escape menu offers Resume, Settings and "Leave replay", and pauses the replay while it is open, as against the AI.
The sync line is hidden, and the Result and Game over screens show the status recorded in the file.
A file that cannot be read, or whose `game_version` is not this game's (its rules may differ), leads back to where the replay was started, the Replays screen or the main menu, with "That match file could not be read."; the harness prints the same sentence and exits with status 1.
For a file of another version the harness then prints a second line, "The file is from version X; this is version Y.", X being the file's `game_version` and Y this build's; when the file's `game_version` is not 1 to 32 characters of printable ASCII (space to `~`), the line reads "The file is from another version; this is version Y." (Q303).
A file that decodes but cannot be replayed to the end (its rounds out of order, for example) is not treated as unreadable by the harness: `run` and `verify` print the lines of everything they could replay, then the same sentence, and exit with status 1 (Q186).
The game does the same: it shows the battles it can replay, then returns to where the replay was started with "That match file could not be read." (Q225).

**A file that starts from a situation** (A266) is replayed from it: the first round's build phase begins with the state and the offer the situation gives, and gold is granted and offers are worked out by R8.20 and R20.4 from the round after it on.
`run`, `verify`, `xp`, the game's replay and the re-run of a mismatch report all do so.
A situation that section 13.11 refuses makes the file one that cannot be read.
The Replays screen lists such a file like any other and says in its row which rounds it holds (section 10.16).

**One stepper.** The game's replay and the re-run of a mismatch report (section 13.4) rebuild a match from its file with one piece of code, a stepper in `session`: the ban lists; each round's gold and plans, with the players who are out for a plan that is not valid or, in the larger battles, for having none (section 16.9); a round robin's pairs; the players of an attempt's `out`; the battle of an attempt, or in a round robin its boards; the ticks, with the ticks at which a digest is taken and the fault injection (section 13.7); what a verified attempt changes, which is the pack statistics and life points or, in a free-for-all, points; and the players of `out_at_end`.
The re-run of a round robin's board gives the stepper the pair and the players out that it was itself handed (section 16.9), where a replay takes them from the file.
`mech-harness` steps a match with code of its own and does not use the stepper, so that `run` and `verify` are a second opinion on it; a test puts the same match files, of each mode, through both and compares what they give (Q287).

### 13.4 The mismatch report

When a round is not verified (R7.12), each client, once the round's status is final (every `last` digest is in, or the player is gone), runs that battle again from the recorded inputs and writes `reports/mismatch-XXXXXXXX-rN-aM.json` (the first 8 digits of the match ID, the round, the attempt).
With three or more players a report is also written for a round that is verified, when a digest of a player who forfeited in that battle for being gone had differed (R7.13).
The report type is defined in `protocol`.
The re-run is a function of `session` that takes the round's recorded inputs and the digests seen (in a round robin also the round's pairs and the players who were out when the attempt's boards were created, which the match file records too, section 16.9) and returns the report, touching nothing else; `game` calls it on the worker thread of section 5.3 and hands the result to `gamelog`, and tests call it directly.
It is one JSON object:

- `match`, `round`, `attempt`, `player` (the local slot);
- `match_file`: a whole match file (its 12 header bytes included) as it stands at this point, every seat's `name` emptied (section 13.3), as hexadecimal: the rounds up to and including this one, this attempt with the status it has (2; in the cases of R7.13, 3 in a duel and 1 with three or more players), and `outcome` 0;
- `first_bad_tick`: the lowest tick at which a received digest differed from the local one (it can be 0), a digest with no counterpart counting at the tick section 7.5 gives it; when no received digest differed (a round not confirmed, R7.13), the local final tick (Q181);
- `digests`: a list of `player`, `tick`, `last`, `digest`, holding every digest sent (with the local slot) and received in the round;
- `self_consistent`: whether the second run reproduced every digest this client sent during the battle, with the same tick, `last` flag and value (Q184);
- `window`: a list with one object for every tick from `first_bad_tick` - 30 (or 0, if that is higher) to `first_bad_tick`, from the second run: `tick`, `digest` (the state digest after that many ticks), `units` and `projectiles`, each a list of `id` and `hash`, the hash being the first 8 bytes of BLAKE3 over that entity's canonical bytes (its fields in the order of section 6.5, written as R6.26 says), as 16 hexadecimal digits.

When the match file cannot rebuild the battle, the report is still written, with an empty `window` and `self_consistent` false; the window also ends early when the second run's battle ends before `first_bad_tick` (Q182).

Reading a report back requires `player` to be 0 to 7, accepts upper-case hexadecimal and ignores unknown fields.

`mech-harness compare REPORT_A REPORT_B` prints two lines: `tick T`, the first tick both windows hold at which their digests differ, and `unit ID` or `projectile ID`, the first entity at that tick (units by ID, then projectiles by ID) whose hash differs or that only one side has (LG3); IDs are printed as decimal numbers, and when no entity differs at that tick (the difference is in the tick count, the generator, a delayed blast or a distance field) the second line is `state`.
If the two windows share no tick or do not differ, it prints `no difference` and exits with status 1.
It does not check that both reports are of the same match (Q192).
The `mismatch` event names the file.

### 13.5 The harness: `mech-harness`

A headless command-line program (DV1, DV4):

- `mech-harness run FILE`: replays a match file and prints one line per digest (`digest ROUND ATTEMPT TICK HEX`, for the same ticks as R6.28), one per finished battle (`result ROUND ATTEMPT OUTCOME WINNER_TEAM LP...`, with every player's life points after the round in slot order, players who are out included, Q192), one for each plan that its own validation finds invalid (`forfeit ROUND SLOT invalid_plan`, with round 0 for a ban list, Q187), and a last line `end OUTCOME WINNER_TEAM REASON`.
  The words are those of the event log (section 13.2): OUTCOME is `win`, `draw` or `timeout` in a `result` line, and `win`, `draw`, `not_verified` or `unfinished` in the `end` line; REASON is a `match_ended` reason; a team is its number; anything that does not apply is `-`.
  An attempt with `status` 4 is run to the tick the file records and gets `digest` lines but no `result` line.
  A round in which an invalid plan ended the match (R7.11: fewer than two teams were left) but which records attempts has those attempts ignored (Q189); with two or more teams left, the round's attempts are replayed without the players who forfeited (A176).
  Life points change only after an attempt with `status` 1, so the LP of a `result` line for status 2 or 3 are unchanged.
  The `end` line is read from the file's field 9, since a surrender or a forfeit exists only there: `end not_verified - not_verified` for `outcome` 3 and `end unfinished - -` for `outcome` 0.
  Console output of the tools, the usage texts included, is outside the interface's text table.
  Run twice, or on two machines, the output must be byte-for-byte identical.
- `mech-harness verify FILE`: the same, comparing each attempt's final tick and final digest against those recorded in the file (attempts with `status` 4 are not compared), each AI seat's ban list against the empty list (the AI never bans) and each AI seat's plan against the one the builder makes again from the state at the start of that build phase (Q188), and, where the file says the match was decided on life points (reason `lp`; a draw in which both players reach 0 LP has the reason `both_out` and is not part of this check, Q193), that the replayed life points decide it the same way.
  A round in which an invalid plan ended the match but which records attempts is a difference (Q189).
  It prints exactly what `run` prints; each difference goes to the error stream as a line `difference: ...`, and it exits with status 1 on any difference (Q190).
- `mech-harness xp FILE`: replays a match file as `run` does and prints, for each round that counted and each placed pack, one line `xp ROUND SLOT PACK KIND LEVEL XP THRESHOLD` with the values after that round's battle, in slot and purchase order (A149).
  A round counted when one of its attempts has `status` 1; a round robin's round prints its lines once, after its boards.
  PACK is the pack's first unit ID as a decimal number, KIND the kind's name as the event log writes it (section 13.2), LEVEL and XP the pack's level and `xp` (R17.6), and THRESHOLD the experience the pack needs to buy its next level (R17.10).
  Every player's packs are listed, also those of a player who is out.
  It prints nothing else; a file that cannot be read or replayed to its end is answered as `run` answers it, with the `xp` lines of the part that could be replayed.
  Its output is the same on every run.
- `mech-harness compare REPORT_A REPORT_B`: section 13.4.
- `mech-harness report-match REPORT --out FILE`: writes the match file that a mismatch report holds in its `match_file` field (section 13.4) to FILE, as match files are written (to `FILE.tmp`, which then replaces FILE; section 13.3), so that `run` and `verify` replay it (Q303).
  REPORT and `--out FILE` come in either order.
  It prints nothing when it works.
  A report that cannot be read, or whose `match_file` is empty, prints "That mismatch report could not be read." to the error stream and exits with status 1; a FILE that cannot be written prints "The match file could not be written." and exits with status 1.
  The match file itself is not checked: `run` does that.
- `mech-harness feedback FILE DIR`: section 13.10.
- `mech-harness scenario NAME` runs one of the golden scenarios (section 13.8) and prints one line `digest NAME TICK HEX` for tick 0, for every tick that is a multiple of 30 and for the last tick run, one line for a tick that is both (as R6.28), then one line `result NAME TICK OUTCOME WINNER_TEAM`: TICK is the last tick run; OUTCOME is `win`, `draw` or `timeout` when the battle is over and `stopped` when the run reached its tick limit first; WINNER_TEAM is a team's number, or `-` (Q96).
  A NAME that is not a golden scenario is an argument not understood (Q97).
  `mech-harness scenario --list` prints their names, one per line.
- `mech-harness play --seed N --rounds R --builder A --builder B --out FILE`: plays an offline match between two AI players on the `duel` layout, walls random, without draft/ban, until it is decided or R rounds were played, and writes its match file.
  With no person in the match the battles run at 1x and each Result screen ends in the same update (Q91).
  Every setting but Starting gold is where a lobby against the AI starts (section 4.4), so reinforcement cards are on, and the builders choose them by R20.31.
  A and B are `random`, `easy`, `medium` or `hard`, for slot 0 and slot 1, each written as its seat's `builder` in the file (section 13.3); `counter` is no longer understood (R19.1).
  Everything follows from N: the random source handed to `session` is a generator of section 6.4 seeded with N, giving each of its values as 8 bytes, little-endian; `session` draws the match ID first (16 bytes), then in each round the nonces in slot order (32 bytes each).
  The options come in any order, each once, and `--builder` exactly twice, the first for slot 0; `--rounds 0` is an argument not understood.
  `--starting-gold G` may be given once: it sets the Starting gold setting (R17.13) to G, which is 0, 100 or 200, and any other value is an argument not understood; without it the setting is 100, the value a lobby starts at.
  `--situation FILE` may be given once: the match then starts from that situation (section 13.11).
  It stops at the first match file that is decided or holds the asked rounds, and writes it; it gives up with status 1 after 10,000 updates without a new match file; it writes no event log and prints nothing when it works (Q191).
- `mech-harness cards --seed S --rounds N`: prints the offers (R20.4) of the match that `play --seed S --rounds N --builder medium --builder medium` plays (our reading, P70.7): an offer depends on the packs placed, the cards held and the nonces of the rounds before it, so it exists only within a match.
  For each round from 2 on, and each card of its offer in order, it prints one line `offer ROUND POSITION CARD KIND COST`: POSITION is 1 to 4, CARD the card's identifier (section 12.17), KIND the kind a template was drawn with, by the name the event log uses, or `-`, and COST the row's gold, or `-` for Veteran, whose cost each player's packs set.
  A Wild Drop's kind differs by player (R20.15), so its line is followed by one line `wild ROUND SLOT KIND` for each player who is not out, in slot order.
  N is at least 1, and a match decided sooner prints the rounds it had; the options come in either order, each once.
  With `--situation FILE` (section 13.11) it prints those of the match `play` plays from it, the offer of the situation's round first.
  Its output is the same on every run; a match that reaches no match file is answered as `ladder` answers it.
- `mech-harness ladder [--seeds N]` (Q425): plays duels between every two of the four builders `random`, `easy`, `medium` and `hard`, each match as `play` plays one: on the `duel` layout, walls random, without draft/ban, at the settings a lobby starts at, Starting gold 100 among them.
  Each of the six pairs plays the seeds 1 to N, each seed twice, once with either one in slot 0, so a pair plays 2N matches; a seed is what `play` takes as `--seed`.
  N is 100 unless `--seeds N` is given, once; `--seeds 0`, a value that is not a decimal number and any other argument are arguments not understood.
  A match is played until it is decided or 100 rounds were played, as `play --rounds 100` plays it; a match not decided by then counts as a draw (P64.1).
  It prints one table in Markdown and nothing else: a row and a column for each builder, in the order above, the first column holding the row's name.
  A cell holds the row's share of its 2N matches against the column that the row won, as a percentage with one decimal, rounded half up, then the pair's draws in brackets, as in `62.5% (3)`; a builder's cell against itself is `-`.
  The matches run on several threads and are counted in the order of pair, seed and slot, so the output is the same, byte for byte, on every run (AC105).
  A match that reaches no match file, as `play` gives up on one, prints "The match did not reach a match file." to the error stream and no table, and the command exits with status 1.
  No share is a pass mark (Q425), and it is not run by CI.

- `mech-harness balance SUITE [--seeds N] [--budget G] [--walls W] [--csv FILE] [--card NAME[:KIND]] [--card-b NAME[:KIND]]`: runs a balance suite of headless battles and prints its tables in Markdown (a developer tool for balance work, outside the match flow; `context/balance/README.md` gives the procedure it serves).
  SUITE is `matrix` (each kind against each kind, itself included, each side G gold of packs of its one kind, default 1,200), `techs` (each kind's army, two packs of Sentinels and 600 gold of the kind, against three reference armies of 1,000 gold, as it is, with each of its techs, and with 200 gold more of its packs, so that what a tech adds stands beside what its price in packs adds), `mixes` (N pairs of random armies of G gold each, default 200 pairs of 2,000, with a least-squares fit of each kind's worth per 100 gold to the results) or the path of a JSON suite file, which lists matchups, each with two sides (packs, techs, and optionally the line a kind stands in) and optional expected bands for side A's win percentage and its share of value lost.
  The reference armies of `techs` are four: `line` (2 packs of Sentinels, 2 of Strikers, 1 of Rangers), `swarm` (4 of Chaff, 2 of Scouts, 2 of Bruisers), `siege` (2 of Dragoons, 2 of Artillery) and `melee` (2 of Sentinels, 3 of Bruisers), a slow melee army that must cross the ground a Seeder lays; `techs` measures the first level of each tech.
  The random armies of `mixes` draw from all 16 kinds that can be bought, so their pairs are not those of the runs before the Summoner.
  In a suite file an item of a side's `packs` is `["Kind", count]` or, for packs above level 1 or on the flank, `{"kind": "Kind", "count": count, "level": N, "flank": true}`: `count` is 1 when left out, `level` (1 to 9) is 1 and `flank` is false; any other field is an error.
  Packs with a level are created at that level (R17.7), and cost their pack's cost once per level (R17.10).
  **Cards.** `--card NAME[:KIND]` gives side A of every matchup a reinforcement card, held as if taken this round, and `--card-b` gives side B one; each may be given more than once, for several cards in the order taken (our reading, P70.8).
  A side of a suite file may have a list `cards` of the same texts, as `"cards": ["improved:Ranger", "munitions"]`, so one suite can fight a board with and without a card; the command line's come after them.
  NAME is the card's identifier (section 12.17), and KIND a kind the template is open to, which a template needs and no other card may have.
  Only a card that changes a battle by being held is accepted: the kind upgrades but Elite and Veteran, Mass-Produced, the army-wide cards but Drilled Crews, and the variants; Elite and Veteran are measured with packs at a level, and what the others give is gold, packs or orders, which a suite writes as its packs and techs.
  None of these is repeatable, so a side holds one once for each kind: a card given again adds nothing.
  A side's label names its cards; its cost and its pack gold do not count them, and a Mass-Produced pack counts at its cost of section 12.2.
  A card the command line names wrongly is an argument not understood; in a suite file it is an error like any other.
  Each matchup is run for seeds 1 to N (default 4; for `mixes`, N is the number of pairs) and each wall layout (W, default none; a file lists its own), once with side A in slot 0 and once in slot 1, on the `duel` layout as round 1.
  The packs are placed rotated in three lines (front: melee kinds, the Dragoon and the Scout; middle: the Striker, Skirmisher, Interceptor, Shield, Seeder and Summoner; back: the Ranger, Artillery, Sniper and Echo), each line centred along the front, its centre moved by up to 40 by the seed, the front lines starting 160 apart; techs apply without gold or the limits of R8.22, and the battle is created with the seed as round seed and run as R8.14 to R8.16 run it.
  Packs on the flank stand beside the lines, as a player rushing a back line places them (Q369, A167): in a row of their own at the front line's depth, on the side of larger y, the first pack's near edge 300 beyond the furthest any line of their side reaches along the front towards larger y, and each further pack 10 beyond the one before.
  The seed moves them only with the lines: a line moved towards smaller y takes the flank with it.
  A side with no pack in a line has its flank 300 beyond the middle of the front.
  A pack on the flank that has no valid place there (R8.24), because its row runs out of the deploy zone or a wall stands in it, is an error: the command prints no table, names the matchup, the kind, the wall layout and the seed in one line on the error stream, and exits with status 1.
  Tables give, per matchup, wins, draws and losses, timeouts, A's win percentage (a draw or timeout counts half), each side's value lost (unit value x the HP fraction of its survivors, against its pack gold; a unit above level 1 is worth its value once per level, as its pack cost), the margin between them, the average length and a verdict code (`S+` A wins 90% or more losing under 20% of its value, `H+` A wins 90% or more, `F+` 65% to 89%, `E` 36% to 64%, and `F-`, `H-`, `S-` the same for B), and, when the file sets bands, whether each matchup meets them (`true` or `false`); per kind, damage, soak and kills per gold, damage per second per living unit, value left, and its share of its side's damage and soak against its share of the gold.
  A Thrall counts in the Summoner's row, for what it deals, soaks, kills and leaves, as its statistics count for its Summoner's pack (R21.13); in the value lost each surviving Thrall counts its 15, so a side with Summoners can end with more value than it bought, and its loss is then 0 (P79.4).
  `--csv` also writes one line per battle.
  The output is the same, byte for byte, on every run; the command exits with status 1 when a matchup misses its bands, a pack on the flank has no place or a file cannot be read or written.
  It is not run by CI.
  **The counter suite** is the suite file `crates/harness/suites/counters.json`: one matchup for each designed counter, with its band (`context/design/balance-testing.md`).
  For the Echo (section 12.1) it holds `echo-v-chaff` (2 packs of Sentinels and 3 packs of Echo, three Echoes, against 2 of Sentinels and 6 of Chaff) and `echo-v-skirmisher` (the same with Skirmishers), each needing the Echo side to win at least 65%; and `striker-v-echo`, `dragoon-v-echo` and `berserker-v-echo` (3 packs against 3 packs of Echo), each needing the first side to win at least 65% while losing at least 15% of its value.
  For the Summoner (section 21.7) it holds four, each 1,000 gold a side behind 2 packs of Sentinels, the first side to win at least 65% while losing at least 15% of its value (P79.2): `scout-v-summoner` (6 packs of Scouts against 2 Summoners), `striker-v-summoner` (3 of Strikers) and `echo-v-summoner` (3 of Echo), the fast and the wide-hitting kinds that should beat it; `summoner-v-sniper` (2 Summoners against 6 packs of Snipers), the lone shooters its Thralls should swamp behind a front.
  A fifth, against 3 packs of Interceptors, was written for stronger Thralls and is not held at the numbers of A239, where the Interceptors win 75% of it.
  Its `interceptor-v-artillery` (2 packs of Sentinels and 3 of Interceptors against 2 of Sentinels and 2 of Artillery) needs the Interceptor side to win at least 65% while losing at least 20% of its value (A187).
  Its win had an upper end of 90% until the fading interception of R8.7: the measurement of that rule's variants showed that none brings the win under 100%, as other ranged kinds in the Interceptors' place already beat those Artillery armies, so the band asks only that the counter wins and pays for it; this band is a reading for treemom to confirm.
  Its `berserker-v-artillery` (2 packs of Sentinels and 3 of Berserkers against 2 of Sentinels and 2 of Artillery) places the Berserkers in the middle line, behind their Sentinels (Q405, A185; they stood on the flank from A167 until then, and no check of the suite uses the flank now); the Berserker side must win at least 65% while losing at least 15% of its value.
  Its `shield-v-ranged` is two matchups against one ranged army, 2 packs of Sentinels and 5 of Rangers (Q408, A185).
  In `shield-v-ranged`, 2 packs of Shields in the front line with 2 packs of Strikers and 2 of Rangers behind them must win at least 65% while losing at least 15% of their value.
  In `shield-v-ranged-without`, the same army with the Shields' 600 gold spent on 3 packs of Sentinels must win at most 50%.
  A suite file has no band that compares two matchups, so "the same gold without Shields does worse" is held by those two bands, 15 points apart.
  Its `mixed-even` sets 2 packs of Sentinels, 2 of Strikers and 1 of Artillery against 2 packs of Dragoons, 1 of Strikers, 1 of Rangers and 1 of Artillery, an army that the `mixes` fit rates within 2.0 points of the first (12.0 and 10.6 at 2,000 gold), the only one of ten such armies measured inside the band (Q409, A185; the army is a reading for treemom to confirm); the first side must win between 35% and 65%.
  **The Chaff Bay suite** is the suite file `crates/harness/suites/chaff-bay.json`, which measures Chaff Bay (section 12.3) with levelled packs and has no band, so it judges nothing (A194).
  It holds three armies of Sentinels alone, 1,000 gold each as a suite file counts a level: `l1`, 5 packs at level 1; `l2`, 2 packs at level 2 and 1 at level 1; `l3`, 1 pack at level 3 and 2 at level 1.
  Each army meets each of the four reference armies of `techs`, written out in the file, once as it is and once with Chaff Bay: 24 matchups, named as `l2:base-v-siege` and `l2:chaff_bay-v-siege`.
  What Chaff Bay adds to an army is its margin over the same army's without it.

### 13.6 The benchmark: `mech-bench`

Budgets 1 to 4 and 10 of section 9.3: `mech-bench duel-2000`, `mech-bench ffa-5000`, `mech-bench field`; `mech-bench summoners-200` holds the Summoner's scenario to budgets 1, 2 and 4 (section 9.3); `mech-bench` with no argument runs them all (DV3), `summoners-200` last.
`mech-bench steps` prints the average time of each part of the tick for both scenarios and judges no budget (section 9.3; Q293).
The other budgets are measured by the game's bench scene, by the two-client test and by hand, as section 9.3 says.

### 13.7 Debug tools

Off by default in release builds; on with `--debug`; always available in debug builds (DV5).
In an online match only the overlay, the fault injection and the verification texts work.
The debug screens are in English only, are not in the text table, and are outside the accessibility checks of section 11, though they are built from the same controls and work by keyboard.

- **Verification on screen:** while the debug tools are on, the match screens show whether the clients' results agree: the sync line and the texts of sections 7.5 and 10.7 that section 10.1 lists.
  Without them a player sees none of these (Q203).
- **Overlay** (`debug.overlay`): tick time (last and average; `game` times the ticks, since `session` reads no clock, R5.3), unit and projectile counts, the current tick, the last digest, the status (verified, not verified, not confirmed) and result code of the last finished round and of the match (the match's result code is that of the last battle that finished on this client, Q94), frame time, the connection path and the round trip of the last `Ping`.
- **Debug panel** (`debug.panel`): a small window with a check box for each view: the distance field of a chosen team (as shaded cells), the uniform grid, unit IDs (which `render` draws with digit shapes of its own, since it draws no text, as the full number of the ID, the same as in the logs and match files, so slot 1's first unit reads 16777217; Q211), targets (a line from each unit to its target), hit discs.
- **Sandbox:** a screen reached from an extra button on the main menu.
  For each of the two sides: a count from 0 to 10 for each pack kind and a check box for each tech of each kind.
  A seed field, a wall layout choice, and the buttons Run, Pause, Step (one tick), Reset and Back; a speed choice of 1x, 2x, 4x, 8x and 16x (here up to 32 ticks may run per frame).
  Run places the packs with the AI's placement rule (R8.34), using one generator seeded with the seed: side 0 first, then side 1, kinds in the order of section 12.1; a pack for which the rule finds no place is left out.
  Every checked tech is applied in the order of section 12.3, without gold or the limits of R8.22.
  Then it creates the battle with the seed as round seed and shows it on the Battle screen's view.
- **Fault injection:** `--debug-corrupt TICK` adds 1 raw unit to the HP of the lowest-ID living unit in every battle on this client, replays and the re-run for a mismatch report included (in the re-run, the earlier rounds' battles too, as they ran on this client; Q185), to exercise the mismatch path in a two-client match (HR3, LG3).
  It is applied when the state's tick count becomes TICK, before that tick's digest is taken (for 0: when the battle is created); if no unit is alive then, nothing happens.

### 13.8 Tests and commands

- `cargo check --workspace --locked` type-checks during development.
  The full gate is `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run --workspace && cargo test --workspace --doc` (CQ1, DV6); because the root is a virtual manifest, each part covers every crate.
  GitHub's checks run the full gate on every pull request (section 13.9), and a pull request merges only when they pass (A259).
  Before a push a branch runs the format check, the lints and the tests of what it touched: those of each crate it edited, and any test elsewhere that it knows its change moves.
  It does not run the whole suite first; it reads what the checks report and fixes it.
  In CI the clippy and test parts also get `--locked`.
- **Test runner (A261):** cargo-nextest runs every test in a process of its own and the tests of all crates side by side, where `cargo test` runs one test program after another and leaves the cores idle at the end of each.
  It runs the same tests with the same checks; it does not run documentation tests, so `cargo test --workspace --doc` runs those.
  Its settings are in `.config/nextest.toml`: no test is retried, and one failure does not stop the others.
  `cargo test` still runs any crate's tests where the runner is not installed.
- **Long battles in tests (A262):** a test plays a whole match only when what it checks needs one.
  Tests that check different things about the same long match share one playing of it, or make their runs of it side by side.
  A test that needs a certain situation (an offer that holds a certain card, a player with a pack about to level) starts from that situation (section 13.11, A267) and does not play or search its way to it, so that a change to a number or to the AI does not break it.
  Two kinds of test keep the normal rules: a test of a limit itself (gold, packs per round, deploy zones), and a few whole matches of each mode, which show that normal play gets from round to round.
  A test of how an offer or the pairs are drawn may try values of the seed, on the draw alone or after one short round of a few units, never by playing a match for each.
- The development profile, which the tests and the debug harness use, compiles every dependency and `sim` at optimization level 2, keeping debug assertions and overflow checks on, so the battles in the tests run several times as fast; the other workspace crates stay unoptimized so an edit rebuilds quickly.
  `sim` uses only integer arithmetic (section 6.1), so its results do not depend on the optimization level, and the golden digests run by the debug build are the check.
  Its debug information is line tables only, so a backtrace still names files and lines while a target folder stays smaller.
  CI keeps the compiled dependencies between runs.
- **Rule tests** in `sim`, written from sections 6, 8 and 12 before the code (CQ2, CQ3): at least one per rule number, per worked example of section 8.13, per unit kind (UN2) and per tech (UN6), and one that compares the data tables with section 12.
- **Determinism tests:** the same battle run twice gives the same digest at every tick; a battle with 8 teams on `test-8` runs to the end (TC4); the digest function fails its test if a state field is not hashed.
- **Golden digests:** a set of fixed scenarios in `sim` whose digests CI compares between `main` and each pull request: each kind against each of three others; every tech in use at least once, that is, owned by a player who fields units of its kind in one of the small scenarios (any but the two of section 9.3), and, for a tech whose effect is an event of its own (a dodge, an intercepted rocket, a spawn, a barrier hit), seen to fire (Q99); each wall layout; and `duel-2000` and `ffa-5000`, each for its first 600 ticks (Q95; 300 until A253).
  Apart from those two (section 9.3), their exact contents (which opponents, positions and seeds) are chosen by the build and named in `mech-harness scenario --list`.
  The third milestone adds `third-1`, listed last: a duel of 4,000 gold a side, its packs and one level, that fields Echoes with Aftershock, Rangers with Toxin, Pierce and Range at level 2, Skirmishers with Incendiary Rounds, a Sniper, Sentinels with Armour at level 3, Seeders with all five of their own techs, Wide Canisters at level 2 and Lingering Ground at level 3, and one level 2 pack on each side; the techs and their levels (R8.1) are owned without gold, as in every scenario, and it is built by the harness from `sim`'s public functions.
  Each of those effects is seen in its run: a delayed blast, poison, a burn, a ground that lies 180 ticks within 55 of its centre, its fire, which damages an enemy, and a freeze.
  The fourth milestone adds Chaff Bay to the small scenario `kinds-striker-vs-sentinel`: the player who fields its Sentinels owns Chaff Bay, the one tech owned in a `kinds` scenario, and loses Sentinels in the run, so the spawn is seen to fire, five `Spawned` events at a Sentinel's death (A194).
  `techs-sentinel`, whose player owns every tech of the Sentinel, owns Chaff Bay too, but loses no Sentinel.
  The reinforcement cards add the small scenario `cards-1`, listed after the wall layouts and before `ffa4-1`: a duel in which both players hold every army-wide card that acts in battle and player 0 also the eight kind cards that change a stat, each for a kind it fields (R20.19, R20.21); its run lasts past tick 600, so Attrition Doctrine acts in it, and a shield, Last Stand's share of HP and a heal of Field Repairs are seen.
  Package 68 adds `variants-1`, listed after `ffa4-1`: a duel on the open arena in which each player has one pack of every kind but the Summoner and holds all fifteen variant cards, so that every status of section 8.5's variant rules and every ground of R20.29 and R20.30 is in play, each seen in its run (AC125).
  The cards are held without an offer or a cost, as the techs of a scenario are owned without gold.
  Package 69 adds `beacon-1`, listed after `variants-1`: a duel on wall layout 1 in which both players have a beacon (R20.25), with followers that fight on the way, follow the field round the wall, and reach the end of their path.
  Package 77 adds `summoners-1`, listed after `beacon-1`: a duel on the open arena in which each player has Summoners with Necromancy, Acidic Retort, Healing Spawns and Soul Link, but not Ranged Spawns, behind a front of other kinds, so that copies, acid under units of both sides and a heal by a spawn's death are each seen in its run (AC141, AC142).
  The techs of section 21 add one small scenario each, listed after `sim`'s other scenarios: `tech-final-stand`, `tech-undying`, `tech-retribution`, `tech-elusive`, `tech-toxic-skin`, `tech-bulk-up` and `tech-regeneration`.
  Each is a duel without walls in which player 0 owns that one tech, for every kind that may have it and that player 0 fields, player 1 owns none, and the tech is seen to fire in the run.
  The Summoner has its four as each kind has: `kinds-summoner-vs-striker`, `kinds-summoner-vs-sentinel`, `kinds-summoner-vs-ranger` and `techs-summoner`, in which Thralls are summoned, with all eight of its techs in the last.
  The scenarios written before it keep the fifteen kinds they had: `walls-1` to `walls-5`, `ffa-8`, `ffa4-1` and `variants-1` field no Summoner, and the players of `duel-2000`, `ffa-5000` and `rr8-4000` own no tech of the Summoner (section 21.12), so each ends as it did, on the same tick with the same units.
  Package 79 adds the benchmark `summoners-200` (section 9.3), listed last, for its first 600 ticks (AC144; 300 until A253).
  The benchmark scenarios' golden runs are twice as long since A253 because their armies meet later at half the pace: `duel-2000`'s first hit is in tick 154 and `summoners-200`'s in tick 400, so 300 ticks would hold little or no fighting.
  The digests of a build are one text: the output of `mech-harness scenario` for every scenario, one after another, in the order of `--list` (Q96).
  They are not committed (A144): `main`'s are the regression pins, worked out by CI on each system from `main` itself, and a pull request's digests are compared with them.
  They differ only when the pull request says it changes the simulation: its work file's `Sim: yes` or its log entry's `Compatibility` holding `sim` (`context/log/README.md`).
  A scenario that `main` does not list is new: its lines are not compared, and the comparison names it.
  A last job of the same run compares the Windows digests with the Linux ones, and the pull request merges only when it passes (Q98).
  They are not expected values in the sense of CQ3.
  `python3 context/golden_digests.py` makes the same comparison on a developer's machine.
- **Two-client test** (DV2): two `session` instances in one process on the in-memory transport, with the delays of section 7.8, a seeded random source and a fake clock, play scripted matches to the end; variants cover a surrender, both players surrendering at once, a closed connection in each state, a waiting allowance running out, an invalid plan, a corrupted client (both sides report the mismatch, the round is replayed, a second mismatch ends the match), a rematch, and speed changes.
- **Eight-client test** (NE6): section 7.12.
- **Protocol tests:** round-trip of every message; random bytes and truncated messages never panic (CQ9); a different protocol version is refused with the version message; each row of R7.19.
- **Interface tests** with the interface library's harness: the accessibility checks of R11.8; each screen's states render; the settings round-trip through the file.
- **Camera tests:** screen to world and back; zoom keeps the focus point fixed; a drag keeps the grabbed point under the cursor at every rotation while the focus is inside its bounds; the easing test of section 10.12; no camera call can reach `sim`.
- Unit tests use no real clock, network or unseeded randomness (CQ5).

### 13.9 Continuous integration and releases

Added with the first build pull request (Q15): a GitHub Actions workflow that, on every pull request and on each push to `main` (whose compiled dependencies every pull request's run can then reuse), on a current Windows runner and a current Ubuntu runner, runs `python3 context/check.py`, `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo nextest run --workspace --locked` with `cargo test --workspace --doc --locked` (A261), and, from the pull request that adds the scenarios (package 19 of section 15.6), `mech-harness scenario` for every golden scenario.
A run on `main` keeps its digests for each system; a pull request's run compares its own with those `main` kept for the same system, building `main`'s harness when none are kept, and passes a difference only as section 13.8 says (A144).
Every run uploads its digests, and a last job compares the two systems' digests with each other (Q98).
The workflow installs whatever system packages the pinned crates need on Linux and lists them in the workflow file.

A release is built by a second GitHub Actions workflow, `.github/workflows/release.yml`, when a tag `vVERSION` is pushed (VERSION is the `game` package's version; which version carried which change is in `PATCH_NOTES.md` and `context/releases/`).
It builds nothing until the tag names a commit on `main` whose `game` version is VERSION, whose `PATCH_NOTES.md` has a section for VERSION and whose `context/releases/` has its record, and no release of VERSION exists yet; it publishes nothing until, in addition, the CI run of the push to `main` of that commit has passed, which it waits for while it builds.
Then, on a Windows runner and an Ubuntu 24.04 runner, it runs `cargo build --release --locked`, packs `mech-game-VERSION-windows-x86_64.zip` or `mech-game-VERSION-linux-x86_64.zip`, holding the `mech-game` program and a `README.txt` (how to start it, how to host and join, where logs are, and the note on Windows of section 2.3), unpacks the zip and starts the program until its events file holds `app_started` with VERSION (section 13.2).
Last it creates the GitHub release `vVERSION`, titled `Mech Game Dev VERSION`, whose text is VERSION's section of `PATCH_NOTES.md`, with both zips and a `SHA256SUMS.txt` of them.
The same workflow, started by hand, by a pull request that changes it or by each push to `main`, builds, packs and starts the zips without publishing anything.
Only the runs of pushes to `main` save the compiled dependencies of the release build, so that a tag's build, which can read `main`'s but no other ref's, starts from them.
`python3 context/release.py` prepares the release pull request (the version, the patch notes, the record) and, once it is merged, pushes the tag.
The static C runtime on Windows is set in `.cargo/config.toml` (`-C target-feature=+crt-static` for the MSVC target).

### 13.10 The feedback file

Written by Send and by "Save only" on the Feedback screen (section 10.14) as `feedback/feedback-YYYYMMDD-HHMMSS.json` in the data folder, named by the UTC time of the save; if that name is taken, `-2`, `-3` and so on are added before `.json`.
Its type is defined in `protocol`; `game` collects the answers, and `gamelog` reads the chosen files, builds the file and writes it as `NAME.tmp`, renamed over the real name, as it writes mismatch reports.
The 20 newest are kept, checked after each save.
The game sends a feedback file only on Send, to its own service (R18.15 to R18.19), and opens no connection for one otherwise (Q226, A200; R7.17).
The player can open the folder from the form or from the Logging page.

It is one JSON object (Q231), of format 2 since the three forms (A200).
Fields, in this order:

| Field | Value |
| --- | --- |
| `format` | 2 |
| `game_version` | the game version |
| `form` | `experience`, `balance` or `problem`: the form it was saved from |
| `created` | the UTC time of the save, as in section 13.2 |
| `os` | `windows` or `linux` |
| `graphics_backend` | `vulkan`, `dx12`, `gl`, or `none` when no graphics device was made |
| `instance` | the instance name (section 13.1) |
| `kind`, `severity`, `screen`, `repeats` | the codes of section 10.14; `kind` is `EXP` for the experience form, `BAL` for the balance form and the About choice (`BUG`, `CRASH`, `NET` or `PERF`) for a problem; `severity` and `repeats` are `null` unless the form is `problem` |
| `ratings` | an object with the keys `balance`, `feel`, `interface`, `look`, `performance` and `fun`, in that order whatever the order on the screen, each 1 to 5 or `null` for "Skip" (B0.5); all `null` unless the form is `experience` |
| `match` | the match of the offered files, as 32 hexadecimal digits, or `null` |
| `round` | the round in progress, or the last one played, in that match; `null` without a match |
| `after_crash` | `true` when saved from the crash offer, otherwise `false` |
| `details`, `wanted` | the two texts section 10.14 writes under these names for the form, as typed, with control characters other than line breaks removed; `""` when empty |
| `enjoyed`, `frustrated` | the experience form's first two texts, treated the same way; `""` when empty and on the other forms |
| `too_strong`, `too_weak` | the balance form's ticked kinds, each a list of kind identifiers (section 12.1's, as `echo`) in that section's order; `[]` on the other forms |
| `settings` | when "Settings" is ticked, the settings in effect as one object of objects, by the sections and keys of the settings file (section 12.11), without `display_name`, `relay` and `log_dir`; otherwise `null` |
| `files` | a list, in the order shown on the form, of the ticked files, each an object: `name` (the file name only; a match file's is written `match-YYYYMMDD-HHMMSS-XXXXXXXX.mgm`, with its UTC start time and the first 8 hexadecimal digits of its match ID, because its own name holds display names; A236), `type` (`events`, `diagnostics`, `match` or `report`), `bytes` (its size on disk), `truncated` (`true` or `false`), `encoding` (`text`, or `hex` for a match file) and `content`; a match file is written with every seat's `name` emptied (section 13.3) |

A file of format 1, written by a build before 0.7.0, has no `form`, `enjoyed`, `frustrated`, `too_strong` or `too_weak`, and its `kind` may be one of `BAL`, `FEEL`, `UX`, `IDEA` and `GEN` with ratings.
The game writes format 2 only.

An event or diagnostics log longer than 4 MiB is cut to its last 4 MiB, starting after the first line break of what is kept, and gets `truncated` `true`; match files and reports are never cut.
A file that cannot be read when the feedback file is saved is left out, with a warn line in the diagnostics file that names the file by file name only, or a match file as "a match file" (A236).

**What it may contain (HR7, LG6; Q227).** The codes, the texts as the player typed them, and files that already follow the rules of section 13.2.
Never the display name, chat text, the relay address, the log folder or any full path.
Network addresses appear only in a diagnostics log that holds them and that the player ticked although the form marked it.

**Uploading it (Q432, Q433; A200).**

- **R18.15 The request.** One HTTPS `POST` to the service address plus `/v1/feedback`, with the feedback file's bytes packed with gzip (RFC 1952) as the body, `Content-Type: application/gzip`, and the header `X-Game-Version` holding the game version.
  The body is a packed file and not a packed way of sending one, so there is no `Content-Encoding`, and nothing on the way unpacks it (A248).
  The saved file itself stays as it is, one JSON object, for GitHub and for sending by hand.
  It is made on the worker thread (section 5.3), once for each press of Send or "Try again", with a 30 second limit for the whole exchange, follows no redirect, and checks the server's certificate with the client's own verifier, against the system's roots (section 2.2).
  A response with status 201 is success; anything else, and any failure to connect, is "Not sent" (section 10.14), with one diagnostics line holding the status or the kind of failure, never the address of the player's machine.
  Each attempt ends with a `feedback_sent` event (section 13.2).
  The upload limit is 8 MiB, the size of the packed body; a file that packs to more is not sent, and no event is written for it.
  Logs and reports pack to between a third and a seventh of their size, so a saved file of about 25 MiB of them fits (A248).
  The client is given its address by its caller, so a test hands it a server on the test's own machine (AC114).
- **R18.16 The address.** A constant of `game`, of the form `https://HOST`: `https://mech-game-uploads.botmech.workers.dev`, the service treemom made on 2026-12-22; it is public and may be committed.
  No setting changes it, so a changed settings file cannot send a player's file elsewhere.
  A build whose constant is empty offers no Send (section 10.14).
- **R18.17 The service.** A Cloudflare Worker on an account treemom owns, with a bucket of object storage and an index database.
  Its program is in the repository under `server/`, with a README of the steps to deploy it; it is not part of the cargo workspace or the game's zip.
  For `POST /v1/feedback` it takes the file packed, as R18.15 sends it, or plain; a body that starts with gzip's two bytes, 1F 8B, is a packed one.
  It refuses a body over 8 MiB as sent (status 413) and one that is not a JSON object whose `format` is 2 and whose `game_version` is a version text (400); otherwise it stores the body as sent as one object, `feedback/YYYY/MM/DD/ID.json`, ID being 16 random hexadecimal digits, adds one index row (the time received, ID, `game_version`, `form`, `kind`, `screen`, the six ratings, the size of the body in bytes) and answers 201.
  Of a packed file it unpacks and checks only the start, up to the key `files` and at most 64 KiB, because the host's free plan gives a request 10 ms of processor time (A248); what follows is checked when the file is fetched.
  Every other method and path is answered 404.
  It keeps no sender address, no header of the request and no log of them.
  One address may make 5 requests in 60 seconds; a request over that is answered 429 and stored nowhere, and the game shows it as "Not sent" like any other failure.
  The limit is counted by the host's own rate limiting, bound to the Worker, which stores nothing of ours (P60.1).
  Nothing can be read through the service: files are fetched by treemom's account only, with the script `server/fetch.py`, which lists the index rows after a date and writes each object to a folder, unpacked, where `mech-harness feedback` reads it.
  It refuses an object that does not unpack, or unpacks to more than 256 MiB.
  The Worker's name and the game's address change together, in one pull request: a test, `server/test_address.py`, fails when the address is not the Worker's.
  A merge to `main` that changes `server/` or the address deploys the service and checks that the address answers as it (P60.9).
- **R18.18 One service for both uploads.** The path `/v1/match` is kept for uploading each match file at Game over, a later stage of the AI builder work that treemom approved in outline on 2026-12-21 and that is specified when it is opened: it is sent without a press, so it needs a consent setting that feedback does not.
  Until then the service answers that path 404, as any other.
  That stage reuses R18.15's client, R18.16's address and R18.17's program and storage.
  It is section 22: once package 80 is deployed the service takes `POST /v1/match` as R22.8 says.

What leaves the machine with an upload is R18.19, in section 7.11.

**Sending it by hand (Q226, B0.5).** "Send it myself" starts the system's file manager as "Open data folder" does (section 13.1): on Windows `explorer` with the two arguments `/select,` and the file's path joined as one (`/select,PATH`), so the file is shown selected; on Linux `xdg-open` with the `feedback` folder.
"Send on GitHub" opens the address `https://github.com/Sun-flow/mech-game-ddev/issues/new?title=TITLE&body=BODY` in the system's browser, the two values percent-encoded as UTF-8 (every byte but the unreserved characters of RFC 3986).

- **R18.25 Opening the issue page (Q432, P60.2; A244).** The address is handed to the crate `webbrowser`, never to `explorer`, which opens a folder window for an address that holds a query.
  On Windows the crate starts the program Windows names as the default browser, with the address as its argument.
  On Linux it tries the browsers of the variable `BROWSER`, then the desktop's own setting, then the opener of the desktop in use, then `x-www-browser`, and takes the first that starts; when none does, `game` starts `xdg-open` with the address, which the crate does not try.
  Its feature `hardened` makes it refuse any address that is not `http` or `https`.
  It is called on a thread of its own, because a text browser named in `BROWSER` holds its caller until it is closed: an answer that has not come after 2 seconds counts as started.
  The address is at most 2,000 characters.
  That it opens the browser on a real Windows machine is a playtest check (AC118), as the screen's other looks are (AC69 to AC71).

The repository's address is a constant of `game`.
TITLE is `[KIND] SCREEN, version VERSION`, for example `[EXP] main_menu, version 0.7.0` or `[BUG] build, version 0.7.0`.
BODY is Markdown: a table with the header row `| Field | Value |` and one row each for `form`, `kind`, `severity`, `screen`, `repeats`, the six ratings (as `rating balance` and so on), for a balance form `too_strong` and `too_weak` (the kinds' names, separated by a comma and a space), `game_version`, `os`, `graphics_backend`, `match` (its first 8 digits), `round`, `after_crash` and `file` (the feedback file's name), `-` standing for `null` and for an empty list; then the form's texts in the form's order, each under a level-3 heading that is its label on the form ("What did you enjoy?", "What happened", and so on), `-` when empty; then the line "Attach FILE here: drag it from the folder the game showed into this box."
Where the address would be longer than 2,000 characters, the texts are shortened from their ends, the longest first, and each one shortened ends with "(cut: the whole text is in the file)" (P60.6).
Nothing else from the file goes into the address: no file contents and no settings.

**Reading one back.** `mech-harness feedback FILE DIR` prints one line `NAME VALUE` for each of `game_version`, `form`, `os`, `graphics_backend`, `kind`, `severity`, `screen`, `repeats`, `match`, `round` and `after_crash`, in that order (`-` for `null`), then one line `rating NAME VALUE` for each of the six ratings, then one line each `too_strong NAMES` and `too_weak NAMES`, NAMES being the kind identifiers separated by commas, or `-` when there are none, then one line `file NAME TYPE BYTES TRUNCATED` per file.
It writes each file into DIR under its name, decoding a match file from hexadecimal, and writes `details.txt`, `wanted.txt`, `enjoyed.txt`, `frustrated.txt` and, when present, `settings.json` beside them.
It reads a file of format 1 as before: `form`, `too_strong` and `too_weak` are shown as `-`, and `enjoyed.txt` and `frustrated.txt` are not written (P60.6).
DIR is created if it does not exist; a name that holds a path separator or is not a file name of section 13.1, or a file that already exists in DIR, stops it with status 1, as does a feedback file that cannot be read.
It never runs or replays what it writes out.

### 13.11 Situations

A **situation** is the state of a match at the start of a round's build phase, written down instead of played to (A265).
From it a match runs on by the normal rules, with a seed for everything that is drawn afterwards.
It is a tool for tests and for work on the game: no lobby offers it, no message carries it (section 7.2), and no match between players starts from one.

**What it holds.** Everything has a default, so a test names only what it is about:

| Field | What it is | Default |
| --- | --- | --- |
| `banned` | the kinds banned | none |
| `round` | the round whose build phase starts, from 1 | 1 |
| `offer` | `drawn`, worked out by R20.4; `none`; or up to four cards in order, each with its kind where the card has one, and the kind of a Wild Drop for each player | `drawn` |
| `seed_before` | the round seed of the round before, which a drawn offer reads (R20.4) | 0 |
| `fought`, `unpaired` | in a round robin, the pairs of real players of up to three rounds fought before, oldest first, and who was unpaired in the round before (R16.4) | none |
| per player: `gold` | what the player has to spend in this build phase, the round's grant included | what R8.20 has given by this round to a player who spent nothing |
| per player: `lp`, `points`, `out` | life points, points of a free-for-all, and the round the player went out in | the starting life points, 0, still in the match |
| per player: `packs` | the packs placed, each with kind, centre, rotation, `level`, `xp`, the round it was bought in, what was paid for it (R20.9) and its first unit counter | none; a pack is not rotated, at level 1, without experience, bought in round 1 for its price of section 12.2 once per level, with the next free counter |
| per player: `techs`, `cards` | the techs owned, and the cards held, each card with its kind, its tech, the round it was taken in and whether Field Research is used up; both in order | none; a card was taken in round 1 and is not used up |
| per player: `bulk_count` | the packs counted for Bulk Order (R20.17) | 0 |

The layout, the walls in use and the settings are not part of it: they are the match's, from its lobby or its file, as for any match.
The rest of the match state (R8.17) follows: the next free unit counter comes after the highest a pack uses (R6.19) unless it is given, no beacon stands, and the statistics, the gold spent and the gold from cards are 0 unless they are given, as the rounds before were not played.
Nothing else passes from one round to the next: every battle, AI plan, offer and pairing has a generator of its own, seeded from the match ID, the round and the nonces (R7.9, R8.31, R20.4, R16.4).

**No limits.** A situation is not a plan and is not checked as one: gold, the packs per round, prices, tiers, deploy zones and bans do not apply to it, and a player may hold any card or tech any number of times that the match state can count.
What a card did at the moment it was taken is not done again: a situation holds what came of it.
What a player does from there on is checked by the normal rules (R8.22).
It is refused only when no battle could hold it: players who are not those of the layout's seats, a kind, tech or card that does not exist, a tech its kind cannot have, a card's kind missing or not one the card is open to, an offer of more than four cards, a round of 0, a pack level of 0, a pack whose box leaves the arena or overlaps a wall, unit counters used up or given twice, fewer than two teams still in the match, or points, pairs or an unpaired player in a mode without them.
The refusal names the field.

**Starting from one.** `sim` makes the match state from a situation (`rules::situation`), and three callers use it:

- `session`: a session at the main menu can be told the situation its next match starts from.
  The match then begins in that round's build phase, with no ban phase, and is otherwise a normal match, against the AI or online.
  A situation that does not fit the match's layout and walls starts no match.
  In a test of several clients each is told the same one; a client told another disagrees at the first digest, as any wrong client does.
  The game never calls it.
- `mech-harness play --situation FILE`: plays the match of section 13.5 from the situation in FILE, a JSON file with the fields above by name, and with `layout` and `walls` (0 for none) beside them; `--layout` and `--starting-gold` are then arguments not understood.
  Kinds, techs and cards are written by the names the event log uses, positions as whole numbers, a pack's counter as `first_unit_counter`, and an offer as `"drawn"`, `"none"` or `{"cards": [{"card", "kind"}], "wild_kinds": [{"slot", "kind"}]}`.
  A file that cannot be used prints "That situation file could not be read:" and the reason to the error stream and exits with status 1.
  `--rounds` counts the rounds played, not the round's number.
- A match file with a `situation` (section 13.3).

A situation gives the same battles as playing to it would.
A test takes a match that was played, of each mode, cuts the first rounds from its file, puts the situation of the next build phase in their place, and has `verify` compare what is left with the digests and the AI's plans the match recorded.

## 14. Acceptance criteria

Each criterion can be checked by a test, a command or a walkthrough, and names the definition-of-done items it proves.
"First" marks the first milestone; "Playtest" marks criteria added for the builds that go to playtesters after it; "Later" marks criteria that wait.

| # | Milestone | Criterion | Proves |
| --- | --- | --- | --- |
| AC1 | First | The same match file run twice by `mech-harness run`, on Windows and on Linux, prints identical digests and results. | HR1, HR2, HR9, DV1 |
| AC2 | First | In a two-client match every round's Result screen shows the same winner and LP changes on both clients, and both logs hold the status "verified" and equal final digests for every round. | HR1, HR2, HR3, UI6 |
| AC3 | First | With `--debug-corrupt` on one client and the debug tools on both, both clients show "Results differ" during the battle and "Round not counted" on the Result screen (a client without the debug tools shows no sync line and the same headline), no LP changes, the round is replayed, and both write a mismatch report from which `mech-harness compare` names the first differing tick and entity. | HR3, LG3 |
| AC4 | First | A second mismatch in the same round ends the match on both clients with no winner. | HR3 |
| AC5 | First | `mech-bench`, the game's bench scene, the two-client test's byte counters and the memory reading show that no budget of section 9.3 marked first is exceeded on the reference machine or one that is not faster, and review of the tick steps finds no loop over all pairs of units. | HR4, TC7, DV3 |
| AC6 | First | A search of the repository, a two-client match's logs, its match file and a mismatch report finds no real name, email address, account, machine or user name, network address, home path, display name (other than the seats' names in the match file itself, A133) or chat text. | HR5, HR6, HR7 |
| AC7 | First | No file from another game is in the repository; reference notes are in our own words. | HR8 |
| AC8 | First | A test fails when a field is added to the battle state without being added to the digest; the golden digests match on Windows and Linux. | HR9 |
| AC9 | First | A search of `sim` finds no random source other than the generator of section 6.4, and that generator's words are in the digest. | HR10 |
| AC10 | First | Each of the 15 packs can be bought and fielded, and the data test shows every value of sections 12.1 and 12.2. | UN1, UN5 |
| AC11 | First | For each of the 15 kinds a test written from section 8 shows it moving, choosing a target, attacking and dying, and its defining behaviour (rage, barrier, interception, retreat inside minimum range, splash). | UN2, UN9 |
| AC12 | First | For each of the 53 techs a test written from sections 8 and 12.3 shows its effect; Chaff cannot buy Armour; a Sentinel with Barrier absorbs projectiles until 1,500 damage. | UN6 |
| AC13 | First | Tests show the rulings of 2026-12-09: Death Throes damages the dead Berserker's enemies; Expendable triggers when a Chaff is shot dead; a shell damages the unit it hit once; a piercing shot hits two different units; an evading Scout rolls once per shot; an entrenched unit keeps its stacks when nudged by less than 10 and loses them when it walks further. | UN17 |
| AC14 | First | Tests show the rulings of 2026-12-10: two units that kill each other in the same tick both die; a shell that ends its flight without a hit bursts there, and one stopped by a wall does not; an Interceptor does not shoot down a rocket behind a wall; no unit is ever in a blocked cell, whether by a push, by its own step, by placement or when it appears; Scavenge spawns Chaff when the Chaff that made the kill died in the same tick. | UN20 |
| AC15 | First | Each worked example of section 8.13 passes as a test with the numbers printed there. | UN9, S7 |
| AC16 | First | The ledger of section 12.8 passes as a test: gold, tech prices, the pack limit, round damage and timeout damage. | UN7 |
| AC17 | First | A scripted match walks every transition of section 4.1, including the ban phase, a replay and each way of reaching Game over. | UN4 |
| AC18 | First | In the build phase a player can buy (the pack drops into the deploy zone at the free spot nearest its centre), move, rotate, sell and undo, select with a drag box and by keyboard; packs from earlier rounds cannot be moved or rotated without a card (R20.23) and are sold only as R20.24 says, and techs for their kinds can still be bought; selling the last pack of a teched kind keeps the tech; Undo retraces every edit of the build phase, a sale included; a move or rotation onto another pack, a wall or outside the deploy zone is not applied and shows the warning colour and a cross; the timer locks in automatically. | UN8, UN16 |
| AC19 | First | With draft/ban on, each player bans up to 2 kinds, the bans are revealed together, and banned kinds are absent from both shops; with it off the phase is skipped. | UN10, UI2 |
| AC20 | First | With each wall layout, units path around walls, shots stop at them, units behind them are not targeted while others are visible, no unit attacks a target it has no line of sight to, and a pack cannot be placed on one; with walls off there are none. | UN11 |
| AC21 | First | A full match against the AI can be played from the main menu at each level, Easy, Medium and Hard (section 8.12); every AI plan passes validation; the same match file replays to the same AI plans. | UN12 |
| AC22 | First | Surrender from the escape menu shows Game over on both clients, with the same player named as having surrendered also when both surrender at the same moment; when both ask for a rematch both return to the lobby with the same seats, entries and settings. | UN13 |
| AC23 | First | Each of the 8 team entries can be picked; no two players hold the same one; units show colour and pattern, and every kind is recognisable by shape and size in greyscale, judged at 1,920 x 1,080 with the view height at half the arena fit or closer. | UN14, UI8, W4 |
| AC24 | First | The info box's damage dealt and kills (the selected-pack panel's until package 50), and the damage soaked of the statistics behind them, equal a hand count of a scripted battle, per round and in total. | UN15, UI4 |
| AC25 | First | Changing one row of the look table changes how that kind is drawn and needs no change outside `render`. | UI9 |
| AC26 | First | From the main menu a player reaches a hosted lobby in one action and a joined lobby in two (with the invite on the clipboard), and every control of the lobby works as section 10.3 says. | UI1, NE1 |
| AC27 | First | The build screen shows the shop, gold, timer, pack count, army value, every player's LP and the placement overlays of section 10.5. | UI3 |
| AC28 | First | The battle screen shows units with health, barriers, projectiles, splash marks, the clock, LP and unit counts, and the sync line only with the debug tools on. | UI5 |
| AC29 | First | The escape menu opens in Ban, Build, Battle and Result, offers Resume, Settings, Surrender and Leave match, and no input reaches the game or camera while it is open. | UI7, W6 |
| AC30 | First | The camera pans by keys and by dragging at every zoom and rotation; while dragging, the grabbed point of ground stays under the cursor as long as the focus is inside its bounds. | CA1 |
| AC31 | First | While zooming, the ground point at the centre of the view stays fixed; zoom stays within its limits; the zoom is smooth with easing on and immediate with reduced motion. | CA2, W5 |
| AC32 | First | Camera motion passes the frame-rate test of section 10.12 at 30 and at 144 frames per second, and frame time stays within budget 6 while the camera moves over `duel-2000`. | CA3 |
| AC33 | First | A match played with constant camera input and one played with none have identical digests; the `camera` crate does not depend on `sim`. | CA4 |
| AC34 | First | The camera's rotation and zoom are about the focus point, and the tilt is a field of the camera value that is fixed at top-down. | CA5 |
| AC35 | First | Two machines on different networks complete a match: one hosts, the other joins with the pasted invite, with no file edited and no router configured. | NE1 |
| AC36 | First | Each failure of section 7.3 shows its message and leaves the player on the stated screen. | NE2 |
| AC37 | First | The two-client test finishes a whole match with every round verified under both delay profiles of section 7.8, with no player action needed to stay in sync. | NE3, DV2 |
| AC38 | First | Closing one client in Lobby, Ban, Build, Reveal, Battle, Result and Game over gives the outcome of section 7.6 on the other, with a banner and log events; a silent client forfeits when its 60 s allowance is used up, and the banner counts it down. | NE4 |
| AC39 | First | A client with a different protocol or game version is refused with the version message. | NE5 |
| AC40 | First | The automated test with 8 simulated clients on the `test-8` layout plays two verified rounds; a simulation test fields 8 teams. | NE6, TC4, TC9, TC10 |
| AC41 | First | Chat messages travel both ways in the lobby and in a match, are limited to 200 characters, can be muted per player, and appear in no log, match file or report. | NE7 |
| AC42 | First | The battle speed in use is always the lowest speed any player has chosen; choosing a faster speed alone changes nothing; digests still match at every speed. | UN19, UN3 |
| AC43 | First | Settings open from the main menu and from the escape menu and show the same values. | ST1 |
| AC44 | First | On Windows and on Linux the three display modes (two on Wayland) switch without restarting; the keep-or-revert dialog reverts after 10 s without an answer. | ST2 |
| AC45 | First | Every setting that section 12.11 marks as shown on the settings screen is on its page with its current value; each page and the whole menu can be reset. | ST3 |
| AC46 | First | A changed setting, key binding and display name are still there after quitting and starting again; an unreadable settings file is set aside and defaults are used. | ST4 |
| AC47 | First | Two clients with different settings (scale, display mode, reduced motion, bindings) play a match with every round verified. | ST5 |
| AC48 | First | A key can be rebound on the Controls page, a conflict is reported with the offer to swap, and the new key works after a restart. | ST6, W7 |
| AC49 | First | A release build writes the game event file with the events of section 13.2 for a whole match. | LG1 |
| AC50 | First | The two clients' event files of one match can be joined on match, round, attempt and tick, and every digest sent by one appears as received in the other. | LG2 |
| AC51 | First | Two copies started on one machine with different instance names write separate files; the log folder (with `--log-dir` or the settings file) and both levels can be changed. | LG4 |
| AC52 | First | `mech-harness verify` on a saved match file reproduces every recorded digest; `mech-game --replay` shows its battles. | DV4 |
| AC53 | First | Each debug tool of section 13.7 works with `--debug` and is absent without it in a release build. | DV5 |
| AC54 | First | `cargo check --workspace --locked` and the full gate both run as documented and pass. | DV6, CQ1 |
| AC55 | First | Every screen can be operated from start to finish by keyboard alone, in visual order, with a visible focus ring; on the Build screen packs are moved with the arrow keys once the setting "Arrow keys move packs" is on. | W1, W2 |
| AC56 | First | The automated checks of R11.8 pass: contrast of every colour pair, focus order of every screen, a label on every control. | W3, W8 |
| AC57 | First | The manual walkthrough of every screen against R11.1 to R11.7 is recorded in the final review on Windows and Linux. | W9 |
| AC58 | First | At 75% and at 150% interface scale, at 1,280 x 720 and in each display mode, every control of every screen is visible and usable. | W10 |
| AC59 | First | The game builds with the pinned toolchain and starts on Windows 10 or 11 and on Linux under X11 and Wayland. | TC1, TC6 |
| AC60 | First | `sim` has no dependencies, and a headless test runs a whole battle with it alone. | TC8 |
| AC61 | First | The game is played with flat shapes only; no feature needs more than the instanced shape renderer. | TC5 |
| AC62 | First | Random bytes, truncated messages and oversized lengths fed to the decoder never panic and close the connection with a protocol error. | CQ9 |
| AC63 | First | A plan with a fourth pack, a banned kind, a pack outside the zone, on or too close to a wall or overlapping, a tech it cannot afford, or a wrong unit ID is rejected by every client, and its sender forfeits. | UN18, UN8, HR1 |
| AC64 | First | The first milestone contains nothing from section 15.2. | P13 |
| AC65 | Later | `ffa-5000` meets budget 3 as an enforced limit. | HR4 |
| AC66 | Later | A match with 3 to 8 players on a larger layout, with team modes. | TC4 |
| AC67 | Later | A player who lost their connection can rejoin a running match. | NE4 |
| AC68 | Later | Sound, driven by the simulation's event list. | TC8 |
| AC69 | Playtest | From the main menu, the escape menu of an online match and Game over, and with F8, the Feedback screen opens; saved with "Save only" and every box ticked, it writes one feedback file, the game opens no connection for it, `mech-harness feedback` prints its codes and writes back files identical to those in the data folder, "Send on GitHub" opens the browser on a new issue of the repository whose title and table hold the file's codes and ratings, and "Send it myself" shows the file in the file manager. A feedback file saved from the form "Your experience" with three ratings holds `severity` and `repeats` `null` and those ratings. | LG5 |
| AC70 | Playtest | A feedback file saved with network diagnostics on and every box ticked holds no display name, chat text, relay address, log folder or full path; the diagnostics log was offered unticked and marked "Holds network addresses". | LG6, HR7 |
| AC71 | Playtest | After the game is ended by the system rather than closed, the next start shows "The game closed unexpectedly last time." on the main menu, and its "Send feedback" button opens the screen on the form "Report a problem" with About "Crash or freeze" and that run's logs offered. | LG5 |
| AC72 | Playtest | On the main menu, in the escape menu of a match and on the Build screen, the Units icon opens the Units guide and pressing it again or Escape closes it, focus returning to the icon; choosing each of the 15 kinds shows its stats as section 12.1 lists them, its range in the chart and its techs; with the Range tech bought for Strikers, resting the pointer on the Strikers shop item shows range 200 beside its base 160. | UI12 |
| AC83 | Playtest | Automated: a lobby's match settings of section 4.4 reach every client in `Lobby` and `Start` and the match file; with each non-starting value the match uses it (the build timer and No limit, the ban timer following it, the last player timer, starting life points including a custom value, points to win, bans per player, gold, packs and the longest battle), a replay of its match file gives the same digests, and at the starting values the golden digests are unchanged. | UI15 |
| AC84 | Playtest | In the lobby the host changes each setting of section 4.4, the others see it disabled, "More settings" opens and closes, and a match started with changed settings is remembered: the next lobby of that mode, online or against the AI, opens with them. | UI15 |
| AC82 | Playtest | From the main menu, Replays lists the saved and the recent match files, a renamed one too, with the players' names; Watch plays the chosen one in the game and returns to the list; Save moves a recent one to Saved; a file from another version is listed, disabled. | UI14 |
| AC148 | Playtest | Automated: a match's file is named by the people who played, the mode, the local date and the game's version; a second match of the same people, mode, day and version gets its start time too, and neither file is written over; characters a file name cannot hold are left out, and eight long names stay within 100 bytes; a renamed file is listed, watched, saved and offered with feedback; so is a file in a folder the player made in `matches/kept/`, under the folder's name (A246); the clean-up deletes no file with a name of the player's own; no log line and no feedback file holds a match file's name. | UI14, HR7 |

## 15. Milestones and out of scope

### 15.1 The first milestone

A 2-player online match with confirmed state agreement, and everything in this document that is not marked [Later].
In the words of the brief's list:

1. All 13 unit kinds exist and function (sections 8 and 12).
2. The camera pans, zooms and rotates fluidly (section 10.12).
3. Hosting and joining are easy: one action to host, two to join (section 7.3).
4. The settings menu is complete, reachable from the main menu, the lobby and inside a match, saved, and has three display modes (section 10.9).
5. Battles, matches and connections are logged as traceable events (section 13.2), with match files and mismatch reports.
6. Brought over from the old game by treemom's decisions: the 31 techs, the economy and scoring, the build phase, draft/ban, walls, the AI opponent with both builders, chat, surrender and rematch, team colours with patterns, combat statistics, key rebinding; and, decided while this spec was written, battle speed.

Also in the first milestone: the determinism harness, golden digests, the two-client and eight-client tests, the benchmark, the debug tools, the accessibility rules, and the CI workflow.
The first build stops here (P13).

Added after the milestone was built, for the builds that go to playtesters (brief B0.4, B0.5): the Feedback screen and the feedback file (sections 10.14 and 13.10), checked by the criteria of section 14 marked "Playtest".

The milestone is done when every first-milestone criterion of section 14 passes and the final review script (`context/deliverables/final-review.md`) has been run on Windows and on Linux.

### 15.2 Later

Nothing here is started until treemom opens the next milestone.

- Team modes, starting with two teams facing each other, and the rules they need (shared or separate life points).
  The free-for-all of four and the round robin of eight are the second milestone, section 16.
- Enforcing the 5,000-unit budget.
- Reconnecting to a running match.
- Destructible cover.
- Artillery that fires over cover: it needs range but not line of sight.
- Player commands during a battle (the plan exchange extends to timed inputs).
- Entities that are placed rather than moved, several of which Shift could place in a row (treemom's note on Q136).
- Camera tilt; unit models and a 3D look in place of flat shapes; a team marker on units.
- Customisation beyond team colour.
- Sound.
- Other languages; screen-reader support.
- Signed Windows builds; macOS, web and ARM builds.
- Play on a local network without the internet; short typed room codes; spectators.
- A unit with a beam that sweeps along a line on the ground and damages what it passes over, as an original design (treemom, Q345, 2026-12-18).
- Tech trees, in which one branch closes another; a kind that only lays ground effects, if Q359 is answered so.
- In a match of three or more players, a player who is out may keep watching, with a full view of every other player during the build phase, or leave to their own Game over screen, which shows the match so far and leads back to the main menu (Q77).
- The board database and what the AI reads from uploaded matches (the AI plan's fourth stage; section 22.8).
- Old backlog ideas listed at the end of `context/legacy.md`.

### 15.3 Out of scope

Not built, in any milestone, unless treemom decides otherwise.
This list includes every row of the legacy audit that she decided as drop.

| Row | What is left out |
| --- | --- |
| L43 | The shared state struct that simulation, interface and networking all wrote to (`GameContext`, `BattleState`). Replaced by the crates of section 5. |
| L46 | The April 2026 design and plan documents under `docs/superpowers/`. Removed when the rewrite lands; git history keeps them. |
| L48 | The old agent setup files, retired at the start of this work. |
| L49 | `.claude/GUIDELINES.md`, removed when the rewrite lands. (The `condense-repo` skill beside it stays.) |
| L50 | The host deciding the round result for the other player. |
| L51 | A random generator outside the synchronised state. |
| L52 | All-pairs loops in targeting and separation. |
| L53 | A variable time step in single-player. |
| L54 | The hard-coded third-party signalling server. |
| L56 | Logging compiled out of release builds, and debug dumps that are always on. |
| L57 | The old code's formatting and lint failures; the old code is removed, not repaired. |
| L58 | Settings and the player name not being saved. |
| L59 | Rule numbers and player-facing text spread through the code. |
| L61 | The local game logs from April 2026. Never committed. |
| L62 | The local duplicate-code reports and layout mockups. Never committed. |
| L63 | The local-only branches and local tool settings. Never committed. |

Also out of scope: accounts, matchmaking, ranking, friends lists, telemetry, a shop or any payment, a word filter for chat, and copying any content from another game.

### 15.4 How the build is run

Process and code rules the build follows.
They come from the definition of done; this section says where each applies.

- **Branches and merging (P1, P15).** Nothing is committed to `main` directly.
  Every change is a pull request that treemom merges; shared branches are never force-pushed.
- **Spec first (P2, P3, P11).** This file is committed alone, in its own pull request.
  Until it is on `main`, no file matching `src/**`, `**/*.rs`, `Cargo.toml`, `Cargo.lock` or `build.rs` is touched outside the experiments folder.
  Afterwards the build follows this file; if they must differ, this file changes first, in a commit of its own.
- **Work files, log entries and the check (P4, P8).** Each branch claims its work with a work file and closes it with a log entry; `python3 context/check.py` passes before every push.
- **Pull requests (P12, CQ6).** Each build pull request names the sections and definition-of-done items it covers, how they were verified (the exact command, the test count, what was not run), and its risk tier.
- **Reports (P14).** Reports to treemom lead with the outcome or the question and back each "done" with a command and its result.
- **Tests before code (CQ2, CQ3, CQ4, P16).** Tests are written from this document before the code and seen failing first.
  Expected values come from this document or a hand calculation.
  No test is weakened, skipped or deleted to get a green run.
  Each legacy row decided as keep or change is covered by such a test before the old code that implemented it is removed.
- **Code (CQ7, CQ10, CQ13, CQ15).** Descriptive names; one responsibility per function; repeated logic in its own function; comments only where the logic is complex; small, focused diffs; shared code reused, not copied; code, tests and git history outrank notes.
- **Order of work.** Shared foundation first (`sim` with its data, `protocol`, `settings`), then the feature areas (`net`, `session`, `ai`, `camera`, `render`, `ui`, `game`, tools), then the cross-cutting passes (accessibility, performance, both platforms), then the final review, as `context/deliverables/prototype.md` lists.
  Section 15.6 breaks this into work packages with their dependencies, what can run in parallel, and the effort each needs.
- **When the rewrite lands (P17, P18, S11).** The old `src/` is gone; the root `README.md` is rewritten for the new game; the `balance/` folder is removed (its numbers are in section 12 and its reasoning stays as a reference note in `context/`); `docs/superpowers/` and `.claude/GUIDELINES.md` are removed; the `condense-repo` skill stays.
- **Mockups (VZ2, VZ3, VZ4).** After this spec merges, one static mockup per screen of section 10 is committed under `context/design/mockups/` as a PNG at 1,920 x 1,080 with its SVG source.
  Each follows the accessibility rules a still image can show (contrast, not colour alone), and shows the team patterns and unit shapes of section 12.
  A mockup is guidance: where the build or the mockup should differ from this document, neither wins by default; the difference is put to treemom, with a picture of each side where that is cheap, what she chooses changes this document first, and the rest is rejected in writing (Q122).
- **Look files (VZ5).** `look/palette.toml` and `look/rules.md` (section 12.12) are added by one pull request after the painter's colours are in the tables (Q212), with the tests that compare the tables of `render` and `ui` with the palette file.
  Reading a TOML file in those tests is a development-only dependency on the `toml` crate already in the workspace.
- **Cold read (S8).** Before this file was put up for merging, a fresh reader given only this file was asked to list every question it would need answered to build from it; the result is recorded in the log entry of the follow-up pull request.

### 15.5 Where each definition-of-done item is specified

Every item of `context/definition-of-done.md`, with the section of this document that specifies it.
"Preamble" is the text before section 1.

| Item | Section | Item | Section | Item | Section |
| --- | --- | --- | --- | --- | --- |
| P1 | 15.4 | P2 | 15.4 | P3 | 15.4 |
| P4 | 15.4 | P5 | 3 | P6 | 3 |
| P7 | 3 | P8 | 15.4 | P9 | 2.2, 9.4 |
| P10 | 2.4 | P11 | preamble, 15.4 | P12 | 15.4 |
| P13 | 15.1, 15.2 | P14 | 15.4 | P15 | 15.4 |
| P16 | 15.4 | P17 | 15.4 | P18 | 15.4 |
| S1 | the 15 headings | S2 | 3 | S3 | 14 |
| S4 | preamble, 14 | S5 | 15.3 | S6 | 15.5 |
| S7 | 12.14 | S8 | 15.4 | S9 | 3 |
| S10 | 2 | S11 | 12, 15.4 | S12 | 15.6 |
| TC1 | 2.1 | TC2 | 3 | TC3 | 9.4 |
| TC4 | 7.12, 12.5 | TC5 | 1, 12.9 | TC6 | 2.3 |
| TC7 | 9 | TC8 | 5.1, 6.1 | TC9 | 6.3, 7.2 |
| TC10 | 6.3, 8.9 | HR1 | 6, 7.4, 7.5 | HR2 | 6.7 |
| HR3 | 7.5, 10.7, 13.4 | HR4 | 8.2, 8.4, 9 | HR5 | 2.4 |
| HR6 | 2.4 | HR7 | 7.11, 13.1, 13.2 | HR8 | 2.4 |
| HR9 | 6.5, 6.7 | HR10 | 6.4 | UN1 | 12.1 |
| UN2 | 8 | UN3 | 15.1 | UN4 | 4 |
| UN5 | 12.2 | UN6 | 8.1, 12.3 | UN7 | 8.8, 8.9, 8.11, 12.8 |
| UN8 | 8.9, 10.5 | UN9 | 8, 8.13 | UN10 | 8.10, 10.4 |
| UN11 | 7.3, 8.3, 8.5, 8.9, 12.5 | UN12 | 8.12, 4.3 | UN13 | 4.1, 7.10 |
| UN14 | 12.6 | UN15 | 8.8, 10.5 | UN16 | 10.5 |
| UN17 | 8.4, 8.6, 8.7 | UN18 | 7.4, 8.9 | UN19 | 7.7, 10.6 |
| UN20 | 6.6, 7.7, 8.2, 8.4, 8.5, 8.6, 8.7, 10.12 | UI1 | 10.1, 10.2, 10.3 | UI2 | 10.4 |
| UI3 | 10.5 | UI4 | 10.5 | UI5 | 10.6 |
| UI6 | 10.7, 10.8 | UI7 | 10.10 | UI8 | 12.9 |
| UI9 | 12.9, 5.5 | UI10 | 10.7 | UI11 | 10.8 |
| UI13 | 10.5, 10.6 | | | | |
| CA1 | 10.12 | CA2 | 10.12 | | |
| CA3 | 10.12, 9.3 | CA4 | 10.12, 6.8 | CA5 | 10.12 |
| NE1 | 7.3 | NE2 | 7.3 | NE3 | 7.1, 7.8 |
| NE4 | 7.6 | NE5 | 7.2, 7.3 | NE6 | 7.12 |
| NE7 | 7.9, 10.11 | ST1 | 10.9 | ST2 | 10.9 |
| ST3 | 10.9, 12.11 | ST4 | 10.9, 13.1 | ST5 | 10.9, 6.8 |
| ST6 | 12.10 | LG1 | 13.2 | LG2 | 13.2 |
| LG3 | 13.4 | LG4 | 13.2 | DV1 | 13.5 |
| DV2 | 13.8, 7.8 | DV3 | 9.3, 13.6 | DV4 | 13.3, 13.5 |
| DV5 | 13.7 | DV6 | 13.8 | VZ1 | 10 |
| VZ2 | 15.4 | VZ3 | 15.4 | VZ4 | 15.4 |
| VZ5 | 12.12, 15.4 |  |  |  |  |
| CQ1 | 2.1, 13.8 | CQ2 | 13.8 | CQ3 | 13.8, 8.13 |
| CQ4 | 15.4 | CQ5 | 13.8, 5.1 | CQ6 | 15.4 |
| CQ7 | 15.4 | CQ8 | 6.1 | CQ9 | 5.1, 7.2 |
| CQ10 | 15.4 | CQ11 | 9.4 | CQ12 | 5.5, 12.4 |
| CQ13 | 15.4 | CQ14 | 5.1 | CQ15 | 15.4 |
| W1 | 11, 10.1 | W2 | 11, 10.1 | W3 | 11, 12.12 |
| W4 | 11, 12.6 | W5 | 11, 10.12 | W6 | 11, 10.1 |
| W7 | 11, 12.10 | W8 | 11 | W9 | 11 |
| W10 | 10.13 |  |  |  |  |

### 15.6 Build plan: order, dependencies and parallel work

The first milestone is built as 35 work packages.
Each is one branch and one pull request, small enough for one agent, and names the sections of this document its agent needs to read.
The table says what each package needs before it can start; everything whose needs are met can be built at the same time.

**Why this can run in parallel.** Cargo enforces which crate may use which (section 5.1), and packages 1 and 2 fix every crate's public interface before anything else is written.
After that a package works behind its own interface: it changes only its own crate, or inside a crate that several packages share only its own modules, so two packages that run side by side never edit the same file (R5.6).

**Effort tiers.** Each package has a tier that says how much thought it needs, so that the agent given to it is no stronger, and no more costly, than the work calls for.
Of the 35 packages, 14 are Deep, 19 are Standard and 2 are Light.

- **Deep:** a subtle mistake would make two clients disagree, break a game rule without failing to compile, or shape everything built on top.
  These go to the strongest agent at high effort, and the pull request is then read by a second agent that is given only the package's sections and the diff.
- **Standard:** well specified, with some judgement in how to structure it.
  A mid-range agent; its own tests are the check.
- **Light:** transcription and mechanical work whose result a test compares with this document.
  The cheapest agent.

Which model and effort setting each tier means is recorded in `context/setup.md`, because that changes faster than this document.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 1 | Workspace and core interfaces: the workspace with pinned versions and the CI workflow; the public types, traits and function signatures, with no behaviour, of `sim`, `protocol`, `net`, `settings`, `camera` and `gamelog`; the module layout of `sim` and `net`; the tick as one function per step | all | 2, 5, 6.1, 6.3, 6.5, 6.6, 7.2, 8.1, 8.9, 10.12, 12.1 to 12.5, 12.10, 12.11, 13.2 to 13.4, 13.9 | nothing | Deep |
| 2 | Presentation interfaces, which this document describes in words and this package turns into types: the view of the match that `session` shows the interface, the commands it accepts and the presentation events it returns; what `render` is handed each frame; the screen list; the module layout of `session` and `ui`, with `session`'s command handling and view written as calls into one empty function per module | `session`, `render`, `ui` | 4, 5, 6.8, 7.5 to 7.7, 10, 12.9, 13.7 | 1 | Deep |
| 3 | Numbers and generator: `Fx`, its arithmetic, square root and step rules, the generator and its test vectors | `sim` | 6.1 to 6.4 | 1 | Deep |
| 4 | Data tables: units, packs, techs, constants, layouts and walls, Scavenge offsets, the AI's categories, and the tests that compare them with section 12 and check the rules of section 12.14 | `sim` | 6.2, 12.1 to 12.5, 12.7, 12.13, 12.14 | 3 | Light |
| 5 | Messages and files: the envelope, all twenty messages, the invite, every hash, the match-file layout, the event and report types; the round-trip and random-bytes tests | `protocol` | 7.2, R7.5, R7.8 to R7.10, R6.27, 13.2 to 13.4, 13.8 | 1 | Standard |
| 6 | Client settings, the action table and key bindings, the settings file | `settings` | 12.10, 12.11, 13.1 | 1 | Light |
| 7 | Camera value, its maths and tests | `camera` | 10.12, 13.8 | 1 | Standard |
| 8 | Files in the data folder: folders, the instance lock, event lines, diagnostics, rotation, writing match files and mismatch reports | `gamelog` | 13.1 to 13.4 | 5 | Standard |
| 9 | In-memory transport with the delay model for tests | `net` | 5.2, 7.8 | 1 | Standard |
| 10 | Network transport on the pinned library: hosting, connecting, relay setting, path events, close codes | `net` | 5.2, 7.1, R7.3, R7.5 | 5 | Standard |
| 11 | Renderer base: device and surface, the look and team tables, shapes and patterns, the contrast tests | `render` | 12.6, 12.9, 12.12 | 2 | Standard |
| 12 | Interface base: theme, text table, scale, focus and keyboard rules, the screen router with every screen registered as an empty module, and the pieces several screens share (team swatch, kind icon, LP strip, the banner line with its texts, confirmation dialog, chat panel); the accessibility checks as a harness every screen plugs into | `ui` | 7.6, 10.1, 10.11, 10.13, 11, 12.6, 12.9, 12.12 | 2, 11 | Standard |
| 13 | Distance fields and line of sight | `sim` | 6.2, 8.2, 8.3, 12.5 | 3, 4 | Deep |
| 14 | Battle state: effective stats, creating a battle with its pack positions and unit IDs, canonical bytes and the digest input, the uniform grid, and the frame of the tick with its end test; worked examples 6 and 13 | `sim` | 6.3, 6.5 to 6.8, 8.1, 8.4, 8.8, 8.9, 8.13, 12.3 | 13 | Deep |
| 15 | Match rules: match state, economy, plan validation, bans, round result, match end; worked examples 14 to 17 and 19 | `sim` | 6.3, 8.2, 8.8 to 8.11, 8.13, 12.2, 12.4, 12.8 | 3, 4, 13 | Deep |
| 16 | Targeting, movement, separation, walls, holding position | `sim` | 6.2, 8.3, 8.4, 12.3, 12.4 | 14 | Deep |
| 17 | Attacks and damage: timers, the attack list, damage, interception, the techs that change them, and creating a projectile; worked examples 1 to 5, 7, 8 and 18 | `sim` | 6.2, 6.4, 8.3 to 8.6, 8.13, 12.3, 12.4 | 14 | Deep |
| 18 | Projectiles in flight, barriers, kill effects and the techs that change them; worked examples 9 to 12 | `sim` | 6.2, 6.4, 8.4, 8.6, 8.7, 8.13, 12.3, 12.4, 12.7 | 17 | Deep |
| 19 | Proof of the simulation: determinism tests, the scenarios, whole-battle tests, golden digests with their CI step, `mech-bench`, and the `scenario` command of `mech-harness` | `sim`, `bench`, `harness` | 9, 13.5, 13.6, 13.8, 13.9 | 15, 16, 18 | Standard |
| 20 | The AI's two builders | `ai` | 6.4, 8.9, 8.12, 12.1 to 12.3 | 5, 15 | Standard |
| 21 | A match against the AI, headless: the lobby, a host's included (opening it and seating a joiner, Q88), the state machine, timers, the plan exchange (nonce, commitment, seed, validation), battle pacing and speed, events, the match file's contents, and the fault-injection hook | `session` | 4, 5.3, 5.4, 6.7, 7.4, 7.5, 7.7, 8.9, 8.10, 12.4, 13.2, 13.3, 13.7 | 2, 14, 20, 22 | Deep |
| 22 | The draft plan: buy (with the spot the pack drops into), move, rotate, sell, undo, moves of several packs, and the reason for each refusal | `session` | 6.3, 8.9, 10.5 | 2, 15 | Standard |
| 23 | An online match, headless: lobby messages, relaying, confirmation between clients, late and gone players, surrender, leaving, rematch, chat; the two-client and eight-client tests | `session` | 7.1 to 7.3, 7.5, 7.6, 7.8 to 7.12, 13.8 | 9, 21 | Deep |
| 24 | The mismatch-report re-run and the rest of `mech-harness` | `session`, `harness` | 6.5, 13.3 to 13.5, 13.7 | 8, 19, 23 | Standard |
| 25 | Screens outside a match: main menu, Join panel, lobby, settings with staging and rebinding | `ui` | 7.3, 10.2, 10.3, 10.9, 12.10, 12.11 | 6, 12 | Standard |
| 26 | The Build screen | `ui` | 8.9, 10.5, 12.2, 12.3 | 12, 22 | Standard |
| 27 | The other match screens: draft/ban, battle, round result, game over, escape menu | `ui` | 7.5, 7.7, 10.4, 10.6 to 10.8, 10.10 | 12 | Standard |
| 28 | Drawing the world: arena, walls, units between ticks, bars, barriers, projectiles, marks, selection and dragged packs, debug views | `render` | 6.8, 10.5, 10.6, 10.12, 10.13, 11, 12.9, 13.7 | 7, 11, 14, 15 | Standard |
| 29 | The game program: window, event loop, input order, frame loop, display modes, clock and random source, clipboard, first-run name, worker thread, command line; a whole match against the AI on screen | `game` | 4.1, 5.3, 5.4, 10.2, 10.9, 10.10, 10.12, 12.10, 13.1 to 13.3, 13.7 | 7, 8, 21, 22, 25, 26, 27, 28 | Deep |
| 30 | Online play in the game: the transport wired in, hosting and joining, network diagnostics | `game` | 7.1, 7.3, 7.6, 7.11, 10.9, 12.11, 13.2 | 10, 23, 29 | Standard |
| 31 | Debug tools, the sandbox, the bench scene, replay, and the fault-injection option | `game`, `ui` | 9.3, 13.3, 13.7 | 24, 30 | Standard |
| 32 | Accessibility pass over every screen | `ui` | 10, 11 | 31 | Standard |
| 33 | Performance pass against every first-milestone budget | all | 9, 13.6 | 19, 32 | Deep |
| 34 | Both platforms and the release: builds, packaging, the README, removing the old `src/`, `balance/` and old documents once the list of tests that cover each kept legacy row is complete | repository | 2.3, 3, 13.9, 15.4 | 33 | Standard |
| 35 | Final review, on Windows and Linux, with a match between two machines | repository | 14, 15.1 | 34 | Deep |
| 36 | Feedback, for playtesters: the feedback-file type, gathering and writing it, the clean-close marker and its event, the screen and its three entry points, `feedback.open`, and `mech-harness feedback` | `protocol`, `gamelog`, `ui`, `game`, `harness` | 10.2, 10.8, 10.10, 10.14, 12.10, 13.1, 13.2, 13.5, 13.10, 14 (AC69 to AC71) | 35 | Standard |

**What runs at the same time.** A package's wave is one more than the latest wave among the packages it needs, so the packages of one wave never wait for each other.
A package can start as soon as its own needs are merged, even while others of an earlier wave are still open.

| Wave | Packages that can run side by side | How many |
| --- | --- | --- |
| 1 | 1 | 1 |
| 2 | 2, 3, 5 to 7, 9 | 6 |
| 3 | 4, 8, 10, 11 | 4 |
| 4 | 12, 13 | 2 |
| 5 | 14, 15, 25, 27 | 4 |
| 6 | 16, 17, 20, 22, 28 | 5 |
| 7 | 18, 21, 26 | 3 |
| 8 | 19, 23, 29 | 3 |
| 9 | 24, 30 | 2 |
| 10 | 31 | 1 |
| 11 | 32 | 1 |
| 12 | 33 | 1 |
| 13 | 34 | 1 |
| 14 | 35 | 1 |
| 15 | 36 | 1 |

The longest chain, which sets how long the build takes however many agents run, has 14 packages: 1, 3, 4, 13, 14, 17, 18, 19, 24, 31, 32, 33, 34, 35.
Every package outside such a chain has slack: it can start later, or share an agent with another, without delaying the end.
At most six packages run at once.

**Rules for the packages.**

- **What every agent reads.** Besides the sections in its row: section 2.4, rules R5.1 to R5.6, section 15.4, these rules, and the public interfaces of the crates its crate may use.
  It does not need the rest of this document.
- **One package, one place.** A package changes only the crate in its row, and in a crate that several packages share, only its own modules, which packages 1 and 2 lay out: in `sim`, numbers; data; fields and line of sight; state (with creating a battle, the grid and the frame of the tick); match rules; movement; attacks; projectiles; scenarios.
  In `net`, the in-memory transport and the network transport.
  In `session`, the match; the draft plan; online play; the report re-run; package 2 writes the command handling and the view as calls into one function per module, so these packages fill in functions and do not share a file.
  In `ui`, the base with the router and the shared pieces, then one module per screen, each with its own part of the text table; package 12 registers every screen with the router as an empty module, so a screen package changes only its own module.
  The tick calls one function per step, so packages 16, 17 and 18 fill in different functions.
  Package 29 creates `game`; packages 30 and 31 change it one after the other.
  Packages 32, 33 and 34 may touch any crate and run one after the other.
- **Interfaces change in the open.** If a package finds that an interface from package 1 or 2 must change, it stops, and the change goes in a small pull request of its own that touches only signatures and types (and this document first, where it says otherwise).
  Packages that use that interface pick it up before they continue.
- **Tests first, from the listed sections** (section 15.4).
  The worked examples of section 8.13 are divided among packages 14 to 18 as their rows say; package 19 adds the tests that need whole battles.
  Package 17's tests set each unit's target by hand, so it does not wait for package 16.
  Screens are built and tested against values of the view types from package 2, so a screen needs no working match; the Build screen is the exception, because it runs the draft plan's edits.
- **Events of the tick.** The presentation events of R6.6 are returned by the package that owns the step that causes them (16 to 18); `session` (package 21) passes them on unchanged.
- **Legacy rows.** Each pull request lists the legacy rows, decided as keep or change, that its tests cover.
  Package 34 removes the old code only when every such row is on that list.
- **Starting before a merge.** A package may start from the branch of a package it needs that is not merged yet.
  Its pull request is then stacked on that one and merged after it.
- **Battles before the battle code is in.** Until packages 16 to 18 are merged, a package that runs battles (21, 23, 28, 29) uses a battle with no units, which ends after one tick (section 6.6).
  Package 29's match on screen is accepted with real battles once they are in.
- **Continuous integration.** Package 1's workflow runs the format check, the lints, the build and the tests.
  Package 19 adds the golden-scenario step, when the command it calls exists.
- **The old code** stops being compiled when package 1 turns the root into a workspace, stays in the tree for reference, and is removed by package 34.

## 16. The second milestone: larger battles

This section belongs to the **second milestone**, which treemom opened on 2026-12-12 (brief B0.8): "i think id like to begin on a spec for larger battles. we could start with a 4 player build, free for all. or an eight player build, fighting in round robin style one board at a time. let's build a spec for both." It is not built until it is merged.
Everything outside this section that it does not change holds for the new modes as written.
It is written from treemom's answers to Q242 to Q251 (A129), each named where it applies.

Two modes join the duel:

- **Free-for-all**, four players on one arena, every player against every other at once, each on a team of their own.
- **Round robin**, eight players who are paired off each round into duels, each duel on a board of its own; the four boards of a round are fought at the same time, and every player sees their own board and can switch to any other (Q242).

Both use the match flow of section 4, the plan exchange of section 7.4, the confirmation of section 7.5 and the economy of section 8.9.
The round robin also keeps life points and the rule of section 8.11: a player at 0 LP or less is out, and the last team with a player in wins.
The free-for-all has no life points: players score points, and the first to the match's points to win, 3,000 to start (section 4.4), wins (R16.3).
The networking already handles eight connections (section 7.12).
What is new is below: two layouts, points, how a round-robin round is paired and fought, AI players in an online match, the ban vote, the placings at the end, and what the screens show for more than two players.
Starting LP, gold and the packs a player may buy per round are those of the duel (Q247).

### 16.1 The layouts

Two rows join the table of layouts in section 12.5.
Numbers 0 and 1 are unchanged.

| Layout | Number | Arena | Seats | Walls allowed | Offered in the lobby |
| --- | --- | --- | --- | --- | --- |
| `ffa-4` | 2 | 4,000 x 4,000 | 4 | none, 7, 8 | yes, as "Free-for-all (4 players)" |
| `rr-8` | 3 | 2,000 x 3,500 for each board | 8 | none, 1 to 5 | yes, as "Round robin (8 players)" |

The lobby offers the duel as "Duel (2 players)".

**Seats of `ffa-4`.** One deploy zone in the middle of each edge, 2,250 long and 875 deep; the corners and a centre square of 2,250 x 2,250 belong to nobody.
Every seat has the same view of the arena turned a quarter turn: an opposite player and two neighbours (Q245).

| Slot | Team | Deploy zone (x from, x to, y from, y to) | Camera start: the world direction that points up the screen |
| --- | --- | --- | --- |
| 0 | 0 | 875, 3,125, 3,125, 4,000 | (0, -1) |
| 1 | 1 | 0, 875, 875, 3,125 | (+1, 0) |
| 2 | 2 | 875, 3,125, 0, 875 | (0, +1) |
| 3 | 3 | 3,125, 4,000, 875, 3,125 | (-1, 0) |

Two zones that are neighbours touch only at a corner point.
Slot 0 faces slot 2 and slot 1 faces slot 3.

**Wall layouts of `ffa-4`.** Two layouts join the table of section 12.5, each the same after a quarter turn about the centre (2,000, 2,000), so that no seat is favoured.
The rules of section 12.5 hold: the blocked rectangles are at least 40 apart and at least 40 from the edge, and none touches a deploy zone.

| Number | Name in the lobby | Walls |
| --- | --- | --- |
| 7 | Centre block | (2,000, 2,000, 165, 165) |
| 8 | Four pillars | (1,500, 1,500, 65, 65), (2,500, 1,500, 65, 65), (1,500, 2,500, 65, 65), (2,500, 2,500, 65, 65) |

**`rr-8`.** Each board is the duel arena, with the duel's two seats as its board seats 0 and 1.
A player plans on their own half in the frame of the duel's slot 0, whatever board seat they fight from: their deploy zone is always x 0 to 1,000, y 0 to 3,500 (section 16.3).
Team = slot.
The duel's wall layouts are each the same after a half turn about the arena's centre, so a player's half looks the same from either board seat.
The host's wall choice applies to every board for the whole match.

- **R16.1 The walls setting.** The `walls` setting of the lobby takes 0 (off), a wall layout the chosen layout allows, or 6 (random).
  With random, the match uses the item v % k of the layout's allowed wall layouts in ascending number, k being their count and v the value of R7.10; for the duel this is R7.10 unchanged.
  A `walls` value the layout does not allow, which no lobby produces, gives no walls.

### 16.2 Free-for-all

A free-for-all round is one battle with every player who is not out, as R8.14 already creates it, with four teams.

- **R16.2 Distance fields.** There is one per team with a player who is not out (R8.2); their refresh keeps the rule of section 6.6, so teams 0 to 3 rebuild on four different ticks of every six.
- **R16.3 Points, not life points (Q246).** treemom: "surviving units give points to their owner, totaling at 3000. the first player to reach 3000 wins the game." In a free-for-all no player has LP, R8.16's LP losses and R8.30's rule on 0 LP do not apply, and nobody goes out except by surrendering or forfeiting.
  A round's result lists no LP loss there, in a live match and in a replay of its match file alike (A175).
  Every player starts with 0 points.
  After each round that counts (R7.12), every player who was in the battle gains the sum of the unit values (section 12.2) of their own units alive in the final state, units spawned by Scavenge or by Chaff Bay counting as Chaff, whether one team, none or several were left.
  Then, if any player has the match's points to win (section 4.4), 3,000 to start, or more, the player with the most points wins the match; if two or more share the most, the match is a draw with no winner.
  A player who surrenders or forfeits is out at once and keeps their points; when one player is left in the match, that player wins.
  A player who surrenders or forfeits while a battle runs was in that battle and still gains its points when the round counts, and the test of 3,000 and of the most points is made over every player, whoever is out, so every client gives the same points and the same winner whenever the message reached it, except when the surrender or forfeit leaves one player in the match and so ends it before the round's end on some clients: that case is R7.21's exception of two events crossing.
  A match decided on points, won or drawn, has the reason `lp` in `match_ended` and reason 1 in the match file (sections 13.2 and 13.3), read there as "the round's score decided it", and names no player as out.
  The `lp` of the match state (R8.17) is neither read nor changed.
  The headline of the Result screen names the round's winner as in section 10.7 when exactly one team is left.
  Section 12.4 gains "Points that win a free-for-all: 3,000".
- **The AI.** R8.34 places a pack along the zone's longer side and near the middle of its shorter side: in it, read "x" as the coordinate along the shorter side and "y" as the one along the longer side.
  For the duel, whose zones are longer along y, this is R8.34 unchanged.
  The opponent an AI reads in a free-for-all is R19.5's: every other player who is not out, for the kinds and for the positions (A250).

### 16.3 Round robin

- **R16.4 Pairing (Q243).** At the start of each build phase n, every client works out the round's pairs the same way, at random with no recent repeats.
  Let L be the players who are not out, in ascending slot order, and k its length; a player's recent opponents are the real players they fought in their last r battles that were fought (a copy, R16.5, does not count), r = min(3, k - 2).
  Seed a xoshiro256++ generator (R6.23) with the first 8 bytes, as a little-endian `u64`, of BLAKE3(`mgd/pairs/1`, `match_id`, `round` as `u32` little-endian).
  Up to 100 times: shuffle a copy of L by Fisher-Yates from the last place down to place 1, drawing `next value % (i + 1)` for place i (no value is drawn for place 0); pair places 0 and 1, 2 and 3, and so on; if k is odd, the player in the last place is unpaired.
  The first shuffle is used in which no pair are each other's recent opponents and the unpaired player, if any, was not unpaired in round n - 1.
  If none of the 100 is, the shuffle with the fewest pairs of recent opponents is used, the earliest on a tie.
  The pairs are fought on boards 1, 2, ... in shuffle order, and in each pair the lower slot takes board seat 0.
  The pairs are known to every player from the start of the build phase.
  A battle is fought when its round's boards were created (R16.6), whether or not the round then counted, and a round that is replayed (R7.12) is one battle; a battle against a copy, or on a board whose other player had gone out, is one of the last r and adds no recent opponent.
  "Unpaired in round n - 1" goes by that round's pairs, fought or not.
- **R16.5 Fighting a copy (Q244).** An unpaired player fights a copy of another player's army on the next board.
  Whose army is drawn from the same generator, after the shuffle: one of the other players who are not out, in ascending slot order, by `next value % (k - 1)`; the value is drawn once the shuffle to use is known, straight after that shuffle when it is the first that passes, and after the hundredth when none does.
  The copy is that player's army as it stands for this round's battle: every pack they have placed, this round's included, their techs, the cards they hold and the beacon of their plan.
  The unpaired player takes board seat 0 and the copy seat 1, with the copied player's slot and team.
  Only the real player's LP can change: if the copy wins the board, the real player loses the value of the copy's survivors as R8.16 says; if the real player wins, nobody else loses LP; a timeout costs the real player 1 LP per living unit of the copy.
  The copy's statistics count for nobody.
- **R16.6 The battles.** Each pair's battle is created by R8.14 on the duel arena with the round's walls, from that pair's two players only, or from the player and the copy.
  A board is fought under the match's settings (section 4.4), as the one battle of the other modes is: it ends at the match's longest battle (R8.15), not always at 5,400 ticks (A174).
  The player in board seat 1 has their army turned a half turn about the arena's centre: every unit that R8.23 places at (x, y) in that player's plans stands at (2,000 - x, 3,500 - y).
  The three points of that player's beacon (R20.25) are turned the same way, and so are the paths of its followers: each `route_offset` changes sign.
  Plans are validated in the planning frame (R8.24), before the turn.
  Each battle has its own seed: the first 8 bytes, as a little-endian `u64`, of BLAKE3(`mgd/board/1`, `match_id`, `round` as `u32` little-endian, `attempt` as one byte, the board number as one byte, the N of the pair's two players in slot order, or for a copy the N of the real player and then that of the copied player); a player with no plan applied this round adds no N. The pairs stand for the whole round: a player who goes out after they were worked out has no units on their board (R8.14), which is fought all the same, and a copy of such a player is still their army as it stood.
  The battles are independent states: `session` steps every board once per tick, in board order, and may step them on separate threads, because no board reads another.
- **R16.7 Every client runs every board.** No client takes a board's result from the two players on it (B4.1, HR3).
  Each client creates and runs every board, sends a `Digest` for every board (section 16.5), and checks every board with every other player as section 7.5 says for one battle.
  The Battle state ends on a client when every board's battle is over (R8.15).
  A board that ends first stays on screen in its final state.
- **R16.8 Round result.** Each board's result is that of R8.16 between its two players.
  A round is verified only when every board is verified; if any board is not verified, the round is not verified (R7.12) and every board is fought again as attempt 1; no round is "not confirmed": a player gone before their `last` digest of every board arrived forfeits at once (R7.13).
  LP changes are applied, all at once, only when the round is verified.
- **Statistics.** Each pack's statistics come from the board it fought on (section 8.8).
- **The AI.** The opponent an AI reads in a round robin is R19.5's: the player this round's pairs give it, or the player whose army it will fight a copy of.

### 16.4 AI players in an online match

- **R16.9 AI seats (Q249).** In an online lobby of any layout the host can put an AI in any empty seat and take it out again; a joiner takes the lowest empty seat, never an AI's.
  Every client works out each AI's plans itself, by section 8.12 and R8.31, so nothing about an AI travels on the wire after `Start`.
  An AI's nonce for a round is BLAKE3(`mgd/ainonce/1`, `match_id`, `round` as `u32` little-endian, `attempt` as one byte, always 0 because plans are committed only in attempt 0 (R7.12), the AI's slot as one byte), its 32 bytes.
  An AI the host adds takes the lowest free colour and is ready; adding or removing one clears no `ready`.
- **R19.2 One level per AI seat (Q414).** Each AI seat has a level of its own, Easy, Medium or Hard (section 8.12), and a free-for-all or a round robin can mix them.
  In the lobby an AI seat shows its level after its name, and whoever owns the lobby, the host or the player against the AI, changes it there as a setting is changed: Left and Right or a click go round Easy, Medium, Hard (section 10.3).
  The level travels in `Lobby` as the seat's `level` (section 7.2), so every client holds the same levels; only the owner of the lobby changes one, and no message of a joiner's does.
  Changing a level clears no `ready` (P63.1).
  A seat the host adds an AI to starts at the level the host last gave an AI seat, remembered in the settings file as `ai_level` (section 12.11); it starts at Medium (treemom's answer of 2026-12-25).
  "Play against the AI" starts every AI seat the same way, in all three layouts.
  A rematch keeps each seat's level, and the match file records it as the seat's `builder` (section 13.3).
  An AI is never late and sends no digests: a round is checked between the people in the match.
  An AI locks in when every person who is not out has locked in, continues at once, and always agrees to a rematch.
  A match against the AI with no network keeps section 4.3 as written.
- **AI names (Q285).** An AI seat has a made-up name, like a player's: when the host adds it, it takes the first name of this list that no seat of the lobby holds: Anvil, Bastion, Cinder, Dynamo, Ember, Flint, Gauntlet, Harrier, Ironclad, Javelin.
  The name travels in `Lobby` as any seat's name does.
  The AIs of a match against the AI with no network, a duel's included, are named the same way, in slot order, so a duel's AI is Anvil unless the player's name is Anvil (A136).
  The name is written in the match file as any seat's is, so the Replays screen and the replay name the AI (section 10.16).
- **Against the AI, offline.** "Play against the AI" offers the three layouts.
  In a free-for-all the player has three AI opponents, and in a round robin seven; each plays at its seat's level (R19.2).
  The player changes the layout there as a host does (section 16.5); every seat but the player's is then an AI again, each taking the lowest free colour in slot order.
  An AI seat the new layout still has keeps its level, and a seat it adds starts as R19.2 says (P63.2).

### 16.5 Changes to the protocol

The protocol version becomes 2 (R7.2).
Clients of version 1 and 2 refuse each other as section 7.3 says.

- `Lobby`: `walls` takes 0 to 8 (R16.1); `layout` takes 0, 2 or 3 in a lobby (1 only in tests); the host changes `layout` like any setting, which clears every `ready`.
  A layout with fewer seats than the lobby has people cannot be chosen; its AI seats beyond its seat count are removed.
  Nor can a layout be chosen while a person sits in a seat it does not have: a person keeps the slot of their `Welcome` for as long as they are in the lobby, since no message moves them.
  Seats the new layout adds are empty, and every other seat stays as it is but for its `ready`.
  A `walls` value the new layout does not allow becomes 0 (off); off and random stay.
  The host can set `walls` only to 0, 6 or a wall layout the lobby's layout allows (R16.1).
  Choosing the layout the lobby already has changes nothing.
- `Digest` gains `board`: `u8` after `attempt`, 0 in the duel and the free-for-all, the board number 1 to 4 in a round robin.
  A `Digest` for a board that the round does not have is a protocol error, and so is a second `Digest` for the same round, attempt, board and tick (R7.19).
  Two cases come before the board is looked at: a `Digest` from a player who is out is ignored whatever its board, since a player who is out is not compared with (R8.30); and a client whose own player is out ignores a `Digest` for a board it does not have, since it follows the host's phases (R7.7) and may not hold the round's pairs.
- A client's `last` digests are one per board.
  R7.14's case 4 holds while any of a player's `last` digests is missing.
- Section 12.4 gains a limit for the host: during a round-robin battle the host sends at most 16 KiB per second, relayed digests included.
  Budget 8 holds for every other client.
  Both are meant at 1x, as budget 8 is, and are measured by byte counters in the eight-client test of the round robin (AC75), the host's over its busiest second.

### 16.6 Bans with more players

- **R16.10 The ban vote (Q248).** Each player still names up to the match's bans per player (R8.29).
  Count, for each kind, the players who named it.
  Order the named kinds by that count, highest first; kinds with the same count are put in the order of a shuffle seeded from the match, the first 8 bytes of BLAKE3(`mgd/bans/1`, `match_id`) as a xoshiro256++ seed (R6.23), the 16 kinds of section 12.1 that can be bought, in table order, shuffled by Fisher-Yates from the last place down to place 1, drawing `next value % (i + 1)` for place i (no value is drawn for place 0).
  The first 4 kinds of that order, or all of them if fewer are named, are banned.
  In a duel the vote is not held: every named kind is banned, as before, up to 6 with 3 bans per player (A142).
  Section 12.4 gains "Most kinds banned in a match: 4".

### 16.7 The end of a match and placings

- **R16.11 Placings (Q250).** Every player gets a place from 1 to the number of seats.
  Players who share a place are followed by the place after them skipped as many times as they are minus one.
  - **Free-for-all:** by points at the end, most first, whoever was out; treemom: "by using aggregating points, the leaderboard is just whatever totals players ended up at".
    Equal points share a place, except that the winner is always alone in first place.
  - **Round robin:** the winning team's players are first.
    The others are placed by when they went out, later better: a player out after round n (on LP, R8.30) or during round n (surrender, forfeit) is placed above everyone out earlier.
    Players who went out in the same round share a place.
    A draw shares first place between the players who went out last.
    A match that ends with no winner and players still in (results could not be verified) shares first place between those players, and the others are placed below them as above.
    A duel is placed by this rule.
- Game over (section 10.8) shows the placings as a table, in place order: place, swatch, name, and in a free-for-all the points, in a round robin how they went out ("0 LP in round n", "surrendered in round n", "forfeited in round n", or "winner") and their LP at the end.
- `match_ended` (section 13.2) gains `placings`: a list of `player`, `place`; the match file (section 13.3) gains the same list after `outcome`, and `walls_in_use` takes 0 to 8.

### 16.8 Screens

The screens of section 10 change only where more than two players need it.
Mockups of each changed screen come before the screen packages, as in the first milestone.

- **Lobby (10.3).** A Mode setting, the first of the match settings: "Duel (2 players)", "Free-for-all (4 players)", "Round robin (8 players)".
  The seat list shows as many seats as the mode has.
  On an empty seat the host has "Add AI"; on an AI seat, "Remove", and the seat reads "AI" after its name where a person's reads "host" (Q285).
  The seats are one list in seat order, with the match settings beside it (Q275).
  Terrain walls lists only the wall layouts of the chosen mode.
  Start needs every seat filled, by a person or an AI, and every person ready.
- **The standings.** On the Build, Battle and Result screens of a match of more than two players, the top bar of a round robin shows the local player's LP only; that of a free-for-all shows every player's swatch, name and points, the local player first and the others in slot order, then "of 3,000" (Q276).
  In both modes a standings list also floats at the upper left of the arena view, leaving the arena view unchanged: one row per player, ordered by LP, or points, highest first (lower slot on a tie), each with swatch, name and LP or points; a player who is out is drawn as disabled with "out".
  In a round robin each row also names that player's board this round, and an unpaired player's row reads "copy of NAME".
  The list folds to its heading and opens again with a click or Enter; it starts folded on the Build screen, where the top bar already shows every player's points, and open on the Battle and Result screens; each of the two remembers its own state for the rest of the match (Q323).
  On the Build screen, in an online match, the row of each person who has locked in (whose `Commit` is held) shows "locked in" after the name in small muted text, a word and not a colour (Q321).
- **Build (10.5), round robin.** The top bar adds "Board b against NAME" with the opponent's swatch, or "Board b against a copy of NAME".
  The field is the player's own board in their planning frame: their half at the bottom, and the opponent's packs from earlier rounds on the other half, turned as they will stand in the battle (R16.6).
  Free-for-all: the whole arena, with every other player's packs from earlier rounds.
- **Camera (10.12), free-for-all.** The camera starts on the local player's side of the field: focus = the point halfway between the centre of their deploy zone and the centre of the arena, view height = the side fit, rotation = the seat's starting direction (Q323).
  The side fit is the smallest view height at which the deploy zone and the arena's centre point, together, fit in the view with the margins of the fit heights.
  Each Battle screen starts by easing to the whole field, as `camera.recentre` does (Q320: at the zone fit of a corner zone the armies, which meet in the middle, walked out of the view), and each Build screen after the first eases back to the side view; between those moments the camera is the player's.
- **Battle (10.6), round robin.** A row of board tabs in the top bar, one per board, each with the two swatches of its pair and the board number with both names, as "2 Kestrel v Halcyon" or "4 Anvil v copy of Osprey" (Q277); the local player's own board is shown first and marked with a bar under its tab, and the board in view is drawn pressed.
  A tab, or `battle.next_board` and `battle.previous_board` (Page Down and Page Up; two actions that join section 12.10, active in Battle), shows that board.
  The camera keeps its focus and zoom; on the player's own board it is turned so that their half is at the bottom, and on another board as board seat 0 sees it.
  A player who is out starts on board 1.
  The units-alive list at the lower left shows the players of the board in view.
- **Result (10.7).** Free-for-all: a line per player with points before, "+N" ("+0" for a player who gained none) and points after, and the line "NAME reached N points", N being the points to win, when the round decides the match.
  On a timeout the headline is "Time ran out", with the line "Survivors give points to their owner" under it, in place of "Time ran out: draw" (Q318).
  Round robin: one block per board in a column, the local player's first, each with its headline ("NAME wins the board", "Draw", "Time ran out: draw") and its two players' lines; on a copy's board the copy is named "Copy of NAME" and has no LP line.
  Beside the column, the damage chart of the board in view (Q278).
  The board tabs stay in the top bar, so the board in view can be changed.
- **Game over (10.8).** At the top the placings table of R16.11, with the best packs beside it, and the match statistics' army value and spending below them (Q279, Q284).
  Below those, reached by scrolling, the Rounds panel and the damage by unit kind of section 10.8 (Q286); in a round robin the Rounds panel lists, for each round, the winner of each board, or "Draw".
  The buttons stay at the bottom while the rest scrolls.
  The headline is "You win" or "NAME wins the match".
- **Replay (13.3).** A replay of a round robin shows every board, with the tabs, from slot 0's view.

### 16.9 Logging, files and tools

- `match_started` gains nothing: `layout` and `seats` already say the mode.
- A new event, `pairings`, at the start of each round-robin build phase: `boards`, a list of `board`, `seat0`, `seat1` (slots), `copy` (yes/no: `seat1` is a copy of that player).
- In a free-for-all `round_result` gains `points`: a list of `player`, `before`, `after`, one item per player of the match in slot order, a player who is out included; `after` differs from `before` only in a round that counts.
  Its `lp` list is empty there, as no player has LP (R16.3).
- `battle_started`, `digest_sent`, `mismatch` and `round_result` gain `board` (0 outside a round robin), with one `battle_started` and one `round_result` per board.
  `digest_received` and `battle_ended` gain `board` in the same way, with one `battle_ended` per board, so that the boards of a round can be told apart in the log.
  A board's `round_result` lists the life points of its own players, a copy left out; `battle_started` and `battle_ended` count a copy's units under the copied player's slot.
- The mismatch report (13.4) gains `board`, and one report is written for each board that differs: its `digests`, `first_bad_tick`, `self_consistent` and `window` are that board's.
  In a round robin its file name gains the board, `reports/mismatch-XXXXXXXX-rN-aM-bB.json`, so that two boards of one round do not write the same file; in the other modes the name is that of section 13.4.
  The re-run of a round robin's board is handed, besides the match file and the digests, two things the client holds, which the match file records too (below): the round's pairs (R16.4, R16.5) and the players who were out when that attempt's boards were created (R16.6), a player who went out during the build phase, during attempt 0's battle or on its Result screen included.
  It applies the plans of the file's rounds up to this one, in order, as a replay does (a player whose plan is not valid is out, R7.11), then puts out the players it was handed and creates the board of the pair it was handed, by R16.6.
  What a later plan may buy depends on the battles before it, on their experience (R17.9) and on the gold of cards (R20.11), so in every mode the verified attempt of each earlier round is run again first and counted, in a round robin on the boards of that round's `pairs` in the file, with the fault injection (13.7), as they ran on this client.
  The report's fields stay those of section 13.4 with `board`, and the pairs and the players who were out are in its `match_file`; a re-run that is not handed the board's pair gives the empty window of section 13.4.
  Outside a round robin the re-run is handed neither: before it creates the battle of an attempt, the one asked for or an earlier one it runs again, it puts out the players of that attempt's `out` in the file.
- In the match file (13.3) an attempt of a round robin holds, as `final_tick`, the tick on which its last board ended and, as `digest`, the first 16 bytes of BLAKE3(`mgd/round/1`, every board's final digest in board order, 16 bytes each); the round's result code (R6.27) is the start of that digest.
  An attempt that is not finished holds the tick its boards had reached.
- The match file (13.3) records what a replay cannot work out from the plans (A134), in a file of any mode:
  - Each round gains `pairs`, after `plans`: a list, in board order, of `board` (`u8`), `seat0` (`u8`), `seat1` (`u8`), `copy` (yes/no), the round's pairs as its `pairings` event has them (R16.4, R16.5).
    It is empty outside a round robin.
  - Each attempt gains `out`, after `status`: a list of slots (`u8`) in ascending order, the players who were out when that attempt's battle was created (R8.14), or in a round robin its boards (R16.6); a player who went out during the build phase, during attempt 0's battle or on its Result screen is in the `out` of the attempts created after that.
  - Each round gains `out_at_build`, after `attempts`: a list of slots (`u8`) in ascending order, the players who were out when the round's build phase started, which is when its offer is worked out (R20.4); a replay cannot tell them from the plans, as a player who goes out during the build phase has no plan either (P65.5).
    It is empty in a duel, whose file ends in the round a player goes out.
  - The file gains `out_at_end`, after `out_reason`: a list of slots (`u8`) in ascending order, the players who were out when the match ended, however they went out; it is empty while `outcome` is 0.
  - Reading a match file also refuses: `pairs` that is not empty outside a round robin; more than 4 pairs; a `board` that is not its place in the list, counted from 1; a seat that is not a slot 0 to 7; a pair whose two seats are the same slot; and an `out`, `out_at_build` or `out_at_end` that is not slots 0 to 7 in ascending order, each at most once.
- A replay of a match file (13.3: `--replay`, and `run` and `verify` of the harness) uses what the file records, so that it matches the live match also when a player went out mid-round.
  In a free-for-all and a round robin, a player who is in the match and has no plan in a round's list is out before the round's plans are applied: a player out before the round's commitments reveals no plan (a duel's file ends in the round a player goes out).
  A replay puts such a player out after the round's offer is worked out, unless the round's `out_at_build` names them, who are out before it.
  A plan revealed by a player who went out after committing stays applied, and the attempt's `out` puts them out.
  A player whose plan is not valid is out as the replay applies the round's plans (R7.11), and the round's attempts are replayed without them, as the live match fought them (A176); a round whose reveal ended the match holds no attempt.
  A replay judges a plan by its bytes alone, as the file holds no commitment: a plan that was invalid only because it did not match its commitment, and whose bytes are a valid plan, is applied, and that round's battles can then differ from the match's (Q411).
  A round robin's pairs are those of the round's `pairs`; a replay works none out.
  Before a replay works a round's offer out (R20.4), straight after the round's gold, it puts out every player of that round's `out_at_build` who is not out yet.
  Before a replay creates an attempt's battle or boards, it puts out every player of that attempt's `out` who is not out yet: their plans stay applied, they have no units (R8.14), and in a round robin a copy of them is still their army as it stood (R16.6).
  After the last round it puts out every player of `out_at_end`.
  A file whose round of a round robin has an attempt and no pairs cannot be replayed to the end (13.3).
- `mech-harness play` takes `--layout ffa-4` or `--layout rr-8`, and `run` and `verify` replay both modes.
  - **`play`.** `--layout` is given at most once, and without it the layout is `duel`.
    Every seat of the layout is an AI.
    `--builder` is still given exactly twice: the seats with an even slot use A and those with an odd slot B, which for the duel is section 13.5 unchanged.
    Walls are random among those the layout allows (R16.1), and everything else is as section 13.5 says, the random source included.
  - **`run` on a free-for-all** prints the lines of section 13.5, a `result` line holding every player's points after the round, in slot order, where a duel's holds life points; points change only after an attempt with `status` 1 (R16.3).
    A player with no plan in a round's list, and the players of an attempt's `out`, are out as said above.
    Where the file's reason is `lp`, `verify` checks that the replayed points decide the match as the file says, a draw included (R16.3).
  - **`run` on a round robin** prints, for each round, after its `forfeit` lines, one line `pairs ROUND BOARD SEAT0 SEAT1 KIND` per board of the round's `pairs`, in board order: the slots of board seats 0 and 1, and KIND `pair`, or `copy` when board seat 1 is a copy of that player (R16.5).
    A round with a plan that is not valid has its `forfeit` and `pairs` lines, and then the attempts the file holds for it, fought without that player (R7.11).
    Then, for each attempt, every board in board order, one after another: its digests as lines `digest ROUND ATTEMPT TICK HEX BOARD` and its result as a line `result ROUND ATTEMPT OUTCOME WINNER_TEAM BOARD`, with no life points; and after the last board one line `round ROUND ATTEMPT TICK HEX LP...`: the tick on which the last board ended, the round's digest as the match file holds it, and every player's life points after the round in slot order.
    An attempt with `status` 4 has every board run to the tick the file records, or to its end if that comes first, and gets `digest` lines and no `result` or `round` line.
    `verify` compares the tick and digest of each `round` line with the file's attempt, and each AI seat's plan as section 13.5 says, each AI reading the opponent of R19.5 from the round's pairs (section 16.3).
    Where the file's reason is `lp`, the replayed life points are judged with the players of `out_at_end` out.
    Before that, `verify` reports as a difference every player the replay itself has out that `out_at_end` does not list.
- **Replaying in the game (13.3).** A replay of a free-for-all shows the points it works out, on the standings and the Result screen.
  A replay of a round robin takes the pairs from the file as above and runs every board of a round together, a tick of each in board order; the board in view at the start of a battle is slot 0's own, or board 1 when slot 0 is out, and the board keys and tabs change it (section 16.8).
  Game over shows the placings the file holds.
  Of how each player went out it shows what a replay can know: a player out on life points, with the round; and the player of the file's `out_slot`, with the last round of the file.
  A player who surrendered or forfeited earlier in a match that went on is shown as out with no such line.
  A player who surrendered during a round robin's battle and whose board then took them to 0 LP is shown as "0 LP in round n", where the match showed "surrendered in round n": the file cannot tell the two apart.
- **`mech-bench`** (13.6) measures the three budgets below with `mech-bench ffa4-3000` and `mech-bench rr8-4000`, and with no argument runs them after the others.
  For `rr8-4000` a tick is one step of every board that is not over, in board order, on one thread, timed as one; the 30 ticks that are not timed come first, as in section 9.3.
- Two benchmark scenarios join section 9.3: **`ffa4-3000`**, the `ffa-4` layout without walls, 750 units for each of the four players, in the order and proportions of `ffa-5000` scaled by 6/5 (every count multiplied by 6 and divided by 5, rounded down, the remainder added to Chaff), standing in rows from the inner edge of their zone in the pattern of `ffa-5000`; and **`rr8-4000`**, four boards of the duel layout with wall layout 2, each holding two players of 500 units in the first 500 places of the order of `duel-2000`, standing as in `duel-2000`.
  In `ffa4-3000` a row holds 100 units, as it did in the zone of 1,620 that A253 made longer: slot 0's unit p stands at x = 893 + 16 x (p % 100), y = 3,173 + 16 x (p / 100), and every other seat, units included, is slot 0's turned about (2,000, 2,000): slot n's units are slot 0's with (x, y) taken to (4,000 - y, x) n times.
  In `rr8-4000` board b holds slots 2b - 2 and 2b - 1, the lower slot standing as `duel-2000`'s slot 0 and the other as its slot 1 (not the half turn of R16.6), each battle has only its pair's two players, every player has every tech, and every board has seed 1 and 1,800 ticks, as `duel-2000`.
  Their budgets are second-milestone budgets, and since the second milestone is built, going over one makes `mech-bench` exit with status 1 as a first-milestone limit does (Q317):

| # | Budget | Limit | Scenario |
| --- | --- | --- | --- |
| 11 | Simulation tick, average | 12 ms | `ffa4-3000` |
| 12 | Simulation tick, slowest single tick | 24 ms | `ffa4-3000` |
| 13 | One step of every board, average | 12 ms | `rr8-4000` |

- Golden scenarios (13.8) gain one battle of each mode: `ffa4-1`, a free-for-all round 1 with one fixed plan per seat and no walls, and `rr8-1`, round 1 of a round robin with eight fixed plans and wall layout 2, which checks the half turn of R16.6 and the board seeds.
  - `rr8-1` is built by the harness and not by `sim`, because the pairs and the board seeds are `session`'s and `protocol`'s: its match ID is the 16 bytes of the text `mgd/golden/rr8-1`, the player in slot s has the nonce of 32 bytes s + 1, the plans are applied as round 1's (R8.24), the pairs are those of R16.4 and the boards those of R16.6 for attempt 0.
    Like every golden scenario outside section 9.3, its plans are chosen by the build.
  - The two benchmark scenarios above join the golden set for their first 600 ticks, as those of section 9.3 do (13.8; 300 until A253).
    `mech-harness scenario --list` names the new scenarios after those of the first milestone, in this order: `ffa4-1`, `ffa4-3000`, `rr8-4000`, `rr8-1`; scenarios of later packages stand where section 13.8 puts them.
  - A scenario of several boards (`rr8-4000`, `rr8-1`) prints its boards one after another in board order, each as section 13.5 prints a scenario, with the board's number as one more word at the end of every line: `digest NAME TICK HEX BOARD` and `result NAME TICK OUTCOME WINNER_TEAM BOARD`.

### 16.10 Acceptance criteria

Their mark is "Second", the second milestone.

| # | Mark | Criterion | Covers |
| --- | --- | --- | --- |
| AC73 | Second | A lobby offers the three modes; choosing one shows its seats and only its wall layouts; Start is enabled only with every seat filled and every person ready; the host can add and remove AI seats. | TC4 |
| AC74 | Second | Four simulated clients on the in-memory transport play a free-for-all with scripted plans until a player reaches 3,000 points: every round is verified on every client, the points after each round are those of R16.3 worked by hand, and the match ends in the round the first player reaches 3,000. | TC4, HR1 |
| AC75 | Second | Eight simulated clients play a round robin of seven rounds with scripted plans: every client works out the same pairs, no pair are each other's recent opponents where R16.4 allows it, every board of every round is verified on every client, and after a player goes out in round 3 one player fights a copy in each later round, never twice running. | TC4, HR1 |
| AC76 | Second | A round robin in which one client corrupts one board's battle is not verified on every client and replays every board as attempt 1 (R16.8). | HR3 |
| AC77 | Second | An online match with an AI seat produces the same AI plans on every client, and its match file replays to the same digests. | UN12, DV4 |
| AC78 | Second | With eight players naming kinds, the ban vote bans at most 4 kinds, the same on every client; a duel's bans are unchanged. | TC4 |
| AC79 | Second | Game over shows the placings of R16.11, and `match_ended` holds them. | TC4 |
| AC80 | Second | Budgets 11 to 13 are within their limits on the reference machine (section 9.1). | HR4 |
| AC81 | Playtest | Four machines play a free-for-all to Game over; then eight seats, people and AIs, play a round robin to Game over, switching boards during battles. | TC4 |

### 16.11 Build plan

The second milestone is built as packages 37 to 44, on the rules of section 15.6.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 37 | The two layouts, wall layouts 7 and 8, the walls rule of R16.1, the new constants, the AI's placement along the longer side, and the two benchmark scenarios | `sim` | 12.4, 12.5, 16.1, 16.2, 16.9 | none | Standard |
| 38 | Protocol version 2: `Digest` with `board`, the new ranges, the new events and fields | `protocol`, `gamelog` | 7.2, 13.2 to 13.4, 16.5, 16.7, 16.9 | none | Standard |
| 39 | The ban vote, placings and AI seats online with their nonces | `session` | 8.10, 8.11, 8.12, 16.4, 16.6, 16.7 | 37, 38 | Deep |
| 40 | Free-for-all in the match flow, its points, and the four-client test | `session` | 4, 7.4 to 7.6, 16.2 | 39 | Deep |
| 41 | Round robin: pairing, fighting a copy, the boards and their seeds, per-board digests and verification, and the eight-client test | `session` | 4, 7.4 to 7.6, 8.8, 16.3, 16.5 | 39 | Deep |
| 42 | Mockups of the changed screens, for treemom's review | `context/design/` | 10, 16.8 | none | Standard |
| 43 | The screens: Mode and AI seats in the lobby, the standings, the board tabs, the Result blocks, the placings | `ui`, `game` | 10.3, 10.5 to 10.8, 12.10, 16.8 | 40, 41, 42 | Standard |
| 44 | Harness, benchmark and golden scenarios for both modes; the second-milestone review with four machines | `harness`, `bench`, repository | 9.3, 13.5, 13.8, 16.9, 16.10 | 43 | Deep |

Packages 37, 38 and 42 run side by side, then 39, then 40 and 41 side by side, then 43 and 44. treemom chose to build both modes side by side (Q251).

## 17. The third milestone: playtest 2

This section belongs to the **third milestone**, which treemom opened on 2026-12-16 with her list after the second playtest (brief B0.13).
It is not built until it is merged.
It is written from her answers to Q338 to Q370 (A145 to A154 and A159 to A167), each named where it applies; everything outside this section that it does not change holds as written.

**How this section meets the rest of the spec.** Sections 4 to 13 describe the game as it is built today, and a test compares section 12 with the data tables.
Each package of section 17.13 therefore moves the numbers and rules it builds from this section into the sections they belong to (12.1 to 12.4, 8, 10, 13), in its own pull request, in a commit before its code.
Until a package has done so, this section is the law for what it changes, and the older text is the law for the game as built.

All of its numbers that are marked "measured" were run with `mech-harness balance` before they were proposed; the others are first numbers from arithmetic, measured by package 52 before the milestone is released (`context/balance/README.md`).

### 17.1 Changed numbers of the existing kinds

**Moved by package 45.** The numbers of this section now live in sections 12.1, 12.3 and 12.4, the melee splash rule in R8.11 and the Overwhelm limit in R8.11 and 12.3; where this section and those differ, they hold.
The tables and measurements below stay as the record of why the numbers were chosen.

Rows of section 12.1 (A145, A147, A160 to A166):

| Kind | Stat | Old | New | Source |
| --- | --- | --- | --- | --- |
| Chaff | HP | 100 | 110 | Q338, Q370 |
| Sentinel | Damage | 100 | 85 | Q338 |
| Sentinel | Splash radius | 20 | 12 | Q341 |
| Bruiser | Splash radius | 25 | 15 | Q341 |
| Berserker | Damage | 200 | 135 | Q340 |
| Berserker | Attacks/s | 1.0 | 1.5 | Q340 |
| Berserker | Splash radius | 12 | 0 | Q340 |
| Striker | Damage | 220 | 210 | Q363 |
| Striker | Range | 200 | 160 | Q344 |
| Striker | Move speed | 120 | 140 | Q344 |
| Ranger | Damage | 200 | 185 | Q344, Q361 |
| Scout | HP | 350 | 340 | Q365 |
| Artillery | HP | 800 | 850 | Q364 |
| Dragoon | HP | 1,000 | 900 | Q362 |
| Shield | Barrier HP | 2,500 | 3,500 | Q367 |
| Sniper | Projectile | laser | instant | Q339 |
| Sniper | Projectile speed | 1100 | 0 | Q339 |

The Splash tech (section 12.3, tech 3; Q342) no longer adds 15 for every kind:

| Kind | Splash tech, first level |
| --- | --- |
| Sentinel, Bruiser | splash radius + 10 |
| Berserker | splash radius = 12 |
| Artillery | splash radius + 15 |

Overwhelm (section 12.3, tech 19; Q368, A167) counts at most 6 other living Chaff within 50, not 10, so it adds at most + 18.

The Berserker's is a set value because two units never stand nearer than 10.5 (two Chaff, the separation distance of section 12.4), so a radius below that reaches nobody.

**The breakpoints these numbers are chosen for (Q338, Q370).** Chaff's HP is set by the splash of the melee area hitters, which reaches the units around the one aimed at at 70% (R17.1): 110 is the HP at which their splash needs as many hits as their full splash needed against the 150 HP chosen first, with and without Hardened Frame (x 6/5, 132 HP), except two High-Caliber cases that need one hit more: a Berserker's splash with the Splash tech on a Chaff of 110 HP, and a Bruiser's on a Chaff with Hardened Frame.
Hits needed to kill one Chaff standing in the splash, at 110 HP and at 132 HP with Hardened Frame:

| Attacker | Splash damage | Chaff, 110 HP | Chaff with Hardened Frame, 132 HP |
| --- | --- | --- | --- |
| Sentinel | 59.5 | 2 | 3 |
| Berserker with the Splash tech | 94.5 | 2 | 2 |
| Berserker with High-Caliber and the Splash tech | 108.675 | 2 | 2 |
| Bruiser | 112 | 1 | 2 |
| Bruiser with High-Caliber | 128.8 | 1 | 2 |
| Echo (section 12.1; not melee, full splash) | 280 | 1 | 1 |
| Echo with High-Caliber | 322 | 1 | 1 |
| Artillery (not melee, full splash) | 450 | 1 | 1 |

Hits needed to kill the Chaff the attack is aimed at:

| Attacker | Damage | Chaff, 110 HP | Chaff with Hardened Frame, 132 HP |
| --- | --- | --- | --- |
| Scout | 80 | 2 | 2 |
| Sentinel | 85 | 2 | 2 |
| Berserker | 135 | 1 | 1 |
| Bruiser | 160 | 1 | 1 |
| Dragoon | 180 | 1 | 1 |
| Echo | 280 | 1 | 1 |
| Artillery | 450 | 1 | 1 |

A change to any number in this table, or to Chaff's HP or Hardened Frame, is checked against it, and the table changes with it.
Package 55 changed the Echo's rows with its damage (section 18.2): they read 160 and 184 for the pack of two, when the second table's row was "Bruiser, Echo | 160", then 240 and 276 by A193, and read 280 and 322 since treemom's choice of A212.

- **R17.1 Melee splash deals less to the units around the target (Q353).** In R8.11 sub-step 3, every unit other than t that a melee attack's splash reaches takes x x 7/10 (R6.10), not x; Cleave and armour apply to that amount as before.
  The splash of a projectile and of a burst (R8.8) is unchanged: every unit it reaches takes the projectile's full damage.
  So a Bruiser's swing of 160 kills the Chaff it is aimed at and takes 112 from each Chaff around it, which kills them too at 110 HP (the first breakpoint table above).

Measured on `main` at `f0c35a6`, with Chaff at 150 HP (before A160), the Berserker at 135 damage, 1.5 attacks per second and splash radius 12, the Sentinel's and Bruiser's radii above, and a Splash tech of + 8: the worth of Chaff per 100 gold went from -1.3 to +0.9, the Sentinel's from 2.3 to 1.0, the Bruiser's from 0.2 to -0.8, the Berserker's from 1.1 to 0.7; with the Striker's row as well, the Striker's from 2.8 to 1.8.
Measured on `main` at `903f284` with every row of the first table above, melee splash at 70%, the Splash tech per kind and the Ranger's pierce: Chaff at 150 HP was worth +3.4 per 100 gold at 2,000 gold, and at 110 HP (A160) +0.8, with +0.1 at 4,000; the spread of worth across the kinds went from 1.78 to 1.49 at 2,000 gold, and the counter suite stayed at 10 of 15.
The other rows from Q361 to Q368 were measured one at a time on the same numbers (worth per 100 gold at 2,000 gold): the Ranger -2.1 to -1.7, the Dragoon 2.1 to 1.3, the Striker 1.7 to 1.4, the Scout 1.1 to 0.7, the Shield -2.9 to -1.9, the Artillery unchanged at -2.6 and Overwhelm's margin in `techs` 66 to 32; package 52 measures them together.
The Sentinel's damage of 85, the Berserker's splash of 0, the Splash tech's values and R17.1 were not in that run.

### 17.2 The Sniper's instant shot

**Moved by package 45.** This rule now lives in R8.11 sub-step 4, R8.9 and R6.6, its look in section 12.9 and its texts in sections 10.4 and 10.15; where this section and those differ, they hold.
One reading was made in the move: the Units guide and the shop's stat block showed no projectile speed for any kind, so the word "instant" stood in the Sniper's texts and in its Draft/ban role, not in a stat row.
treemom changed it (Q380, A172): every stat block has a projectile speed row, and the Sniper's reads "instant" (sections 10.5 and 10.15); the Draft/ban role keeps "Ranged, instant".

- **R17.2 (Q339, A146).** A kind whose projectile is "instant" is ranged (it is not "none"), and creates no projectile.
  In R8.11 sub-step 4, for attacker u with such a kind and target t: if t died earlier in this step, nothing more happens (the cooldown is spent).
  Otherwise let S be the segment from u's position to t's position.
  1. **Barrier.** If S touches the barrier disc (R8.8) of any enemy unit of u that has a barrier, t's own included, the barrier whose unit is nearest to u (lower ID on a tie) absorbs x as R8.9 says, Reflective Barrier included, and nothing more happens.
  2. **Evasion.** Otherwise, if t is a Scout whose owner has Evasion, make the 25% roll of R8.8; on success nothing more happens.
  3. **Hit.** Otherwise t takes x from u (R8.12), ignoring armour if u's owner has Armour Pierce for u's kind.
  Units between u and t are not touched, and no wall test is made: the attack already needed line of sight to t (R8.11).
- The simulation emits a `Shot` event (attacker, the point where the shot ended: t's position, or the centre of the barrier unit that absorbed it) beside its `Hit` events, for `render` only.
- **Look.** A line 2 pixels wide from the attacker to that point, in the attacker's team colour, drawn for 150 ms; with reduced motion on it is drawn for the same time without fading.
- The Sniper's row in the Units guide and the shop reads "instant" where a projectile speed would stand.

### 17.3 The Ranger's pass-through shot

**Moved by package 45.** This rule now lives in R8.8 and section 12.4, and Pierce's text in section 12.3; where this section and those differ, they hold.

- **R17.3 (Q344, A147).** Every Ranger's projectile is created with `pierce_left` = 1, and with 3 when its owner has Pierce for the Ranger (the tech now adds two more units; section 12.3's text for Pierce becomes "Each shot can pass through two more units").
  In R8.8 step 3, when a projectile hits a unit and continues because `pierce_left` was above 0, its `damage` becomes `damage` x 7/10 (R6.10) before it goes on.
  So a Ranger's shot of 185 deals 185 to the first unit it hits, 129.5 to the second, and with Pierce 90.65 and 63.455 to the third and fourth (treemom: "pierce shots should deal 70% damage, stacking as it passes through multiple targets").
  A dodge by Evasion is not a hit: it uses no `pierce_left` and does not lower the damage.

### 17.4 The Echo

**Moved by package 46.** The Echo's rows now live in sections 12.1 to 12.3, its category in R8.33, the pulse in R8.7 and R8.8, Aftershock and the delayed blasts in sections 6.5 and 6.6, R8.8, R8.15 and section 12.4, its look in section 12.9 and its texts in sections 10.4 and 10.15; where this section and those differ, they hold.
Package 53 added the Seeder of section 17.9, so the kinds are 15 and the range of a `kind` field is 0 to 14; the text below stays as the record.
Package 55 made the Echo's pack one unit with other numbers (section 18.2), so its rows and its guide text below are the record of the pack of two.

A fourteenth kind (Q343, Q354, Q355, A148): a ranged kind whose slow shot bursts over an area.
It is meant to beat Chaff and Skirmishers and to lose to Strikers, Dragoons and Berserkers at equal gold.
Its number is 13, after the Interceptor, in every table and list ordered by kind: sections 6.5, 7.2, 8.12, 10.15, 12.1 to 12.3 and 12.9; the Seeder of section 17.9 is number 14.
"The 13 kinds" reads "the 15 kinds" throughout, and the range a `kind` field allows becomes 0 to 14.

Its row of section 12.1:

| Kind | HP | Damage | Range | Min range | Attacks/s | Projectile | Projectile speed | Move speed | Radius | Armour | Splash radius | Barrier radius | Barrier HP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Echo | 700 | 160 | 280 | 0 | 0.4 | pulse | 250 | 75 | 12 | 0 | 15 | 0 | 0 |

Its attacks per second became 0.6 with treemom's answer to Q399 (A184), and 1.0 when section 18.2 made the pack one unit (A193): section 12.1 holds, and the 0.4 above is the record of its first number.
The splash radius is treemom's answer to Q354: "15 radius".
With a fresh pack of 18 Chaff standing 12.5 apart in 3 rows of 6, a burst on a front-row unit reaches 4 of them and one on a middle-row unit 5 (at radius 25 it would be 9 and 11, at 30, 13 and 15).

Its row of section 12.2:

| Pack | Kind | Rows | Columns | Size | Cost | Tier | Unit value | Spacing | Width | Height |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Echoes | Echo | 1 | 2 | 2 | 200 | 2 | 100 | 30 | 54 | 24 |

Its techs, six: Range, Armour, Hardened Frame, High-Caliber, Slow Shells and Aftershock.
Range, Hardened Frame, High-Caliber and Slow Shells each gain the Echo in their "Applies to" column.

- **R17.4 The pulse.** The pulse is projectile kind 4.
  It follows R8.8 as written: it hits the first enemy unit its path touches and its splash lands around the point of the hit; if its flight ends without a hit it bursts where it ends, as the Artillery's shell does (the remark in R8.8 that only the shell has splash no longer holds).
  It is not a rocket, so Interceptors do not shoot it down (R8.7).
- **R17.5 Aftershock (tech 32, behaviour, Echo; treemom: "a second blast, 1 second after impact of the shot, in the same AOE that the original shot exploded").** When a pulse whose attacker's owner has Aftershock lands its splash, by a hit or at the end of its flight, a delayed blast is created at the point the splash was centred on (c or b of R8.8), with `ticks_left` = 30, the pulse's `splash_radius`, `slows` and attacker, and `damage` = the pulse's `damage` x 1/2 (Q355).
  A pulse removed by a wall or absorbed by a barrier creates none.
  Delayed blasts are a list of the battle state after the projectiles, in the order they were created: `team` (`u8`), `attacker` (`u32`), `pos` (2 x `Fx`), `ticks_left` (`u16`), `damage` (`Fx`), `splash_radius` (`Fx`), `slows` (`u8`).
  At the end of step 7 of the tick, for each delayed blast in list order: `ticks_left` decreases by 1; at 0, every living enemy of its team within `splash_radius` of `pos` takes `damage` from the attacker, in ID order, with armour and `slows` applying as for a burst, and the blast is removed.
  A blast created in this tick's step 7 is counted down from the next tick.
  The battle is not over (R8.15) while a delayed blast exists.
- **Look (section 12.9).** The Echo is a filled circle of radius r / 2 inside a ring of outer radius r and width r / 6; it has no front, as the Scout's ring has none, and differs from it by its filled centre.
  A pulse is a ring of radius 4, never smaller than 3 pixels.
  A delayed blast shows a thin ring at its radius that closes to its centre over the second it waits (with reduced motion: a still ring), then the splash ring of section 12.9.
- **The Units guide (section 10.15)** gains the Echo: summary "A slow shot that bursts over an area."; how it is played: "Clears swarms from behind a front line. Its shot is weak against anything sturdy, and it fires only once every two and a half seconds, so fast units that reach it win."
  With 0.6 attacks per second (A184) the text of section 10.15 reads "it fires only three shots every five seconds" in place of "it fires only once every two and a half seconds"; the wording is our reading, for treemom to confirm.
  The summaries and texts of the Striker, Ranger, Berserker, Sniper and Chaff are revised with their rules by the packages that change them, and treemom reads them in those pull requests.
- **The AI (R8.33).** The Echo's category is ranged.

### 17.5 Levels and experience

treemom (B0.13): "units should be able to "level up" after gaining experience from killing other units. each pack should have an XP threshold that, when it reaches it, allows an upgrade for it to be purchased (repeat the cost of deploying the unit). By leveling up a unit, hp and damage should double, while all other values remain the same. Units that have armor should gain their base armor value again, as well. [...] Xp to level = base xp threshold * (lvl^2). Xp given on kill = base xp given * lvl."
Decision A149, from Q346 to Q348.

**Moved by package 48.** Its rules now live in the sections they belong to, under their own numbers: R17.6 (what a pack holds) and R17.10 (buying a level) in section 8.9, with the plan's `levels` in R8.21 and their check in R8.22; R17.7 (a levelled unit's stats), R17.8 (experience from a kill), R17.9 (experience into the pack) and R17.11 (what a level does not change) in section 8.8; the unit fields in section 6.5; the numbers by tier in section 12.4; the worked example as example 24 of section 8.13 (21 until packages 48 and 49 met: examples 21 to 23 are the status effects), which AC89 tests; the AI's rule in section 8.12, before R8.32.
Where this section and those differ, they hold.

### 17.6 Tech levels

**Moved by package 47.** The levels of the eleven techs of the first thirteen kinds now live in R8.1 (the level table) and section 12.3, plan checking and the cost in R8.22 step 4, the state in section 6.5 and R6.26, and the AI's rule in R8.32; where this section and those differ, they hold.
Package 53 moved the rows of Wide Canisters and Lingering Ground to R8.1 and section 12.3.
A reading made in moving it, confirmed by treemom (Q372, A168): a later level of Splash adds to whatever the first level left, so the Berserker's radius goes 12, 17, 22.
Readings made in moving it, for treemom to confirm: levels and other techs of a kind are applied in one purchase order, so the match state keeps one entry per purchase and a plan buys a level as one more `techs` entry (the `levels` list of section 17.11 is the pack levels of section 17.5); a tech with levels is in force from its first level, so "applies when its level is 1" is read as "1 or more" for the state's reader, which for a behaviour tech is the same thing; the digest's opening text stays `mgd/state/1`.
A derived value moved with it: the largest legal round plan now names every level of every tech of every kind, 160 entries where it had 68, so budget 9 of section 9.3 reads "a round plan is under 400 bytes" (3 packs of at most 17 bytes, 160 techs of 2 bytes and the two counts: at most 374).
With the Echo (package 46) it names 174: the Echo's six techs, four of them with levels; a pack is at most 16 bytes, as a unit ID's varint has at most 4 (R6.19), so the plan is at most 3 x 16 + 174 x 2 + 3 = 399 bytes.
Package 48's `levels` adds a third count, 400 bytes with no level, and at most 5 bytes for each level a plan buys, with no highest count (Q371).

- **R17.12 (Q349, A150).** The thirteen techs below can each be owned up to three times for a kind, a second and a third purchase being its levels 2 and 3; every other tech stays single.
  In R8.22 step 4, "the player does not own it for that kind already" becomes "the player owns fewer than its levels for that kind": 3 for these techs, 1 for the rest.
  Each purchase counts as a tech owned for that kind, so the cost rule is unchanged: 200 + 200 x (techs and tech levels already owned for that kind).
  Each level is applied in purchase order as R8.1 applies a tech, with the change of its column:

  | Tech | Level 1 | Levels 2 and 3, each |
  | --- | --- | --- |
  | Range | attack range + 40 | + 20 |
  | Armour | armour + 30 | + 15 |
  | Splash, Sentinel and Bruiser | splash radius + 10 | + 5 |
  | Splash, Berserker | splash radius = 12 | + 5 |
  | Splash, Artillery | splash radius + 15 | + 7.5 |
  | Hardened Frame | maximum HP x 6/5 | x 11/10 |
  | Overdrive | move speed x 6/5 | x 11/10 |
  | High-Caliber | damage x 23/20 | x 43/40 |
  | Rapid Fire | attacks per second + 0.4 | + 0.2 |
  | Frenzy | attacks per second + 0.5 | + 0.25 |
  | Expand Barrier | barrier radius + 30 | + 15 |
  | Blast Radius | splash radius + 25 | + 12.5 |
  | Fortify | maximum HP + 250, armour + 15 | maximum HP + 125, armour + 7.5 |
  | Wide Canisters (section 17.9) | splash radius + 10 | + 5 |
  | Lingering Ground (section 17.9) | a ground's time + 60 ticks | + 30 ticks |

- **The state.** In the battle state's header (section 6.5) the tech mask of a kind is replaced by that kind's tech levels: one `u8` per tech of section 12.3 in table order, 0 for a tech not owned.
  A behaviour tech applies when its level is 1.
- **The AI (R8.32).** "The techs for that kind it does not own" becomes "the techs for that kind it can still buy a level of".
- Trees, in which buying one branch closes another, are not part of this milestone; they belong to the tech redesign pass (section 15.2).

### 17.7 Starting gold

**Moved by package 48.** R17.13 (Q351, A151) now lives in section 4.4, with its row of the settings table; the field `starting_gold` is in sections 7.2 and 13.3, the lobby's control in section 10.3, the remembered setting in section 12.11, the start of a match in R8.20 and the value a lobby starts at in section 12.4.

### 17.8 Status effects

**Moved by package 49.** Toxin and Incendiary Rounds now live in section 12.3 and their numbers in section 12.4, the rolls in sections 6.4 and R8.8 (creation and step 3), the unit's and the projectile's fields in section 6.5, the damage over time in section 6.6 step 4 and R8.11, the marks in sections 10.6 and 12.9, and worked examples 21 to 23 in section 8.13; where this section and those differ, they hold.
Package 53 moved the unit card's names, "Poison x3" and "Burning", to section 10.6, and added the Seeder's five techs, so the techs are 39.
Readings made in moving it, for treemom to confirm: 30% is 5,033,165 in 16,777,216, as written below; the poison's last damage, when its time reaches 0, is dealt with the stacks it had, which are cleared after it; a unit the hit killed, and a unit that dodged, get no roll, and so use no value of the generator; the rolls come straight after the hit's damage and slow, before the hit's splash, which changes nothing while no kind has both; `poison_by` and `burn_by` keep their value when the time has run out; each mark is twice the bar's height in width and height, just outside the outline at its end of the bar.
Readings made in moving it, confirmed by treemom: "maximum HP" is the unit's own effective maximum HP: that of its kind for its owner (R8.1) at the unit's level (R17.7), so a level 2 Sentinel with three stacks loses 132 each time (Q373, A168); a mark is drawn only when the health bar is (Q374), and she added that poison and burn reveal the bar as damage does, so the setting's middle choice is Impaired (A169; sections 10.6, 12.9 and 12.11).
A derived value moved with it: the largest legal round plan names 176 purchases with the two techs, at most 3 x 16 + 176 x 2 + 3 = 403 bytes, and 404 with the count of package 48's `levels` when the plan buys no pack level, so budget 9 of section 9.3 reads "a round plan is under 500 bytes", which leaves room for the Seeder's techs; each pack level a plan buys adds at most 5 bytes (Q371).

Two effects, each given by a tech (Q350, A152; treemom: "give rangers poison and skirmishers burn (as techs), with a chance on hit to apply the status. poison should deal %max hp damage, based on stacks. skirmisher chance should be low, like 30%, and ranger can be around 50%").
Their strengths and times are treemom's answer to Q356.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 33 | `toxin` | Toxin | behaviour | Ranger | Each unit its shot hits has a 50% chance to gain a stack of poison. |
| 34 | `incendiary_rounds` | Incendiary Rounds | behaviour | Skirmisher | Each hit has a 30% chance to set the unit burning. |

With Aftershock (tech 32) and the Seeder's five (section 17.9) section 12.3 has 39 techs; the Ranger has 7, the Skirmisher 4, the Echo 6, the Seeder 8.

- **R17.14 Applying.** A projectile gains the fields `poisons` and `burns` (`u8` each), 1 when its attacker's owner has Toxin, or Incendiary Rounds, for the attacker's kind.
  In R8.8 step 3, after a hit's damage and only if the unit hit is still alive: if `poisons`, make a roll of 8,388,608 in 16,777,216 (R6.25), and on success the unit's `poison_stacks` becomes min(5, stacks + 1), its `poison_ticks` 120 and its `poison_by` the attacker's ID; then if `burns`, make a roll of 5,033,165 in 16,777,216, and on success its `burn_ticks` becomes 90 and its `burn_by` the attacker's ID.
  The rolls are made in that order after any Evasion roll, and for each unit a passing shot hits (R17.3).
  Splash does not apply either effect.
- **R17.15 Damage over time.** Each unit gains `poison_stacks` (`u8`), `poison_ticks` (`u16`), `poison_by` (`u32`), `burn_ticks` (`u16`) and `burn_by` (`u32`), all 0 at the start of a battle.
  In step 4 of the tick, for every living unit in ID order, after its other timers:
  if `poison_ticks` is above 0 it decreases by 1; if it is then a multiple of 15, the unit takes (its maximum HP x `poison_stacks` / 100) from the unit `poison_by`, ignoring armour; when it reaches 0, `poison_stacks` becomes 0.
  Then, if the unit is still alive and `burn_ticks` is above 0, it decreases by 1; if it is then a multiple of 15, the unit takes 15 from the unit `burn_by`, ignoring armour.
  So a stack of poison removes 2% of maximum HP a second for 4 seconds from the newest stack (a Sentinel of 2,200 HP with five stacks loses 220 a second), and a burn 30 a second for 3 seconds; a new burn starts the time again and does not stack.
  The damage counts for the statistics and the experience of the unit named, alive or not, and a death goes to this tick's death list with that unit as the killer.
- **Look.** A poisoned unit shows a small downward triangle at the left end of its health bar and a burning one a small upward chevron at the right end, in the light marks colour, so neither relies on colour; the unit card of section 10.6 names them, as "Poison x3" and "Burning".

### 17.9 The Seeder and ground effects

**Moved by package 53.** The Seeder's rows now live in sections 12.1 to 12.3 and 12.13, the levels of Wide Canisters and Lingering Ground in R8.1, its numbers in section 12.4, its category in R8.33, the pick of its random target in section 6.4 and R17.17 in section 8.5, the grounds, the three unit fields and the kind and tech ranges in sections 6.5, 6.6 and 7.2, R17.18 to R17.21 in section 8.6, with their marks in R8.3 to R8.5, R8.7, R8.10, R8.11, R8.14 and R8.15, its look in section 12.9, the unit card's status names in section 10.6, the dash for its damage in sections 10.5 and 10.15, its role in section 10.4 and its guide text in section 10.15; where this section and those differ, they hold.
The text below stays as the record.
The harness's reference army for the `techs` suite, the last line of this section, is package 52's with the rest of the harness (section 17.13); it is the `melee` army of section 13.5.
Readings made in moving it, for treemom to confirm:
- The grounds act on a unit in the same pass of step 4 as its poison and burn, straight after them, and only if it is still alive; the frost part runs only if the fire has not killed it.
- The Draft/ban screen's detail line shows the Seeder's damage as a dash, "Damage -", as the info box, the shop's stat block and the Units guide do, where this section named only those three (section 10.4; a reading made by package 52).
- The list C is made when the list of attackers is made, so a unit of C that died earlier in the step can still be picked, and its canister lands where it lies.
- A ground created in step 6 is counted in step 7 of the same tick, so a canister with a `delay` of 1 lies from the next tick.
- An `Attacked` event is emitted for each canister; a ground has no event of its own, as `render` draws grounds from the state's list.
- A frozen unit's speed is 0 for the tick, also with Unstoppable; its `slow_ticks` and its holding counter (R8.6) run on, and it chooses targets.
- Own-team ground damage includes a Seeder standing on its own ground; a death by it joins the death list with the Seeder as killer, so Death Throes and Expendable of the victim follow, and nothing else is credited.
- A ground's fire and the burn of Incendiary Rounds are separate, and a unit under both takes both; the fire's 20 does not grow with the Seeder's level.
- The unit card reads "Burning" for the burn of Incendiary Rounds only; standing on burning ground shows on the ground itself.
- The card's status line is one line, "Poison x3 · Burning · Frozen", with only the statuses the unit has.
- A canister in flight is drawn from the ground's `delay` and the Seeder's place now, as the state keeps no starting point; the frozen ring's radius (5/4 of the unit's) and the ground's drifting lines are `render`'s choices.
- The Seeder's role on the Draft/ban screen reads "Support, canister, splash", from the same data as every kind's.
- The largest legal round plan names 194 purchases with the Seeder's eighteen (three levels each of Range, Armour, Hardened Frame, Wide Canisters and Lingering Ground, and three single techs): at most 3 x 16 + 194 x 2 + 3 = 439 bytes, and 440 with the count of `levels` when the plan buys no pack level, so budget 9 of section 9.3 stays "under 500 bytes" (Q371's default).

A fifteenth kind (Q357 to Q359, A159), which deals no damage itself: it lobs canisters that leave an effect on the ground.
treemom: "the goal was to create ground "domain" effects (Such as burning ground that does constant damage to anything standing on top of it, or freezing ground that slows and then periodically freezes units inside of it, etc)"; and on the kind: "give the AOE techs to this unit, instead of Artillery. this unit should shoot at a random enemy in range, rather than just specifically the closest one. give it a tech that allows it to fire a second canister at a second target during each launch."
"Seeder" is a working name; treemom may change it in this section's pull request or later, and only the text table and this section change with it.
The Artillery keeps Slow Shells and gains no ground tech.

It stands in the middle of an army, not at its back (treemom: "i think this should be a mid-line unit, not a long long backliner. it should die before things like ranged carries."): its range of 220 lies between the Striker's 160 and the Echo's 280 and the Ranger's 300, so it must stand in front of them to reach.
Since A214 the Echo's range is 200, under the Seeder's; the Ranger's 300 is still over it.

Its row of section 12.1 (the damage, speeds, radius and ground radius are first numbers):

| Kind | HP | Damage | Range | Min range | Attacks/s | Projectile | Projectile speed | Move speed | Radius | Armour | Splash radius | Barrier radius | Barrier HP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Seeder | 900 | 0 | 220 | 0 | 0.25 | canister | 250 | 70 | 12 | 0 | 40 | 0 | 0 |

Its attacks per second of 0.25 is one launch every 120 ticks, 4 seconds; its splash radius is the radius of the ground a canister lays.
Its HP, its rate and its ground's time are treemom's, after seeing it beside the other packs of 200 gold: "lets go with 800 for now, and lengthen the firing time by 1s", then "lets do 900. seeder base duration should be 2s, with a 4s cooldown".
A pack then has 1,800 HP, as much as the Strikers', and a Seeder survives one Sniper shot of 800.
A ground lies for 2 of the 4 seconds between launches, so one Seeder keeps ground down half the time, and all the time with the first level of Lingering Ground.

Its row of section 12.2:

| Pack | Kind | Rows | Columns | Size | Cost | Tier | Unit value | Spacing | Width | Height |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Seeders | Seeder | 1 | 2 | 2 | 200 | 2 | 100 | 30 | 54 | 24 |

Its techs, eight: Range, Armour, Hardened Frame, and five of its own (treemom, asked whether it has techs for radius and duration: "yes, add those techs").
Range and Hardened Frame gain the Seeder in their "Applies to" column.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 35 | `incendiary_canisters` | Incendiary Canisters | behaviour | Seeder | Its ground burns: a unit standing on it loses 40 HP a second, ignoring armour. |
| 36 | `cryo_canisters` | Cryo Canisters | behaviour | Seeder | Its ground freezes: a unit that has stood on it for 1.5 seconds is frozen for 0.75 seconds. |
| 37 | `twin_launch` | Twin Launch | behaviour | Seeder | Each launch fires a second canister at a second enemy in range. |
| 38 | `wide_canisters` | Wide Canisters | stat | Seeder | Splash radius +10, so its ground is wider. |
| 39 | `lingering_ground` | Lingering Ground | behaviour | Seeder | Its ground lasts 2 seconds longer. |

Wide Canisters and Lingering Ground have three levels (R17.12): Wide Canisters adds 10 to the splash radius, then 5 and 5; Lingering Ground adds 60 ticks to a ground's time, then 30 and 30, so a ground lasts 2, 4, 5 or 6 seconds.
Lingering Ground is a behaviour tech with levels, the one exception to R17.12's rule that only the techs that change a stat have them: the time a ground lasts is not a stat of section 12.1.

- **R17.17 The launch.** A Seeder moves and holds a target as every unit does (R8.3, R8.4).
  It is in the list of attackers of R8.11 when its `cooldown` is 0 or below and the list C is not empty: C is every living enemy at a distance from it of at least its minimum range and at most its attack range, to which it has line of sight (R8.13), in ID order; its own target need not be in C.
  Its attack spends the cooldown as sub-step 1 says, then picks one unit of C at random: index (next value of the battle's generator, R6.24) % (the length of C) (treemom: "a random enemy in range, rather than just specifically the closest one").
  A canister is created for that unit.
  With Twin Launch, if C holds another unit, a second is picked the same way from C without the first, and a second canister is created for it.
  A Seeder's attack damages nothing, so sub-steps 2 to 4 of R8.11 do not apply to it.
  This is the second use of the generator after the Evasion roll (R6.22), and the status rolls of R17.14 are the third.
- **R17.18 Canisters and grounds.** A canister is not a projectile of R8.8: nothing stops it and it hits nothing on its way.
  It is created as a ground, an item of a list of the battle state after the delayed blasts, in the order created: `team` (`u8`), `attacker` (`u32`, the Seeder), `pos` (2 x `Fx`: the position of the unit picked, as it is when the canister is created), `radius` (`Fx`: the Seeder's splash radius), `delay` (`u16`: the distance from the Seeder to `pos` divided by its projectile speed per tick, rounded up, at least 1), `ticks_left` (`u16`: 60, plus 60 for the first level of Lingering Ground its owner has and 30 for each further level), `burns` and `freezes` (`u8` each: 1 when the Seeder's owner has Incendiary Canisters, or Cryo Canisters).
  At the end of step 7 of the tick, after the delayed blasts, for each ground in list order: if `delay` is above 0 it decreases by 1, and the ground lies from the tick after it reaches 0; otherwise `ticks_left` decreases by 1 and at 0 the ground is removed.
  A ground that lies acts on every living unit whose centre is within `radius` of `pos`, whichever team it is on, its owner's units included (Q357; treemom: "anything standing on top of it").
  Every ground slows, with or without a tech, as the first effect of R17.19 says (Q360: treemom chose "Slowing ground from the start"); the two ground techs each add an effect to it.
  Grounds do not keep a battle from ending (R8.15).
- **R17.19 Standing on ground.** Each unit gains `fire_ticks`, `frost_ticks` and `frozen_ticks` (`u16` each), 0 at the start of a battle.
  In step 4 of the tick, for every living unit u in ID order, after the damage over time of R17.15, with G the grounds that lie and hold u, in list order:
  1. **Slow.** If G is not empty, u's `slow_ticks` becomes at least 2, so u moves at half speed while it stands there and for a tick after (R8.5; Unstoppable ignores it as any slow).
  2. **Fire.** If a ground of G has `burns`: `fire_ticks` increases by 1, and when it reaches 15 it becomes 0 and u takes 20 from the `attacker` of the first such ground, ignoring armour.
     Otherwise `fire_ticks` becomes 0.
     Standing in two burning grounds is the same as standing in one.
  3. **Frost.** If `frozen_ticks` is above 0 it decreases by 1.
     Otherwise, if a ground of G has `freezes`: `frost_ticks` increases by 1, and when it reaches 45 it becomes 0 and `frozen_ticks` becomes 22 (treemom: "freeze can occur after 1.5 seconds, and lasts .75 seconds"; 0.75 seconds is 22.5 ticks, and treemom chose 22).
     Otherwise `frost_ticks` becomes 0.
- **The last tick counts (treemom: "2s of ground time would cause the 1s freeze at the end, as the final tick should still reach the frozen status").** A ground with `ticks_left` = n is seen by step 4 in exactly n ticks, the last of them the tick at whose end it is removed, so a unit that stands on it for its whole time has its counters raised n times.
  A count that needs as many ticks as the ground lasts is therefore reached on the ground's last tick: a burning ground of 60 ticks deals its fourth 20 on that tick, and a freeze that needed 60 ticks of standing would begin on it.
  `frozen_ticks` and its count-down do not need the ground, so a freeze that begins on a ground's last tick runs its full time after the ground is gone.
- **R17.20 Frozen.** A unit whose `frozen_ticks` is above 0 does not move in step 3 (separation and walls still move it), is not in the list of attackers of R8.11, launches no canister and intercepts no rocket; its timers run, it can be targeted and damaged, and its barrier still absorbs.
- **R17.21 Damage to one's own side.** When a unit takes ground damage from a unit of its own team, the amount removed counts for the victim's `damage_soaked` only: the Seeder's `damage_dealt` and `kills` do not change, it is not added to the victim's `damagers`, and a death by it gives no experience to anyone (R17.8, with w = 0) and is not an enemy's kill for Scavenge.
  Ground damage to an enemy counts as any damage does.
- **Look (section 12.9).** The Seeder is a semicircle, its flat side at the back.
  A canister in flight is a square 4 across that travels from the Seeder to `pos` over its `delay`.
  A ground is a disc outlined in its team's colour: a plain outline when it only slows, crossed by diagonal lines when it burns, dotted when it freezes, both when both, so the kinds of ground do not rely on colour; with reduced motion its lines do not move.
  A frozen unit is drawn with a ring around it in the light marks colour, and the unit card of section 10.6 reads "Frozen".
- **The Units guide (section 10.15):** summary "Lays ground that slows, burns or freezes; deals no damage itself."; how it is played: "It fights from the middle of your army, ahead of your long-range units and behind your front line. Its ground acts on everyone standing in it, your own units too, so mind where your melee fights."
  The shop's stat block and the info box show its damage as a dash.
- **The AI (R8.33).** The Seeder's category is support.
- The harness's `techs` suite (section 13.5) needs a reference army in which ground matters: package 53 adds one, a slow melee army.

### 17.10 Screens

Decision A153, from Q352 and two items of B0.13 that needed no question.

**Moved by package 50.** The info box (UI16) now lives in section 10.5: its place, contents, icons, keys, and what it shows for another player's pack and for several packs; the shop's stat block with the same icons and grid in section 10.5; the unit card's level and pack line in section 10.6; sections 10.1, 10.12, 10.13, 10.15 and 11 name the box where they named the selected-pack panel.
Where this section and those differ, they hold.
treemom approved the picture of 2026-12-16: "smaller info box looks great. Love it."
Readings made in moving it, answered by treemom (decisions A168 and A171):
- "Lv N" was written as words and a number only, without the picture's row of diamonds; she asked for the diamonds (Q378), and section 10.5 has them.
- Confirmed (Q378): a changed stat's base value is the bare number in small muted text, as the picture draws it, without the word "base" the panel had.
- Confirmed (Q378): a level's cost on the button is a bare number, as "Level up · 200", and a tile's cost too; the card writes "N gold".
- Confirmed (Q381): a tech's card shows the effect text of the level it names: the next level to buy, or the level reached once nothing more can be bought, as for every tile of another player's pack.
- Confirmed (Q379): the Units guide (section 10.15) keeps its stats as lines with names; the icons are for the info box and the shop's stat block.

Readings made in moving it, for treemom to confirm:
- The name in the box is the kind's, as the panel had it ("Striker"), and the count is written "x3".
- A stat's icon shows its name as a tooltip on hover and carries it as its label; the icons are not stops for the keyboard, since Tab enters the box at Level up and the arrow keys move between the tiles.
- Level up and the tiles are one group: Left and Right step through Level up, then the tiles in table order, also across the rows; the box starts at Level up each time the selection changes.
- The level, the experience and the stats of an own pack count the levels bought this round, as they count this round's techs (Q139): after a Level up the box shows the next level and the experience left.
- A tile's level reached stands in its lower left corner, the cost in its lower right.
- A stat tech that changes two stats shows the icon of the first: Fortify the heart, Barrier the ring, Fortress Mode the ring with a bar.
- Another player's pack with no techs has no "Techs" heading.
- A pack that cannot level and whose owner also lacks the gold says "Not enough XP".
- The unit card's pack line counts the match total as the match so far plus this round's battle so far, and the level it shows is the unit's own, so a Chaff spawned by Scavenge shows "Lv 1".

Readings of A169 to A172, made in building treemom's answers of 2026-12-20, for her to confirm:
- The diamonds are one filled diamond per level, in the text colour, up to level 5; from level 6 the box shows "Lv N" alone. The picture drew three, one filled and two empty, which would read as a highest level of 3, and there is none.
- DPS is damage x attacks per second of the stats shown, with one decimal (up to three since A258, section 10.5), for every kind; it counts no splash, pass-through, second blast, behaviour tech, rage, poison or burn. It carries the letters "DPS" where an icon would stand.
- The stats change their order so that DPS stands next to damage and attacks per second: those three are the first row of the grid, then HP, armour and move speed, then range and the rest; the Units guide lists HP, damage, attacks per second, DPS, then range.
- DPS and projectile speed are in the shop's stat block and the Units guide too, since the three share one list of stats; the unit card of the Battle screen lists no stats and gains nothing.
- A level's gains show also while Level up is faded, and stand where a stat's base value stands; after a level is bought they stay hidden until the pointer or the focus has left Level up and come back.
- A melee kind has no projectile speed row, as a kind without splash has no splash row.
- The Health bars choices are listed "Never", "Impaired", "Always", in her order; the settings file keeps the value `damaged` for Impaired, so its `version` does not rise.

**Targets before battle (UI17).** treemom: "Aiming lines look good too. Put an arrow at the end, to indicate the directionality of the information".
Package 51 moved its rules into the sections they belong to: R17.16 First targets to section 8.3, the facing to section 12.9, and the focus lines to section 10.5.

### 17.11 Protocol, files and tools

- **Protocol version 4 (R7.2).** `kind` fields allow 0 to 14 and `tech` fields 1 to 39, which packages 46 and 53 widen with their kinds.
  Moved by package 48: the version, the `RoundPlan`'s `levels` after `techs` and the lobby settings' `starting_gold` (`u16`, after `longest_battle_s`) are in sections 4.4 and 7.2.
- **The match file (section 13.3)** carries the new setting and the new plan field (moved by package 48: section 13.3); a file of an earlier game version is listed as section 10.16 says.
- **The mismatch report (section 13.4)** holds the battle state with its new fields.
- **Events (section 13.2).** `plan_invalid` has the reason `level` (moved by package 48: section 13.2).
- **The battle state (section 6.5)** (package 53 moved the three ground fields of a unit, as fields 30 to 32, and the grounds, to section 6.5) gains, in digest order: per unit, after `kills`: `level`, `xp_earned`, `damagers` (its length as `u32`, then the IDs), `poison_stacks`, `poison_ticks`, `poison_by`, `burn_ticks`, `burn_by`, `fire_ticks`, `frost_ticks`, `frozen_ticks`; per projectile, after `tested`: `poisons`, `burns` (the poison and burn fields done by package 49: section 6.5); the delayed blasts after the projectiles, then the grounds (R17.18); the tech levels in place of the tech masks (done by package 47: section 6.5).
  Package 48 moved `level`, `xp_earned` and `damagers` to section 6.5 as fields 22 to 24, before package 49's five (25 to 29).
  The test of HR9 covers them.
- **The game version** is raised before any build with a package of this section reaches players (`context/releases/README.md`).
- **The harness (section 13.5), the golden scenario (section 13.8) and the benchmark (section 9.3).**
  Moved by package 52: the Echo's and the Seeder's line, a pack's level and flank in a suite file, the counter suite's new checks and `mech-harness xp` are in section 13.5, `third-1` in section 13.8 and the benchmark's sentence in section 9.3; where this section and those differ, they hold.
  The text below stays as the record.
  Readings made in moving it, for treemom to confirm:
  - A pack with a level or on the flank is written as an object, `{"kind": "Berserker", "count": 3, "flank": true}`, beside the pair `["Berserker", 3]`; a level is 1 to 9.
  - A levelled pack costs its pack's cost once per level in a side's gold, and its units are worth their value once per level, so a level 2 army at full HP has lost nothing.
  - The flank is a row at the front line's depth on the side of larger y, 300 beyond the furthest any line of the side reaches towards larger y; every flank pack of a side stands on the same side.
  - A pack on the flank with no valid place is an error with status 1, where a pack of a line that finds none is still left out, as before this package.
  - The `techs` suite's fourth reference army, `melee`, is 2 packs of Sentinels and 3 of Bruisers; `techs` still measures only the first level of a tech.
  - `mixes` draws its random armies from all 15 kinds, so its pairs are not those of the runs before this package.
  - `xp` writes the kind as the event log does, lists the packs of a player who is out, and counts a round when one of its attempts is verified.
  - `third-1`'s 4,000 gold is 3,800 of packs and one level of 200; its techs and their levels cost nothing; it is built by the harness, as `rr8-1` is, and listed after it.
  - `third-1` has a stat tech above level 1 on two kinds (Armour at level 3, Range at level 2) and both of the Seeder's techs with levels above level 1, so that the golden digests cover the levels of R8.1.
  - A golden scenario that `main` does not list is not compared, so that a branch can add one without saying it changes the simulation.
  - `mech-harness play` gains `--starting-gold`, which this section did not ask for: without it no AI match could be played at another Starting gold than 100, and `xp` is easier to check on a match in which packs level early.
  - `balance` places the Echo in the back line with the Ranger and the Seeder in the middle line with the Striker; a pack in a suite file may carry `"level": N`.
  - The counter suite gains: `echo-v-chaff` (2 Sentinel packs and 3 Echo packs against 2 Sentinel packs and 6 Chaff packs) and `echo-v-skirmisher` (the same with Skirmishers), each needing the Echo side to win at least 65%; `striker-v-echo`, `dragoon-v-echo` and `berserker-v-echo` (3 packs against 3 Echo packs), each needing the first side to win at least 65% while losing at least 15% of its value.
  - A pack in a suite file may stand on a flank, beside the lines; the counter `berserker-v-artillery` places its Berserkers there (Q369, A167), as a player rushing Artillery does.
    Since treemom's answer to Q405 (A185) they stand in the middle line; section 13.5 holds.
  - `mech-harness xp FILE` replays a match file and prints, for each round that counted and each placed pack, one line `xp ROUND SLOT PACK KIND LEVEL XP THRESHOLD` with the values after that round's battle, in slot and purchase order; PACK is the pack's first unit ID.
    Its output is the same on every run.
- **Golden scenarios (section 13.8)** gain `third-1`: a duel of 4,000 gold a side that fields Echoes with Aftershock, Rangers with Toxin and Pierce, Skirmishers with Incendiary Rounds, a Sniper, Seeders with all five of their own techs, and one level 2 pack on each side.
- **The benchmark (section 9.3)** keeps budgets 1 to 4 and 10 with the new fields.

### 17.12 Acceptance criteria

Their mark is "Third", the third milestone.

| # | Mark | Criterion | Covers |
| --- | --- | --- | --- |
| AC85 | Third | The data tables hold the rows of sections 17.1 and 17.4, the Echo's as in section 12.1 (section 18.2, A212; AC107), and a test works the breakpoint table of 17.1 from them: each attacker kills a Chaff of 110 and of 132 HP in the stated number of hits, with splash at 70% where the attack is melee. | UN21, UN25 |
| AC86 | Third | A Sniper's attack removes its damage from its target in the tick it fires, with a unit of the target's team standing between them untouched; with a barrier on the line the barrier loses that much and the target nothing. | UN24 |
| AC87 | Third | A Ranger's shot fired along a line of four enemy units deals 185 and 129.5 without Pierce and 185, 129.5, 90.65 and 63.455 with it. | UN24 |
| AC88 | Third | An Echo's pulse that hits one of a group damages every enemy within its splash radius and no other; with Aftershock the same units still within the radius 30 ticks later take the second blast; an Interceptor in range does not shoot the pulse down. | UN21 |
| AC89 | Third | The worked example of section 17.5 holds in a test: the shares of the kill, the pack's `xp` after the battle, the level bought, the gold taken, the next threshold, and the level 2 units' HP, damage and armour. | UN22 |
| AC90 | Third | A plan that levels a pack without the `xp`, or a pack of this round, is rejected with reason `level` on every client; a levelled pack's survivors take the same life points as at level 1. | UN22 |
| AC91 | Third | Each tech of R17.12 can be bought three times and no more, at 200, 400 and 600 when bought alone for a kind, and the kind's stats after each level are those of its table worked by hand; a behaviour tech is refused a second time. | UN23 |
| AC92 | Third | With seeds chosen by hand from R6.24, a Ranger's hit with Toxin adds a stack on a successful roll and none on a failed one; a unit with three stacks loses 3% of its maximum HP each 15 ticks; a burning unit loses 15 each 15 ticks for 90 ticks; a kill by either credits the unit that applied it. | UN24 |
| AC93 | Third | With Starting gold at 100, every client gives each player 300 gold in round 1, and the match file replays to the same digests. | UN25 |
| AC94 | Third | For a Build screen state with enemy packs known, the first targets of R17.16 equal the targets the battle's units hold after its first tick when the enemy adds no pack; each unit is drawn facing its target. | UI17 |
| AC95 | Playtest | The info box in the lower right corner shows a pack's level with its diamonds, experience, stats with icons, DPS and projectile speed among them, damage and kills and its techs as tiles; while Level up is hovered or focused each stat a level raises shows its gain as "+N"; a level and a tech level can be bought from it with the mouse and with the keyboard; an opponent's pack shows their techs; a selected pack draws arrowed lines to the packs it aims at. | UI16, UI17 |
| AC96 | Third | `mech-harness balance` passes the counter checks of sections 13.5 and 17.11, three of them as changed by A185, and its reports before and after the milestone's numbers are in package 52's pull request. | UN21, UN25 |
| AC97 | Third | A Seeder's canister lands where its target stood when it was fired and lays ground for 60 ticks, 120 with Lingering Ground, within 40 of that point, 50 with Wide Canisters: a unit of either team standing in it moves at half speed; with Incendiary Canisters it loses 20 each 15 ticks it stands there, in one disc or in two; with Cryo Canisters it is frozen for 22 ticks after each 45 ticks it stands there, and neither moves nor attacks while frozen. The Seeder earns no experience and no kill from its own team's units. A unit that stands on a burning ground of 60 ticks for all of its time loses 80, the last 20 on the ground's last tick; a unit whose 45th tick of standing on freezing ground is that ground's last tick is frozen for the full 22 ticks after the ground is gone. | UN26 |
| AC98 | Third | With seeds chosen by hand from R6.24, a Seeder with three enemies in range fires at the one the draw names, not the nearest; with Twin Launch it fires a second canister at another of them, and one canister when only one enemy is in range. | UN26 |
| AC99 | Playtest | In an online lobby a joiner types a new name in its own seat and presses Enter: the host and every other player see it in the seat list and in chat, nobody's READY changes, and after leaving, the main menu's Display name field holds it; the host does the same; against the AI the seat's name changes. | UI20, NE5 |

### 17.13 Build plan

The third milestone is built as packages 45 to 53, on the rules of section 15.6 and of "Parallel branches" in `context/setup.md`.
Every package but 50 and 51 changes the simulation, and says so in its work file.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 45 | The changed numbers, melee splash, the Sniper's instant shot, the Ranger's pass-through shot | `sim`, `render` | 8.5, 8.6, 12.1, 12.3, 17.1 to 17.3 | none | Standard |
| 46 | The Echo: the fourteenth kind in every table, its pack, the pulse, Aftershock, its look and its guide text | `sim`, `ai`, `render`, `ui`, `protocol` | 6.5, 8.6, 10.15, 12.1 to 12.3, 12.9, 17.4 | 45 | Deep |
| 47 | Tech levels: the tech levels in the state, plan checking, the level table, the AI's tech rule | `sim`, `session`, `ai` | 6.5, 8.1, 8.9, 12.3, 17.6 | 45 | Standard |
| 48 | Levels and experience, starting gold, protocol version 4, the match file | `sim`, `session`, `protocol`, `ai` | 4.4, 6.5, 7.2, 8.8, 8.9, 13.3, 17.5, 17.7, 17.11 | 46, 47 | Deep |
| 49 | Poison and Burn | `sim`, `render` | 6.4, 8.6, 17.8 | 46, 47 | Standard |
| 50 | The info box, the icons, the shop's stat block, the battle card, an opponent's techs | `ui`, `game` | 10.5, 10.6, 11, 17.10 | 48 | Standard |
| 51 | First targets, facing and focus lines | `sim`, `ui`, `render`, `game` | 8.3, 8.8, 12.9, 17.10 | none | Standard |
| 52 | Harness: the Echo's and the Seeder's line, pack levels in suites, the new counter checks, `xp`, the golden scenario; the balance measurement of every first number, with a page for treemom where a number misses its target; the patch notes and the review | `harness`, `bench`, repository | 9.3, 13.5, 13.8, 17.11, 17.12 | 48, 49, 50, 51, 53 | Deep |
| 53 | The Seeder and ground effects: the fifteenth kind, canisters, the grounds, its random target, its five techs, its look and guide text | `sim`, `ai`, `render`, `ui` | 6.4, 6.5, 8.3, 8.5, 12.1 to 12.3, 12.9, 17.9 | 48, 49 | Deep |

Packages 45 and 51 run side by side; then 46 and 47; then 48 and 49; then 50 and 53; then 52.
So that the pairs do not meet in one file:

| Package | Owns |
| --- | --- |
| 45 | the changed rows of `data/units.rs` and `data/techs.rs`, the attack and projectile rules |
| 46 | new rows and the kind list in `data/`, the delayed blasts |
| 47 | the tech levels in the state and in `stats`, plan checking of techs |
| 48 | the unit fields `level`, `xp_earned` and `damagers`, the match state, the plan's `levels`, the lobby setting |
| 49 | the status fields of units and projectiles, step 4's damage over time |
| 51 | the first-targets function, in a file of its own, and the Build screen's drawing of facing and lines |
| 53 | the Seeder's rows in `data/`, the grounds and the canister rule, in files of their own; in `ui` only the guide text and the unit card's status names |

Packages 48 and 49 both add fields to the unit and to the digest, one field per line, each after the other's place as section 17.11 orders them; the second to merge merges `main` first.

## 18. The fourth milestone: playtest 3

This section belongs to the **fourth milestone**, which treemom opened on 2026-12-21 with her list after the third playtest (brief B0.19, B0.20).
It is not built until it is merged.
It is written from her answers to Q426 to Q438 of 2026-12-21 (A192 to A201), each named where it applies; everything outside this section that it does not change holds as written.

**How this section meets the rest of the spec.** As in section 17: sections 4 to 13 describe the game as it is built, and each package of section 18.13 moves the rules and numbers it builds from this section into the sections they belong to, in its own pull request, in a commit before its code.
Until a package has done so, this section is the law for what it changes, and the older text is the law for the game as built.

**What is not here.** Two items of her list, the level-up arrow and the level diamonds that did not show in 0.6.0, were repaired ahead of this milestone and released as 0.6.1 (A188, A189).
Section 18.5 builds on that label.

**Moved by package 54.** R18.1 (section 18.1) now lives in section 10.5, in the state "Locked in" and in the sentences of its contents that section 18.1 names, and in section 12.10; R18.10 and R18.11 (section 18.7) in section 10.1 under "Times" and "The timer alert", with their places in sections 10.4 and 10.5; the info box's part of R18.6, no round in its first line or in its list for several packs, in section 10.5; the key `timer_alert` and its rows of section 18.11 in sections 10.9 and 12.11; with the readings package 54 made while building them (P54.1 to P54.6).
Where this section and those differ, they hold.
The pack's label, with its round mark, and the key `pack_names` are moved by package 57 (section 18.5); the key `tutorial_seen` is not moved: it is package 61's.
AC106 and AC112 stay in section 18.12.

**Moved by package 61.** R18.20 to R18.24 (section 18.10) now live in section 10.2 (the button Tutorial and the offer line), in the new section 10.17 (the match, the coach and its steps, fourteen since treemom's word of 2026-12-22 in place of R18.23's twelve), in sections 10.5 (the coach's stop in the Tab order) and 10.8 (Game over), with the flow of section 10.1; the key `tutorial_seen` and its rows of section 18.11 in section 12.11, whatever the note above says of that key; with the readings package 61 made while building them (P61.1 to P61.18).
Where this section and those differ, they hold.
The table of R18.23 below is the twelve steps as first specified: the player now buys Chaff, three steps are checklists of controls, a step shows a pack's arrow, and the battle's step names the speed buttons (brief B0.23).
Step 6's second ending, "a stat card was shown", is met in the frame after the info box shows a stat's card (section 10.5).
AC116 stays in section 18.12.

### 18.1 The Build screen after Lock in

Decision A192.
treemom: "allow players to hover units on board and in shop after locking in. all UI in build phase should exist in waiting phase, the player should just be barred from editing anything or spending money."

- **R18.1 Nothing leaves the screen at Lock in.** From Lock in until the battle starts, the Reveal wait included, the Build screen shows everything it shows while planning: the top bar, the shop with every item, the arena with every mark, circle and line, the toolbar, the info box and the chat panel.
  What changes is only that no edit can be made: no purchase, sale, move, rotation, undo, tech, level or lock.
- **Reading.** Everything that only shows works as while planning, and three older sentences go: section 10.5's that the shop's stat block "is not shown while locked in" and that the gains of a level "show only while planning", and section 12.10's limit of the wait to the camera and pack-stepping actions, which now leaves `build.toggle_grid` active too.
  What works: the shop's stat block for the item under the pointer or with focus; selecting any pack and reading its info box; a tech tile's card; the gains of a level while Level up is hovered or focused; the range circles of the selected and the hovered pack; focus lines; the marks of section 18.5, the level-up arrow among them; the Units guide; the grid toggle; the camera and chat.
- **Controls that edit.** Each shop item, tech tile and Level up, and Undo, Rotate and Sell, is drawn as a control that cannot be used (section 10.1), keeps its place, its tooltip and its stop in the Tab order, and can be focused.
  A click or Enter on one changes nothing and shows "Locked in" in place of the hint line for 5 seconds, as "Cannot buy" shows its reasons.
  A tech tile's card shows its cost and effect as while planning, without a second reason.
  Lock in itself reads "Locked in" and is disabled.
- **The banner** of section 10.5 is unchanged: online, "Waiting for the other player" (and section 16's forms); against the AI no waiting line.
- A plan locked in cannot be reopened; that is unchanged.

### 18.2 The Echo is one unit

**Moved by package 55.** The Echo's rows now live in sections 12.1 and 12.2, with their derived values in sections 12.13 and 12.14, its breakpoints in section 17.1, its guide text in section 10.15 and the counter suite's wording in section 13.5; where this section and those differ, they hold.
The tables and measurements below stay as the record of why the numbers were chosen.

treemom: "echoes 1 unit per pack, massively improve attack speed (66%), scale stats to be reasonable for 1 unit instead of 2".
Her choice of the three sets measured, Q426 (A193).
After package 55 measured that set she changed it: HP 1,800, damage 280 and splash radius 25 (A212); the last paragraph of this section has the measurement, and section 12.1 holds.
The "New" column below is her first set, A193's, kept as the record.

Its row of section 12.1:

| Kind | Stat | Old | New |
| --- | --- | --- | --- |
| Echo | HP | 700 | 1,600 |
| Echo | Damage | 160 | 240 |
| Echo | Attacks/s | 0.6 | 1.0 |
| Echo | Splash radius | 15 | 20 |

Its row of section 12.2:

| Pack | Kind | Rows | Columns | Size | Cost | Tier | Unit value | Spacing | Width | Height |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Echo | Echo | 1 | 1 | 1 | 200 | 2 | 200 | 30 | 24 | 24 |

- **R18.2** The pack is one Echo, and its name is "Echo", as the Sniper's pack is "Sniper".
  Its attacks per second of 1.0 is the old 0.6 raised by 66%, to the nearest tenth; its range, speeds, radius, armour, projectile and techs are unchanged.
  Its range of 280 became 200 later, by A214 (section 12.1).
  Its unit value of 200 follows from domain rule 6, so a surviving Echo takes 200 life points; as a pack of one it gives its pack's whole experience when it dies (R17.8).
- **The breakpoints of section 17.1.** The Echo's rows of the first table read 240 and, with High-Caliber, 276, and the second table's row "Bruiser, Echo | 160" splits, the Echo's reading 240; it still kills a Chaff of 110 and of 132 HP in one shot, aimed at or in its burst, and the table changes with this number.
  With A212's damage of 280 they read 280 and 280 x 23/20 = 322, and it still kills both in one shot.
- **The Units guide (section 10.15):** "it fires only three shots every five seconds" becomes "it fires once a second, at one target's worth of ground".
  With the numbers of A212 the sentence no longer held, so section 10.15 now says only "Fast units that reach it win." after its first sentence; the wording is ours, for treemom to confirm (`P55.5`).
  The wording is ours, for treemom to read in the package's pull request.
- **Measured** with `mech-harness balance` on `main` at `0e0149e`, counter suite and `mixes` with 300 seeds at 2,000 gold and 150 at 4,000, the worth per 100 gold: today's pair -4.3 and -3.8; one Echo of 1,400 HP, 160 damage and radius 15: -4.2 and -4.1; 1,400 HP, 200 damage, radius 15: -3.5 and -3.3; 1,600 HP, 240 damage, radius 20: -2.7 and -3.4.
  Each set passed the Echo's five counter checks, with three packs of one Echo where the suite had three of two; the suite as a whole stayed at 20 of 21 bands.
  The Echo stays below the band of -2.0 to 2.0; package 55 measures her set again with 1,000 seeds and puts a miss to treemom, as package 52 did.
- **Changed by treemom (A212).** Package 55 measured the set of A193 with `mixes` at 1,000 seeds at 2,000 gold and 500 at 4,000: -3.0 and -2.1 per 100 gold, below the band (`main`'s pair: -4.1 and -2.5).
  On the package's question about the numbers she picked "1,800 HP, 280 damage, radius 25"; attacks per second stay 1.0 and the range 280.
  The range became 200 after that choice, by A214; the measurements of this paragraph are at 280.
  That set measures -1.4 and -1.3, inside the band.
  The counter suite, 20 seeds, holds 20 of 21 bands with it, `melee-v-shield` missing as before, and the Echo's five checks pass: `echo-v-chaff` wins 100% losing 7%, `echo-v-skirmisher` 100% and 13%, `striker-v-echo` 94% with the Strikers losing 78%, `dragoon-v-echo` 100% and 39%, `berserker-v-echo` 100% and 42%.

### 18.3 The Sentinel's Chaff Bay

**Moved by package 55.** The tech's row now lives in section 12.3, its rule in R8.10 (section 8.7) with its count in section 12.4, its offsets in section 12.7, the 40 tech levels in section 6.5, the range of a `tech` field in section 7.2, the largest round plan and `duel-2000` in section 9.3, its suite file in section 13.5 and its golden scenario, `kinds-striker-vs-sentinel`, in section 13.8; where this section and those differ, they hold.
Confirmed by treemom on the package's page (A213): "whatever killed it" includes Death Throes, which Scavenge leaves out ("Every death"); the count stays 5 ("Keep 5"); the name stays ("Keep Chaff Bay").
Readings made in the move, for treemom to confirm: the 5 stands in the constants of section 12.4, as Scavenge's counts do; the measurement with levelled packs is a suite file of its own, `chaff-bay.json`, beside the `techs` suite's rows; `ffa-5000` has no techs (section 9.3 and the code), so the sentence below that its players own Chaff Bay did not hold, and budget 3 does not see the spawn.
Each of these has its row in `context/open-questions/P55.md`.
The text below stays as the record.

treemom (B0.20): "give sentinels a tech that makes them explode into crawlers when they die".
Her answer to Q427 (A194): "let's try something crazy like, based on max hp. so crawlers spawned would scale with levels and other HP techs. let's start with 5 at base hp, and scale a rounded-down proportion of that equivalent to max HP".
The crawlers are Chaff, as Scavenge spawns them, which she did not change.
"Chaff Bay" was a working name; treemom kept it (A213).

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 40 | `chaff_bay` | Chaff Bay | behaviour | Sentinel | When it dies, Chaff appear where it stood: 5, and more the higher its maximum HP. |

Section 12.3 then has 40 techs, the Sentinel 6, and a `tech` field allows 1 to 40.

- **R18.3 (R8.10, a fourth kill effect, after Scavenge).** When v is a Sentinel whose owner has Chaff Bay, whatever killed it: n new Chaff appear for v's owner, n being the whole part of 5 x (v's maximum HP) / 2,200.
  v's maximum HP is its own effective one, with its owner's techs and its level (R8.1, R17.7); 2,200 is the Sentinel's HP of section 12.1, the number this rule is tied to, so a change to it changes this rule's with it.
  So a Sentinel of level 1 leaves 5 Chaff, of level 2 (4,400 HP) 10, of level 3 (6,600 HP) 15, and a tech that raised a Sentinel's maximum HP would raise the count the same way; none exists today.
  In raw values n is (maximum HP as `Fx` x 5) divided by the raw value of 2,200, the remainder dropped; no rounding rule of R6.10 is needed.
  The i-th Chaff, i from 1, appears at v's position plus offset number ((i - 1) mod 20) + 1 of the table below, then moved as Scavenge moves a new position; from the 21st on they start on places already used, and the separation of R8.4 moves them apart in the ticks that follow.
  Each is created as Scavenge creates a Chaff, with v's `owner`, `team` and `pack_id`, the owner's effective Chaff stats, and level 1, whatever v's level.
  They are living units from that moment: they count for R8.15, so a team whose last unit was that Sentinel is not yet destroyed; a survivor counts as a Chaff for life points and for a free-for-all's points (unit value 5); its damage and kills count for the Sentinel's pack, and so does the experience it earns.
  A Chaff spawned by Chaff Bay that makes a kill spawns more only if its owner has Scavenge, as any Chaff.
- **Offsets (section 12.7),** raw `Fx` pairs, a ring of 8 at distance 10 and then a ring of 12 at distance 20, each ordered so that the first few lie on opposite sides:

  | # | Offset | # | Offset | # | Offset | # | Offset |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | 1 | (655,360, 0) | 6 | (-463,410, -463,410) | 11 | (0, 1,310,720) | 16 | (655,360, -1,135,117) |
  | 2 | (-655,360, 0) | 7 | (-463,410, 463,410) | 12 | (0, -1,310,720) | 17 | (655,360, 1,135,117) |
  | 3 | (0, 655,360) | 8 | (463,410, -463,410) | 13 | (1,135,117, 655,360) | 18 | (-655,360, -1,135,117) |
  | 4 | (0, -655,360) | 9 | (1,310,720, 0) | 14 | (-1,135,117, -655,360) | 19 | (-1,135,117, 655,360) |
  | 5 | (463,410, 463,410) | 10 | (-1,310,720, 0) | 15 | (-655,360, 1,135,117) | 20 | (1,135,117, -655,360) |

  463,410 is 10 / √2 = 7.07106781 as a raw value, and 1,135,117 is 20 x √3 / 2 = 17.3205081.
- **Look.** The `Spawned` events draw as Scavenge's do.
- **The AI.** It buys Chaff Bay as it buys any behaviour tech.
- **The largest round plan** names 195 purchases with it: with the five packs a host can allow (section 4.4) at most 5 x 16 + 195 x 2 + 4 = 474 bytes, the three counts and one more byte included, so budget 9 of section 9.3 stays "under 500 bytes".
- **The battle state (section 6.5).** The tech levels of a kind become 40 `u8`, so the state's bytes and every golden digest change; AC12's "the 39 techs" reads 40.
- **Golden scenarios and the benchmark (sections 13.8 and 9.3).** One small scenario gains a player who owns Chaff Bay and loses a Sentinel, so the spawn is seen to fire; package 55 names it.
  `duel-2000` and `ffa-5000`, whose players own every tech, own Chaff Bay too: each Sentinel that dies there leaves 5 Chaff, package 55 measures budgets 1 to 4 and 10 again, and a budget that no longer holds goes to treemom before the package merges.
- The 5 is treemom's first number, not measured when she chose it: five Chaff are 28 gold of units for each level 1 Sentinel that dies, and a level 3 pack leaves 30 Chaff, more than a pack and a half.
  Package 55 measures it in the `techs` suite, with a levelled pack among its armies, before the milestone is released.
  Measured, it adds 6 points of margin for its 200 gold, where 200 gold of Sentinels adds 32; a count of 8 adds 10 points and 10 adds 12.
  treemom kept 5 (A213).

### 18.4 Selling a tech or a level bought in this build phase

treemom: "right click a tech bought during this build phase to sell it (and undo any tech cost increase associated)".
Decision A195; that a pack's level can be taken back the same way is her answer to Q428.

**Moved by package 56.** R18.4 and R18.5 now live in R8.25, the controls, the dot, the card's line and Level up's tooltip line in section 10.5, and the right click and `build.sell` in sections 11 and 12.10, with the readings package 56 made while building them (P56.1 to P56.5); where this section and those differ, they hold.

- **R18.4 Selling a tech (R8.25, a new edit).** The draft plan's `techs` holds this build phase's tech purchases in order.
  Selling a tech for a kind removes the last entry of the draft plan that names that kind and that tech, so for a tech with levels the highest level bought this build phase; a level owned from an earlier round is never sold.
  The costs of the plan's remaining entries are worked out again as R8.22 step 4 does, each purchase for a kind costing 200 + 200 x (those before it), so the player's gold rises by the cost of the plan before the sale less its cost after it.
  Example: a player with no techs for Strikers buys High-Caliber (200) and then Range (400); selling High-Caliber leaves Range as the first purchase at 200, and 400 gold comes back.
  A sale cannot fail, and the plan it leaves is valid: a tech's later level is always removed before an earlier one.
- **R18.5 Taking back a level (Q428).** The same edit exists for a pack's level: it removes the last entry of the draft plan's `levels` that names that pack and gives back the pack's cost.
- **Undo.** Both are edits of the build phase: Undo retraces a sale by putting the entry back at its place in the order, with the costs as they were.
- **Controls (section 10.5).**

  | Control | Mouse | Keys |
  | --- | --- | --- |
  | Sell a tech level bought this build phase | right click its tile in the info box | `build.sell`, with the tile focused |
  | Take back a pack's level bought this build phase | right click Level up | `build.sell`, with Level up focused |

  While a tile or Level up has the keyboard focus, `build.sell` (Z by default) acts on it and not on the selected packs; with nothing there to sell it does nothing.
  No new key is needed.
  The right button over the info box never pans the camera.
- **What shows.** A tile with a level bought this build phase carries a small dot in the success colour in its upper right corner, and its card ends with the line "Bought this round. Right click to sell: +N gold", N being what the sale gives back.
  Level up, for a pack levelled this build phase, has the tooltip line "Right click to take the level back: +N gold".
  A right click on a tile or Level up with nothing to sell does nothing.
- Nothing of this reaches the simulation or the protocol: the plan that is sent holds what is left.

### 18.5 Marks above a pack: techs over levels, names by a setting

treemom: "hard to tell who has techs units and opponents have, show the tech symbol above the packs during build phase for purchased techs (on both sides)"; "2 layers, one for level info one for tech info. techs above level stars, level up icon on same line as level stars."; "remove placed round indicator from UI (R1, R2, R3), it's useless for the player. also, add a toggleable menu setting (default on) to disable unit names over units during build phase".

Decision A196, from her answers to Q429 ("looks great") and Q430.
The label above a pack's box on the Build screen (section 10.5; A99, A157, A188) becomes two lines.

**Moved by package 57.** The label of R18.6 to R18.8, its placing and when it shows now live in section 10.5 ("The level line", "The tech line", "Pack names"), with the readings package 57 made while building it: how a label is raised over one it would cover, now that labels differ in height (P57.1), a tile's outline, icon and letters (P57.2), where the bars stand (P57.3), the level line's height and what stands at its start, and the label of a pack with one line or none; the setting is in sections 10.9 and 12.11 with its key `pack_names`; where this section and those differ, they hold.
The round's removal from the info box's first line and from its list of several packs (R18.6) was moved by package 54 (section 18.1's note).

- **R18.6 The level line,** the lower one: the pack's name, when it shows (R18.8); then the level diamonds, or "Lv N" from level 6, of A188; then the level-up arrow of A188.
  The round a pack was bought is no longer written: no "· R2" in the label, in the info box's first line, or in the list the info box shows for several selected packs, which keeps each pack's name and cost.
  A pack of this round is still told apart by its outline and tint.
  A line with nothing on it is not drawn.
- **R18.7 The tech line,** above the level line (Q429): one tile for each tech the pack's owner has for the pack's kind, in the order of section 12.3.
  A tile is 14 points square, with an outline in the control outline colour and the icon the tech's tile has in the info box (section 10.5), drawn at that size in the text colour: the stat's icon, or the two letters of a behaviour tech.
  A tech owned at level 2 or 3 shows two or three short bars under its tile, each 3 points wide and 1 high, 1 point apart, in the text colour; a tech at level 1, and a tech with one level, shows none.
  The tiles stand 2 points apart, centred over the box, and the line is 3 points above the level line.
  For the local player's packs the line counts the techs and levels bought this build phase, as the info box does (Q139); for another player's packs, those they had in the last battle.
  Techs belong to a kind, so every pack of a kind shows the same line.
  A kind with no tech shows no tech line.
  The tiles take no pointer and no focus: a pack's techs are read in full in its info box.
- **R18.8 Pack names (Q430).** The setting "Pack names" (Interface; section 18.11) says whether the level line starts with the pack's name.
  It starts on, her answer: names are shown until a player turns them off.
  With it off, the name still shows for a pack while the pointer is on it, while it is selected and while it is dragged or grabbed.
- **Placing labels.** The two lines are one label for the rule that labels never overlap (A157): its width is that of its wider line and its height both lines'.
- **When.** While planning and after Lock in, for every player's packs; the Battle screen draws none of it.
- The tech tiles differ from the diamonds and the arrow by shape and by line, so nothing here relies on colour.

### 18.6 What a stat means

**Moved by package 58.** R18.9 now lives in section 10.5: the card of a stat's cell in item 3 of the info box's contents, with the readings package 58 made while building it (P58.1, P58.2), the twelve texts in the table "What a stat means", and the shop's stat block without cards; the Units guide's cards and its group "What the stats mean" are in section 10.15; where this section and those differ, they hold.
AC111 stays in section 18.12.

treemom: "hovering over a stat in a card should show text indicating what the stat is (damage, attack speed, HP, armor [with explanation]".

Decision A197.

- **R18.9** In the info box (section 10.5), each stat's cell, its icon and its value together, shows a card while the pointer rests on it: the stat's name as a heading and one or two lines from the table below.
  The card replaces the icon's name tooltip, and the name stays the icon's label for R11.8.
  The Units guide (section 10.15) shows the same card for each stat line of a kind, and gains a group "What the stats mean" at its end that lists every name and text, so the texts can be reached without a pointer.
  The shop's stat block follows the pointer and takes none, so it has no cards.

| Stat | Text |
| --- | --- |
| HP | The damage a unit can take before it is destroyed. |
| Damage | What one attack takes from its target's HP, before armour. |
| Attacks per second | How often the unit attacks. |
| DPS | Damage per second: damage x attacks per second against one target, before armour. |
| Armour | Taken off every hit before it lands, so a hit of 100 on 30 armour removes 70. A hit always removes at least 1. Strong against many small hits, weak against a few large ones. |
| Move speed | How far the unit moves in a second. |
| Range | How far away the unit can attack. |
| Minimum range | The unit cannot attack an enemy nearer than this. |
| Projectile speed | How fast its shot travels. An instant shot lands at once. |
| Splash radius | Its attack also hits enemies within this distance of where it lands. A melee attack's splash deals 70%. |
| Barrier radius | The size of the barrier that stops enemy shots. |
| Barrier HP | The damage the barrier absorbs before it breaks. |

### 18.7 The timer alert

treemom: "make a toggle able setting (default on) to have the "time is running out" warning more obvious in the middle of the screen, for the last 15 seconds".

- **R18.10 Fifteen seconds.** The warning of section 10.1 for a timer that ends a phase by itself starts when the timer shows 0:15, where it started at 0:10.
- **R18.11 The alert (Q431, A198).** treemom approved the picture and added: "for first 3 seconds here, then smoothly shrink it to the upper right corner".
  Section 10.1's "no words" no longer holds for it.
  With the setting "Timer alert" on (Interface; section 18.11; it starts on), the Build screen and the Draft/ban screen also show the alert for those 15 seconds: the warning sign and the words "Time is running out" at heading size, and under them the time left at 64 points, both in the warning colour on a backing in the panel colour at 85% opacity that reaches 12 points beyond them, a pair the contrast rule of section 11 already covers, centred across the arena view (on Draft/ban, across the cards), with their top a quarter of the view's height below its top edge.
  That is its place and size for its first 3 seconds, while the timer shows 0:15 to 0:13.
  Then, over half a second, it moves and shrinks to the upper right corner of the same view, 10 points from its top and right edges, with the time at 28 points and the words at normal size beside it, and stays there until the timer ends; with reduced motion on it is drawn there at once, without the move.
  It is drawn over the field and its marks and under every panel, the info box and a shop stat block included.
  It takes no pointer and no focus: clicks, drags and the wheel reach what is under it.
  Apart from that one move it does not flash, grow or move; the sign and the words carry the meaning, not the colour.
  It is not shown to a player who has locked in, or has confirmed their bans, and not in a phase without a time limit.
  It runs for whichever timer runs for this player, the last player timer included.
- No sound; sound is Later.

### 18.8 Statistics

**Moved by package 59.** R18.12 now lives in section 10.8, and R18.13 and R18.14 in section 10.7 (the switch of "Damage by unit kind" in section 10.8), with the readings package 59 made while building them (P59.1 to P59.4); where this section and those differ, they hold.
AC113 stays in section 18.12.

treemom: "post round stats and post match stats could be improved. economy share could be split into a graph of how much of spent money share is taken by units, techs, levels, (in the future, reinforcement cards) etc."

- **R18.12 Spending (UI11; Q436, A199).** On Game over the chart "Tech share" is replaced by "Spending".
  A player's spending up to a round is three sums over the plans of the rounds so far, that round's included: **units**, the cost of every pack placed; **techs**, the cost of every tech purchase, a level counting as a purchase; **levels**, the cost of every pack level.
  A pack or tech sold in its build phase is in no plan and counts nowhere.
  The chart has one row for each player, in slot order, the local player first, each headed by the player's swatch and name, and in each row one bar for each round.
  A bar's height is that player's total spending up to that round, on one scale for the whole chart, marked as the army value chart's is; it is stacked, from the bottom: units, techs, levels.
  The parts differ by fill, in the text colour, never by the player's colour: units filled, techs crossed by diagonal lines 2 points wide and 4 apart, levels an outline only; a legend names the three.
  The chart is one stop in the Tab order: Left and Right move from round to round, Up and Down between players, and the focused or hovered bar shows its values as text, as "Round 5 · NAME: units 1,000 (63%), techs 400 (25%), levels 200 (13%)", each share rounded to the nearest whole per cent of that bar's total.
  A round that did not count still has its bar, since its plans were bought.
  A fourth part, for reinforcement cards, joins in a match with them (section 20.10).
- **R18.13 Spent this round.** The Round result panel (section 10.7) shows, under each player's line, in small muted text: "Spent: units N · techs N · levels N", the costs of that player's plan of the round.
- **R18.14 Dealt, soaked, kills (Q437).** "Damage this round" on the Round result and "Damage by unit kind" on Game over each gain a row of three choices above the chart, one stop in the Tab order whose arrow keys choose: "Dealt", "Soaked", "Kills", starting on "Dealt".
  The chart shows the chosen measure of the same statistics (section 8.8): rows ranked, segments divided and cells scaled by it, and its heading reads "Damage dealt", "Damage soaked" or "Kills".
  Every kind fielded keeps its row, also with a measure of 0.
  The choice lasts for the screen and is not kept.
- `session` already keeps what these need (section 10.8); the match file is unchanged, and a replay shows the same charts.

### 18.9 Feedback: three forms, sent by the game

treemom: "submitting feedback files seems to have issues with the "through GitHub" button, which only opens the file explorer but no webpage or submission area. can we use the same sort of server we're using for match files coming from post-game submission for people to submit feedback?"; "feedback form is very bug-focused, id like to make different form types. the default form type should be about experience, enjoyment, player feel, any specific feedback about game/UI/balance/bugs, and what features they would like to see added / changes in the game".

Decision A200, from her answers to Q432 to Q435.

**Moved by package 60.** This section's rules now live in the sections they belong to, under their own numbers: the three forms, their controls, Send, "Save only" and the states in section 10.14, with the crash offer's form in section 10.2; the feedback file of format 2, R18.15 (the request), R18.16 (the address), R18.17 (the service), R18.18 (`/v1/match`), R18.25 (opening the issue page), the issue's body and `mech-harness feedback`'s output in section 13.10; R18.19 (what leaves the machine) in section 7.11, with R7.17 and section 2.4's bullet on network traffic; the HTTPS client's rows in section 2.2, with `game`'s row in section 5.1 and the worker thread in section 5.3; the `feedback_sent` event in section 13.2; and section 15.2's list; where this section and those differ, they hold.
They differ in what package 60 settled while building it, each a question treemom answered on 2026-12-23: the service's limit is 5 requests in 60 seconds, not 30 an hour (P60.1); the issue page is opened through the crate `webbrowser`, with no `windows-sys` row in section 2.2 (P60.2, A244); the client is `reqwest` with the features of section 2.2 and `rustls` beside it for the crypto provider (P60.3); the file is packed with gzip before it is sent, and the 8 MiB count the packed body (A248); and the readings P60.4 to P60.7.
AC114, AC115 and AC118 stay in section 18.12, and AC69 and AC71 of section 14 are reworded for the three forms.

**The defect, and its repair (Q432).** "Send on GitHub" starts `explorer` with the address as its argument on Windows (section 13.10).
Explorer opens a folder window, not the browser, for an address that holds a query, which this one always does; it was never seen on a real Windows machine before 0.2.0 went out (`context/status.md`).
treemom keeps the button beside the upload, repaired:
- **R18.25 Opening the issue page.** On Windows the address is opened by the shell's `open` action (`ShellExecuteW`), never through `explorer`; on Linux by `xdg-open`, as before.
  The shell's action takes an address of about 2,000 characters, so the address is at most 2,000 characters where section 13.10 allowed 8,000, the two texts shortened as that section says.
  The call needs the `windows-sys` crate, which `Cargo.lock` already holds: package 60 adds its row to section 2.2, pinned at the locked version, in its spec commit.
  "Send it myself" keeps `explorer` with `/select,`, which shows a file and works.

**Form types (Q434).** The first control of the Feedback screen is "Form", a group of three choices, her answer: "Your experience", which it opens on, "Balance and units" and "Report a problem".
From the crash offer of section 10.2 it opens on "Report a problem".
Each form keeps its own answers while the screen is open, and changing the form shows the other's; the Attach ticks are shared.

**Your experience (Q435).** In this order, each one stop:

| Control | Contents | Written as |
| --- | --- | --- |
| Ratings | headed "How was it? (optional)": six rows of 1 to 5 and "Skip", each row one stop as today, in the order Fun, Feel, Balance, Interface, Look, Performance | `ratings` |
| "What did you enjoy?" | text, up to 500 characters | `enjoyed` |
| "What frustrated or confused you?" | text, up to 500 characters | `frustrated` |
| "Anything specific about the game, the interface, balance or bugs?" | text, up to 1,000 characters | `details` |
| "What would you like added or changed?" | text, up to 500 characters | `wanted` |
| Attach | as today; the match file and "Settings (without your name)" ticked, every log unticked | `files`, `settings` |

Each text shows its count from 50 characters before its limit, and the line "Please write no names, addresses or other personal details." stands once, under the first.
The form can be sent once one rating is given or one text is not empty; until then Send and "Save only" are disabled with the tooltip "Answer at least one question first".
Its `kind` is `EXP`, its `screen` the screen it was opened over, and `severity` and `repeats` are `null`.

**Balance and units (Q434).** In this order, each one stop:

| Control | Contents | Written as |
| --- | --- | --- |
| "Which units felt too strong?" | one check box per kind, in the order of section 12.1, each with the kind's shape and name, in three columns | `too_strong` |
| "Which units felt too weak?" | the same boxes | `too_weak` |
| "Why? Which matchups?" | text, up to 1,000 characters | `details` |
| "What would you change?" | text, up to 500 characters | `wanted` |
| Attach | as on the experience form | `files`, `settings` |

A kind may be ticked in both groups.
A group of boxes is one stop: the arrow keys move between its boxes and Space or Enter ticks.
The form can be sent once one box is ticked or one text is not empty.
Its `kind` is `BAL`, its `screen` the screen it was opened over, `severity` and `repeats` are `null`, and its ratings all `null`.

**Report a problem.** Today's form without its Ratings group, and with About holding only the four problems: "Bug", "Crash or freeze", "Connection or results", "Slow or stuttering".
The five feedback choices of About (`BAL`, `FEEL`, `UX`, `IDEA`, `GEN`) leave the screen; `mech-harness feedback` still reads a file that holds them.
Its two texts keep their problem labels, "What happened" and "What you expected", and `enjoyed` and `frustrated` are `""`.

**Sending (Q432).** The line under the heading reads "Send uploads your answers and the files you tick to the game's developers. Nothing is sent until you press Send."
The buttons are Send, "Save only" and Cancel.

- Send saves the feedback file as today, then uploads it (R18.15); the message line reads "Sending...", and Send, "Save only" and Cancel are disabled.
- Sent: "Sent. Thank you. A copy is saved as FILE." and Done, with focus on Done.
- Not sent: "Could not send it. It is saved as FILE." with "Try again", "Send on GitHub", "Send it myself" and Done, focus on "Try again".
  "Try again" uploads the same file again; "Send on GitHub" and "Send it myself" act as today, with R18.25, and keep their lines and the 25 MB limit of section 10.14.
- "Save only" saves the file and shows "Saved as FILE (N KB). How do you want to send it?" with "Send on GitHub", "Send it myself" and Done.
- A saved file larger than the upload limit is not uploaded: the message line reads "Saved as FILE, but it is too large to send. Send it yourself, or untick a log and send again." with "Send on GitHub", "Send it myself" and Done, and the form's answers stay so that Send can be pressed again.
- A build whose service address is empty shows no Send, and the line under the heading reads as it did: "The game sends nothing. It saves a file, and you choose how to send it."
- The issue's body (section 13.10) gains rows for `form`, and for a balance form `too_strong` and `too_weak` as kind names; an experience form's four texts each stand under their label.

**The upload service (Q433; her choice: a Cloudflare Worker on an account she owns).**

- **R18.15 The request.** One HTTPS `POST` to the service address plus `/v1/feedback`, with the feedback file's bytes as the body, `Content-Type: application/json`, and the header `X-Game-Version` holding the game version.
  It is made on the worker thread (section 5.3), once for each press, with a 30 second limit for the whole exchange, follows no redirect, and checks the server's certificate with the client's own verifier, against the system's roots.
  A response with status 201 is success; anything else, and any failure to connect, is "Not sent", with one diagnostics line holding the status or the kind of failure, never the address of the player's machine.
  The upload limit is 8 MiB, the size of the file as saved.
- **R18.16 The address.** A constant of `game`, of the form `https://HOST`, set in the package's pull request once treemom has made the service; it is public and may be committed.
  No setting changes it, so a changed settings file cannot send a player's file elsewhere.
- **R18.17 The service.** A Cloudflare Worker on an account treemom owns, with a bucket of object storage and an index database.
  Its program is in the repository under `server/`, with a README of the steps to deploy it; it is not part of the cargo workspace or the game's zip.
  For `POST /v1/feedback` it refuses a body over 8 MiB (status 413) and one that is not a JSON object whose `format` is 2 and whose `game_version` is a version text (400); otherwise it stores the body as one object, `feedback/YYYY/MM/DD/ID.json`, ID being 16 random hexadecimal digits, adds one index row (the time received, ID, `game_version`, `form`, `kind`, `screen`, the six ratings, the size in bytes) and answers 201.
  Every other method and path is answered 404.
  It keeps no sender address, no header of the request and no log of them; a limit of 30 requests an hour for one address is enforced by the host's own rule, which stores nothing of ours.
  Nothing can be read through it: files are fetched by treemom's account only, with the script `server/fetch.py`, which lists the index rows after a date and writes each object to a folder, where `mech-harness feedback` reads it.
- **R18.18 One service for both uploads.** The path `/v1/match` is kept for uploading each match file at Game over, a later stage of the AI builder work that treemom approved in outline on 2026-12-21 and that is specified when it is opened: it is sent without a press, so it needs a consent setting that feedback does not.
  That stage reuses R18.15's client, R18.16's address and R18.17's program and storage.
- **R18.19 What leaves the machine.** Four places change with this rule.
  Section 2.4's bullet on network traffic allows one more destination, "and, when the player presses Send on the Feedback screen, the game's own feedback service", and its sentence on the feedback file reads "A feedback file is written to the player's own disk and sent by the game only on Send", the part on the GitHub issue staying.
  R7.17's first sentence becomes "The only things a client sends in a match are the messages above".
  Sections 10.14 and 13.10 no longer say that the game opens no connection for a feedback file.
  R7.17's last sentence becomes: "A feedback file (section 13.10) is sent by the game only when the player presses Send on the Feedback screen, to the game's own service and nowhere else; otherwise the player sends it, by attaching it to a GitHub issue the form opens in the browser or another way (Q226)."
  The upload is the only connection the game opens besides a match's.
  What a feedback file may contain is unchanged (HR7, LG6): no display name, chat, relay address, log folder or path, and network addresses only in a diagnostics log the player ticked although the form marked it.
  The service sees the sending machine's network address, as any server does, and does not keep it.
- **A dependency (section 2.2).** `game` gains an HTTPS client, a new row of section 2.2's table: proposed `reqwest`, at the 0.13.5 that `Cargo.lock` already holds through `iroh`, with its blocking client and `rustls` with `rustls-platform-verifier`, both already in `Cargo.lock`; the features it turns on, and any crate they add to the lock file, are listed in that commit.
  Package 60 adds the row, pinned, in its spec commit, for treemom to approve with it.

**The feedback file (section 13.10), format 2.** `format` is 2.
After `game_version` comes `form`: `experience`, `balance` or `problem`.
`kind` is `EXP` for the experience form and `BAL` for the balance form.
After `details` and `wanted` come `enjoyed` and `frustrated`, `""` when empty, then `too_strong` and `too_weak`, each a list of kind identifiers (section 12.1's, as `echo`) in that section's order, `[]` on the other forms.
`ratings` is as before, all `null` for a problem.
`mech-harness feedback` prints `form` after `game_version` and one line each `too_strong NAMES` and `too_weak NAMES` (`-` when empty) after the ratings, writes `enjoyed.txt` and `frustrated.txt` beside the other texts, and reads a file of format 1 as before, with `form` shown as `-`.

**Events (section 13.2).** `feedback_sent`, with the file's name, its size and `ok` (`true` or `false`), beside `feedback_saved`.

**The root `README.md`** section "Report a problem or give feedback" is rewritten for Send by package 60.

### 18.10 The tutorial

treemom: "about time for a simple tutorial in the next major build, i think".
Her answer to Q438 (A201): a guided match against the AI.

- **R18.20 Where it starts.** The main menu gains the button "Tutorial", after "Play against the AI".
  At the first start, and until the tutorial has been finished or the line dismissed, the main menu shows, on a line of its own under the message line, "New here? The tutorial takes about five minutes." with the buttons "Play the tutorial" and "Not now", and the menu's focus starts on "Play the tutorial".
  The line is not cleared by a key press or a click, and the message line and the crash line of section 10.2 stand above it as before.
  The settings file keeps `tutorial_seen` (section 18.11), set by "Not now", by finishing the tutorial and by leaving it.
- **R18.21 It is a real match.** The tutorial is a match against the AI on the duel layout with the settings a lobby against the AI starts with (section 4.4), no walls, no draft, the build timer at No limit, and a fixed `match_id`, a constant of `game`.
  The AI's plan of round 1 is then the same every time on one game version; later rounds differ with the battles, whose seeds take the player's nonce (R7.10), so no step's text or condition depends on what the opponent fields.
  The tutorial's opponent is Easy (section 8.12), the AI seat's level being set by `game` and not by a lobby.
  Nothing in `sim`, `session` or the protocol knows the match is a tutorial: every rule holds, the match file is written, and it replays as any match.
- **R18.22 The coach.** A panel 320 points wide in the upper left corner of the arena view, over the field and under the info box, with: "Tutorial · step k of n"; the step's text, at most three lines; "Skip step" and "Leave tutorial".
  The control or area the step is about carries a highlight, an outline 2 points wide in the focus ring colour drawn 3 points outside it, which with reduced motion off fades between full and half opacity once a second.
  A step ends when its condition is met by what the player does, or by "Skip step"; nothing else is blocked, so a player may do anything the screen allows at any step, and a step whose condition is already met when it is reached is passed over.
  "Leave tutorial" asks "Leave the tutorial?" with Leave and "Keep playing", and leads to the main menu.
  The coach panel is one stop in the Tab order, after the field and the info box and before the toolbar.
- **R18.23 The steps.** Texts are in the text table; the wording is ours, for treemom to read in the package's pull request.

  | # | Screen | Text | Highlight | Ends when |
  | --- | --- | --- | --- | --- |
  | 1 | Build, round 1 | "Two armies fight on their own. You choose what to field and where it stands. The first to run out of life points loses." | the life points in the top bar | Skip step is pressed, here labelled "Next" |
  | 2 | Build | "Buy a pack of Strikers from the shop. Point at a pack to see what it does." | the Strikers item | a pack is bought |
  | 3 | Build | "Drag the pack to move it inside your zone. Press R to turn it." | the deploy zone | a pack of this round is moved or rotated |
  | 4 | Build | "Click the pack. The box shows its stats; point at one to see what it means. The dashed circle is its range." | the info box | a pack is selected for 3 seconds, or a stat card was shown |
  | 5 | Build | "Spend the rest of your gold. Sturdy units in front keep your shooters alive." | the gold in the top bar | the player has less than 100 gold, or 3 packs this round |
  | 6 | Build | "Lock in when you are ready. The battle starts when both sides have." | Lock in | the plan is locked in |
  | 7 | Battle | "The battle runs by itself. Drag with the right button to pan, and use the wheel to zoom." | none | 10 seconds have passed, or the battle ends |
  | 8 | Round result | "The loser pays life points for the enemy units left standing, by their value. Units you bought stay for the whole match." | the life point lines | Continue is pressed, or the Round result closes |
  | 9 | Build, round 2 | "You can now see what the enemy fielded. Click one of their packs to inspect it. The book in the corner explains every unit." | the enemy's side of the field | an enemy pack is selected, or the Units guide is opened |
  | 10 | Build | "Techs improve every unit of one kind. Select one of your packs and buy a tech from its box." | the info box's tiles | a tech is bought |
  | 11 | Build, from round 3 | "Units earn experience from kills. When a pack shows a green arrow, it can level up: its HP, damage and armour rise by the kind's own again." | a pack that can level, or else none | a level is bought, or the plan is locked in |
  | 12 | Build | "That is everything. Play the match out, or leave when you like." | none | "Next" |

  The key and button named in a step's text are those bound at that moment (section 12.10).
  After step 12 the coach panel is gone and the match goes on as any other.
- **R18.24 The end.** On Game over the line "Tutorial complete" stands above the headline when step 12 was reached or passed, and Rematch is replaced by "Play against the AI", which opens the lobby against the AI.
- The tutorial is not offered inside a replay, and a replay of the tutorial's match file shows no coach.

### 18.11 Settings, files and versions

- **Client settings (section 12.11),** three keys in `[interface]`, each with its row in the table and on the Interface page of section 10.9:

  ```toml
  pack_names = true            # the Build screen writes each pack's name above it
  timer_alert = true           # the large countdown for a timer's last 15 seconds
  tutorial_seen = false        # the main menu no longer offers the tutorial
  ```

  | Group | Setting | Values | Default | On the settings screen |
  | --- | --- | --- | --- | --- |
  | Interface | Pack names (section 18.5) | on, off | on | yes, with the line "On the Build screen, write each pack's name above it" |
  | Interface | Timer alert (section 18.7) | on, off | on | yes, with the line "A large countdown for the last 15 seconds of a timer" |
  | Interface | Tutorial offer | seen, not seen | not seen | no: the main menu sets it |

  A missing key takes its default, so the file's `version` does not rise for these.
  A feedback file's `settings` (section 13.10) holds the two keys, as it holds every key but the three that section leaves out: they are no name and no address.
  Moved by package 57: `pack_names`, its row and its line on the Interface page are in sections 12.11 and 10.9.
- **The protocol and the match file** are unchanged by this section but for the range of `tech`, 1 to 40 (section 7.2); the battle state holds 40 tech levels for a kind where it held 39 (section 18.3), so a mismatch report's state has that layout.
- **The feedback file** is format 2 (section 18.9).
- **The game version** is raised before any build with package 55 reaches players, as the Echo's pack and Chaff Bay change the simulation (`context/releases/README.md`); the milestone is released as 0.7.0.
- **The harness (section 13.5).** The counter suite's Echo checks keep their armies by gold: "3 Echo packs" is three Echoes; the `techs` suite measures Chaff Bay on the `melee` army.
  Every golden digest changes with package 55 (section 18.3).
- **Section 15.2 (Later)** loses "The game uploading feedback reports itself", which this section builds, and gains "Uploading each match file at Game over, with a consent setting (the AI builder's later stage)".

### 18.12 Acceptance criteria

Their mark is "Fourth", the fourth milestone.
AC100 to AC105 belong to the AI's levels (section 19).

| # | Mark | Criterion | Covers |
| --- | --- | --- | --- |
| AC106 | Fourth | After Lock in the Build screen still shows the shop's stat block for a hovered item, the info box of a selected pack with its tiles' cards, and the range circles of a hovered pack; a click on a shop item, a tile, Level up, Undo, Rotate or Sell changes neither the plan nor the gold and shows "Locked in". | UI21 |
| AC107 | Fourth | The data tables hold the Echo's rows of sections 12.1 and 12.2, the numbers of section 18.2 as changed by A212; a pack is one unit worth 200; a test works the Echo's rows of the breakpoint table of section 17.1 from them. | UN28 |
| AC108 | Fourth | A Sentinel whose owner has Chaff Bay, killed by an attack, by poison or by ground fire, leaves 5 living Chaff of its owner at the first five offsets, at level 1, with its `pack_id`; a level 2 Sentinel leaves 10 and a level 5 one 25, the last five on the first five offsets again; a team whose last unit was that Sentinel has not lost while one of them lives; without the tech none appear. | UN29 |
| AC109 | Fourth | With High-Caliber and then Range bought for one kind in a build phase, selling High-Caliber returns 400 gold and leaves Range in the plan at a cost of 200; selling a level 2 bought this phase leaves level 1; a tech owned before the phase cannot be sold; a pack's level bought this phase is taken back for the pack's cost; Undo restores each. | UN30 |
| AC110 | Fourth | On the Build screen a pack whose owner has techs for its kind shows one tile per tech above its level line, with bars for levels 2 and 3, for the local player's packs with this phase's purchases and for another player's as of the last battle; no label shows a round; with Pack names off a name shows only for the hovered, selected or dragged pack. | UI22 |
| AC111 | Playtest | Resting the pointer on each stat of the info box shows its name and text, armour's with its example; the Units guide lists all twelve texts. | UI23 |
| AC112 | Fourth | With a build timer running, the top bar's warning and, with Timer alert on, the alert show from 0:15 to 0:00 and not before; the alert stands in the upper middle until the timer shows 0:12 and in the upper right corner from half a second later, at once with reduced motion; the alert is not shown after Lock in, not with the setting off, and a click at its place reaches the field. | UI24 |
| AC113 | Fourth | For a scripted match, the Spending chart's bars equal the plans' costs summed by hand for units, techs and levels, a sold tech counting nowhere; the Round result shows each player's spending of the round; with "Soaked" and "Kills" chosen the charts rank and scale by those statistics. | UI25 |
| AC114 | Fourth | The experience form saves a file of format 2 with `form` `experience`, `kind` `EXP` and the four texts, and the balance form one with `form` `balance`, `kind` `BAL` and the kinds ticked; Send posts a body that unpacks to exactly the saved file's bytes to `/v1/feedback` of a local test server and shows "Sent" on 201 and "Could not send it" on 500 and on no answer, the file being saved in each case; a saved file over 8 MiB that packs to less is posted, and one that packs to more than 8 MiB is not; with no press nothing is posted. | LG7 |
| AC115 | Fourth | The service's program, run locally, stores a valid body, packed or plain, as sent, and one index row and answers 201; it answers 413 for a body over 8 MiB, 400 for one that is not a format 2 object or whose start does not unpack, and 404 for every other method and path; nothing it stores holds a header or an address of the request. | LG7 |
| AC116 | Playtest | A person who has never played finishes the tutorial's fourteen steps without help; each step's highlight is on the control its text names; the match that follows plays to Game over. | UI26 |
| AC117 | Fourth | `mech-harness balance` passes the counter checks with the Echo as one unit, and its reports before and after the milestone's numbers, with the `techs` rows of Chaff Bay, are in package 55's pull request. | UN28, UN29 |
| AC118 | Playtest | On a Windows machine, "Send on GitHub" opens the browser on a new issue filled in from the form, for a short text and for texts at their limits. | LG7 |

### 18.13 Build plan

The fourth milestone is built as packages 54 to 61, on the rules of section 15.6 and of "Parallel branches" in `context/setup.md`.
Only package 55 changes the simulation, and says so in its work file.
Package 60 needs the service address from treemom before it can be finished.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 54 | The Build screen after Lock in; the round mark out of the info box; the Timer alert setting, the top bar's warning and the alert | `ui`, `settings` | 10.1, 10.4, 10.5, 10.9, 12.10, 12.11, 18.1, 18.7, 18.11 | none | Standard |
| 55 | The Echo as one unit; Chaff Bay; the harness's suites; the AI's counter table run again (section 12.16); the balance measurement of both, with a page for treemom where a number misses its target | `sim`, `ai`, `ui`, `harness`, `bench` | 6.5, 7.2, 8.7, 8.12, 9.3, 12.1 to 12.3, 12.7, 12.16, 13.5, 13.8, 17.1, 18.2, 18.3 | none | Deep |
| 56 | Selling a tech and taking back a level | `session`, `ui` | 8.9, 10.5, 12.10, 18.4 | none | Standard |
| 57 | The pack's label: the round mark out, the level line, the tech line, the Pack names setting | `ui`, `settings` | 10.5, 10.9, 12.11, 18.5, 18.11 | none | Standard |
| 58 | Stat cards in the info box and the Units guide | `ui` | 10.5, 10.15, 18.6 | none | Light |
| 59 | Statistics: Spending, spent this round, the measure switch | `session`, `ui` | 8.8, 10.7, 10.8, 18.8 | none | Standard |
| 60 | Feedback: the three forms, format 2, Send, the repaired GitHub button, the service's program and its fetch script, the README | `protocol`, `gamelog`, `game`, `ui`, `harness`, `server/` | 7.11, 10.14, 13.2, 13.10, 18.9 | none | Deep |
| 61 | The tutorial and its setting | `game`, `ui`, `settings` | 8.12, 10.2, 10.5 to 10.8, 18.10, 18.11 | 54, 58 | Deep |

**Depth and waves.** Seven packages, 54 to 60, need nothing of each other and run side by side; package 61 follows packages 54 and 58, so the longest chain is two packages.
Package 61 needs package 54 for the Build screen its step 6 leads into, and package 58 for the stat card its step 4 points at; it needs none of 55, 56, 57, 59 and 60, and starts when 54 and 58 have merged.
The longest single pieces are package 55, with its measurement and its possible page, and package 60, which cannot be finished before treemom gives the service address; neither holds another package up.
Inside package 60 the service's program in `server/` and the game's side share only the request of R18.15 to R18.17, so two writers build them side by side.
The milestone's review (the criteria of section 18.12 marked Playtest, and the final review's sections for the screens changed) is run with the release of 0.7.0, when all eight have merged; each package writes its own file in `patch-notes/`.

**Why these need nothing of each other.**
Package 56's right click and package 54's fading both read the flag the Build screen already holds for "the plan can be edited"; package 56 offers no sale when it is off, and adds its two draft edits and their Undo in `session`, where the draft plan's edits live.
Package 58 changes the stat cells of the info box, package 56 its tiles and Level up, package 54 how the tiles are faded: three places of one file.
Package 57 owns the whole label, so no other package draws in it.
Package 59 reads what a locked plan cost, so a sale of package 56 never reaches it.

So that the packages do not meet in one place:

| Package | Owns |
| --- | --- |
| 54 | the Build screen's locked state in `build.rs`, `shop.rs`, `toolbar.rs` and, in `info_box.rs`, how tiles and Level up are faded and the round mark's removal; the top bar's warning and the alert; the key `timer_alert` and its row on the settings screen |
| 55 | the Echo's rows and the new tech's row in `data/`, the fourth kill effect, the spawn offsets, the counter table's numbers; the suites of `harness`; in `ui` only the guide text and the pack's name |
| 56 | the two draft edits and their Undo; in `info_box.rs` the tiles' and Level up's right click, `build.sell`, dot and card line |
| 57 | the label in `field.rs`: the round mark's removal, the level line, the tech line, the name; the key `pack_names` and its row on the settings screen |
| 58 | the stat cells' cards in `info_box.rs`; the Units guide's cards and group |
| 59 | the Round result and Game over charts |
| 60 | the Feedback screen, the feedback file, the upload client, `server/` |
| 61 | the coach, the main menu's button and offer, Game over's tutorial line; the key `tutorial_seen` |

Where two packages must add to one file, each adds at a place of its own and never at the file's end, since two additions at one place conflict:
a package's tests of the Build screen go in a test file of its own beside `build/tests.rs`;
its texts go in the `texts!` block next to the texts of the part they belong to;
its settings key goes in the order of section 18.11.
Of two packages that still meet, the second to merge merges `main` first.

## 19. The AI's difficulty levels

This section belongs to the work treemom opened on 2026-12-21 with her list for a better AI builder (brief B0.18).
It is not built until it is merged.
It is the first stage of the plan she approved: a builder made of rules alone, with difficulty levels, that turns and groups its packs.
It is written from her answers to Q413 to Q425 (A191), each named where it applies; everything outside this section that it does not change holds as written.
The later stages (a builder that fights its candidate boards in the simulation, match reporting, a board database, a local model) are not specified here.

**How this section meets the rest of the spec.** As in section 17: each package of section 19.9 moves the rules it builds from this section into the sections they belong to (4.4, 7.2, 8.12, 10.3, 12, 13.3, 13.5, 16), in its own pull request, in a commit before its code.
Until a package has done so, this section is the law for what it changes, and the older text is the law for the game as built.

**First numbers.** Every number of sections 19.3 to 19.7 (depths, gaps, steps, scores, shares, chances) is a first number from reasoning, not a measurement.
Package 64 reports what the levels do with them (section 19.8), and a change to one is a change to this section, proposed to treemom like any other.
Nothing here changes the simulation: an AI's plan is an input like any player's, and it passes R8.22 as before.

**Readings for treemom to confirm.** Where her answers left a point open, this section says "our reading" and the pull request lists them.
treemom answered them on 2026-12-25 (A250 to A252): the readings stand, but for three changes written in section 8.12, which holds: a free-for-all's AI reads every player's positions (R19.5, R19.8, R19.15), Easy no longer stops buying packs early (R19.19), and Medium and Hard choose levels and techs by what they are worth for their price (R19.21, section 12.19).
The flanks of R19.15 stay as built: "its fine to leave the flank artifact for now", until a later pass on the AI (P62.4).

**Moved by package 62.** R19.1 and R19.4 to R19.21 (sections 19.2 to 19.6) now live in section 8.12 under their own numbers, with the readings package 62 made while building them (P62.2 to P62.9); the roles of R19.10 in section 12.15 and the counter table of R19.16 in section 12.16; the seat's `level`, the settings without `ai_builder` and the protocol version in sections 4.4 and 7.2; the match file's `settings` and `builder` in section 13.3; `play --builder`'s four names in section 13.5; where this section and those differ, they hold.
The protocol version is 6, not the 5 that R19.3 names, which `SetName` had taken (P62.1).
The setting "AI builder" is gone from sections 4.4 and 10.3, and its key from section 12.11.

**Moved by package 63.** R19.2 now lives in section 16.4 under its own number, with the readings package 63 made while building it (P63.1 to P63.3): the level on each AI seat and its control in section 10.3, a level being no match setting in section 4.4, "Play against the AI" in section 4.3, and `ai_level` under `[lobby]` in section 12.11 with the settings file's version, now 2; where this section and those differ, they hold.
AC100 stays in section 19.8.

**Moved by package 64.** `mech-harness ladder` (section 19.7) now lives in section 13.5, with what package 64 settled while building it: the seeds are 1 to N, the cell's form, and the 100 rounds after which a match counts as a draw (P64.1); where this section and section 13.5 differ, section 13.5 holds.
AC105 stays in section 19.8.

### 19.1 The levels and where they are chosen

- **R19.1 The levels (Q413, Q415).** An AI seat plays at one of three levels, **Easy**, **Medium** or **Hard**.
  A fourth level above Hard is kept for the builder that fights its candidate boards: its number is reserved, it has no name yet and no lobby offers it.
  The counter-picking builder of R8.33 is removed.
  The random builder stays, for tests and the harness only: no lobby offers it.
  Numbers, wherever a level is stored: 0 the random builder, 1 Easy, 2 Medium, 3 Hard, 4 reserved.
- **R19.2 One level per AI seat (Q414).** The match setting "AI builder" of section 4.4 is removed.
  Each AI seat has a level of its own, and a free-for-all or round robin can mix them.
  In the lobby (section 10.3) an AI seat shows its level after its name, and the host changes it there as a setting is changed: Left and Right or a click go round Easy, Medium, Hard.
  A seat the host adds an AI to starts at the level the host last gave an AI seat, remembered in the settings file as `ai_level` (`"easy"`, `"medium"` or `"hard"`), which replaces `ai_builder`; it starts at `"medium"` (our reading: her option of Q413 named no starting level, and the proposal she did not pick named Medium).
  "Play against the AI" starts every AI seat the same way.
  A rematch keeps each seat's level.
- **R19.3 On the wire and in files.** `Lobby`'s `settings` lose `ai_builder`, and each item of its `seats` gains `level` (`u8`) after `kind`: 1 to 3 for an AI seat, 0 for a person or an empty seat; any other value, 4 included, is a protocol error.
  The same holds wherever a message repeats the settings or the seats.
  The protocol version becomes 5 (R7.2).
  In the match file (section 13.3) the `settings` lose `ai_builder`, and a seat's `builder` holds the numbers of R19.1: 0 for a person, 0 to 3 for an AI seat, 0 written only by the harness; reading refuses 4 and above.
  A replay and `mech-harness verify` make each AI seat's plans again at the seat's level, as section 13.3 says for its builder.
  The settings file's version is raised with the new key (section 12.11).
- **R19.4 What does not change (Q418).** The AI never bans a kind, never chats, locks in as soon as every person has, continues at once and always agrees to a rematch.
  Its generator is R8.31's, and every random choice below is "pick one of n at random" of R8.31, drawn in the order the rules are written and only when a rule says so, so every client and every replay makes the same plans.
  It buys at most the match's packs per round, and its unspent gold carries over.

### 19.2 What a level reads

- **R19.5 The opponent it is about to fight (Q417).** treemom: "it should match what the human would see, so the last round board of the upcoming opponent".
  In a duel the opponent is the other player.
  In a round robin it is the player this round's pairs give the AI (R16.4); an unpaired AI reads the player whose army it will fight a copy of (R16.5; our reading).
  In a free-for-all it is every other player who is not out, for the kinds they field; for positions it is the facing seat alone (section 16.1), and nobody when that player is out (our reading).
  What is read is the opponent's board as it stood in the last battle: every pack they placed in an earlier round, with its kind, centre, rotation and level, and the techs they own.
  Their plan for the round being built is never read, as a person never sees it.
  In round 1, and against an opponent with no pack, there is nothing to read.
- **R19.6 What each level reads (Q416).** Easy reads nothing of its opponent.
  Medium reads the kinds and the positions.
  Hard reads those and the pack levels and the techs.

### 19.3 The field as the AI measures it

- **R19.7 Across and depth.** In the AI's deploy zone, **across** is the coordinate along the zone's longer side, from a0 to a1, and **depth** is the distance from the zone's **front edge**, the end of its shorter side that is nearer the arena's centre.
  A pack is **wide** when the longer side of its box lies across, and **deep** when it lies along the depth; `rotated` is set to whichever gives that in the seat's zone, and a pack whose box is square is not rotated.
  ha and hd are half of the pack's box across and along the depth, as it is turned, each rounded up to a whole number.
  All positions the AI chooses are whole numbers.
- **R19.8 Where an opponent's pack stands across.** For a duel and for the facing seat of a free-for-all, it is the coordinate of the pack's centre along the AI zone's longer side.
  For a round robin it is 3,500 less that coordinate, because one of the two fights turned a half turn (R16.6).
- **R19.9 Mass.** The mass of a set of packs is the sum of (across x cost) over the packs divided by the sum of their costs, in whole-number division.
- **R19.10 Roles.** A data table in `sim`, beside the categories:

  | Role | Kinds | Row depth |
  | --- | --- | --- |
  | Screen | Chaff | 40 |
  | Front | Sentinel, Bruiser, Dragoon, Berserker, Scout | 110 |
  | Support | Shield | 180 |
  | Line | Striker, Ranger, Skirmisher, Interceptor, Echo, Seeder | 260 |
  | Back | Artillery, Sniper | 400 |

  The **fast** kinds are Scout, Skirmisher and Berserker.
  The **long-range** kinds are Ranger, Artillery, Sniper, Interceptor and Echo.
- **R19.11 Clear.** A position is clear when it is valid (R8.24) and the pack's box, grown by 10 on every side, overlaps no box of the AI's other packs, placed or bought earlier this round.

### 19.4 Placement

- **R19.12 Easy (Q419, Q420).** R8.34 as written, with the pack wide instead of not rotated.
- **R19.13 The anchor, Medium and Hard.** Worked out once per round, before any pack is bought.
  Let the target be the mass of the opponent's packs whose positions are read (R19.5), or the middle of the zone, (a0 + a1) / 2, when there are none; it is kept between a0 + 300 and a1 - 300.
  If the AI has packs from earlier rounds, the anchor is their mass moved towards the target by at most 150; otherwise it is the target.
  So the army starts opposite the opponent's mass, stays together, and drifts towards it over the rounds.
- **R19.14 A pack's place in its row (Q419, Q420).** The pack is wide.
  Its depth is its role's row depth, and its across positions are tried in the order anchor, anchor + 20, anchor - 20, anchor + 40, anchor - 40 and so on, leaving out those where the box would leave the zone, until both sides are used up; the first clear position is used.
  If the row has none, the same is tried 70 deeper, and again, while the box stays inside the zone.
  If that finds none, R19.12 places it; if that finds none either, the pack is not bought and no more packs are bought this round.
- **R19.15 Flanks (Q421).** Before R19.14, for a pack of a fast kind, when no pack was sent to a flank earlier this round.
  An opponent's pack is **exposed** when its kind is long-range and no pack of theirs with the role Screen or Front stands within 250 of it across.
  If the opponent has an exposed pack: Hard flanks; Medium picks one of three at random and flanks on the first.
  The flank side is the half of the zone, split at its middle, opposite which the opponent's packs cost less, the lower half on a tie.
  The pack is deep, at depth hd + 20, and its across positions are tried from 60 + ha inside that end of the zone, moving 20 towards the middle each time, eleven positions in all; the first clear one is used.
  If none is clear, R19.14 places it.
  Easy never flanks.

### 19.5 Buying packs

- **R19.16 The counter table (Q422).** A data table in `sim` and in section 12: for each kind against each kind, a whole number from -2 to +2, and 0 against itself.
  Package 62 fills it from `mech-harness balance matrix --seeds 2` on the commit it builds on, by the row kind's win share W against the column kind: 75 or more gives +2, 60 to 74 gives +1, 41 to 59 gives 0, 26 to 40 gives -1, 25 or less gives -2.
  A balance change runs the matrix again and changes the table with it (`context/balance/README.md` gains the step).
- **R19.17 A kind's score, Medium and Hard.**
  1. **Counter.** If there are opponent packs to read: the sum over them of (the table's number for this kind against the pack's kind x the pack's weight x 10), divided by the sum of the weights, truncated towards zero; otherwise 0.
     For Medium a pack's weight is its cost.
     For Hard it is cost x level x (2 + the tech levels the opponent owns for its kind) / 2.
  2. **Need.** Plus 6 if the kind's category (R8.33) is below its share: 100 x the cost of the AI's packs of that category is less than the share x (the cost of all the AI's packs + this kind's cost), counting packs placed and bought this round.
     The shares are frontline 35, ranged 35, support 15, swarm 15.
  3. **Repeat.** Less 4 for each pack of this kind bought earlier this round.
- **R19.18 Choosing (Q422).** While the AI has bought fewer than the match's packs per round: list the kinds that are not banned and cost no more than its remaining gold; if there is none, stop.
  - **Easy:** the category with the largest value of (share x B - 100 x gold spent on packs of that category this round), as R8.33 has it with the shares above and no adjustment, B being its gold when the pack buying starts; then one of the affordable kinds of that category at random, or of all affordable kinds if it has none.
  - **Medium:** order the list by score, highest first, the dearer kind first on a tie and then the order of section 12.1; pick one of the first three at random (of all, if fewer).
  - **Hard:** the first of that order.
  Then place the pack (section 19.4).
- **R19.19 Gold left unspent (Q424).** Easy: before each pack after the round's first, it picks one of four at random, and on the first it buys no more packs this round.
  Medium spends all it can.
  Hard may save: before buying, it scores every kind that is not banned and costs no more than its gold plus the next round's grant; if the best of them costs more than its gold, scores at least 8 above the best kind it can afford, the AI has a pack from an earlier round, and it bought a pack in the round before, it buys nothing this round.
  At the settings a lobby starts at, every pack is affordable from round 1, so Hard saves only in matches with less gold.

### 19.6 Levels and techs

- **R19.20 Easy (Q423).** As today, before the packs: the coin flip per pack (R17.10's bullet in section 8.12), then R8.32.
- **R19.21 Medium and Hard (Q423).** After the packs, with the gold left.
  Order the kinds the AI has packs of by the cost of those packs, placed and bought this round, highest first, then the order of section 12.1; take the first three.
  For each in turn: every pack of the kind from an earlier round, in purchase order, that can level and whose level costs no more than the gold left, gets one level; then the kind's techs that can still be bought a level of, in the order of section 12.3, are bought while the cost (R8.22 step 4) is no more than the gold left, at most two for the kind this round.
  A round in which Hard saves (R19.19) buys none.

### 19.7 The harness

- `mech-harness play --builder` takes `random`, `easy`, `medium` or `hard`; `counter` is no longer understood.
- **`mech-harness ladder [--seeds N]`** (Q425) plays duels between every two of the four, N seeds each (100 unless given), each seed once with either one in slot 0, at the settings a lobby starts at with walls random, and prints one table: the row's share of matches won against the column, with draws beside it.
  Its output is the same on every run.
  No share is a pass mark: treemom answered "No fixed number", so the pull request of package 64 shows the table and she judges the levels by playing.

### 19.8 Acceptance criteria

Their mark is "Levels".

| # | Mark | Criterion | Covers |
| --- | --- | --- | --- |
| AC100 | Levels | A lobby shows a level on each AI seat and the host changes each on its own; every client and the match file hold the same levels; a rematch keeps them. | UN12 |
| AC101 | Levels | At every level, in each of the three layouts, every plan of a 15-round match passes validation, and the match file replays to the same AI plans. | UN12, DV4 |
| AC102 | Levels | No pack of Easy, Medium or Hard stands with its longer side along the depth, but a pack sent to a flank. | UN27 |
| AC103 | Levels | Medium and Hard: a test per rule of sections 19.3 to 19.6, on boards worked by hand: the anchor, the row order, a clear position, an exposed pack and the flank side, a kind's score, the saving rule, levels and techs. | UN27 |
| AC104 | Levels | Easy never reads the opponent: its plans for a round are the same whatever the opponent has placed. | UN27 |
| AC105 | Levels | `mech-harness ladder` prints the same table twice. | UN27 |

### 19.9 Build plan

Packages 62 to 64, on the rules of section 15.6 and of "Parallel branches" in `context/setup.md`.
None changes the simulation.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 62 | The roles and the counter table; the level numbers, protocol version 6 (P62.1) and the match file; the three levels' rules, with the counter-picking builder removed | `sim` (data only), `protocol`, `ai` | 7.2, 8.12, 12, 13.3, 16.2, 16.3, 19.1 to 19.6 | none | Deep |
| 63 | A level per AI seat in the lobby, the settings file and the match flow; the opponent an AI reads in each mode | `session`, `settings`, `ui`, `game` | 4.3, 4.4, 10.3, 12.11, 16.4, 19.1, 19.2 | 62 | Standard |
| 64 | `play --builder`, `verify` and `ladder`; the ladder's table for treemom | `harness` | 13.5, 16.9, 19.7, 19.8 | 62 | Standard |

Package 62 first, then 63 and 64 side by side.

## 20. Reinforcement cards

This section belongs to the work treemom opened on 2026-12-21 with her ask for a reinforcement card system (brief B0.21).
It is not built until it is merged.
It is written from the design proposal she reviewed and approved that day, with her changes to it (A202 to A209), each named where it applies; everything outside this section that it does not change holds as written.
Two categories of the proposal are not specified here: the gambits, which she held for later, and the ordnance (strikes placed on the arena), a later step; a category acting on life points was dropped (A206).

**How this section meets the rest of the spec.** As in sections 17 and 19: each package of section 20.14 moves the rules it builds from this section into the sections they belong to (4.4, 6.5, 6.6, 7.2, 8, 10, 12, 13), in its own pull request, in a commit before its code.
Until a package has done so, this section is the law for what it changes, and the older text is the law for the game as built.

**First numbers.** Every number of a card (its cost, its first round, its effect) is a first number from arithmetic against the prices of section 12, not a measurement.
Package 72 measures them with `mech-harness balance` before the milestone is released, and a change to one is a change to this section, proposed to treemom like any other (`context/balance/README.md`).

**Readings for treemom to confirm.** Where the proposal left a point open, this section says "our reading" or names the question she answered (Q439 to Q451, A210); Q452 is still open and holds its default.

### 20.1 The offer

**Moved by package 65.** R20.1 (the setting) now lives in section 4.4; R20.2 to R20.7 (when, the pool, the draw, template cards, taking or skipping, held cards) in section 8.9, after R8.20; R20.8 (the plan's fields) in section 8.9, after R8.21, with the bytes of a plan in section 7.2.
Where this section and those differ, they hold.
Readings made in building it, for treemom to confirm, each written where its rule now stands: P65.2 and P65.5 (`context/open-questions/P65.md`); treemom answered P65.3 (A235) and P65.6 (A231).
### 20.2 Checking a plan with a card

**Moved by package 65.** R20.9 (what is paid is what is refunded) now lives in section 8.9, after R17.10, and R8.25 reads it; of R20.10, step 0a (the card), the skip and the card's cost in step 5 live in R8.22.
**Moved by package 66.** Of R20.10, the drops of steps 2 and 3, the prices of step 4, step 5 and the cards that act when taken live in R8.22; R20.11 (gold from cards) lives in section 8.9, after R8.20, with `salvage` in section 6.5 and R8.12.

- **R20.10 The order of checks.** R8.22 gains steps before its step 1, and its other steps read what they set.
  A plan that fails one is rejected with the reason named and, for a list, the index of the entry.
  - **0a, the card (`card`).** `card` is 0 to 4 and no more than the offer's length; the card can be taken (R20.7); `card_kind`, `card_tech` and `card_pack` hold what the card's row asks for (R20.14, R20.18) and "none" otherwise; the card is added to the player's held cards.
    In a round with an offer, `card` 0 is a skip and adds 50 to the player's gold.
  - **0b, 1 and 4b.** Moved by package 69 into R8.22: the sells, then the moves, the packs per round of R20.20, in which `drops` are not counted, and the beacon.
  - **2 to 5.** Moved by package 66 into R8.22.

### 20.3 Costs and first rounds

**Moved by package 65.** R20.12 (cost steps) and R20.13 (cards that pay every round) now live in section 12.17, above the card table.
### 20.4 The cards

**Moved by package 65.** The 72 rows now live in section 12.17, as data (`crates/sim/src/data/cards.rs`) that a test compares with them (AC124); wherever this section says "section 20.4", read section 12.17.
### 20.5 Unit drops

**Moved by package 66.** R20.14 (a drop) and R20.15 (Wild Drop) now live in section 8.9, after R20.9 and the prices of R20.16; where this section and those differ, they hold.

### 20.6 Prices and experience

**Moved by package 66.** R20.16 (prices), R20.17 (Bulk Order) and R20.18 (experience, levels and techs from cards) now live in section 8.9, after R20.9, and Drilled Crews in R17.9 as well.
The readings made in building them, P66.1 to P66.4, are in `context/open-questions/P66.md`.

### 20.7 Kind upgrades and army-wide cards

**Moved by package 67.** R20.19 (card changes to stats) now lives in section 8.1, with its table; the cards held in the battle state's header and the three unit fields of R20.21 in section 6.5; R20.21 in R8.11 (Opening Volley, Attrition Doctrine), in the attack rate of section 8.5 (Adrenaline), in R8.12 (Last Stand, the shield), in R8.14 (Deployment Shields) and in step 4 of R8.11 (Field Repairs), with its numbers in section 12.4; the count of Chaff Bay with cards in R8.10; and worked example 25 in section 8.13.
Where this section and those differ, they hold.
Readings made in building it, for treemom to confirm, each written where its rule now stands: P67.1 to P67.6 (`context/open-questions/P67.md`).
A round robin's copy fights with the copied player's cards (R16.5), and with that player's beacon (R20.25), turned for board seat 1 as R16.6 says.
Every field section 20 adds to a unit, a ground or a player is written after the last field of its struct in section 6.5; the package that merges first takes the first numbers.

- **R20.22 The order in step 4.** Cooldowns and Expendable; poison; burn; grounds (slow, fire, frost, then toxic, R20.29); Static Barrier; `mark_ticks`, `chill_ticks` and `chill_immune` fall; then Field Repairs, as R8.11 has it.
  Of a hit's amount (R8.12), the mark (R20.27) and the armour lost (R20.26) stand in section 8.5: the mark multiplies the amount before armour is taken off.

### 20.8 Deployment

The deploy zones of a duel are the two halves of the arena (section 12.5), so no card grows a zone or places a pack outside it (A209).

**Moved by package 69.** R20.23 (moving packs of earlier rounds), R20.24 (refunding and selling) and R20.25 (beacons) now live in section 8.9, after R8.27, with what a beacon does in battle in section 8.4, before the uniform grid; R20.20 (packs per round) in section 8.9, after R8.20; their checks in R8.22, their edits in R8.25, their numbers in section 12.4.

### 20.9 Variants

**Moved by package 68.** R20.26 (armour loss), R20.27 (the mark), R20.28 (chill) and R20.30 (the other variants) now live in section 8.5, after R8.11, and R20.29 (toxic ground) in section 8.6, after R17.21; the fields are in section 6.5, their part of R20.22 in R8.11 and section 6.6, the slows in R8.5, the mark and the armour loss in R8.12, Toxic Swarm's pool in R8.10, the numbers in section 12.4 and the golden scenario in section 13.8.
Where this section and those differ, they hold.
Readings made in building it, for treemom to confirm, are in `context/open-questions/P68.md`.
The looks stay here for package 71, which reads them from the unit's `mark_ticks`, `armour_lost` and `chill` and the ground's `toxic`.

- **Looks.** A marked unit shows a small ring above its health bar, a unit that has lost armour a broken chevron at the bar's middle, both in the light marks colour; a toxic ground is drawn as a ground with a dotted edge; none relies on colour.
  The unit card (section 10.6) names them: "Marked", "Armour -N", "Chilled".

### 20.10 Screens

Package 71 makes a mockup of each of these first, and treemom reviews them before the screens are built, as for sections 10 and 16.

- **The offer (Build screen, section 10.5).** When a build phase with an offer opens, a panel lies over the top of the field, under the top bar: the heading "Reinforcements", the four cards in a row and the button "Skip · +50".
  It is an overlay and never resizes the field.
  It lies at the top in every mode, over the other players' packs, until it is folded (A223; treemom, P71.1).
  In a match of more than two players it covers the folded standings (section 16.8), and its tab stands to the right of the standings list, folded or open.
  While the panel is open the timer alert (section 10.1) shows below it.
  In the tutorial the coach panel (section 10.17) stands below the panel, and below its tab while it is folded (P71.10).
  A card shows its name (with its kind for a template or a variant, and the kind's shape), its category, its cost as a bare number or "Free", and its text.
  Nothing is marked when it opens.
  Clicking a card takes it; clicking Skip marks Skip and adds its 50 to the Gold shown (R20.8); clicking what is marked unmarks it, which leaves nothing chosen.
  Unmarking Skip, or taking a card after it, when its 50 is already spent and cannot be spared, changes nothing and says "Not enough gold".
  A card the player cannot afford is faded and says why only when tried (section 10.1).
  A card that asks for a choice then asks for it in a line under the row, as "Choose a tier 2 kind" with the kinds' tiles, or "Choose a pack" with a click on the field.
  The packs that can be chosen have a dashed outline, and the choice names its effect at the pointer, as "Strikers: level 1 to 2".
  The panel folds to a tab that names the card taken, or "Skip · +50", or "Choose a card" while nothing is chosen, and opens again with a click or `build.cards` (C by default); it folds by itself at the first purchase after a choice.
  Arrow keys move between the cards and Skip; Space or Enter takes; Escape folds the panel.
  After Lock in the panel shows the choice and nothing in it can be changed.
  - Our readings (P71.9), made in building it:
    - The screen still opens with focus on the field (Q216); in the order of Tab the panel comes after the Units guide's icon and before the shop, its fold button first, then the cards and Skip as one group, then the choices of a card that waits for one.
    - A card that waits for its choice has the outline of a focused choice and is named by the tab as "Choose a card"; clicking it again, or Escape, drops the wait, and Escape folds the panel only when no choice waits.
    - The kinds and the techs offered as choices are those the plan's check accepts (R20.14, R20.18); one whose card the player cannot pay for is refused as the card is.
    - While a card waits for a pack, a click on the field chooses a pack and selects nothing, a click that hits none of the packs that can be chosen changes nothing, `build.next_pack` and `build.previous_pack` step through those packs and Enter on the field chooses the one stepped to.
    - A purchase is a pack, a tech or a level bought; the panel folds by itself once a round.
    - After Lock in a card tried says "Locked in", as the other controls that edit do (A192).
    - After Lock in with nothing chosen the panel and its tab show Skip as marked and the Gold counts its 50, as locking in without a choice is a skip (R20.8).
    - A card that starts to wait for a pack moves the focus to the field, so that Enter and the keys that step work at once; a kind or a tech that completes a choice gives the focus back to its card.
    - Escape first ends a drag, then drops the waiting choice, then folds the panel, and only then clears the selection.
    - While the panel is open in a match of more than two players the folded standings under it are not drawn.
    - A card for which the player has nothing to choose is faded and says "Nothing you can choose for it".
    - Another card or Skip tried while the draft uses what the card taken gives, a move, a sell or a beacon, is refused with "Undo what the card you have was used for first".
    - A card stops waiting, and the screen says why, once it could no longer be taken, as when its gold was spent on a pack.
    - Undo while a card waits only drops the wait, unless choosing the card unmarked something; then it marks that again.
    - Space takes a card only where section 10.1 lets it activate a control on this screen (Q216); Enter always does.
    - A player who is out sees no panel and no tab (R20.2).
    - In a small window (section 10.13) the cards stand two by two, the panel leaves the lowest part of the field free and scrolls inside, and while a card waits only that card and its question show.
      The panel also ends above the info box where it can; where the window is too low for both, the info box is not drawn until the panel folds.
- **Drops** land in the deploy zone when their card is taken, marked as drops, and are moved and sold like a pack of this round.
  The mark is the icon of the category Unit drops, an arrow onto a line, in the success colour before the name in the pack's label; it shows also where the name does not, and goes with the round.
- **The board as the draft leaves it.** Wherever the Build screen shows or counts the player's packs, it counts them with the draft's `sells` and `moves` made (R20.23, R20.24): on the field, for the first targets of R17.16, in the army value (R8.26), and in the packs bought, whose limit is the player's packs per round (R20.20).
  Our readings (P71.11):
  - Prices are the player's own (R20.16): on the shop's items and in its stat block, on Level up and on the tiles; an item's stat block shows the stats after cards of a pack as it would arrive, so at level 2 with Elite held.
  - The info box and the labels show a pack at the level the plan leaves it, a level given by the card taken included.
  - The outline and tint of a pack that can be moved show on the packs of this round and on those of earlier rounds the draft has moved, not on every pack that a move left could still move, so the round's own packs stay told apart.
  - A move or a turn of more earlier packs than there are moves left is refused with "Not enough moves left this round"; with no move left at all the packs of earlier rounds stay where they are, as before the cards, and nothing is said (P69.2).
    A sale with no sell left is refused with "No sell left this round", and so is giving up a card whose sells were made.
  - The info box has a tile for a tech Cross-Training allows for the pack's kind, after the kind's own techs, and the pack's label shows the tech once it is owned.
  - A drag box still selects the packs of this round only.
- **Refund and Sell.** The info box of a pack, a tech or a level bought this round has "Refund · N" where it had Sell, with what was paid, and `build.sell` becomes `build.refund`.
  Dragging a pack bought this round back onto the shop refunds it too.
  The info box of any pack of the player's has "Sell · N" with its `paid` while a sell is left, and the top bar shows the sells left as "Sell 1/1"; with none left the button is faded and says why when tried.
  A button "Sell" floats over the field too, in the lower left corner of the arena view beside the shop, with an icon of stacked coins and the sells left; the chat (section 10.11) stands above it (A223; treemom: "put the sell button in the lower left of the battlefield hud, and give it a money icon of some sort"; "sell should have a button on the battlefield window (HUD style) that, when clicked, allows you to select a unit to sell by clicking on it. When you click the sell button, unit values should show up above packs").
  Pressing it clears the selection, moves the focus to the field and leaves the button pressed: every pack of the player's shows its `paid` in gold above its label, or beside it where a neighbouring pack is in the way, and a click on one of them sells it; the button is released by the last sell, by a click on it, by Escape or by Lock in.
  `build.sell_pack` (X by default, a new action of section 12.10; P71.6) sells the selected pack, and with none selected presses or releases the button; while it is pressed the key only releases it, `build.next_pack` and `build.previous_pack` step through the player's own packs without selecting them, and Enter sells the one stepped to.
  Our readings (P71.12):
  - The button over the field and the counts in the top bar show in every match, with cards off too, as a sell needs no card; the count of moves shows only in a round that has any.
  - `build.sell_pack` with several packs or another player's selected presses the button, as it does with none.
  - Only one thing takes the next click on a pack: pressing the button drops a card's wait for a pack, a card that starts to wait for one releases the button, and so does buying a pack, which becomes the selection.
  - While the button is pressed nothing is selected or dragged, a click elsewhere does nothing, and the hint line says "Sell: click a pack to sell it for the gold above it · Esc or X: stop".
  - The order of Tab is the field, the Sell button over it, then the info box; in the box Level up, Refund, Sell, then the tiles.
    A pack refunded or sold from the box takes the box with it, and the focus goes to the field.
  - A pack dragged onto the shop is refunded when the button of the mouse is let go there, and until then the shop says "Refund · N"; of several packs those bought this round are refunded and the others stay where they were.
- **Moves and beacons.** With a move left, a pack of an earlier round can be grabbed and turned as one of this round; with a beacon, the button "Beacon" in the top bar starts drawing: a click sets the circle, a second the bend, a third the end, and Escape drops the last point.
  A first click on one of the player's packs sets the circle's centre, where the line starts, on the centre of that pack; one on open ground sets it there.
  In battle every beacon's band stays for the whole battle, fainter, with arrowheads along its middle in place of the line and the chevrons, in the owner's colour, on the lowest layer of the field, under grounds, walls, units and every mark (treemom: "keep the glow active during battle, but reduce it and render it on the most bottom layer of the field so that it doesn't interfere with other information").
  Along the path, from the circle on, a see-through band as wide as the circle shows the shape of the paths the units will follow (A223; treemom: "show a transparent width indicator around the line the radius of the beacon, to show where units will actually travel"); chevrons across the whole band, in the band's own colour, point along each leg the way the units go, and the circles at the start and the bend stay plain; where the two legs overlap, each keeps the side nearer its own line (treemom: "apply a directional chevron texture to the transparent layer, which points in the direction of the line drawing it"); the line itself ends in one arrowhead; a label at the circle counts the units that follow.
  The top bar shows the moves left as "Move 1/1"; a moved pack leaves its old place as a dashed outline until Lock in.
  Our readings (P71.13):
  - The button stays pressed while the beacon is drawn; pressing it clears the selection, releases the Sell button, drops a card's wait for a pack and moves the focus to the field, and a second press stops the drawing.
    Only one of the three takes the next click on the field.
  - The point to be set follows the pointer, or the arrow keys, by 10 or by 1 with Shift, whatever "Arrow keys move packs" says; `build.next_pack` and `build.previous_pack` bring it to the centres of the player's own packs, and Enter sets it, as a click does.
    With the grid shown it snaps to the grid, but for the centre of a pack.
  - The leg that is not set yet is dashed; where it cannot be, it is in the warning colour, and a click there sets nothing and says why: "A beacon starts in your deploy zone", "The path stays inside the arena" or "The path cannot cross a wall".
  - Escape and a right click drop the last point, and with none set they stop the drawing.
  - The third point puts the beacon in the draft, in place of one drawn before, which shows until then; Undo takes it back.
  - The label "N units follow" has a button "Remove" beside it while the plan can still be changed, for a beacon in the draft; both are a stop after the field in the order of Tab.
  - The band is drawn where the arena is, and nowhere outside it.
  - After Lock in the beacon shows as it was drawn and the button is faded; the button shows only while the player has a beacon to draw (R20.25).
- **Held cards.** Each player's cards show as a row of small tiles beside their name, on the Build, Battle and Round result screens, in the order taken; hovering or focusing a tile opens the card with the round it was taken in.
  A tile shows the icon of the card's category, and before it the kind's shape for a card about one kind (A223; treemom, P71.2).
  A row holds the newest eight; a tile before them, as "+4", counts the rest and opens the list of all the player's cards (P71.4).
  In a match of more than two players the rows are in the standings list, which starts folded on the Build screen as before (P71.5), and each player also has a "Reinforcements" icon with the number of their cards: beside their name in a free-for-all's top bar, and in a round robin beside the local player's and the opponent's, and on every row of the standings list.
  Hovering or focusing the icon opens the list of that player's cards, each with its icon, name, text, cost and round (treemom: "I'd like to be able to hover over an icon for each player indicating "reinforcements" that, when hovered, will show a list of the reinforcements and their descriptions").
  An info box's stats are those after cards, and its tech row gains the kind's variant, when held, as a tile.
  Where the top bar has no room (section 10.13), a duel's rows give way to the same icon, and then the counts of sells and moves are left out, as the Sell button shows its own.
  In the order of Tab, each player's row or icon as one group, then the Beacon button, come after the Units guide's icon.
  Our readings (P71.14):
  - On the Build screen the local player's row holds the card taken in the draft too, as the draft leaves them (P71.11); the other players' are those of the rounds before.
  - A player who holds no card has no row and no icon.
  - A card opened from its tile has its kind's shape, its name, its cost, its category with the kind chosen for it or that its name leaves unsaid, its text and "Taken in round N"; the cost is the card's own, with no price of the player's in it.
  - The list has the player's swatch and name and the word "Reinforcements", then the cards in the order taken, each with its tile, and stands in two columns or more where it would be higher than the window.
  - A duel's rows show where they leave the left of the bar the room its items need; where a larger match has no such room its icons are left out of the top bar, as the standings list has them.
  - In a free-for-all the standings list has a row of tiles for each player while it is open and takes at most a third of the arena's width with them, and the icon where it would take more; in a round robin it always has the icon.
  - In a round robin the opponent's icon stands beside their name on the Build screen's top bar, and only in the standings list on the others.
  - The variant's tile stands under the info box's tech tiles, with the category's icon, the card's name and the word "Card"; it opens the card as a held tile does, and is the last item of the box's group.
- **Statistics.** The spending shares of the Round result and Game over screens count the gold spent on cards as a part of its own, named "Reinforcements", and the gold from skips and cards as income, "From reinforcements: +N", left out at 0 (A223; treemom: "call them "Reinforcements"").
  Our readings (P71.15):
  - In a match with the cards off nothing of them shows: no fourth part, no name of it in the legend, no "reinforcements 0".
  - The gold from reinforcements is the skips' 50, what economy cards give at the start of a round, and what they give after a battle; a price a card lowers and a pack sold are not in it.
  - A round's is what came in between the start of the battle before and the start of the round's own, so gold given after a battle counts in the next round, where it can be spent; Game over's is the sum up to the last battle's start.
  - Where a Round result's line does not fit, as on a round robin's boards, it goes on in a line below.
- **Lobby (section 10.3).** "Reinforcement cards: On / Off", the last under "More settings"; rulesets (R20.4) may later stand there too.
  A match setting with three or more values that are not steps of one quantity, which are Mode and Terrain walls, opens a list of all its values (A224; treemom: "clicking on the setting bar should open up a dropdown with the available options (so you can see them all rather than having to scroll through them)").
  Our readings (P71.16):
  - The list stands under the bar, as wide as it, and over the bar where there is no room below; it lies over the settings under it.
  - The bar keeps the focus while its list is open, and moving the focus away closes it; so do a second click on the bar and choosing.
    The value to be chosen is marked by its background, the current one by a tick, and the pointer moves that mark as Up and Down do, which go round at the ends.
  - A mode that cannot be chosen now (section 16.5) is in the list in muted text; Up and Down step over it and a click on it does nothing.
  - Left and Right change the value while the list is open too, and it stays open with the new value marked.
  - The heading of the fold names Reinforcement cards when they are off, as it names every other setting changed.
- **Units guide (section 10.15).** The guide's header has two buttons, "Units" and "Cards". The page "Cards" lists every card by category with its text, cost and first round.
  Our readings (P71.17):
  - The page stands in the same two columns as Units: at the left the seven categories in the order of section 12.17, each with its icon, its name and how many cards it has; at the right the chosen one's name and a line about it (below), over its cards in the order of section 12.17, in columns headed "Cost" and "From round".
  - A card's row has its name, its cost as on a held card ("Free" for 0, "75% per pack" for Veteran), its first round, and its text under them; a card that names a kind has the kind's shape before its name, and a variant the kind's name after it in small muted text.
  - The guide is the same whether the match has cards or not, and names a banned kind's cards as any other.
  - The first time the guide opens in a run it shows Units, after that the page last shown, with each page's choice kept.
  - The buttons are one stop, between the icon and the list, whose Left and Right keys choose; focus starts on the list, and the list and the right column work as those of Units do.

| Category | Its line in the guide |
| --- | --- |
| Unit drops | Packs that land at once, besides those you may buy. |
| Kind upgrades | Each is offered for one kind, named with it. |
| Economy | Gold and lower prices; most pay back over several rounds. |
| Deployment | More packs, sells and moves, and beacons. |
| Army-wide | For every unit you have. |
| Variants | Each changes what one kind does. Offered to everyone, also for a kind you do not own yet. |
| Tech and veterancy | Techs, experience and levels. |

- **Texts.** Every card name and text is a row of the text table (section 5.5), from the columns of section 12.17.

### 20.11 Protocol, files, the AI and tools

- **Protocol.** `Lobby`'s settings gain `cards` (yes/no) and `card_ruleset` (`u8`), and the round plan the fields of R20.8.
  The protocol version is raised by one from whatever it is when package 65 is built (R7.2).
  Moved by package 65: the fields are in section 7.2, the version is 7 (sections 4.4 and 7.2), budget 9 is in section 9.3, the match file's two settings in section 13.3, the remembered setting in section 12.11 and the two events in section 13.2.
  Budget 9 of section 9.3 becomes "a round plan that buys no pack level is under 700 bytes with the five packs a host can allow and three drops, plus 16 for each further pack, 17 for each further drop and 5 for each level bought": the fields of R20.8 add 7 bytes for the card and its choices, 1 + 3 x 17 for three drops, 1 + 3 x 15 for three moves, 1 + 3 x 4 for three sells and 1 + 30 for a beacon, 149 in all.
- **The match file (section 13.3)** records the two settings; the plans carry the rest, and a replay works every offer out again.
  A file of an older version is told apart by its version, as before.
- **Logging.** `card_offered` (round, the four card numbers and kinds) and `card_taken` (round, slot, card, kind, or a skip), written at the reveal.

**Moved by package 70.** The AI's part now lives in section 8.12 as R20.31 (which card), R20.32 (the choices), R20.33 (drops and free copies) and R20.34 (what its other rules read with cards); the harness's `cards` and `balance --card` in section 13.5.
Where this section and those differ, they hold.
Readings made in building it, for treemom to confirm, each written where its rule now stands: P70.1 to P70.8 (`context/open-questions/P70.md`).

### 20.12 What is not in this section

- The gambits (cards with a price other than gold): treemom: "economy for life is absurdly strong and dangerous to implement. keep them as proposals for later."
- The ordnance (strikes and devices placed on the arena), with her rule for it: "all ordinance should have cooldowns based on value, with a minimum cooldown of 2 turns".
- Rulesets for the draw other than the random one, and a lobby's own choice of them.
- Cards acting on life points, which she dropped.

### 20.13 Acceptance criteria

Their mark is "Cards".

| # | Mark | Criterion | Covers |
| --- | --- | --- | --- |
| AC119 | Cards | With the setting on, every round from 2 offers the same four cards to every player on every client, and a replay of the match file works out the same offers; with it off no offer shows, and every golden scenario ends on the same tick with the same survivors, HP and statistics as before this section was built. | UN31, UI27 |
| AC120 | Cards | A plan that takes a card pays its cost; a plan that takes none gains 50 gold; a plan naming a card that cannot be taken is rejected with the reason `card`. | UN31 |
| AC121 | Cards | A card of every cost step is in no offer before its first round, a card naming a banned kind is in none, and over 1,000 seeds every card of the pool is drawn. | UN31 |
| AC122 | Cards | Selling a pack bought at a discount returns the discounted price; a sold pack returns the gold paid for it and its levels; a sold drop returns its kind's cost of section 12.2 times its level, and a level granted to a pack the player already has returns nothing; a second sell in a round without Recycler, of a pack or of a drop, is rejected with the reason `sell`, and a refund is never counted. | UN32 |
| AC123 | Cards | A test per card of sections 20.5 to 20.9 against a value worked by hand from this section. | UN33, UN34, UN35 |
| AC124 | Cards | The data tables hold the 72 rows of section 12.17, and a test compares them. | UN33 |
| AC125 | Cards | A battle with every status of section 20.9 in play gives the same digest on Windows and Linux. | UN35, HR2 |
| AC126 | Cards | The offer, a choice, a drop, a move, a refund, a sell and a beacon can each be made with the keyboard alone and with the mouse alone; every held card can be read on the Build, Battle and Round result screens. | UI27, UI28 |
| AC127 | Cards | At every level, in each layout, every plan of an AI in a 15-round match with cards passes validation. | UN36 |
| AC128 | Cards | Budgets 1 to 4 hold with 1,000 units a side under Deployment Shields, Field Repairs and a toxic ground. | UN35 |

### 20.14 Build plan

Packages 65 to 72, on the rules of section 15.6 and of "Parallel branches" in `context/setup.md`.
Packages 65 to 70 change the simulation or plan checking, so the game version is raised before a build with any of them reaches players.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 65 | The base: the card table as data, the offer's draw, the plan's fields and step 0, held cards in the match state, costs and the skip, `paid` and refunds, the settings, the protocol version and the match file | `sim`, `protocol`, `session` | 4.4, 7.2, 8.9, 13.3, 20.1 to 20.4 | none | Deep |
| 66 | Unit drops; prices, gold grants and Bulk Order; experience, levels and techs from cards | `sim`, `session` | 8.9, 12, 20.5, 20.6 | 65 | Deep |
| 67 | Kind upgrades and army-wide cards: stat changes, the battle state's header, the six battle rules | `sim` | 6.5, 6.6, 8.1, 8.5, 20.7 | 65 | Deep |
| 68 | Variants: armour loss, mark, chill, toxic ground and the other six, with their marks' data | `sim` | 6.5, 6.6, 8.4, 8.5, 8.6, 20.9 | 65 | Deep |
| 69 | Deployment: packs per round, moves, refunding and selling, and beacons | `sim`, `session` | 8.4, 8.9, 20.8 | 65 | Deep |
| 70 | The AI's card choice; `play`, `verify`, `cards` and `balance --card` | `ai`, `harness` | 8.12, 13.5, 19, 20.11 | 66 | Standard |
| 71 | Screens: mockups for treemom first, then the offer panel, drops, moves, Refund and Sell, the beacon, held cards, statistics, the lobby setting and the lists of Mode and Terrain walls, the guide page, the looks and texts | `ui`, `render`, `game` | 10, 11, 12.9, 20.10 | 65 for the panel; 66 to 69 for what each adds | Standard |
| 72 | Measuring: every card's worth with `balance`, the proposal's worth column against the results, changed numbers proposed to treemom | `harness` (suites only) | 12.17, 20.3, 20.4, `context/balance/README.md` | 66 to 70 | Standard |

Package 65 first; then 66 to 69 side by side, each owning its own rule files and its own rows of the card table's effect code; 71's mockups can start with 65.
Packages 66 to 69 all add fields to the battle state or the match state: each adds its own at the end of the struct it extends, and the second and later to merge take `main` first.

## 21. New techs and the Summoner

**Moved for packages 73 and 74.** The rows of techs 41 to 47 now live in section 12.3 with each kind's count, the 47 tech levels in section 6.5, the range of a `tech` field in section 7.2 and the largest round plan in section 9.3; where this section and those differ, they hold.
The two packages share that move, as the code numbers techs without a gap; each moves its own rules after it.

This section belongs to the work treemom opened on 2026-12-22 with her list of new techs and a new unit (brief B0.22; A216, A225).
It is not built until it is merged.
Her words are quoted where a rule comes from them; everything outside this section that it does not change holds as written.
It has two parts, planned to ship apart (treemom, 2026-12-22) and now both for version 0.7.0 (A237; treemom, 2026-12-23: "if summoner is ready, we can add it for 0.7.0"): sections 21.1 to 21.6, seven techs for the kinds of today, one of them shared by four kinds, and sections 21.7 to 21.13, the Summoner.

**How this section meets the rest of the spec.** As in sections 17, 18 and 20: each package of section 21.16 moves the rules and numbers it builds from this section into the sections they belong to (6.5, 6.6, 8, 10, 12, 13), in its own pull request, in a commit before its code.
Until a package has done so, this section is the law for what it changes, and the older text is the law for the game as built.

**First numbers.** A number treemom gave is quoted with her words; she marked three of them with a question mark and the Summoner's seven seconds as provisional.
Every other number is a first number from arithmetic against section 12, not a measurement.
Packages 75 and 79 measure them with `mech-harness balance` before each part is released, and a change to one is a change to this section, proposed to treemom like any other (`context/balance/README.md`).

**Her answers.** Where her list left a point open, a question was put to her, Q456 to Q471; she answered all sixteen on 2026-12-22 (A227, `context/decisions/2026-12-22-new-techs-and-summoner.md`).
A rule that names its question is written as she answered it: twelve as proposed, and four changed, Undying's first fall (Q456), Toxic Skin's chance (Q459), the acid's time (Q467) and what counts for Soul Link (Q469).
She added to Q471: "intangible = unable to be targetted or harmed, frozen = unable to act, attack, or move", which is R21.1 and R17.20.

**Beside the reinforcement cards.** Section 20 adds statuses that these rules meet: armour loss (R20.26), the mark (R20.27), toxic ground (R20.29), the shield and Field Repairs (R20.21).
Poison here is the poison of R8.11, a ground is a ground of R17.18, and where a rule of this section and a card act on one number the order is given in R21.2.

**Timers.** A timer field of this section that a rule sets during a tick is first lowered in step 4 of the next tick, even when step 4 set it, and what it stands for holds while it is above 0.
So a timer set to 60 in tick T is above 0 for the rest of tick T, for the whole of the 59 ticks after it and for steps 1 to 3 of tick T + 60, in whose step 4 it reaches 0.
In step 4 the whole list of R20.22 and of this section runs for one unit before the next, in ID order, as R8.11 has it.

**Moved by package 73.** The rules of R21.1 to R21.6, R21.9 and R21.10 now act from the sections they belong to: the rolls in section 6.4, the seven unit fields in section 6.5, the tick's steps in section 6.6, targets in R8.3, haste in R8.4, damage, the amount, the fall, the shares of HP and being struck in R8.12, the timers, the counters and Toxic Skin in R8.11, shots and areas in R8.8, the fall's kill effects in R8.10, the end of a battle in R8.15, grounds in R17.19, the numbers in section 12.4 and domain rule 11 in section 12.14; where this section and those differ, they hold.
Of the cards' parts of R21.2, Last Stand and the shield are in R8.12 (package 67), and so are the mark and armour loss (package 68) and the acid's parts (package 77).
Package 73's own readings, for treemom to confirm, are in `context/open-questions/P73.md`.

**Moved by package 75.** The looks and the unit card's lines of section 21.6 now live in sections 10.6 and 12.9, with the measures it left open, and the golden scenario of each tech in section 13.8; where this section and those differ, they hold.
Package 75's own readings, for treemom to confirm, are in `context/open-questions/P75.md`.

### 21.1 Words this section uses

- **R21.1 Intangible.** Each unit gains `intangible_ticks` (`u16`), 0 at the start of a battle; in step 4 of the tick it falls by 1 while it is above 0.
  A unit whose `intangible_ticks` is above 0, and a reviving unit (R21.6), is intangible (treemom: "untargetable and does not block bullets"):
  1. **It cannot be targeted.** In R8.3 it is no enemy's candidate, a unit that holds it as its target has lost its target, and a field's `label` that names it counts as not alive; it is not in a Seeder's list C (R17.17), and a unit whose target is intangible when the list of attackers of R8.11 is made is not in that list.
     An attacker already in the list whose target becomes intangible earlier in the same step treats it as a target that died earlier in the step: sub-steps 1 and 2 run, a melee blow and an instant shot do nothing more, and a projectile is still created.
  2. **Shots pass through it.** A projectile's step 3 (R8.8) does not collect it, so it is neither hit nor added to `tested`; no splash, burst, delayed blast, Flak Burst or melee splash reaches it.
  3. **Nothing damages it.** "v takes x damage" (R8.12) does nothing when v is intangible, whatever the source: an attack, poison, burn, a ground, a kill effect; no `Hit` event is produced.
  4. **No status reaches it.** It gains no status from a hit or a card while it is intangible, and no ground of any player holds it (R17.19, R20.29, R21.17), so `fire_ticks`, `frost_ticks` and `toxic_stand` become 0; the timers of the statuses it already has, `frozen_ticks` among them, run on, their damage doing nothing.
  It stays a living unit for everything else: it counts for the end of the battle (R8.15), the separation of R8.4 moves it and others round it, it can be healed, and its own barrier, if it has one, still absorbs.
  It moves and attacks as any unit does unless a rule says otherwise.
  That an intangible unit takes no damage at all, and that it keeps fighting, is her answer to Q471.
- **R21.2 Struck, and the order of a hit's amount.** Unit v is **struck** by unit k when v takes damage from k under R8.12, k being an enemy of v, by one of these: a melee blow or its splash, a projectile's hit, splash or burst, an instant shot, a delayed blast, a Flak Burst; a hit that armour brings down to 1 counts, and so does one a shield of R20.21 takes whole.
  Not being struck: poison, burn, a ground, a kill effect (Death Throes, a spawn's explosion of R21.17), Reflective Barrier, a counterattack of R21.5, and any hit that a barrier absorbed, that was dodged or that found the unit intangible.
  Toxic Skin (R21.9) and Retribution (R21.5) read it.
  **The amount** a unit takes, with every rule of sections 20 and 21 in play: x; x (100 + `mark_pct`) / 100 while marked (R20.27); x 6/5 while on acid (R21.17); less its armour, which is its stat with Soul Link (R21.19), less `armour_lost` (R20.26) and never below 0, then halved while on acid; at least 1 and never more than the amount before armour (R8.12); x 13/20 under Last Stand (R20.21), at least 1; x 7/10 while bulked up (R21.10), at least 1; then a shield of R20.21 takes its part.
  Each factor is one R6.10 ratio, applied in this order on the result of the one before; damage that ignores armour skips only the armour step.
- **R21.3 Reaching a share of HP for the first time.** Final Stand and Bulk Up each fire once a battle for a unit, the first time damage leaves it alive with HP at or below the share named of its maximum HP (R17.7), tested in R8.12 straight after its HP has decreased.
  Damage that brings its HP to 0 fires neither, whether the unit dies or falls under Undying (R21.6).
  A unit healed above the share and brought below it again does not fire a second time.

### 21.2 The Berserker: Final Stand, Undying, Retribution

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 41 | `final_stand` | Final Stand | behaviour | Berserker | The first time it falls to 30% of its HP it becomes intangible for 2 seconds: it cannot be targeted or damaged, and shots pass through it. |
| 42 | `undying` | Undying | behaviour | Berserker | The first time it would die it instead freezes, intangible, for 2 seconds while its HP rises to 30%, then fights on at double move speed for 6 seconds. |
| 43 | `retribution` | Retribution | behaviour | Berserker | When an enemy within its reach strikes it, it has a 30% chance to strike back at once, without spending its cooldown. |

- **R21.4 Final Stand (treemom: "upon reaching 30%hp for the first time, become intangible (untargetable and does not block bullets) for 2 seconds").** Each unit gains `final_stand_used` (`u8`), 0 at the start.
  When a Berserker whose owner has Final Stand reaches 3/10 of its maximum HP for the first time (R21.3): `final_stand_used` becomes 1 and `intangible_ticks` 60 (Timers, above).
  It goes on moving and attacking through those 60 ticks, at the attack rate its low HP gives it (R8.11), and Lifesteal heals it as always.
- **R21.5 Retribution (treemom: "when struck in melee range (not attacked by melee, but within range of attacking the attacker), has a 30% chance to instantly counterattack the attacker (does not consume attack cooldown or change current targeting)").** The battle state gains a list of pending counters, empty outside steps 5 to 7: pairs (Berserker ID, attacker ID).
  Whenever a living Berserker b whose owner has Retribution is struck by k (R21.2) and is still alive after it, the pair (b, k) is added to the end of the list.
  At the end of the step of the tick in which it was added (step 5, 6 or 7), after everything else the step does, the list is gone through in order and then emptied; for each pair, if b and k are both alive, b is neither frozen (R17.20) nor reviving (R21.6), k is not intangible, k is within b's attack range of b (R6.12) and b has line of sight to k (R8.13): make a roll of 5,033,165 in 16,777,216 (R6.25; 30%, the number of Incendiary Rounds), and on success b counterattacks k.
  A **counterattack** is one melee blow of R8.11 sub-step 3 from b on k with b's damage stat: its splash if it has the Splash tech, Lifesteal and a card's Rending Blades apply as for any blow, a Scout k may dodge it (R21.8), and an `Attacked` event (b, k) is produced.
  It is not an attack of step 6 for a card that counts or changes attacks (Opening Volley, Attrition Doctrine, R20.21).
  It does not change b's `cooldown` or `target`.
  A counterattack does not strike (R21.2), so no counter answers a counter, Toxic Skin does not poison for one, and the list cannot grow while it is gone through.
  The roll is made only for a pair that passes every test, one value of the generator each.
  As she answered (Q457): splash that reaches the Berserker counts as being struck; the counter needs line of sight, as every attack does; counters are made at the end of the step, not in the middle of the blow that caused them, which no player can tell apart at 30 ticks a second.
- **R21.6 Undying (treemom: "after dying for the first time, become intangible and frozen (unable to move, take damage, attack, or be targetted) for 2 seconds while you rapidly regenerate to 30% hp, then return to life at 30% hp with a 2x movement speed buff for 6 seconds").** Each unit gains `undying_used` (`u8`), `revive_ticks` (`u16`) and `haste_ticks` (`u16`), 0 at the start.
  In R8.12, when the HP of a Berserker v whose owner has Undying becomes 0 and `undying_used` is 0, v **falls** and does not die: `alive` stays 1.
  `removed` counts for both units' statistics as always, k joins v's `damagers`, and k's `kills` rises by 1.
  The fall (victim v, killer k) joins this tick's death list, marked as a fall, and step 8 handles it as a death for every kill effect of R8.10 and of this section: v's Death Throes, Scavenge for a Chaff that struck the blow, the soul essence and the copy of R21.16, and any card's effect on a death (her answer to Q456: "experience should only be awarded on the final kill, but all other kill/death effects should occur").
  A fall gives no experience: R17.8 is not applied to it, and v's `damagers` stay as they are for its death.
  A fall is not a death for the end of the battle (R8.15) or for the round result, since v is alive.
  Then `undying_used` becomes 1, `revive_ticks` 60 (Timers, above), and v's `poison_stacks`, `poison_ticks` and `burn_ticks` become 0.
  A unit whose `revive_ticks` is above 0 is **reviving**: it is frozen as R17.20 has it, whatever its `frozen_ticks`, and intangible (R21.1), and nothing but this rule changes its HP.
  A Berserker that falls while it is in the list of attackers of step 6 makes no attack from that moment, and its cooldown is not spent.
  Domain rule 11 (`context/domain.md`, section 12.14) gains the exception: a reviving unit is alive with 0 HP.
  In step 4, for a reviving unit: `revive_ticks` falls by 1 and its HP becomes maximum HP x 3/10 x (60 - `revive_ticks`) / 60 (two R6.10 ratios in that order), so it rises in a straight line and is exactly 3/10 of maximum HP when `revive_ticks` reaches 0; at that moment `haste_ticks` becomes 180.
  `haste_ticks` falls by 1 in step 4, from the tick after the one that set it, so the unit moves at the doubled speed in 180 ticks; while it is above 0 its move speed is doubled, before a slow halves it (R8.5) and on top of Unstoppable.
  The second time its HP reaches 0 it dies as any unit does: the kill effects happen a second time, the killer has a second kill, and R17.8 gives the experience, once.
  A fall caused by Death Throes fires v's own Death Throes, as R8.10 has it for a death (A242).
  A Berserker that has not used Final Stand when it revives uses it the next time damage reaches it, since its HP is then at or below 3/10 (R21.3).
  A team whose only living units are reviving has not lost (R8.15).
  Ours, and small: the killer's `kills` counts the fall as well as the death, being a kill effect; poison and burn are cleared, or a poisoned Berserker would die again the moment it returns; a slow still halves the doubled speed.
- **Order of fields and timers in step 4.** After the list of R20.22: `intangible_ticks`, then `revive_ticks` with its HP, then `haste_ticks`, then `bulk_ticks` with its healing (R21.10), then Regeneration (R21.11), then `acid_ticks` (R21.17).

### 21.3 The Scout: Elusive

**Moved by package 74.** R21.7 and R21.8 now live in section 8.5, the dodge's places in R8.8 and R8.11, its rolls in section 6.4, the unit's two fields in section 6.5 and the numbers in section 12.4; where this section and those differ, they hold.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 44 | `elusive` | Elusive | behaviour | Scout | Each attack gives a stack: +2% chance to dodge a shot or a blow aimed at it. At 7 stacks it is shrouded: it dodges the next one for certain, and the stacks start again. |

treemom: "each attack gain a stack of *elusive*. *elusive* stacks grant 2% increased dodge chance. at 7 stacks, become *shrouded*. When shrouded, gain 100% chance to dodge the next hit recieved. cannot gain elusive while shrouded."

- **R21.7 Stacks.** Each unit gains `elusive` (`u8`) and `shrouded` (`u8`), 0 at the start.
  When a Scout whose owner has Elusive makes an attack (R8.11 sub-step 1) and `shrouded` is 0, `elusive` rises by 1; when it reaches 7, `shrouded` becomes 1 and `elusive` 0.
- **R21.8 The Scout's dodge.** One rule replaces the Evasion roll of R8.8 step 3 and of the instant shot (R8.11), and adds a dodge of melee blows.
  It is asked for a Scout t when a projectile would hit it directly, when an instant shot would hit it, and, only if t's owner has Elusive, when a melee blow is aimed at it (R8.11 sub-step 3, before the damage).
  If `shrouded` is 1: t dodges, without a roll, and `shrouded` becomes 0.
  Otherwise let p = 25 if t's owner has Evasion and the hit is a shot, plus 2 x `elusive` if t's owner has Elusive; if p is 0 there is no roll and no dodge; otherwise make a roll of n in 16,777,216 (R6.25), n being 16,777,216 x p / 100 rounded to the nearest whole number (4,194,304 for 25, as today; 335,544 for 2; 6,207,570 for 37, the most), and on success t dodges.
  A dodge produces `Dodged` and is not a hit: a dodged shot does what R8.8 says of a dodge, and a dodged blow does nothing more, no splash and no Lifesteal, its cooldown spent.
  Splash, bursts, damage over time and grounds are never dodged, as today.
  So a Scout with Elusive alone dodges 2% to 12%, one with Evasion too 27% to 37% of shots, and at 1.5 attacks per second it is shrouded every 4.7 seconds of firing.
  As she answered (Q458): a dodged blow lands no splash on the units beside the Scout either; a melee blow can be dodged by Elusive ("the next hit recieved"), though Evasion's own 25% stays for shots only; the chances add; the stacks start again from 0 when the shroud forms.

### 21.4 The Bruiser: Toxic Skin, Bulk Up

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 45 | `toxic_skin` | Toxic Skin | behaviour | Bruiser | Each enemy that strikes it has a 50% chance to gain a stack of poison. |
| 46 | `bulk_up` | Bulk Up | behaviour | Bruiser | The first time it falls to 50% of its HP, for 10 seconds it takes 30% less damage, heals 20 HP a second and deals 30 more damage. |

- **R21.9 Toxic Skin (treemom: "when struck, apply a stack of poison to the attacker").** When a Bruiser v whose owner has Toxic Skin is struck by k (R21.2) and k is alive and not intangible, make a roll of 8,388,608 in 16,777,216 (R6.25; 50%, Toxin's number), and on success k gains a stack of poison as Toxin gives one (R8.8): `poison_stacks` = min(5, stacks + 1), `poison_ticks` = 120, `poison_by` = v's ID.
  The roll is made straight after the damage and after the hit's own rolls (Toxin, Incendiary Rounds), whether or not the blow killed v, one value of the generator for each time v is struck, and at any distance: a Sniper that shoots the Bruiser can be poisoned too.
  The chance and the distance are her answer to Q459: every attacker, with a 50% roll.
- **R21.10 Bulk Up (treemom: "upon reaching 50% hp for the first time, gain 30% dmg resistance, 20hp/s, and 30 damage for 10 seconds").** Each unit gains `bulk_used` (`u8`) and `bulk_ticks` (`u16`), 0 at the start.
  When a Bruiser whose owner has Bulk Up reaches 1/2 of its maximum HP for the first time (R21.3): `bulk_used` becomes 1 and `bulk_ticks` 300.
  While `bulk_ticks` is above 0 the unit is **bulked up**: every amount it takes is x 7/10 after armour, at least 1 (R21.2), an amount that ignores armour included; the damage x of its attacks is 30 higher (R8.11 sub-step 2, before Charge doubles it); and in step 4 `bulk_ticks` falls by 1, and when it is then a multiple of 15, 0 included, its HP rises by 10, up to maximum HP: twenty times in all.
  The 30, the 20 a second and the 10 seconds are flat: they do not change with the unit's level (R17.7).
  As she answered (Q460): resistance applies after armour; the 30 is doubled by Charge.

### 21.5 Regeneration

**Moved by package 74.** R21.11 now lives in section 8.5, its place in the tick in section 6.6 and R8.11, and its number in section 12.4; where this section and those differ, they hold.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 47 | `regeneration` | Regeneration | behaviour | Bruiser, Sentinel, Dragoon, Seeder | It heals 4% of its maximum HP a second. |

**Changed by A234.** The Sentinel heals 2% a second, 1/100 of its maximum HP each time; the numbers for it below are the ones package 75 measured.

- **R21.11 (treemom: "regenerate (4%?) max hp/s").** In step 4 of a tick T with T % 15 = 0 (T as in section 6.6), every living unit whose owner has Regeneration for its kind gains maximum HP x 2/100 (one R6.10 ratio), up to maximum HP.
  It heals at all times, in a fight too; it has one level.
  So a Sentinel regains 88 HP a second and a Bruiser 60, and it cancels two stacks of poison.
  The 4% is her number, kept in her answer to Q461: it is the rate of two Field Repairs as that card then was (R20.21; 2% a second, before A255) without its three quiet seconds, and package 75 measures it.

### 21.6 What the techs change elsewhere

- **Section 12.3** has 47 techs with these seven; the Berserker has 9, the Scout 5, the Bruiser 9, the Sentinel 7, the Dragoon 6 and the Seeder 9; a `tech` field allows 1 to 47.
- **The battle state (section 6.5).** The tech levels of a kind become 47 `u8`, each unit gains the fields of R21.1 to R21.10 at the end of its fields in the order they are named here, and the list of pending counters is not in the canonical bytes, being empty at the end of every tick; the state's bytes and every golden digest change.
- **The generator (section 6.4).** The Scout's dodge draws where the Evasion roll drew, and Retribution's and Toxic Skin's rolls are further uses, after those R6.22 lists, and Elusive's dodge of a melee blow a new place to draw; a battle in which nobody owns Elusive, Retribution or Toxic Skin draws exactly as before.
- **The largest round plan** names 205 purchases with these ten (three, one, two, and Regeneration for four kinds): 20 bytes more than today, so budget 9 of section 9.3 holds as it reads when the package is built: "under 500 bytes" today (474 + 20 = 494 with five packs), and "under 700 bytes at 3 packs a round" once section 20.11 has changed it (3 x 16 + 205 x 2 + 4 + 146 = 608).
- **Events (R6.6).** No new event: an intangible unit, a reviving one, a shroud and a bulked-up unit are read by `render` from the unit's fields, as poison and burn are.
- **Looks (sections 10.6 and 12.9),** none relying on colour:
  an intangible unit is drawn as its outline only, dashed, with no fill, and its health bar hollow;
  a reviving unit the same, with its health bar filling;
  a shrouded Scout has a second, dotted ring just outside its own;
  a bulked-up Bruiser has a second hexagon outline just outside its own;
  a unit with haste shows two small chevrons behind it (with reduced motion: the same, still).
  The unit card names them: "Intangible", "Reviving", "Elusive xN", "Shrouded", "Bulked up", "Haste", and "Regenerating" for a unit with the tech.
- **The Units guide (section 10.15)** lists the seven techs with the Effect texts above; the wording is ours, for treemom to read in package 75's pull request.
- **The AI** buys each as it buys any behaviour tech (R8.32).
- **Golden scenarios and the benchmark (sections 13.8 and 9.3).** A small scenario per tech in which it is seen to fire; `duel-2000` and `ffa-5000`, whose players own every tech, own these too, and package 75 measures budgets 1 to 4 again.

### 21.7 The Summoner

**Moved by package 76.** The two rows now live in section 12.1 with their derived values in section 12.13, the pack's row in section 12.2, the Summoner's techs in section 12.3, R21.12 and R21.13 in section 8.1, R21.14 in section 8.7 with its place in the tick in section 6.6, its fields in section 6.5 and R8.14, its numbers in section 12.4 and its offsets in section 12.7; a Thrall's level in R17.7, its experience in R17.8 and its unit value in R8.16; where this section and those differ, they hold.
What a reinforcement card does for a Thrall (R20.19) is in R21.13 there.

treemom: "summoner (T3) -- creates some sort of spawned unit, with various playstyles deriving from techs. summoned unit should be a melee unit to start, with around 300 hp. summoned every 7 seconds (provisional number)", and "the summoner (which does not have an attack projectile of its own)".

A sixteenth kind that can be bought, number 15, after the Seeder, and with it a kind that cannot: the unit it summons, the **Thrall**, number 16 ("Thrall" is a working name; only the text table and this section change with it).
Their rows of section 12.1:

| Kind | HP | Damage | Range | Min range | Attacks/s | Projectile | Projectile speed | Move speed | Radius | Armour | Splash radius | Barrier radius | Barrier HP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Summoner | 1,200 | 0 | 200 | 0 | 0 | summon | 0 | 60 | 15 | 0 | 0 | 0 | 0 |
| Thrall | 400 | 120 | 30 | 0 | 1.0 | none | 0 | 130 | 6 | 0 | 0 | 0 | 0 |

The Summoner's row of section 12.2; the Thrall has none:

| Pack | Kind | Rows | Columns | Size | Cost | Tier | Unit value | Spacing | Width | Height |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Summoner | Summoner | 1 | 1 | 1 | 300 | 3 | 300 | 37.5 | 30 | 30 |

- **R21.12 The Summoner.** Its projectile is "summon", a fourth word of that column that is not a projectile kind of the battle state: the Summoner is ranged by domain rule 10, attacks nothing and damages nothing.
  It is never in the list of attackers of R8.11, its `cooldown` is not used, and its attacks per second of 0 is never divided by.
  It chooses a target and moves by R8.3 and R8.4 as every unit does, so it walks towards the enemy and holds at its range of 200.
  The pack is one Summoner for 300 gold (tier 3), named "Summoner"; a surviving one takes 300 life points, and its death gives its pack's whole experience, 1,080 (section 12.4).
  The numbers are ours but for the tier, and she took them as proposed (Q462): the HP of a back-line kind that is worth killing first, the Seeder's pace, and a range that keeps it behind a front line.
- **R21.13 The Thrall, a spawned kind.** A spawned kind has a row in section 12.1 and in the look table and none in section 12.2: it is not in the shop, cannot be banned, placed or named by a plan (R8.22 rejects it), has no card on the Draft/ban screen, no row or column of the AI's counter table and no category or role.
  A Thrall's stats for a player are its row with that player's techs for the **Summoner** applied as R8.1 applies them (treemom: "stat techs like damage, armor, and health apply to the spawns and the summoner"); no tech is bought for the Thrall.
  Its level is the level of the Summoner that summoned it, at that moment (R17.7), so the level bought for a Summoner's pack doubles its Thralls' HP and damage as it doubles the Summoner's HP.
  Its unit value is 15 wherever a rule reads a unit value (life points, a free-for-all's points, a card), and its tier is 1 where a rule reads a tier, so Scavenge leaves one Chaff for it; when it dies it gives 30 experience x its level (R17.8), a Skirmisher's.
  A reinforcement card that changes the Summoner's stats (R20.19) changes its Thralls' row in the same way, in the order R8.1 and R20.19 give; Ranged Spawns sets the range to 140 at its place in that order.
  Its damage, kills and experience count for the pack of its Summoner (`pack_id`).
  The row is ours but for "a melee unit to start, with around 300 hp", and she took it and the name as proposed (Q463): three Chaff of HP in one body that hits like a Chaff and a half, quick enough to reach the front from behind it; that it takes its Summoner's level, its value, its tier and its experience are ours too.
- **R21.14 Summoning.** Each unit gains `summon_ticks` and `summoned` (`u16` each); a Summoner has `summon_ticks` = 210 when it is created, at the start of a battle or in it (R21.16), and every other unit 0.
  At the end of step 8 of the tick, after every kill effect, for each living Summoner s that is not frozen, in ID order, the list being the Summoners alive at that moment: `summon_ticks` falls by 1, and at 0 it becomes 210 and s summons one Thrall.
  A frozen Summoner's timer stands still.
  It summons from the start of the battle, whether or not an enemy is near, the first Thrall in the 210th tick, and without a limit: a battle of 90 seconds is at most 12 Thralls a Summoner.
  The Thrall appears at s's position plus offset number (`summoned` mod 20) + 1 of the Chaff Bay table (section 18.3, in section 12.7 once package 55 has moved it), then moved as Scavenge moves a new position (R8.10); `summoned` then rises by 1.
  It is created as Scavenge creates a unit: the next spawn ID of s's owner (R6.19), s's `owner`, `team` and `pack_id`, the kind Thrall, `level` = s's level, `alive` = 1, full HP at the count of R21.19 that includes it (a copy of R21.16 likewise), `start_pos` and `anchor` = its position, and zero in every other field; a `Spawned` event is produced, and it acts from the next tick, as Scavenge's Chaff do.
  Since package 79 a Summoner summons 4 Thralls at once, the first group in the battle's first tick, each with 400 HP and 120 damage, where it summoned one of 300 HP and 45 damage at a time and the first in the 210th tick (A239, treemom's numbers after package 79's measurement: "4 thralls, 400 hp, 120 dmg"), `summon_ticks` is 1 at creation, 13 groups come in 90 seconds, and `summoned` counts from 0 to 19 and starts over (A241); the sentences above are the rule as first written, the row's reason there is that of its first numbers, and section 8.7 holds.
  210 ticks is a number of section 12.4.
  As she answered (Q464): the timer runs from the first tick; there is no limit on living Thralls.
- **Techs.** The Summoner has eight: Armour, Hardened Frame and High-Caliber, which each gain the Summoner in their "Applies to" column and keep their three levels, and the five of sections 21.8 to 21.11.
  "Stat techs like damage, armor, and health" is these three and no other (Q462).
  Armour and Hardened Frame change both the Summoner and its Thralls; High-Caliber changes the Thralls only, 15% more of 0 being 0.

### 21.8 Ranged Spawns

**Moved by package 76.** The tech's row now lives in section 12.3, its change in the table of R8.1, and R21.15 in section 8.1; where this section and those differ, they hold.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 48 | `ranged_spawns` | Ranged Spawns | stat | Summoner | Its Thralls shoot: attack range 140. |

- **R21.15 (treemom: "turn spawned units into ranged units, with range 140").** A stat tech of one level that changes the Thrall's row for its owner and nothing of the Summoner's: attack range = 140, projectile = bullet, projectile speed = 350.
  Its damage, attacks per second and HP stay (her answer to Q466).

### 21.9 Necromancy

**Moved by package 77.** The tech's row now lives in section 12.3, R21.16 in section 8.7 as effect 8 of R8.10, `essence` in section 6.5 and its number in section 12.4; where this section and those differ, they hold.
The unit card's line now lives in section 10.6.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 49 | `necromancy` | Necromancy | behaviour | Summoner | Each unit that dies within its range gives it soul essence. At 15, the next unit to die there rises again on its side. A risen unit rises only once. |

- **R21.16 (treemom: "whenever a unit (allied or enemy) dies within summoner's range, gain a stack of "soul essence". At 15 stacks, spawn a copy of the next unit to die in range").** Each unit gains `essence` (`u8`), 0 at the start.
  A kill effect of R8.10, after the kind's own (Death Throes, Expendable, Scavenge, Chaff Bay, and R21.17 and R21.18): for each death (victim v), for every Summoner s other than v that is alive when this effect begins for v and whose owner has Necromancy, in ID order, with v's position within s's attack range of s: if s's `essence` is below 15 it rises by 1; otherwise, if no Summoner of the same owner has made a copy of v, it becomes 0 and a **copy** of v appears for s's owner; otherwise it stays 15.
  So one death gives each player at most one copy, made by that player's Summoner of lowest ID that stands at 15, and a field of Summoners cannot multiply the dead.
  Every death counts, of any team, s's own Thralls included, but for a copy's: a raised unit rises only once (A232).
  The copy is a unit of v's kind and v's level, with the effective stats and the techs of **s's owner** for that kind, not those of v's owner; it appears at v's position, moved and created as Scavenge creates a unit, with s's `owner`, `team` and `pack_id`, `level` = v's, full HP, `barrier_hp` = its barrier HP stat, `summon_ticks` as R21.14 has it, a shield of R20.21 if its owner holds that card, and zero in every other field, so its once-a-battle techs are unused.
  A copy is a unit of its kind for every rule: its unit value and the experience it gives are those of a unit of its kind's pack at the copy's level (a Thrall's as R21.13 has them), a copied Summoner summons, and its damage, kills and experience count for s's pack.
  Two players' Summoners at 15 each make a copy of the same death.
  A Berserker's fall under Undying counts as a death here (R21.6): it gives essence, and at 15 it is copied while the Berserker itself revives.
  As she answered (Q465): the copy takes its new owner's techs, since a unit's rules read its owner's techs everywhere (R8.1); any kind can be copied; essence starts again from 0; one copy a death for each player.
- The unit card shows "Soul essence N / 15".

### 21.10 Acidic Retort and Healing Spawns

**Moved by package 77.** The two rows now live in section 12.3, the explosion and the healing in R8.10 (section 8.7, effects 6 and 7), the acid ground of R21.17 in section 8.6 and its part of an amount in R8.12, `acid_ticks` and the ground's `acid` in section 6.5 and the numbers in section 12.4; where this section and those differ, they hold.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 50 | `acidic_retort` | Acidic Retort | behaviour | Summoner | A Thrall or a Necromancy copy that dies explodes: 100 damage within 60, and acid on the ground there for 6 seconds that halves armour and adds 20% to damage taken. |
| 51 | `healing_spawns` | Healing Spawns | behaviour | Summoner | A Thrall or a Necromancy copy that dies heals allies within 60 by its maximum HP. |

- **R21.17 Acidic Retort (treemom: "when spawns die, they explode dealing (100?) damage in range (60?), and leaving the effect *acid* on the ground, which shreds the armor of any unit by 50% and amplifies damage against units by 20%").** A kill effect of R8.10: when v is a spawn (R21.19: a Thrall or a copy of any kind) whose owner has it, whatever killed it, every living enemy of v within 60 of v's position takes 100 from v, armour applying, in ID order, with a `Splash` event; the 100 is flat (R17.7).
  Then a ground (R17.18) is created at v's position: `team` and `attacker` v's, `radius` 60, `delay` 0, `ticks_left` 180, and a new field `acid` (yes or no) set; `burns`, `freezes`, `toxic` and `slows` (R20.29) are no, so it does not slow.
  Each unit gains `acid_ticks` (`u16`), 0 at the start: in step 4 it falls by 1 while above 0, and then becomes at least 2 for a unit that stands on a ground with `acid`, of any player.
  While `acid_ticks` is above 0 the unit is **on acid**: its armour is halved and every amount it takes is x 6/5, at the places R21.2 gives; several acid grounds are as one.
  Like every ground it acts on both sides (R17.18), the Summoner's own units included.
  Her answer to Q467: as proposed, and "leave the acid for 6 seconds"; so the acid lies 6 seconds over the explosion's own radius; the explosion is reduced by armour and hits enemies only, as Death Throes does; acid does not stack.
- **R21.18 Healing Spawns (treemom: "when spawns die, they heal for their max hp in a radius of 60").** A kill effect of R8.10, after R21.17: when v is a spawn (R21.19) whose owner has it, every living unit of v's team other than v within 60 of v's position gains v's maximum HP, up to its own maximum HP, in ID order.
  The amount is v's maximum HP as it was when R8.12 killed it, with Soul Link's count (R21.19) before v left it; the death list keeps it with the death.
  It heals allies only, each by the whole amount (her answer to Q468).
- **Every summon counts (A228; treemom, 2026-12-22: "non-thrall copies still get the other summon effects like acidic retort and healing thralls. most effects should apply to all of summoners summons, whether they are specifically thralls or not").** Acidic Retort, Healing Spawns and Soul Link act for every spawn of R21.19, a Thrall or a copy of any kind: a copied Sentinel that dies explodes for 100, leaves acid and heals its allies within 60 by its own maximum HP, 2,200 at level 1 before Soul Link.
  A copied Berserker's fall under Undying fires both, as a kill effect (R21.6), and its death fires them again.
  Two effects stay the Thrall's alone, being changes to the Thrall's row: Ranged Spawns, and the Summoner's stat techs, since a copy has its own kind's row with its owner's techs for that kind (R21.16); that is ours.

### 21.11 Soul Link

**Moved by package 76.** The tech's row now lives in section 12.3, R21.19 in section 8.1, `copied` and `spawns` in section 6.5 and its fraction in section 12.4; where this section and those differ, they hold.

| # | Identifier | Name | Type | Applies to | Effect |
| --- | --- | --- | --- | --- | --- |
| 52 | `soul_link` | Soul Link | behaviour | Summoner | Each of your Thralls and Necromancy copies has +5% HP, armour and damage for every other one of yours alive. |

- **R21.19 (treemom: "for each spawned unit (spawned by any summoner), give other spawns +5% hp, armor, and damage").** A **spawn** is a Thrall, summoned or copied, or a copy of any kind made by Necromancy (her answer to Q469: "Copies count too").
  Each unit gains `copied` (`u8`), 1 for a copy of R21.16 and 0 for every other unit.
  The battle state's header gains `spawns` (8 x `u16`), per slot the number of living spawns its player owns, raised when one is created and lowered when one dies; it stands at the end of the header's fields, after those section 20 adds.
  For a spawn whose owner has Soul Link let n = that number less 1; its maximum HP, its armour and its damage are each its value of R17.7 x (20 + n) / 20 (one R6.10 ratio), read whenever a rule reads them.
  When n rises by one, the spawn's HP rises by what its maximum HP rose by; when n falls, its HP is brought down to its new maximum HP if it is above it.
  The spawns of all of a player's Summoners count together ("any summoner" is any Summoner of the same player); another player's never do; there is no upper limit, so twelve living spawns have +55% each.
  A copy has the bonus on its kind's stats with its owner's techs, so a copied Sentinel beside eleven Thralls has 3,410 HP and armour 93, and a copied Summoner, which counts and gains, has more HP and summons as before.
  A Thrall's armour is 0 before techs, so the armour part does something for it only with the Armour tech.
  A barrier's HP and radius, a unit's speed, range and attack rate are not changed.
  A Berserker copy that falls under Undying is still a living spawn.

### 21.12 What the Summoner changes elsewhere

**Moved by package 76.** The kinds a plan and a ban can name now live in sections 7.2, 8.9 (R8.22), 8.10 and 16.4 (R16.10), the kinds of the battle state, the 52 tech levels, `summon_ticks`, `summoned`, `copied` and `spawns`, and with package 77 `essence`, `acid_ticks` and a ground's `acid`, in section 6.5, the largest round plan in section 9.3, domain rule 3 in section 12.14 and `context/domain.md`, and the Summoner's golden scenarios in section 13.8; where this section and those differ, they hold.
**Moved by package 78.** The looks of the Summoner and the Thrall now live in section 12.9, with the measures this section left open, the shop's stat block and the info box in section 10.5, the unit card's "Soul Link +N%", "On acid" and "Soul essence N / 15" in section 10.6, the acid ground and the mark of a unit on acid in section 12.9 and the guide in section 10.15; where this section and those differ, they hold.
The Draft/ban screen's cards, detail line and layout live in section 10.4 (A238).
The AI and the benchmark scenario below are package 79's.

- **Kinds.** "The 15 kinds" reads "the 16 kinds that can be bought" wherever a rule lists what a player can buy, ban or be shown (sections 7.2, 8.10, 8.12, 10.4, 10.5, 10.15, 12.2, 12.16), and a `kind` field of the battle state allows 0 to 16; a plan, a ban and a card may name 0 to 15 only.
  Domain rule 3 (`context/domain.md`) becomes: sixteen kinds have a pack, and one, the Thrall, is spawned.
- **Section 12.3** has 52 techs; a `tech` field allows 1 to 52; the tech levels of a kind are 52 `u8` for each of the 16 kinds that can be bought.
  Since A281 they are 53, with Swift Summoning, and the largest round plan below names 222 purchases, 6 bytes more; sections 6.5, 7.2, 9.3 and 12.3 hold.
- **The battle state (section 6.5):** the fields `summon_ticks`, `summoned`, `essence` and `acid_ticks` at the end of a unit's, `copied` after them, `acid` at the end of a ground's, `spawns` in the header, and each player's effective stats for 17 kinds.
- **The largest round plan** names 219 purchases with the Summoner's fourteen: 28 bytes more than with the techs of section 21.6: 3 x 16 + 219 x 2 + 4 + 149 = 639 bytes with the cards' fields, so budget 9 as section 20.11 words it, "under 700 bytes at 3 packs a round", holds.
- **Entity counts (section 9.2).** A Summoner adds at most 104 Thralls in a battle of 180 seconds and 208 in the longest a host can set, 10,800 ticks (section 4.4; A239, A253), and Necromancy adds copies; `duel-2000` and `ffa-5000` are not changed, and package 79 adds `summoners-200`, 100 Summoners a side with every tech, and measures budgets 1 to 4 on it (section 9.3).
- **The Draft/ban screen (section 10.4)** shows 16 cards; package 78 makes a mockup of it first, and treemom reviews it.
- **Looks (section 12.9).** The Summoner is a hollow square with a filled dot at its centre, radius 15; the Thrall a teardrop pointing the way it faces, radius 6, never smaller than 3 pixels.
  An acid ground is drawn as a ground with a zigzag edge; a unit on acid shows a small zigzag under its health bar; the unit card says "On acid", and a spawn's with Soul Link "Soul Link +N%".
  The Summoner's info box shows a dash for damage and for attacks per second, and the line "Summons 4 Thralls every 7 s"; its stat block shows the Thrall's row under its own, headed "Each Thrall" (A233).
- **The Units guide (section 10.15)** gains the Summoner: summary "Summons four fighters at once, and four more every seven seconds."; how it is played: "Stands behind the line and grows an army the longer the battle lasts. It cannot fight for itself, so anything that reaches it kills it. Its techs choose what its Thralls are for."
  The wording is ours, for treemom to read in package 78's pull request.
- **The AI.** The Summoner's category is support (R8.33) and its role Support (section 12.15); package 79 runs the counter table again with it (section 12.16).
- **Compatibility.** The Summoner changes the simulation, the plan's allowed values and the match file's contents, so the release that first carries it, 0.7.0 (A237), raises the game version.

### 21.13 What is not in this section

A limit on living Thralls, a Summoner tech with levels, and any change to the reinforcement cards for the Summoner (a variant, a kind upgrade, a drop): the cards of section 20.4 that name a kind by its tier or let the player choose one take the Summoner as they take any kind where the card's row of section 12.17 is open to it (R21.13 says what a stat card does for its Thralls; Swift is closed to it since A255), and no new card is added.

### 21.14 Acceptance criteria

Their mark is "Techs" for the first part and "Summoner" for the second.

| # | Mark | Criterion | Covers |
| --- | --- | --- | --- |
| AC129 | Techs | The data tables hold techs 41 to 47 as sections 21.2 to 21.5 give them, and a test compares them. | UN37 |
| AC130 | Techs | A Berserker with Final Stand brought to 30% of its HP in tick T is, until step 4 of tick T + 60, no unit's target, passed through by a projectile aimed at it, and undamaged by a splash, by poison and by burning ground; it attacks in those ticks; brought to 30% a second time it is not intangible; a blow that takes it from above 30% to 0 does not use Final Stand. | UN37 |
| AC131 | Techs | A Berserker with Undying whose HP reaches 0 in tick T, by a blow or by poison, is alive, frozen and intangible until step 4 of tick T + 60, its HP rising to exactly 3/10 of its maximum then; if it stood in step 6's list of attackers it makes no attack; its killer has a kill and no experience from it, its Death Throes has fired, a Chaff with Scavenge that struck the blow has left Chaff and a Summoner in range has gained essence; it then moves at twice its speed in 180 ticks; with Final Stand unused, the next damage after its return makes it intangible; the next time its HP reaches 0 it dies, the kill effects fire again and the experience is given, once; a team whose last unit is reviving has not lost. | UN37 |
| AC132 | Techs | With a fixed round seed, a Berserker with Retribution struck by an enemy within 60 counters on the rolls section 6.4 gives and on no other; its cooldown and target are unchanged by a counter; a counter lands its splash and Lifesteal; an enemy striking from 61 away or from behind a wall, a strike on a frozen Berserker, and a counter itself, cause no roll. | UN37 |
| AC133 | Techs | A Scout with Elusive has 1 to 6 stacks after as many attacks and is shrouded after the seventh with 0 stacks; shrouded, it dodges the next shot or melee blow aimed at it without a roll and gains no stack until then; with a fixed round seed its dodges at 2% to 12%, and at 27% to 37% with Evasion, are those of the rolls of section 6.4; a splash is never dodged. | UN37 |
| AC134 | Techs | With a fixed round seed, the enemies that strike a Bruiser with Toxic Skin, by a blow, a shot or a splash, from any distance, gain a stack of poison naming the Bruiser on the rolls section 6.4 gives at 50% and on no other, up to five; poison damage, a ground and a counterattack cause no roll. | UN37 |
| AC135 | Techs | A Bruiser with Bulk Up brought to half its HP takes, for 300 ticks, 7/10 of each amount after armour, heals 10 HP twenty times, 15 ticks apart, and deals 30 more damage, 60 more on a Charge; it does so once a battle. | UN37 |
| AC136 | Techs | A Bruiser, a Dragoon and a Seeder with Regeneration each gain 2% of their maximum HP, and a Sentinel 1% (A234), in every tick T with T % 15 = 0, never above it, a level 2 unit twice a level 1 unit's amount; no other kind can buy it. | UN37 |
| AC137 | Techs | A battle with every tech of sections 21.2 to 21.5 in play gives the same digest on Windows and Linux, and every golden scenario in which none is owned ends on the same tick with the same survivors, HP and statistics as before. | UN37, HR2 |
| AC138 | Techs | Each state of section 21.6 is drawn with its mark and named on the unit card, none told apart by colour alone; `mech-harness balance techs` has a row for each of the seven, and its reports are in package 75's pull request. | UI29, UN40 |
| AC139 | Summoner | The data tables hold the Summoner's and the Thrall's rows, the Summoner's pack and techs 48 to 52, and a test compares them; a plan or a ban naming the Thrall is rejected. | UN38 |
| AC140 | Summoner | A Summoner alone summons 4 Thralls at the end of its first tick, its 301st and each 300 after, and each 270, 240 or 210 with one, two or three levels of Swift Summoning (A281), at the offsets of R21.14, with its `pack_id` and its level; a surviving Thrall counts 15 life points, a killed one gives 30 experience x its level and one Chaff to Scavenge, and its kills count for the Summoner's pack; a frozen Summoner's timer stands still; the Summoner never attacks; a Thrall of a player with Armour, Hardened Frame and High-Caliber for the Summoner has the stats worked by hand, and with Ranged Spawns shoots a bullet from 140. | UN38 |
| AC141 | Summoner | A Summoner with Necromancy gains one essence for each death within 200 of it, an ally's too, and none for one at 201; at 15 the next death there leaves a copy of that kind and level on its side with its owner's techs, and its essence is 0; two Summoners of one player at 15 make one copy and the second keeps 15; a copied Summoner summons its first group in the tick after it appeared and a copied Shield has its barrier; a copy's death gives no essence and leaves no copy. | UN39 |
| AC142 | Summoner | A Thrall, and a copied Sentinel, that dies with Acidic Retort deals 100 less armour to each enemy within 60 and leaves a ground of radius 60 for 180 ticks on which a unit of either side has half its armour and takes 6/5 of each amount; with Healing Spawns each ally within 60 gains the dead unit's maximum HP, up to its own. | UN39 |
| AC143 | Summoner | With Soul Link, three living Thralls and a copied Sentinel each have 23/20 of their HP, armour and damage; when one dies the others have 22/20 and no HP above their maximum; another player's spawns change nothing. | UN39 |
| AC144 | Summoner | A battle with Summoners and every tech of sections 21.8 to 21.11 gives the same digest on Windows and Linux; budgets 1 to 4 hold on the scenario of 100 Summoners a side. | UN38, UN39, HR2 |
| AC145 | Summoner | The Summoner can be bought, placed, banned, levelled and read in the Units guide; the Draft/ban screen shows 16 cards at every supported size; a Thrall and an acid ground are drawn with their looks; every plan of an AI at each level in a 15-round match with the Summoner allowed passes validation. | UI30, UN40 |
| AC147 | Techs | A test works one hit by hand through the order of R21.2 on a unit that is marked, on acid (from AC142's package on), short of armour, under Last Stand, bulked up and shielded, and the amount removed is that value. | UN37 |
| AC146 | Playtest | `mech-harness balance` passes its counter checks with the Summoner in the pool, and its reports, with the worth of the Summoner and the `techs` rows of its five, are in package 79's pull request. | UN40 |

### 21.15 Open points

None: treemom answered the sixteen questions Q456 to Q471 on 2026-12-22, and they are recorded in `context/questions-answered/` and in A227.
Her note to Q470 offered the name "Acidic Retort" for the tech her list called acidic retribution, and she chose it the same day (A229: "acidic retort is good yes"); the Berserker's Retribution keeps its name.

### 21.16 Build plan

Packages 73 to 79, on the rules of section 15.6 and of "Parallel branches" in `context/setup.md`.
Packages 73 to 75 are the techs and packages 76 to 79 the Summoner, all for version 0.7.0 (A237); packages 76 to 78 reach `main` in one pull request, and package 79 follows.
Packages 73, 74, 76 and 77 change the simulation and say so in their work files.
All of them need package 55 (Chaff Bay, tech 40, and its offsets) merged.
The techs need nothing of the Summoner, and nothing of the reinforcement cards but the order of R21.2: a package that merges after package 67 or 68 (section 20.14) takes `main` first and places its part of a hit's amount where R21.2 says.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 73 | The Berserker's and the Bruiser's techs: intangible, struck, the order of a hit's amount, reaching a share of HP; Final Stand, Undying and haste, Retribution; Toxic Skin, Bulk Up | `sim` | 6.4 to 6.6, 8.3, 8.5 to 8.8, 12.3, 21.1, 21.2, 21.4, 21.6 | 55 merged | Deep |
| 74 | Elusive and the Scout's dodge; Regeneration | `sim` | 6.4 to 6.6, 8.5, 8.6, 12.3, 21.3, 21.5, 21.6 | 55 merged | Deep |
| 75 | The techs' marks, unit card lines and guide texts; a golden scenario per tech; the `techs` suite's rows, the benchmark and the measurement, with a page for treemom where a number misses | `ui`, `render`, `harness`, `bench` | 9.3, 10.6, 10.15, 12.9, 13.5, 13.8, 21.6 | 73, 74 | Standard |
| 76 | The Summoner and the Thrall: the two kinds' data, the spawned kind in plan checking and the protocol's ranges, summoning, the Thrall's stats from the Summoner's techs and level, Ranged Spawns, Soul Link | `sim`, `protocol`, `session` | 6.5, 7.2, 8.1, 8.8 to 8.10, 12.1 to 12.4, 12.7, 21.7, 21.8, 21.11, 21.12 | 73, 74 merged | Deep |
| 77 | Necromancy; Acidic Retort and the acid ground; Healing Spawns | `sim` | 8.5 to 8.7, 17.9, 20.9, 21.1, 21.9, 21.10 | 76; package 68 merged | Deep |
| 78 | The Summoner's screens: a mockup of the Draft/ban screen with 16 cards for treemom first; the looks, the shop, the info box and stat block, the unit card lines, the guide | `ui`, `render` | 10.4, 10.5, 10.6, 10.15, 12.9, 21.12 | 76; 77 for the acid ground and the essence line | Standard |
| 79 | The AI's category, role and counter table with the Summoner; the harness's suites, the scenario of 100 Summoners and the benchmark; the measurement, with a page for treemom where a number misses | `ai`, `harness`, `bench` | 8.12, 9.3, 12.15, 12.16, 13.5, 19, 21.12 | 76, 77 | Standard |

**Depth and waves.** Packages 73 and 74 run side by side and package 75 follows them: the techs are two packages deep.
Packages 76 to 79 are three deep: 76, then 77 and 78 side by side, then 79; package 76 can start as soon as this section's part two is settled, on a branch cut from `main` that takes `main` again once 73 and 74 have merged.

So that the packages do not meet in one place:

| Package | Owns |
| --- | --- |
| 73 | tech rows 41 to 43, 45 and 46; the unit fields `intangible_ticks`, `final_stand_used`, `undying_used`, `revive_ticks`, `haste_ticks`, `bulk_used`, `bulk_ticks`; everything in R8.3, R8.8 and R8.12 for an intangible unit, a struck unit and the amount; the pending counters |
| 74 | tech rows 44 and 47; the unit fields `elusive`, `shrouded`; the dodge rule; Regeneration's step-4 healing |
| 75 | in `render` and `ui` the marks and texts of section 21.6; the golden scenarios and suites |
| 76 | the kinds' rows, the pack's row, tech rows 48 and 52, `summon_ticks`, `summoned`, `copied`, `spawns`; the 16 and 17 in `protocol` and `session` |
| 77 | tech rows 49 to 51, `essence`, `acid_ticks`, the ground's `acid`; its kill effects |
| 78 | the Summoner's and the Thrall's looks and texts, the Draft/ban layout |
| 79 | the AI's tables, the suites and the scenario |

Packages 73 and 74 both add tech rows and unit fields: the rows stand in the order of their numbers and 73's fields come first, and the second of the two to merge takes `main` first.
Package 74 touches R8.12 nowhere: the dodge is asked before a hit's damage and Regeneration heals in step 4, so the amount's order is package 73's alone.
Each writes its tests in a file of its own, and neither changes the other's rule files.

## 22. Match uploads

This section belongs to the work treemom opened on 2027-01-01 with "let's do match uploads too" (brief B0.24).
It is the third stage of the plan for the AI that she approved in outline on 2026-12-21, the stage R18.18 kept the path `/v1/match` for; her words for it (brief B0.18): "methods for online games to live-report game statistics at the end of their matches, to a database we can use to sample them", and "ability to submit games to a database that can be drawn from for positioning insights and drafts of strong boards".
It is not built until it is merged.
Everything outside this section that it does not change holds as written; sections 2.4, 5.3, 7.11, 10.2, 10.9, 12.11, 13.2, 13.10 and 15.2 each say in one place that this section adds to them.

**What it builds.** With the player's consent, asked when the game first opens, the game sends the file of each match it finishes, with the display names of its players who agreed, to the game's own service; the service stores it; treemom's account fetches the files.
What is made of the files, the board database of the plan's fourth stage and anything the AI reads, is not in this section (section 22.8).

**Decisions.** treemom answered P80.1 to P80.8 on 2027-01-01 (A268 to A271), and P80.12 the same day (A273).
On 2027-01-02 she called the lobby's sharing agreement "a fine way for it to work, too, and probably more replay robust for players" (A274): each game tells the lobby its player's choice, and a copy keeps the names of the players who agreed (R22.12, R22.4).
How that is built is A275, and the prompt's small text for it A276.
P80.9 to P80.11 of `context/open-questions/P80.md` and P81.1 to P81.3 of `context/open-questions/P81.md` are readings she has not answered: a rule that names one of them is written on its default and holds until she does.

### 22.1 Consent: the setting and the prompt

- **R22.1 The setting (A268, A270).** Two keys of `[network]` in the settings file (section 12.11): `share_matches`, off by default, and `share_asked`, off by default.
  While `share_matches` is off the game sends no match, and opens no connection for one.
  The Settings screen's Network page (section 10.9) shows it under the display name, as "Share matches", on or off, with the line "Send each finished match to the game's developers, for improving and balancing the game" under its name.
  It is staged and applied like the page's other settings, and a change acts on the matches that end after the Apply.
  `share_asked` is not on the screen: the prompt below sets it, it is written at once, nothing sets it back, and Apply keeps it as it is.
  An Apply that changes `share_matches` turns `share_asked` on too: a player who chose on the Settings screen is not asked.
- **R22.2 The prompt (A268, A270).** The main menu (section 10.2) asks in a dialog over it (section 10.1, "Dialogs") while both keys are off: so when the game opens for the first time, and at a later start for a player who has not answered, as one who had the game before this section or who closed it with the dialog open.
  It is not shown with the debug tools on (section 13.7) or in a build with no service address (R18.16), which send nothing (R22.3).
  The dialog reads "Share your finished matches with the game's developers, for improving and balancing the game?", under that in small muted text "A match is sent with the display names of the players who share, and without chat. You can change this in Settings, under Network." (A276; P81.2), and has the buttons "Share matches" and "No thanks".
  "Share matches" turns both keys on and writes the settings file at once; the matches that end from then on are sent (R22.3).
  "No thanks" turns `share_asked` on and writes the file at once.
  After either the prompt is not shown again, and the setting stays on the Network page.
  Focus starts on "No thanks", which Escape also answers, as in every dialog (A179; P80.11), so a key pressed to get on does not give consent.
  After the answer focus is back on the control the menu started it on (section 10.2, "States").
- **R22.3 Which matches are sent (A271).** A match can be sent when its file is written with an outcome (section 13.3, field 9 not 0), so at Game over, and all of these hold:
  - some attempt of it has status 1, verified: a battle of it counted;
  - it is not the tutorial's match (section 10.17);
  - it did not start from a situation (section 13.11);
  - the debug tools are off (section 13.7), so a debug build and a run with `--debug` send none;
  - the build has a service address (R18.16).

  A match against the AI is sent like an online one, and so is one that ended in a surrender or a forfeit.
  A replay, the bench scene and the sandbox write no match file (section 13.2) and send nothing.
  In an online match each client decides by its own setting and sends its own copy.
  Each game tells the lobby whether its player shares (R22.12; A274), so a copy holds the display names of the players who agreed and of nobody else (R22.4; A273): the name of a player who has not agreed is in no copy that is sent.
  A match is sent at most once by a client, when its file is written at Game over with `share_matches` on.
  Turning the setting on sends no earlier match.
- **R22.12 The lobby's agreement (A274, A275; P81.1, P81.3).** In an online lobby and match a player's game says to the other players' games whether its player shares, that is whether its `share_matches` is on, and nothing else of its settings.
  A joiner's `Hello` carries it as `shares`, and the host seats the joiner with it; the host's own seat holds the host's; each seat of `Lobby`, and so of `Welcome` and `Start`, carries its `shares` (section 7.2), which is no for an AI's seat and an empty one.
  When the setting changes while the game is in a lobby or a match (an Apply on the Settings screen, which the lobby, the escape menu and Game over open; R22.1), the game says `SetShare` with the new value.
  In the lobby the host gives the sender's seat that value and sends `Lobby`, and no `ready` changes (section 7.3).
  From `Start` the host relays it, as it relays `Speed`, and every client gives that player the value, at Game over too, so that the `Lobby` of a rematch (R7.16) has each seat's choice as it stands.
  A player who is gone keeps the choice their game last said: a change they make after they left the match or lost the connection reaches nobody, and the copies written later go by what they last said (P81.1).
  A joiner whose seat holds another value than its setting, in `Welcome`, in `Start` or in the `Lobby` of a rematch, as after a change made while that message was on its way, says `SetShare` once as it enters the lobby or its match begins.
  A copy goes by the values its game holds when it writes the match's file (R22.4): a player who turns Share matches off before Game over is named in no copy written after their `SetShare` arrived, and one who turns it on is named from then (P81.1).
  No screen shows a player's choice to another player (P81.3), and no event, log line or match file holds it; the other players' games hold it for the length of the lobby and the match.
  Against the AI with no network there is nobody to tell: the player's own seat holds the choice and nothing is said.
  The debug tools change nothing here: a game with them on says its setting as it is, and sends no match itself (R22.3).

### 22.2 What is sent

- **R22.4 The copy (A269, A273, A274; P80.9).** The match file as section 13.3 lays it out and as `session` produced it at Game over, with `started` 0 and with the `name` emptied of every person's seat but the sender's own and those of the players who agreed (R22.12).
  So it holds the game version, the match ID, the layout and the settings, each seat's slot, team, colour and whether it is a person or an AI of which level, the sender's display name, the display names of the other players who share and the names the match gave its AI seats, the ban lists, every round's plans with their nonces and the attempts with their digests, and the outcome.
  The names stay in it: a display name is not counted as personal information here, and the files are to show one player's boards across matches (A269).
  The name of a player who declined, or has not been asked, is in no copy (A273): a game keeps another player's name only while that player's own game says that they share, and its own because it sends only when its player shares.
  The copies the sharing players of one match send have the same match ID, and each holds the names of the players who shared when it was written, so any one of them replays the match with those players named (A274).
  The match says with each file it writes whose names stay: the seats of the people who share at that moment, the local player's among them.
  So a `SetShare` taken in the same update as the match's end counts, and so does one taken before the file of a match the player left is written, as the game goes back to the main menu.
  A file that comes with no such seats keeps no person's name.
  It holds no chat, no network address, no path and no clock time of the player's machine.
  Nothing in it says which seat sent it.
  The file in `matches/` stays as it is, and the copy of a match in a feedback file still has its names emptied (section 13.10).
- **R22.5 The request.** One HTTPS `POST` to the service address (R18.16) plus `/v1/match`, with the copy's bytes packed with gzip as the body, `Content-Type: application/gzip` and the header `X-Game-Version`, made by the client of R18.15 with its limits: 30 seconds for the whole exchange, no redirect followed, the server's certificate checked against the system's roots, no proxy read.
  A copy that packs to more than 256 KiB is not sent: no match comes near that (an eight-player round robin of forty rounds packs to under 8 KiB), and the service takes no more (R22.8).
  A response with status 201 is success; anything else, and any failure to connect, is a failure.
  There is one attempt: a match that was not sent is not tried again, then or at a later start (A271).
  Each attempt, and a copy too large to send, ends with a `match_sent` event (section 22.5), and a failure also with one diagnostics line at level warn that holds the status or the kind of failure and no address.
- **R22.6 Off the play path.** The request is made on a thread of its own, named `match-upload`, started for that one match and ended with it; the match, the Game over screen and a rematch never wait for it.
  Closing the game does not wait for it either: an upload cut off by Quit is lost.
  The feedback upload keeps the worker thread of section 5.3.
- **R22.7 What the player sees (A270).** Nothing: sending is silent.
  No screen says that a match is being sent, was sent or could not be sent; the `match_sent` event and, after a failure, the diagnostics line of R22.5 are the record.

### 22.3 The service

- **R22.8 `POST /v1/match`.** The program of R18.17 takes the copy packed, as R22.5 sends it, or plain; a body that starts with gzip's two bytes is a packed one.
  It refuses a body over 256 KiB as sent (status 413), so that nobody fills the storage through it.
  Of a packed body it keeps only the start, at most the first 1 KiB of what it unpacks to.
  It reads the start of the file and nothing more: the 12 header bytes of R7.2, which must have the four bytes `4D 47 44 31`, type 100, a zero reserved byte and a length of at most 16 MiB; the protocol version, which it keeps; then `game_version`, a version text; then the 16 bytes of `match_id` and the byte `layout`.
  A body without such a start is refused (400).
  The rest of the file has a layout that changes from version to version, so the service does not read it: whether a file is a true match is found when it is fetched and replayed (R22.10).
  Otherwise it stores the body as sent as one object, `match/YYYY/MM/DD/ID.mgm`, ID being 16 random hexadecimal digits, adds one row to the index table `matches` (the time received, ID, `game_version`, the protocol version, the match ID as 32 hexadecimal digits, `layout`, the size of the body in bytes) and answers 201.
  It keeps no sender address, no header of the request and no log of them, as for feedback, and nothing can be read through it.
- **R22.9 The limit.** One address may make 20 requests to `/v1/match` in 60 seconds, counted by a rate limiting binding of its own, so that the eight players of a round robin behind one address are all taken and a match upload never uses up the 5 of `/v1/feedback`; a request over it is answered 429 and stored nowhere.
- **R22.10 Fetching.** `python3 server/fetch.py --matches --since YYYY-MM-DD --out FOLDER` lists the rows of `matches` received on or after that date and writes each object to FOLDER as `ID.mgm`, unpacked, refusing one that unpacks to more than a match file's 12 bytes and 16 MiB.
  A fetched file holds display names, its sender's and those of the other players who share (R22.4): it is a tester's data, kept out of the repository like the files of a data folder (`context/notes.md`, "Hazards").
  Several clients send the same match, and anyone can post to a public address: the table shows each row's match ID, and what reads the files later keeps one copy of a match and only files that `mech-harness verify` replays to the digests they hold.
  The service is deployed as R18.17 says, on a merge to `main`; the new table is made by `schema.sql`, which that deploy runs.

### 22.4 What leaves the machine

- **R22.11** The upload of R22.5 is the third kind of connection the game opens, after a match's and the feedback upload, and the only thing the game sends without a press; it is made only while `share_matches` is on.
  Section 2.4's bullet on network traffic allows it: "and, while the player has turned on Share matches, the game's own service for each finished match (R22.11)".
  The answer to Q11, "no telemetry", is narrowed by this section as it was by A200, and by treemom's answer that asks for the prompt (A268): a player's game still sends nothing about the machine, of the players only the display names of those who agreed, its own player's among them (A269, A273, A274), and nothing at all until that player has said yes.
  Over a match's own connection the game also tells the other players' games whether its player shares, and nothing more (R22.12).
  The service sees the sending machine's network address, as any server does, and does not keep it (R22.8).
  The service has no way for a player to find or take back a match that was sent; the root `README.md` says so where it describes the setting.

### 22.5 Settings, events and versions

- **Client settings (section 12.11),** two keys in `[network]`:

  ```toml
  share_matches = false        # send each finished match to the game's developers
  share_asked = false          # the main menu no longer asks about share_matches
  ```

  | Group | Setting | Values | Default | On the settings screen |
  | --- | --- | --- | --- | --- |
  | Network | Share matches (section 22.1) | on, off | off | yes, with the line "Send each finished match to the game's developers, for improving and balancing the game" |
  | Network | Share matches asked (section 22.1) | asked, not asked | not asked | no: the main menu's prompt sets it |

  A missing key takes its default, so the file's `version` does not rise for these.
  A feedback file's `settings` (section 13.10) holds the two keys, as it holds every key but the three that section leaves out: they are no name and no address.
- **Events (section 13.2).** `match_sent`, with `match`, `bytes` (the size of the copy, unpacked) and `ok` (`true` or `false`), written once for each match the game tried to send.
- **The protocol** is version 8 since the lobby's agreement (R22.12, section 4.4): `shares` in `Hello` and in each seat of `Lobby`, and `SetShare`.
  The match file's layout and the simulation are unchanged.
  A match file's header carries the protocol version (R7.2), so a file written before the rise is one of another version, as after every rise (section 10.16).
- **Threads (section 5.3).** `game` starts one short-lived thread for each match it sends (R22.6).
- **Section 15.2 (Later)** loses "Uploading each match file at Game over, with a consent setting" and gains "The board database and what the AI reads from uploaded matches (the AI plan's fourth stage)".
- **The root `README.md`** gains a section "Share your matches", which says what is sent, the display names of the players who share included, that the other players' games are told the choice and no screen shows it, that it is off until the player says yes, where to turn it off, and that a sent match cannot be taken back.

### 22.6 Screens

- **Main menu (section 10.2).** The prompt of R22.2, a dialog over the menu.
- **Game over (section 10.8)** is as it was: nothing on it tells of sharing (R22.7).
- **Settings (section 10.9),** the Network page: display name; "Share matches" with its line; under "Advanced", the relay address.

### 22.7 Acceptance criteria

Their mark is "Uploads".

| # | Mark | Criterion | Covers |
| --- | --- | --- | --- |
| AC149 | Uploads | With `share_matches` off, a match played to Game over posts nothing to a local test server, also after "No thanks"; with it on, one request reaches `/v1/match` for the match, its body unpacking to a match file with the match's ID, rounds and outcome, the sender's name and the AI seats' names as the match had them, the name of every other person who has not agreed empty and `started` 0, and a `match_sent` event with `ok` true follows; a second write of the file posts nothing more; the Game over screen shows nothing of it. | LG8 |
| AC150 | Uploads | With both keys off and a service address, the main menu opens with the prompt over it and focus on "No thanks"; it does not show with the debug tools on, without a service address, or once either key is on; "Share matches" writes both keys, and the next match played to Game over is posted; "No thanks", and Escape, write `share_asked` alone; after an answer the prompt is gone, at the next start too, and focus is where the menu starts it. | LG8, UI31 |
| AC151 | Uploads | An answer of 500, no answer within the time limit, and no server each leave the Game over screen usable and as it is without sharing, and write `match_sent` with `ok` false and a diagnostics line with no address; nothing is sent again. | LG8 |
| AC152 | Uploads | The service's program, run locally, stores a match file's copy, packed or plain, as sent, and one row of `matches` with its version, protocol version, match ID and layout, and answers 201; it answers 413 for a body over 256 KiB, 400 for a body that does not start as a match file does or does not unpack, and 429 past the limit; a feedback file posted to `/v1/match` and a match file posted to `/v1/feedback` are refused; nothing it stores holds a header or an address of the request. | LG8 |
| AC153 | Uploads | `server/fetch.py --matches` writes each stored copy unpacked under its ID, and `mech-harness verify` passes on a copy the game sent. | LG8 |
| AC154 | Playtest | On a released build, a match played with Share matches on appears in the list `server/fetch.py --matches` prints, and replays. | LG8 |
| AC155 | Uploads | In an online match of two, a joiner whose `share_matches` is on is seated with `shares` yes, and the host's copy holds both names; with the joiner's off it holds the host's name alone; a `SetShare` the joiner says during the match, and one it says in the lobby, changes what the host's copy holds, no `ready` changes for it, and a rematch's `Lobby` has it; the lobby and match screens show nothing of it; clients of protocol versions 7 and 8 refuse each other. | LG8 |

### 22.8 What is not in this section

- What is made of the files: choosing one copy of a match, verifying in bulk, the board database, the AI's openings and the harness's test layouts (the plan's fourth stage), and the positioning model (the fifth).
- Sending a match again after a failure, and sending the matches played before the setting was turned on.
- A way to read, list or delete files through the service.
- Showing a player's choice to the other players on a screen (P81.3); their games are told it (R22.12).
- A line on any screen that says a match was sent (A270).

### 22.9 Build plan

Two packages, 80 and 81, on the rules of section 15.6 and of "Parallel branches" in `context/setup.md`; neither changes the simulation.

| # | Package | Crate | Sections to read | Needs | Tier |
| --- | --- | --- | --- | --- | --- |
| 80 | Match uploads: the two settings keys and the Network page's row; the copy, the client's second path and the upload thread; the main menu's prompt; the event; the service's `/v1/match`, its table and limit; `fetch.py --matches`; the README's section | `settings`, `protocol`, `gamelog`, `game`, `ui`, and `server/` | 5.3, 7.11, 10.2, 10.9, 12.11, 13.2, 13.3, 13.10, 22 | package 60 merged | Deep |
| 81 | The lobby's agreement (R22.12): `shares` in `Hello` and in each seat, `SetShare`, protocol version 8; the session's command for the choice and each player's choice in its match view; the names a copy keeps; the prompt's small text; the README's section | `protocol`, `session`, `game`, `ui` | 4.4, 7.2, 7.3, R7.16, R7.19, R7.20, 22 | package 80 merged | Deep |

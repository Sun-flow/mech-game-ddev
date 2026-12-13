# Design index

One row per system or feature area of the game (brief B10.5).
Each row names the question to settle, the note that lays out the options and evidence, my recommendation, what the first milestone (M1) needs from it, and treemom's decision. **A recommendation is only a proposal.** Nothing here is settled until treemom fills in the decision, in her own words, and it is recorded in `../decisions/` and in the note's Decision section (B10.1 rule 7).
She decided every row on 2026-12-09: see [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).
`SPECS.md` is written only from decided rows.

treemom decided the legacy rows on 2026-12-09 ([decision note](../decisions/2026-12-09-legacy-fates.md)); the rows below that depend on them say so.
All notes are dated 2026-12-09 and written against the proposed defaults in [open-questions.md](../open-questions.md), because the Gate 1 questions were still open.
Where an answer from treemom changes a default, the note is revised first.

## How to read a note

Paths under the root `src/` and `balance/` that the notes cite are at the baseline commit recorded in [setup.md](../setup.md); package 34 removed those folders from the tree (2026-12-11).


Each note has: Summary, What it must do (definition-of-done IDs and legacy rows), Constraints, Options (how it works, costs, risks, what it rules out), Evidence (links with the date checked, spike results quoted, and what was not measured), Recommendation (with the trade-off being chosen), and an empty Decision.

## Systems

| ID | System | Question to settle | Note | Recommendation | M1 needs | treemom's decision |
| --- | --- | --- | --- | --- | --- | --- |
| D1 | Simulation structure | How is the battle simulation laid out, stored and stepped? | [simulation-structure.md](simulation-structure.md) | A dependency-free library crate, arrays in ID order, 30 ticks per second with interpolated drawing, single-threaded | All of it | Option A: our own dependency-free library, arrays in ID order, single-threaded, at 30 ticks per second with drawing smoothed between ticks |
| D2 | Number representation | Floats or fixed-point inside the simulation? | [number-representation.md](number-representation.md) | 32-bit fixed-point (16.16), our own small type; floats only for drawing | All of it | Option A: fixed-point everywhere in the simulation; floats only for drawing |
| D3 | Pathfinding | How do 1000s of units find their way? | [pathfinding.md](pathfinding.md) | One whole-number distance field per team, refreshed a few times a second | Two teams, today's arena, walls if terrain is kept | Option A: one distance field per team |
| D4 | Physics, collision and targeting | How are separation, hits, splash and target search done without all-pairs loops? | [physics-and-collision.md](physics-and-collision.md) | Our own uniform grid with circle and box tests; bounded, staggered target search backed by the distance field | All of it | Option A: our own grid with simple shape tests |
| D5 | Netcode model, match flow and outcome confirmation | How do clients stay aligned and prove it? | [netcode-model.md](netcode-model.md) | Exchange planning inputs (commit, then reveal), simulate locally, compare digests; a mismatch is shown and voids the round, never silently repaired | All of it, for 2 players; no reconnect | Option A: exchange plans (commit, then reveal), simulate locally, compare digests. Mismatch and disconnect rules as proposed (Q26, Q27) |
| D6 | Networking transport and topology | What carries the messages, and who runs any server? | [networking-transport.md](networking-transport.md) | A small transport interface; iroh as the first implementation, relay address in settings; star through the host for more than 2 | Two players; in-memory transport for tests | Option A: iroh behind a transport interface, relay address in settings. More than two players: a star through the host, built and tested for 8 in the first milestone |
| D7 | Hosting and joining | What does the player do to get into a match? | [hosting-and-joining.md](hosting-and-joining.md) | Host copies an invite code, joiner pastes it, both land in a lobby; written failure messages | All of it | Option A: invite code, copied and pasted |
| D8 | Rendering | What draws the game? | [rendering.md](rendering.md) | wgpu 30 with our own small instanced shape renderer | Shapes per unit kind, team markers, effects, interpolation | Option A: wgpu with our own small renderer. Unit looks sit in a small per-kind table, kept simple for now, so a shape can later become a model |
| D9 | Windowing and input | What opens the window and reads input? | [windowing-and-input.md](windowing-and-input.md) | winit 0.30 with our own table of named input actions | All of it, including key rebinding (treemom's decision on L42) | Option A: winit with our own table of input actions, with key rebinding in the first milestone. Selection uses a desktop-style drag box |
| D10 | UI library and accessibility approach | What builds the menus, and how are the accessibility rules met? | [ui.md](ui.md) | egui 0.38, themed, with its test harness for the automated check | Every screen in the wireframes; no screen reader | Option A: egui, themed |
| D11 | Camera | How does the camera move and feel? | [camera.md](camera.md) | Target-and-follow camera: zoom about the camera's ground focus point (treemom's note on L25), one-to-one drag, short tunable easing | All of it | Her own answer: "we discussed camera in the thread directly, so you should get context there. orbiting around a ground focus point, panning due to where the ground is grabbed by the mouse, etc. this should also include unit selection via windows desktop style grab box mechanic." In the thread she agreed to an orbit about a ground focus point with top-down as its starting angle |
| D12 | Settings and display modes | Which display modes and settings, stored how? | [settings-and-display.md](settings-and-display.md) | Windowed, borderless and exclusive (where the platform has it) with a revert prompt; grouped settings in a TOML file | All groups except Audio | Option A: three modes with a safe-revert prompt; settings in a TOML file |
| D13 | Serialization and state digest | How are messages, match files and digests encoded? | [serialization.md](serialization.md) | postcard in a versioned envelope; explicit field-by-field BLAKE3 digest | All of it | Option A: postcard in a versioned envelope, with the field-by-field BLAKE3 digest |
| D14 | Logging | What is logged, in what format, with what identifiers? | [logging.md](logging.md) | Typed game events as JSON lines plus `tracing` for diagnostics; players identified by per-match ID only | All of it | Option A: a defined list of game events as JSON lines, plus `tracing` for diagnostics |
| D15 | Dev tools and test environment | Which tools prove determinism and performance? | [dev-tools-and-testing.md](dev-tools-and-testing.md) | Headless harness, golden digests, in-process two-client test, budget benchmark, debug overlay | All of it | Option A: tools as small programs beside the game |
| D16 | Audio | Is there sound, and with what? | [audio.md](audio.md) | None in M1; keep an event hook; `kira` when audio is scheduled | Nothing | Option A: no sound in the first milestone; an event hook is kept |
| D17 | Build and packaging | How is the code split, built and handed to players? | [build-and-packaging.md](build-and-packaging.md) | A workspace with `sim` as its own library, a pinned toolchain, zipped release builds | Workspace, pinned toolchain, a zip per platform | Option A: a workspace of small crates, a pinned toolchain, a zip per platform |
| D18 | Arena and player layout to 8 | What does "up to 8 players" look like on the field? | [arena-and-player-layout.md](arena-and-player-layout.md) | Layout as data; the duel is the only row in M1; "two sides" proposed as the first larger mode | The duel layout, read from data | Option A: layout as data; the duel now, "two sides" as the first larger mode later |

## Feature areas without a note of their own

These rows have no separate design note, either because the brief fixes the answer or because the choice is a legacy fate that treemom decides in [legacy.md](../legacy.md).

| ID | Area | Question to settle | Where it is covered | Recommendation | M1 needs | treemom's decision |
| --- | --- | --- | --- | --- | --- | --- |
| D19 | Language | Which language? | Brief B5.1 | Rust | Rust | fixed by brief B5.1 |
| D20 | Platforms | Which operating systems? | Brief B5.6; open question Q8 for versions | Windows 10 and 11, Linux x86-64 on X11 and Wayland (Q8 default) | Both platforms | fixed by brief B5.6; versions as the answer to Q8 |
| D21 | Test command and code rules | What gates a change? | Brief B8, B9; definition of done CQ1 to CQ15 | As the brief states | As the brief states | fixed by brief B8 and B9 |
| D22 | Units, packs, techs, economy and match rules | Which of the old game's content carries over, with which numbers? | Legacy rows L2 to L7, L9, L14, L16; Q1, Q2, Q3, Q24; [balance-parity.md](balance-parity.md) | Carry all 13 kinds and the rows marked M1 in the legacy audit, with the code's numbers; rule on the two tech differences the parity note found | The 13 kinds (brief B3.2) plus whatever treemom picks under B7.6 | As proposed: all 13 kinds, packs, 31 techs, economy and match rules with the code's numbers. Chaff cannot buy Armour Boost (as the code). Sentinel Barrier works as the balance document says (radius 40, 1,500 HP) |
| D23 | Terrain | Do walls and cover exist? | Legacy row L10; [pathfinding.md](pathfinding.md) | Walls in M1 (they are what pathfinding is for); destructible cover later | Walls, if treemom agrees | As proposed: walls in the first milestone as a host option; destructible cover later |
| D24 | AI opponent | Is there an offline opponent? | Legacy row L12; [dev-tools-and-testing.md](dev-tools-and-testing.md) | treemom decided keep, M1 for L12: the opponent as it behaves today, with both builders, issuing planning actions like a player. To confirm: whether the counter-picking builder is in M1 | The opponent of L12 | Both builders, as today: the random builder and the counter-picking builder |
| D25 | Randomness | Where do random numbers come from? | Legacy rows L38, L51, L60 and Lesson 23; [simulation-structure.md](simulation-structure.md) | A generator owned by the simulation state, seeded per round from a shared seed, included in the digest | All of it | As proposed: one generator in the simulation state, seeded per round from a shared seed, in the digest |
| D26 | Visual style and team identity | How do units and teams look? | Legacy rows L15, L27; [rendering.md](rendering.md), [ui.md](ui.md) | Flat shapes, one per unit kind. treemom's note on L15: colour-blind-friendly palettes for now. To confirm: colour only, or colour plus a marker so that W4 holds as written | All of it | Colour-blind-friendly palette plus a pattern or marker, so W4 holds as written. "a pattern or marker is a good visual indicator i hadnt considered. as long as we keep it clear what specific unit something is (via differentiation in shape and size), patterns are a perfect method. markers could be valid and interesting too, i would like to explore that but worry it would visually bloat if it didnt fit on top of the unit." |
| D27 | Screens and flow | What is on each screen and where does each control lead? | [wireframes/](wireframes/README.md); legacy rows L17 to L24 | The ten screens in the wireframes | All ten | As proposed: the ten screens, with chat and a key-binding page added. "we can streamline and improve this menu flow, as well. the spec should try to propose a user-friendly flow that is robust to many areas of the game." |
| D28 | Chat | Can players send text? | Legacy row L13 | treemom decided keep, M1 for L13. Proposed rules: chat as in the old game, in the lobby and in a match; sent only to the players in that match; never written to log files; 200-character limit; a per-player mute; no word filter | Text chat | As proposed: chat as in the old game, in the lobby and in a match; only to players in that match; never in log files; 200 characters; per-player mute; no word filter |

## How the choices depend on each other

- **Fixed-point (D2) rules out a float physics engine (D4)** and makes canonical digest bytes simple (D13).
- **The netcode (D5) depends completely on a deterministic simulation (D1, D2)** and needs only reliable ordered messages, which is why the transport (D6) can be chosen for convenience rather than speed.
- **Rendering, windowing and UI (D8, D9, D10) are one set.** egui 0.38 needs winit 0.30 and wgpu 30.
  Choosing macroquad for any one of them changes all three, and puts the display modes (D12) and the automated accessibility check out of reach as written.
- **The invite's form (D7) follows the transport (D6):** a long pasted code with iroh, a short typed one with a relay of our own.
- **Team count and arena size (D18) set the cost of pathfinding (D3).**
- **Dev tools (D15) assume the simulation is a library (D1, D17) and the transport is behind an interface (D6).**

## What the spikes and checks found

| Finding | Source |
| --- | --- |
| All-pairs separation and targeting: 45.7 ms per tick at 5,000 units. Grid: 5.0 ms, of which separation is 0.94 ms | [neighbour-queries](../../spikes/neighbour-queries/README.md) |
| A* per unit: 21.5 ms per tick at 5,000 units. Distance fields: 0.33 ms per tick for two teams | [pathfinding](../../spikes/pathfinding/README.md) |
| Float add, subtract, multiply, divide and square root matched bit for bit between Linux and Windows; sine, cosine, logarithm and power did not. Fixed-point matched everywhere at 0.23 ms per tick | [fixed-vs-float](../../spikes/fixed-vs-float/README.md) |
| With inputs exchanged before the battle, latency and loss cause no stall; all digests arrive within 846 ms at worst (8 players, 300 ms round trip, 2% loss) | [netcode-latency](../../spikes/netcode-latency/README.md) |
| Unit and pack numbers in the code match the balance document; five tech differences | [balance-parity.md](balance-parity.md) |
| Drawing 5,000 units and their projectiles with wgpu takes 2.7 ms per frame on a laptop's integrated graphics and 0.7 ms on its discrete graphics, at 1920 x 1080 | [render-speed](../../spikes/render-speed/README.md) |
| iroh on Windows, both ends on one PC: connected in 88 ms, direct path after 180 ms. Home network to a cloud machine: connected through the relay in 79 ms, direct path after 336 ms, median round trip 26.8 ms. Two home routers facing each other: not run | [transport-connect](../../spikes/transport-connect/README.md) |

Not measured anywhere yet: a connection between two home networks that are each behind their own router, drawing speed on the reference machine of the performance budget, and a whole simulation tick rather than separate kernels.
Each note says so under Evidence.

## First milestone, in one place

Needed: D1 to D15, D17, D18 (duel only), D22 to D28 as treemom decided them in the legacy audit ([decision note](../decisions/2026-12-09-legacy-fates.md)): the 13 unit kinds, techs, economy, build phase, draft/ban, walls, the AI opponent, chat, key rebinding.
Waiting: audio (D16), matches of more than two players (the networking already supports them), reconnect, screen-reader support, destructible cover.

One proposal beyond the legacy audit's M1 marks (B10.5 "if `legacy.md` holds something that should join the first milestone and is not named there, propose it"): none.
The rows already marked M1 there are the ones these notes assume.

## Other files here

| File | What it holds |
| --- | --- |
| [balance-parity.md](balance-parity.md) | Reference: the code's numbers compared with `balance/` (Q3), both at the baseline commit |
| [balance-testing.md](balance-testing.md) | Process: how units and techs are measured with `mech-harness balance`, the targets a balance change aims for, and the steps for a new kind, tech or number |
| [wireframes/](wireframes/README.md) | A text wireframe of each core screen and the flow between them |

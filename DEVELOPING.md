# Developing Mech Game Dev

How to build, test and release the game from source. Players start from [README.md](README.md); player-facing changes are in [PATCH_NOTES.md](PATCH_NOTES.md).

The game is an auto-battler RTS in Rust. Every client simulates each battle from the same inputs, so every client reaches the same result for the same reasons, and the clients compare digests of the battle state to confirm it.

## Status

The first milestone is built from [`SPECS.md`](SPECS.md); where it stands is in [`context/todo.md`](context/todo.md). The networking, the protocol and the simulation already take up to 8 players; the board for more than 2 is for a later milestone.

The April 2026 prototype this replaces is in the git history, up to the baseline commit named in [`context/setup.md`](context/setup.md).

## Requirements

- The Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (1.100.1, with `rustfmt` and `clippy`); `rustup toolchain install`, run in this folder, installs it.
- A C compiler, which some of the pinned crates need to build.
- To run the game: Windows 10 or 11 on x86-64, or Linux on x86-64 with a desktop under X11 or Wayland and graphics drivers with Vulkan or OpenGL. On Linux the window and graphics libraries (X11 or Wayland, xkbcommon, Vulkan or OpenGL) are loaded when the window opens; nothing else is needed to build or to run the tests.

## Running the game

```bash
cargo run --release -p game
```

The program is `mech-game`. Command-line options go after `--`, for example `cargo run --release -p game -- --instance second` for a second copy on the same machine. An option it does not understand prints the list of options and exits with status 2. The options are in `SPECS.md` section 13.1.

Two environment variables of the graphics library choose what the game draws with: `WGPU_POWER_PREF=low` asks for the low-power adapter (on a laptop, the integrated graphics; without it the game asks for the high-performance one), and `WGPU_BACKEND=gl` tries the OpenGL fallback. The bench scene (`--bench-scene duel-2000`, `SPECS.md` 9.3) writes its result, with the adapter's name, type and backend, as one line of the diagnostics file, since on Windows standard output shows only when sent to a file or a pipe. The performance budgets are judged on integrated graphics (`SPECS.md` 9.1), so measure them with `WGPU_POWER_PREF=low` on a machine that has both.

The game keeps its settings in `settings.toml` in the per-user configuration folder, and its logs, match files and mismatch reports in `logs/`, `matches/` and `reports/` of the per-user data folder, both in a folder named `mech-game` (on Linux `~/.config/mech-game/` and `~/.local/share/mech-game/`; on Windows `%APPDATA%\mech-game\config\` and `%APPDATA%\mech-game\data\`). Settings > Logging > Open data folder opens the data folder.

## Tests

The gate for every change (`SPECS.md` 13.8), which GitHub's checks run on every pull request; before a push, run the format check, the lints and the tests of the crates you touched, such as `cargo nextest run --workspace -E 'package(sim)'`:

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run --workspace && cargo test --workspace --doc
```

The tests run under [cargo-nextest](https://nexte.st), which runs the tests of all crates side by side and takes about a third of the time of `cargo test`. Install version 0.9.154 once with `cargo install cargo-nextest --version 0.9.154 --locked`, or in seconds as a prebuilt program from <https://nexte.st/docs/installation/pre-built-binaries/>; its settings are in `.config/nextest.toml`. Without it, `cargo test` runs the same tests.

On Windows, linking every test program at once can run the linker out of memory (error LNK1102, seen with 23 GB); there, cap the parallel builds with `cargo nextest run --workspace --locked --build-jobs 2`.

CI adds `--locked` to the clippy and test parts, runs `python3 context/check.py`, and compares every golden scenario's digests with those of `main`, on Windows and on Ubuntu, and the two systems' with each other (`.github/workflows/ci.yml`); `python3 context/golden_digests.py` makes the same comparison locally. The digests are not committed: a pull request that changes the battle result says so with `Sim: yes` in its work file or `sim` in its log entry's Compatibility line. Two tests need the internet and are ignored by default; run them with `cargo nextest run --workspace --locked --run-ignored only`.

## Tools

Two command-line programs live beside the game:

- `mech-harness` (`cargo run -p harness -- ...`) runs without a window:
  - `run FILE` replays a match file and prints its digests and results;
  - `verify FILE` replays a match file and checks it against what it recorded;
  - `compare REPORT_A REPORT_B` names where two mismatch reports first differ;
  - `report-match REPORT --out FILE` writes out the match file a mismatch report holds, for `run` and `verify`;
  - `scenario NAME` runs a golden scenario and prints its digests, and `scenario --list` names them;
  - `play --seed N --rounds R --builder A --builder B --out FILE` plays a match between two AI players (`random`, `easy`, `medium` or `hard`) and writes its match file; with `--layout ffa-4` or `--layout rr-8` it plays a free-for-all of four or a round robin of eight AI players;
  - `cards --seed S --rounds N` prints the reinforcement cards offered in the match `play` plays with that seed between two `medium` players;
  - `balance SUITE` measures units, techs and cards in headless battles; `--card improved:Ranger` gives side A of every matchup a card and `--card-b` side B (`context/design/balance-testing.md`).
- `mech-bench` (`cargo run --release -p bench -- ...`) measures the simulation's performance budgets: `duel-2000`, `ffa-5000`, `field`, `ffa4-3000`, `rr8-4000` or `summoners-200`, or all of them with no argument. It prints one line per budget and exits with status 1 if a first-milestone budget is over its limit. `mech-bench steps` judges no budget: for `duel-2000` and `ffa-5000` it prints the average time of each part of the tick and its share (`SPECS.md` 9.3); the bench scene's result does the same for the phases of a frame.

## Crates

One Cargo workspace (`SPECS.md` section 5.1):

| Crate | What it holds |
| --- | --- |
| `sim` | The fixed-point number type, the data tables of every game number, the match and battle state, the tick, the digest, the generator and the fixed scenarios. No dependencies, no input or output. |
| `protocol` | Network messages and their encoding, digests and commitments, the invite code, the match file, the game-event and mismatch-report types |
| `net` | The `Transport` interface, the iroh transport and the in-memory transport for tests |
| `ai` | The AI's levels (Easy, Medium, Hard) and the random builder kept for tests |
| `session` | The lobby and the match state machine for one client, headless: messages, time and randomness in; messages, events and a view out |
| `gamelog` | Everything written to the data folder: game events, diagnostics, match files, mismatch reports |
| `settings` | Client settings, the input-action table and key bindings, the settings file |
| `camera` | The camera and its maths, with no window |
| `render` | The wgpu renderer of the world, the look table and the team table |
| `ui` | Every screen in egui, the theme and the table of all player-facing text |
| `game` | The program `mech-game`: window, event loop, input, frame loop, clock, clipboard |
| `harness` | The program `mech-harness` |
| `bench` | The program `mech-bench` |

## Making a release

A release is built and published by GitHub Actions ([`.github/workflows/release.yml`](.github/workflows/release.yml), `SPECS.md` 13.9) and is a zip per system holding the program and [`release/README.txt`](release/README.txt). VERSION is the version of the `game` package. On Windows the C runtime is linked statically, by [`.cargo/config.toml`](.cargo/config.toml); Windows builds are not signed in the first milestone, which the README in the zip explains.

1. Make sure [`patch-notes/`](patch-notes/README.md) holds every change players will see, one file per merged piece of work, following the rules at the top of [`PATCH_NOTES.md`](PATCH_NOTES.md). `python3 context/release.py pending` prints the rows the release will list.
2. Make the release pull request from the newest `main`:

   ```bash
   python3 context/release.py prepare 0.5.1 --summary "The fifth playtest build: what it brings."
   ```

   It raises the version in `Cargo.toml` and `Cargo.lock`, gathers the rows of `patch-notes/` (and any left in an Unreleased section) under `## 0.5.1 (date)` (New, then Changed, Fixed, Removed), moves the rows of `SPECS-decisions/` and `context/questions-answered/` to the end of their tables, with the usual Known issues for a new version and deletes those files, and changes the version in `README.md`, `release/README.txt` and `context/status.md`. It writes the record `context/releases/0.5.1.md` and a log entry, runs `context/check.py`, pushes the branch `release-0.5.1` and opens the pull request with `gh` (or prints its link). `--no-push` stops before pushing; `--final-review "pass | sections B and E"` fills the record's final-review row.
3. Read the pull request, change any wording in it, and merge it once CI passes.
4. Push the tag:

   ```bash
   python3 context/release.py tag 0.5.1
   ```

   The Release workflow builds both zips on GitHub's Windows and Ubuntu 24.04 runners, starts each one until its events file says `app_started` 0.5.1, and, once CI on that commit of `main` has passed, publishes the release `v0.5.1` with the patch notes section as its text, both zips and `SHA256SUMS.txt`. Follow it under Actions, Release. It refuses a version that is already released.

To build the zips without publishing, run the workflow by hand (Actions, Release, Run workflow, on any branch): the zips are kept as the run's artifacts. A pull request that changes the workflow, `context/release.py` or `release/` does the same, and so does each push to `main`, which keeps the build cache warm for the next tag: a release build then takes about 2 minutes instead of 10.

To build a zip by hand instead, on Windows in PowerShell:

```powershell
cargo build --release --locked
Compress-Archive -Path target\release\mech-game.exe, release\README.txt -DestinationPath mech-game-VERSION-windows-x86_64.zip
```

On Linux:

```bash
cargo build --release --locked
zip -j mech-game-VERSION-linux-x86_64.zip target/release/mech-game release/README.txt
```

`python3 context/release.py smoke ZIP VERSION` checks a zip the way the workflow does.

## How the project is run

- [`SPECS.md`](SPECS.md) says what the game is and exactly how it behaves.
- [`context/README.md`](context/README.md) is the rule book and the project's memory: the brief, the definition of done, the decisions, the plan and the session routine. Agents start from [`AGENTS.md`](AGENTS.md) or [`CLAUDE.md`](CLAUDE.md).
- The `condense-repo` skill in `.claude/skills/` finds duplicate code and unused files, for cleanup passes.

## Licence

No licence has been chosen yet.

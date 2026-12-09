---
title: Design note: build and packaging
topic: design
sources:
  - Brief B5.1, B5.6, B8, B9, B10.6; definition of done TC1, TC6, TC8, S10, DV6, CQ1, CQ14; legacy.md rows L28, L40 and Lessons 13, 22
  - Rust stable channel manifest; cargo-dist README; wgpu README; crates.io API for cargo-dist and cargo-deny. All checked 2026-12-09
updated: 2026-12-09
status: stable
---

# Design note: build and packaging

## Summary

Three things are decided here: how the code is split into crates, which Rust toolchain everyone uses, and how a playtester gets a runnable game. The recommendation is a Cargo workspace with the simulation as its own dependency-free library, a toolchain pinned in the repository so treemom's machine, the cloud machine and any CI build with the same compiler, and for the first milestone a plain release build zipped per platform. A release tool that builds installers can come later.

## What it must do

- Build and run on Windows and Linux (TC6, Q8) with the test command of B9 (CQ1, DV6).
- Keep the simulation a separate module that runs headless (TC8; Lesson 13), and give each feature area a marked region of the code (CQ14; Lesson 22).
- Let the spec state exact toolchain and crate versions (S10).

## Constraints

- No file under `src/`, no `Cargo.toml` and no `Cargo.lock` changes until `SPECS.md` is merged; this note only proposes.
- Dependency licences must fit Q14 (permissive only).
- The machines seen so far have different compilers: the cloud machine has Rust 1.97.0, treemom's Windows machine has 1.94.1, and current stable is 1.100.1.

## Options: workspace layout

### A. A workspace of small crates (recommended)

| Crate | Holds | May depend on |
| --- | --- | --- |
| `sim` | Simulation state, rules, digest, data tables | nothing |
| `protocol` | Planning actions, network messages, match-file format | `sim` |
| `net` | Transport interface, the real transport, the in-memory test transport | `protocol` |
| `client` | Window, renderer, UI, camera, input, settings, logging, the game loop | all of the above |
| `harness` | Headless runner and replay tool | `sim`, `protocol` |
| `bench` | Budget benchmark | `sim`, `protocol` |
| `relay` | Only if the transport decision needs a server of ours | `protocol` |

- **How it works.** Cargo enforces the direction: `sim` cannot reach rendering or networking because it does not list them.
- **Costs.** A little more ceremony than one crate.
- **Risks.** Too many tiny crates slow nothing down at this size; the list above is the whole of it.

### B. One binary crate with modules (the old layout)

- **How it works.** Everything under `src/` in one crate.
- **Risks.** Module boundaries are a convention; the old code crossed them freely (L43), and tests could not live outside the binary (Lesson 13).
- **Rules out.** Enforcement of TC8 by the build.

## Options: toolchain

### A. Pin the toolchain in the repository (recommended)

- **How it works.** A `rust-toolchain.toml` names one stable version; `rustup` installs it automatically on every machine. `Cargo.lock` is committed and builds use `--locked`. The version moves by a deliberate pull request.
- **Costs.** An occasional update commit.
- **Risks.** None found. With fixed-point simulation state, outcomes do not depend on the compiler version anyway; pinning removes "works on my machine" from lint and format results.

### B. Whatever stable each machine has

- **Risks.** `cargo fmt` and `clippy -D warnings` results differ between compiler versions, so the gate would pass on one machine and fail on another.

## Options: getting the game to a player

### A. Release build, zipped per platform (recommended for the first milestone)

- **How it works.** `cargo build --release --locked` on Windows and on Linux; the binary and a short README go in a zip. On Windows the C runtime is linked statically so no extra installer is needed. If treemom accepts a CI workflow (Q15), it builds both zips on every tagged commit and attaches them to a GitHub release.
- **Costs.** A small script or workflow.
- **Risks.** A Linux binary built on a new distribution may not run on an older one; building on an older base image is the usual answer. Not tested.

### B. A release tool: cargo-dist

- **How it works.** It generates the release workflow and can produce installers; its README shows a tag push producing a GitHub release.
- **Costs.** Another tool's configuration to keep current.
- **Risks.** More than a two-platform zip needs today.

### C. Players build from source

- **Rules out.** Easy playtesting; every tester would need the Rust toolchain.

## Evidence

All checked 2026-12-09.

- Current stable Rust: 1.100.1, dated 2026-11-25. https://static.rust-lang.org/dist/channel-rust-stable.toml. The cloud machine reports `rustc 1.97.0 (2026-07-07)`; the Windows runs in the spikes used 1.94.1 ([fixed-vs-float spike](../../spikes/fixed-vs-float/README.md)).
- wgpu README: "If you're using `wgpu`, our MSRV is **1.87**." https://github.com/gfx-rs/wgpu
- cargo-dist README: "dist distributes your binaries"; a version tag push "will make this Github Release". https://github.com/axodotdev/cargo-dist. `cargo-dist` 0.34.0, 2026-11-02, MIT or Apache-2.0: https://crates.io/crates/cargo-dist.
- `cargo-deny` 0.22.3, 2026-12-03 (a tool that can check dependency licences against a list, which is how Q14 would be enforced): https://crates.io/crates/cargo-deny.
- The old crate is a single binary on edition 2021 with six direct dependencies (`Cargo.toml` at the baseline); the old async runtime exists only to poll the socket (L40).
- Not tested: a packaged build on a second Linux distribution, and static linking of the C runtime on Windows.
- Unsigned programs and Smart App Control (found 2026-12-09 with the [transport-connect spike](../../spikes/transport-connect/README.md)): a second Windows 11 laptop refused to start the unsigned spike program, offering only "OK" and a link to the store. Microsoft's FAQ: "If the app has a valid signature, Smart App Control will let it run"; "There is currently no way to bypass Smart App Control protection for individual apps". https://support.microsoft.com/windows/smart-app-control-faq-285ea03d-fa88-4d56-882e-6698afdb7003. So an unsigned zip (option A) will not start on such a PC. Whether and when to sign is Q28. Not checked: what signing costs and which services an individual developer can use.

## Recommendation

A workspace with `sim` as a dependency-free library, a pinned toolchain, and zipped release builds for the first milestone. The trade-off treemom is choosing between is a little workspace ceremony with boundaries the compiler enforces (A) against one crate where boundaries are kept by care (B).

## Decision

treemom, 2026-12-09: option A, a workspace of small crates, one pinned Rust version, a zip per platform. A GitHub Actions workflow is added with the first build pull request (Q15). Dependencies carry permissive licences only; no licence file until she chooses one (Q14).

Recorded in [the decision note](../decisions/2026-12-09-design-choices-and-answers.md).

## Open questions

- Q8 (platforms), Q14 (licences), Q15 (CI), all answered. Q28 (signing Windows builds) is answered: unsigned in the first milestone, decided again before builds go to playtesters beyond treemom's own machines.

## Related

- [simulation-structure.md](simulation-structure.md), [dev-tools-and-testing.md](dev-tools-and-testing.md), [networking-transport.md](networking-transport.md), [rendering.md](rendering.md)

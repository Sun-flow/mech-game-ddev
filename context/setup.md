# Setup

How to work in this repository.
One set of rules is in force: this folder.
The old agent setup in `.claude/` was retired on 2026-12-09 (brief B3.4); `.claude/GUIDELINES.md`, which described the old code only and set no rules (Q18), was removed by package 34 on 2026-12-11.

## Session routine

1. **Fetch**, then work on a branch cut from the current `origin/main`, or continue an unmerged branch that covers your task.
   `git fetch origin --prune` comes before reading anything.
2. **Read the "Start here" list** in [README.md](README.md).
3. **Run `python3 context/check.py`** and read all of its output.
   If an unmerged branch covers the same work, read its work file and tell treemom before starting.
   Fix any failure you did not cause.
   If the failure is the spec-before-code rule, stop and tell treemom.
4. **Claim:** in your branch's first commit, add its work file ([work/README.md](work/README.md)) and push.
5. **While working,** record each fact in its home (table below) in the turn you learn it, keep the work file current, and push unfinished work.
6. **Before stopping.** If unfinished: update the work file and push.
   If ready to merge: merge `origin/main` in, tick finished boxes in [todo.md](todo.md), and in one closing commit delete the work file and add a log entry ([log/README.md](log/README.md)).
   The closing commit also updates `status.md` and `notes.md` where the work changed what they say, and a change players can see adds its rows in a file of [patch-notes/](../patch-notes/README.md) named like the log entry.
   Run `check.py`, push, and open or update the pull request saying what it changes and what is left.

## Repository facts

- Repository: `Sun-flow/mech-game-ddev`, public.
  Default branch: `main`.
- Baseline commit: `e3d2a0f9df007d6b3daad2470d4c38c52e78891a` (`main` after PR 2 merged on 2026-12-09).
  `check.py` reads this line.
  The kickoff began at `9c2f526`; PR 2 then added three prototype commits from April 2026 that had existed only in treemom's local clone, at treemom's request (see `decisions/2026-12-09-local-prototype-commits.md`).
  Everything up to this commit is the old prototype.
- Reviewer: treemom.
  Only treemom answers questions, makes design choices, approves exceptions and merges pull requests.
- Baseline test results, run 2026-12-09 in a Linux cloud container (cargo 1.97.0):
  - `cargo test --locked`: 24 passed, 0 failed (18 at `9c2f526`, before PR 2).
  - `cargo fmt --check`: fails (known; old code is exempt, B9).
  - `cargo clippy --locked --all-targets -- -D warnings`: fails with 6 errors (known; three `too_many_arguments` in `src/ui.rs`, `src/settings.rs`, `src/phase_ui.rs`; three `type_complexity` in `src/net.rs`).
  - Do not change old files to make these pass.
- CI: `.github/workflows/ci.yml`, added with the first build pull request (Q15; `SPECS.md` 13.9).
- The old code in `src/` stayed untouched until `SPECS.md` was on `main`; it was replaced by the workspace under `crates/`, and package 34 removed it, with `balance/`, `docs/superpowers/` and `.claude/GUIDELINES.md`, on 2026-12-11.
  Git history keeps them at the baseline commit.
- The Mechabellum reference files are on treemom's Windows PC and are read only through a remote session treemom approves (B2.3, Q13).

## Commands

- Check the rule book: `python3 context/check.py` (start of session and before every push).
  Its own test: `python3 context/test_check.py`.
- Before a push: `cargo fmt --check && cargo clippy --all-targets -- -D warnings`, then the tests of what you touched, such as `cargo nextest run --workspace -E 'package(sim)'`.
  GitHub's checks run the whole suite and compare the golden digests on every pull request; read what they report and fix it, and run neither first ([decision note](decisions/2026-12-26-github-runs-the-whole-suite.md)).
- The test runner is cargo-nextest 0.9.154 (A261).
  In a new cloud container, install the prebuilt program, which takes seconds:
  `mkdir -p ~/.cargo/bin && curl -LsSf https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.154/cargo-nextest-0.9.154-x86_64-unknown-linux-gnu.tar.gz | tar xz -C ~/.cargo/bin`.
- Fast type-check while working: `cargo check`
- On Windows, building every test at full parallelism can run the linker out of memory (LNK1102, seen on a 23 GB machine on 2026-12-11); add `--build-jobs 2` (`-j 2` for `cargo test`).
- Dependencies and `sim` are compiled with optimization in the development profile (`SPECS.md` 13.8), so the first build in a fresh target folder takes about six minutes on 4 cores and later ones are incremental.
- Build output grows with every worktree (12 GB in one, 2026-12-13): `python3 context/clean_builds.py` lists it in the checkout and every worktree, `--delete` removes it, keeping release zips and bundles.
  Clear it when a branch merges or a worktree is no longer used.
- While fixing, run only what failed: one crate or one test by name.
  In a session, build with `--workspace` every time and choose the tests with a filter: `cargo nextest run --workspace -E 'package(ui)'`, or `-E 'package(ui) & test(router::tests)'`.
  `-p ui` alone and `--workspace` select different dependency features, so each new selection compiles the dependencies once more, about two and a half minutes; the harness and the bench come from `cargo build --workspace` for the same reason.
- Never wait for a command by sleeping and looking again: run it in the foreground, or in the background and be told when it ends.

## Rules that are easy to break

1. **Spec before code.** Before `SPECS.md` is on `main`, do not create, change or delete any file matching `src/**`, `**/*.rs`, `Cargo.toml`, `Cargo.lock` or `build.rs`, on any branch, even as scratch.
   The only exception is inside `spikes/`.
   Running `cargo` on the old code is fine, with `--locked` so `Cargo.lock` is not rewritten.
2. **Never commit to `main`.** Never merge your own pull request.
3. **`SPECS.md` is committed alone,** in a pull request holding only that commit.
4. **A default is not a decision.** Design choices and the fate of every legacy row need treemom's own choice, recorded in `decisions/`.
5. **Never change the brief** except to add a dated context message from treemom (B0) or an approved departure.
6. **Nothing private in a public repository:** no email addresses, surnames, account names, machine names, IP addresses or home paths; feedback is anonymized before it is written down (B4.3).
   The reviewer is named only by the handle treemom (Q19).
7. **Nothing from the reference game is committed:** no files, assets or extracted data; notes are in our own words and cite the file (B2.3).
8. **Nothing outside `spikes/` and `context/` may mention or depend on a path inside `spikes/`.** Nothing is copied from a spike into the build.
9. **Verify before saying done:** the tests of what you touched pass here, and the pull request's checks pass on GitHub. A written file is not a compiled file. (Carried from the old `.claude/CLAUDE.md`, B3.4.)
10. **Re-read a file before editing it, and check afterwards that the edit applied.** (Carried from the old `.claude/CLAUDE.md`, B3.4.)
11. **When renaming anything, search separately** for calls and references, type-level uses (generics, trait bounds, `impl` blocks), string literals, `use` and `mod` lines, and re-exports.
    One search does not catch them all. (Carried from the old `.claude/CLAUDE.md`, B3.4.)
12. **Tests come first and are never weakened** to get a green run (CQ2, CQ4).
13. **Never force-push a shared branch.**

## Parallel branches

Several branches are open at once, and each merge must leave the others mergeable. treemom's choices of 2026-12-13 ([decision note](decisions/2026-12-13-merge-conflicts.md)):

- **No shared cell that every branch rewrites.** `status.md` holds no count that changes on each branch, such as the test gate's; a branch records its own counts in its log entry, under Verified.
- **Rows are gathered at release** from one file per branch, named like its log entry: patch notes in `patch-notes/` (check 18; [decision note](decisions/2026-12-19-patch-notes-at-release.md)), decision rows in `SPECS-decisions/` and answered questions in `context/questions-answered/` (check 20; [decision note](decisions/2026-12-20-rows-gathered-at-release.md)).
  No branch adds a row to the gathered file, and none re-dates a `status.md` item it only saw true.
- **`merge=union`** (`.gitattributes`) still joins both sides' lines in `context/brief.md` and in a gathered file when `main` is merged into a branch; check 14 fails on a row or heading that came back twice.
  GitHub's own merge ignores the setting.
- **Check 21 warns of a merge that would conflict,** with `main` or with another open branch, naming the files; it merges nothing.
- **An index that can be worked out is printed, not kept.** The spec's index by source is `python3 context/spec_index.py`.
- **Open questions have one file per package or branch** in [open-questions/](open-questions/README.md), and a package's are numbered by it, as in `P52.1` (check 19; [decision note](decisions/2026-12-20-open-questions-per-package.md)).
- **Other numbers are claimed in the work file.** A branch that adds decision rows (`A`), or questions (`Q`) for work that is not a package, lists them in its `Numbers:` line before writing them, taking the next free numbers after every claim on other open branches.
  Check 15 fails on a number that two open branches claim or write (but for the rows a stacked branch carries from the one it is built on), or a claimed one that `main` already uses, and prints the next free numbers; it reads only what `git fetch` brought.
- **Spec text two open packages both change merges first, alone.** The spec change goes in a small pull request of its own, merged before either package's code; spec before code still holds.
- **Sweeps run between waves.** A change across many crates (renames, visibility, formatting) starts only when no package branch is open, or merges first with every open branch merging `main` right after.
  A milestone's build plan says which package owns which files, as "Code conventions for parallel work" below did for the first; the next milestone's plan has one table like it.
- **One sentence per line** in `SPECS.md` and `context/`, and a reading added to a bullet becomes its own bullet; Markdown still shows a paragraph.
  In Rust, one re-export per `pub use` line.
  Text already written is reflowed in one pull request of its own, between waves.
- **Check 16 warns** when another open branch with a work file changes a file this branch changes.
  Merge the smaller pull request first; the other merges `main` right after.
- **Two branches that change the simulation.** The work file's `Sim:` line says from the claim whether the branch changes the battle result; check 17 warns when another open branch does too.
  The golden digests are derived, not committed (A144), so nothing is rebuilt after a merge; a balance branch that merges second re-runs its balance suite on the merged code.

## Which source wins

**On what to build**, in this order: the [brief](brief.md), then [decisions](decisions/README.md), then the [definition of done](definition-of-done.md), then `SPECS.md`, then the checklists in [deliverables/](deliverables/specs.md).
When two disagree, correct the lower one.
Never change the brief.

**On what exists:** git and the files themselves.
Code, tests and history beat any note; a note that disagrees with them is wrong and gets fixed.

If this folder disagrees with the code, tests or git history, follow the code, tell treemom and fix the note before finishing; never change working code to match a note.
Decisions and the rules in this file are the exception: they hold until treemom changes them.

Reference games and the old code are evidence for design notes, never rules.

## Where things go

| Kind of fact | Its one home |
| --- | --- |
| What treemom asked for, in treemom's words | [brief.md](brief.md) |
| A requirement and how it is checked | [definition-of-done.md](definition-of-done.md) |
| Something unclear, with a default | a row in its package's or branch's file of [open-questions/](open-questions/README.md); once answered, the row moves to the branch's file of [questions-answered/](questions-answered/README.md) |
| An answer or choice from treemom | a note in [decisions/](decisions/README.md) |
| What the old repository contains, and old lessons | [legacy.md](legacy.md) |
| Which tests cover each kept legacy row | [legacy-coverage.md](legacy-coverage.md) |
| Entities and data consistency rules | [domain.md](domain.md) |
| Options, evidence and recommendation for a system | `design/<system>.md`, indexed in `design/README.md` (from Phase 3) |
| What a reference game does | a reference note in `context/`, from the template, in our own words |
| A measurement | `spikes/<slug>/README.md`, quoted in the design note that uses it |
| The plan and what is next | [todo.md](todo.md) |
| Steps for one deliverable | [deliverables/](deliverables/specs.md) |
| Where a branch in flight stands | its file in [work/](work/README.md) |
| What a merged piece of work did | an entry in [log/](log/README.md) |
| How to work here, commands, rules, tools | this file |
| The state of `main`: what works and what is broken | [status.md](status.md) |
| A gotcha, preference, convention or hazard | [notes.md](notes.md) |
| What players reported in a playtest | an entry in [playtests/](playtests/README.md) |
| A change to a game number, and why | an entry in [balance/](balance/README.md) |
| What was shipped to players, when and from which commit | a record in [releases/](releases/README.md) |
| What changed for players in a release | `PATCH_NOTES.md` at the repository root, written at release from the files of `patch-notes/`, one per merged piece of work |
| What the game is and exactly how it behaves | `SPECS.md` (from Phase 4); no other file sets product standards |

## Keeping this folder small

- Every file and entry folder has a word limit in the index of [README.md](README.md), which `check.py` enforces: it fails on a file every session reads and warns on the others, because what every session reads costs every session.
  Only treemom changes a limit.
- Near a limit, remove what is stale or move it to its proper home; never compress sentences into fragments or drop a reason, because a later session needs the reason to apply the rule.
- Store a fact only if a session would go wrong without it and git, the code or a command cannot report it, because anything else is a copy that goes stale.
- A clean-up pass ("reconcile") happens when treemom asks or when the check warns on size or old dates.
  It runs on its own branch, so the review sees only the clean-up, and its log entry says what was removed and what moved.

## Tools

- Rust toolchain with `cargo`, `rustfmt` and `clippy`.
  The exact version is fixed in `SPECS.md`.
- Python 3 and git, for `check.py`.
  Nothing else.
- GitHub pull requests for every change.
- The `condense-repo` skill in `.claude/skills/` is kept for later cleanup passes (B3.4).

## Code conventions for parallel work

Each crate under `crates/` is the marked region of one feature area (`SPECS.md` R5.6).
Package 1 wrote the workspace and the public interface of `sim`, `protocol`, `net`, `settings`, `camera` and `gamelog`; the other crates are empty shells until their packages.
Inside a crate that several packages share, each package owns one folder or file and fills in the bodies there:

| Where | Package |
| --- | --- |
| `sim/src/num/` | 3 |
| `sim/src/data/` | 4 |
| `sim/src/field/` | 13 |
| `sim/src/state/` (with tick steps 1 and 9 in `tick.rs`) | 14 |
| `sim/src/rules/` | 15 |
| `sim/src/movement/` (tick steps 2 and 3) | 16 |
| `sim/src/attack/` (tick steps 4 to 6) | 17 |
| `sim/src/projectile/` (tick steps 7 and 8) | 18 |
| `sim/src/scenario/` | 19 |
| `net/src/memory.rs` | 9 |
| `net/src/network.rs` | 10 |
| `protocol/`, `settings/`, `camera/`, `gamelog/` | 5, 6, 7, 8 |

Shared code, changed only by a pull request of its own that touches signatures and types and nothing else: every `lib.rs` and `mod.rs`, `net/src/transport.rs`, the root `Cargo.toml`, `Cargo.lock` and the CI workflow.
Every crate already declares all the dependencies its row in section 5.1 allows, so a package does not edit a manifest; needing another cargo feature is an interface change.

A body not yet written is `todo!()` under a file-level `#![expect(unused_variables, reason = ...)]`; the package that fills a file removes that line (the lint then insists).
Tick steps 2 to 8 are empty functions, not `todo!()`, so a battle with no units already runs.
Cargo's unused-dependency lint was off in the root manifest until every crate was built; package 33 turned it back on as a warning (`warn`), which the gate does not fail on.

The build plan is in `SPECS.md` section 15 (S12): work packages, what each needs, what runs in parallel, and an effort tier per package.
The spec names the tiers; this is what each tier means in practice, and it is updated here when models change.
The table is treemom's choice of 2026-12-09 ([decision note](decisions/2026-12-09-effort-tier-models.md)); the rule below it for a failing package is her choice of 2026-12-10 ([decision note](decisions/2026-12-10-before-the-spec-merges.md)); who does the second reading is her rule of 2026-12-10 ([decision note](decisions/2026-12-10-second-reader-model.md)):

| Tier | Agent | Review |
| --- | --- | --- |
| Deep | Fable at high or medium effort, chosen per package by the agent that starts it, by how subtle the package's topic is | a second agent of a lower tier than the writer, Opus at high effort, reads the diff against the package's spec sections |
| Standard | Opus at high effort | the package's own tests |
| Light | Sonnet | the package's own tests |

A package whose agent has failed the package's own tests twice stops, and treemom decides what happens next.
It is not retried again and not handed to a stronger agent without her word.

To conserve tokens, an agent is given its package row, the spec sections that row lists and the interfaces it uses, not the whole spec; and no more agents are started than there are packages whose needs are met.

## Gotchas and preferences

Gotchas, preferences, conventions and hazards are in [notes.md](notes.md).

# Setup

How to work in this repository. One set of rules is in force: this folder. The old agent setup in `.claude/` was retired on 2026-12-09 (brief B3.4); `.claude/GUIDELINES.md`, which described the old code only and set no rules (Q18), was removed by package 34 on 2026-12-11.

## Session routine

1. **Fetch**, then work on a branch cut from the current `origin/main`, or continue an unmerged branch that covers your task. `git fetch origin --prune` comes before reading anything.
2. **Read the "Start here" list** in [README.md](README.md).
3. **Run `python3 context/check.py`** and read all of its output. If an unmerged branch covers the same work, read its work file and tell treemom before starting. Fix any failure you did not cause. If the failure is the spec-before-code rule, stop and tell treemom.
4. **Claim:** in your branch's first commit, add its work file ([work/README.md](work/README.md)) and push.
5. **While working,** record each fact in its home (table below) in the turn you learn it, keep the work file current, and push unfinished work.
6. **Before stopping.** If unfinished: update the work file and push. If ready to merge: merge `origin/main` in, tick finished boxes in [todo.md](todo.md), and in one closing commit delete the work file and add a log entry ([log/README.md](log/README.md)). Run `check.py`, push, and open or update the pull request saying what it changes and what is left.

## Repository facts

- Repository: `Sun-flow/mech-game-ddev`, public. Default branch: `main`.
- Baseline commit: `e3d2a0f9df007d6b3daad2470d4c38c52e78891a` (`main` after PR 2 merged on 2026-12-09). `check.py` reads this line. The kickoff began at `9c2f526`; PR 2 then added three prototype commits from April 2026 that had existed only in treemom's local clone, at treemom's request (see `decisions/2026-12-09-local-prototype-commits.md`). Everything up to this commit is the old prototype.
- Reviewer: treemom. Only treemom answers questions, makes design choices, approves exceptions and merges pull requests.
- Baseline test results, run 2026-12-09 in a Linux cloud container (cargo 1.97.0):
  - `cargo test --locked`: 24 passed, 0 failed (18 at `9c2f526`, before PR 2).
  - `cargo fmt --check`: fails (known; old code is exempt, B9).
  - `cargo clippy --locked --all-targets -- -D warnings`: fails with 6 errors (known; three `too_many_arguments` in `src/ui.rs`, `src/settings.rs`, `src/phase_ui.rs`; three `type_complexity` in `src/net.rs`).
  - Do not change old files to make these pass.
- CI: `.github/workflows/ci.yml`, added with the first build pull request (Q15; `SPECS.md` 13.9).
- The old code in `src/` stayed untouched until `SPECS.md` was on `main`; it was replaced by the workspace under `crates/`, and package 34 removed it, with `balance/`, `docs/superpowers/` and `.claude/GUIDELINES.md`, on 2026-12-11. Git history keeps them at the baseline commit.
- The Mechabellum reference files are on treemom's Windows PC and are read only through a remote session treemom approves (B2.3, Q13).

## Commands

- Check the rule book: `python3 context/check.py` (start of session and before every push). Its own test: `python3 context/test_check.py`.
- Test command (the gate for every new or rewritten file): `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- Fast type-check while working: `cargo check`
- On Windows, `cargo test` at full parallelism can run the linker out of memory (LNK1102, seen on a 23 GB machine on 2026-12-11); add `-j 2`.

## Rules that are easy to break

1. **Spec before code.** Before `SPECS.md` is on `main`, do not create, change or delete any file matching `src/**`, `**/*.rs`, `Cargo.toml`, `Cargo.lock` or `build.rs`, on any branch, even as scratch. The only exception is inside `spikes/`. Running `cargo` on the old code is fine, with `--locked` so `Cargo.lock` is not rewritten.
2. **Never commit to `main`.** Never merge your own pull request.
3. **`SPECS.md` is committed alone,** in a pull request holding only that commit.
4. **A default is not a decision.** Design choices and the fate of every legacy row need treemom's own choice, recorded in `decisions/`.
5. **Never change the brief** except to add a dated context message from treemom (B0) or an approved departure.
6. **Nothing private in a public repository:** no email addresses, surnames, account names, machine names, IP addresses or home paths; feedback is anonymized before it is written down (B4.3). The reviewer is named only by the handle treemom (Q19).
7. **Nothing from the reference game is committed:** no files, assets or extracted data; notes are in our own words and cite the file (B2.3).
8. **Nothing outside `spikes/` and `context/` may mention or depend on a path inside `spikes/`.** Nothing is copied from a spike into the build.
9. **Verify with the test command before saying done.** A written file is not a compiled file. (Carried from the old `.claude/CLAUDE.md`, B3.4.)
10. **Re-read a file before editing it, and check afterwards that the edit applied.** (Carried from the old `.claude/CLAUDE.md`, B3.4.)
11. **When renaming anything, search separately** for calls and references, type-level uses (generics, trait bounds, `impl` blocks), string literals, `use` and `mod` lines, and re-exports. One search does not catch them all. (Carried from the old `.claude/CLAUDE.md`, B3.4.)
12. **Tests come first and are never weakened** to get a green run (CQ2, CQ4).
13. **Never force-push a shared branch.**

## Which source wins

**On what to build**, in this order: the [brief](brief.md), then [decisions](decisions/README.md), then the [definition of done](definition-of-done.md), then `SPECS.md`, then the checklists in [deliverables/](deliverables/specs.md). When two disagree, correct the lower one. Never change the brief.

**On what exists:** git and the files themselves. Code, tests and history beat any note; a note that disagrees with them is wrong and gets fixed.

Reference games and the old code are evidence for design notes, never rules.

## Where things go

| Kind of fact | Its one home |
| --- | --- |
| What treemom asked for, in treemom's words | [brief.md](brief.md) |
| A requirement and how it is checked | [definition-of-done.md](definition-of-done.md) |
| Something unclear, with a default | [open-questions.md](open-questions.md) |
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
| How to work here, tools, gotchas | this file |
| What the game is and exactly how it behaves | `SPECS.md` (from Phase 4); no other file sets product standards |

## Tools

- Rust toolchain with `cargo`, `rustfmt` and `clippy`. The exact version is fixed in `SPECS.md`.
- Python 3 and git, for `check.py`. Nothing else.
- GitHub pull requests for every change.
- The `condense-repo` skill in `.claude/skills/` is kept for later cleanup passes (B3.4).

## Code conventions for parallel work

Each crate under `crates/` is the marked region of one feature area (`SPECS.md` R5.6). Package 1 wrote the workspace and the public interface of `sim`, `protocol`, `net`, `settings`, `camera` and `gamelog`; the other crates are empty shells until their packages. Inside a crate that several packages share, each package owns one folder or file and fills in the bodies there:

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

Shared code, changed only by a pull request of its own that touches signatures and types and nothing else: every `lib.rs` and `mod.rs`, `net/src/transport.rs`, the root `Cargo.toml`, `Cargo.lock` and the CI workflow. Every crate already declares all the dependencies its row in section 5.1 allows, so a package does not edit a manifest; needing another cargo feature is an interface change.

A body not yet written is `todo!()` under a file-level `#![expect(unused_variables, reason = ...)]`; the package that fills a file removes that line (the lint then insists). Tick steps 2 to 8 are empty functions, not `todo!()`, so a battle with no units already runs. Cargo's unused-dependency lint was off in the root manifest until every crate was built; package 33 turned it back on as a warning (`warn`), which the gate does not fail on.

The build plan is in `SPECS.md` section 15 (S12): work packages, what each needs, what runs in parallel, and an effort tier per package. The spec names the tiers; this is what each tier means in practice, and it is updated here when models change. The table is treemom's choice of 2026-12-09 ([decision note](decisions/2026-12-09-effort-tier-models.md)); the rule below it for a failing package is her choice of 2026-12-10 ([decision note](decisions/2026-12-10-before-the-spec-merges.md)); who does the second reading is her rule of 2026-12-10 ([decision note](decisions/2026-12-10-second-reader-model.md)):

| Tier | Agent | Review |
| --- | --- | --- |
| Deep | Fable at high or medium effort, chosen per package by the agent that starts it, by how subtle the package's topic is | a second agent of a lower tier than the writer, Opus at high effort, reads the diff against the package's spec sections |
| Standard | Opus at high effort | the package's own tests |
| Light | Sonnet | the package's own tests |

A package whose agent has failed the package's own tests twice stops, and treemom decides what happens next. It is not retried again and not handed to a stronger agent without her word.

To conserve tokens, an agent is given its package row, the spec sections that row lists and the interfaces it uses, not the whole spec; and no more agents are started than there are packages whose needs are met.

## Gotchas and preferences

- 2026-12-09: A cloud session cannot open a game window, so it cannot observe on-screen behaviour. Anything about feel (camera, menus) needs a session on treemom's machine or treemom's own report.
- 2026-12-09: Running `cargo test` on the old code without `--locked` may rewrite `Cargo.lock`, which would break the spec-before-code rule. Always pass `--locked`.
- 2026-12-09: The old `.claude/GUIDELINES.md` (removed 2026-12-11, in git history) was out of date in places (it lists 12 unit kinds and 15 techs; the old code has 13 and 31). Trust the code.
- 2026-12-09: Definition-of-done IDs use the prefixes listed at the top of that file. Unit tiers are written "tier 1", never as a letter and number, so they cannot be mistaken for an ID. `check.py` does not scan `brief.md` for IDs, because the brief quotes other projects' numbering.
- 2026-12-09: treemom's local clone of this repository can hold work that GitHub does not (it had three unpushed commits and untracked logs and mockups). Ask before assuming GitHub is complete. Its untracked `outputs/` logs include third-party network debug lines and must never be committed.
- 2026-12-09: GitHub declines a push whose commits carry a private author address. Commits made for treemom use the GitHub no-reply identity; never work around the block any other way.
- 2026-12-09: treemom's answer to Q13 allows decompiling the reference game's code to understand how it works. It has not been used. Before using it, check the game's licence terms and tell treemom what they say; whatever is learned goes into notes in our own words, and nothing from it is copied or committed (HR8).
- 2026-12-09: treemom merged the Gate 1 and Gate 2 pull requests together, with merge commits, in the same minute as a push to the second branch; that last commit was left out and needed its own pull request. After any merge, compare `origin/main` with the branch head before assuming everything landed, and never leave a temporary file on a branch that is ready to merge.
- 2026-12-09: A workflow file added on a branch runs on GitHub's runners when its trigger names that branch, and a running job's log cannot be read through the API. It was used once to host the connection spike and removed. CI proper arrives with the first build pull request (Q15).
- 2026-12-10: In a shallow clone `python3 context/check.py` reports false commit-order failures, for example about old commits, or about the lock file coming before the spec. Run `git fetch --unshallow origin` first.
- 2026-12-09: Ideas ruled out for good: none yet.

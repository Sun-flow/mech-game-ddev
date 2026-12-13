# Status

The state of the default branch, `main`. Each item ends with `(YYYY-MM-DD)`, the UTC date it was last seen true; re-date an item only after checking it. Edit this file when what works, the current release, a known problem or an open question changes. Work in flight belongs in [work/](work/README.md), the plan in [todo.md](todo.md).

## Works

FR is the Results section of [final-review.md](deliverables/final-review.md).

| What | Command | Seen |
| --- | --- | --- |
| The game starts from its release zip, Linux and Windows | `cargo run --release -p game` | FR (2026-12-11) |
| Two Windows PCs play online to Game over; fault injection shows "Results differ" | `mech-game --debug-corrupt 30` on the host | FR (2026-12-11) |
| Harness lists the golden scenarios; `walls-1` matches its committed digests | `cargo run -p harness -- scenario --list` | run on `main` (2026-12-11) |
| Harness `play`, `run` (byte-identical twice), `verify` | `cargo run -p harness -- play ...` | FR, Linux (2026-12-11) |
| Harness `balance`: matrix, techs, mixes and the counter suite, same output twice | `cargo run --release -p harness -- balance matrix` | run on the balance branch, Linux (2026-12-12) |
| Harness `compare` | `cargo run -p harness -- compare A B` | ? not run since it was built; a run on two mismatch reports would confirm it (2026-12-11) |
| `mech-bench`: budgets 1 to 4 and 10 within limits | `cargo run --release -p bench` | FR, Linux (2026-12-11) |
| Test gate: 2,597 passed, 0 failed, 2 ignored | `SPECS.md` 13.8 | package 44 branch, Linux (2026-12-13) |
| CI on Windows and Ubuntu with the golden scenarios, on pull requests and pushes to `main`, with a build cache | `.github/workflows/ci.yml` | passed at `58a35d3`, same code as `main` (2026-12-11) |

## Current release

| Version | Commit | Platforms | Given to players |
| --- | --- | --- | --- |
| 0.3.0 | in the [record](releases/0.3.0.md): the release pull request's build commit, from `main` at `3cad864` | Windows, Linux zips on [GitHub Releases](https://github.com/Sun-flow/mech-game-ddev/releases/tag/v0.3.0) | yes: balance pass 1 and playtest 1 changes, 2 players (2026-12-12) |

Each released build gets a record in [releases/](releases/README.md); player-facing changes go in `PATCH_NOTES.md` at the repository root.

## Next

The first unticked box of [todo.md](todo.md).

## Known problems

| Area | Problem | Seen | Where recorded |
| --- | --- | --- | --- |
| Tests, Windows | Linking every test at once runs the linker out of memory (LNK1102); use `-j 2` | (2026-12-11) | FR, A5 |
| Rendering | The OpenGL fallback's memory saws up to 737 MB on integrated graphics, over budget 7's 500 MB; Vulkan is flat | (2026-12-11) | FR |
| Performance | No budget run on a reference-class machine | (2026-12-11) | FR, Not run |
| Final review | Not run: a life-point ending between two machines, B7.2 to B7.6 walkthroughs, sections D to F | (2026-12-11) | [log](log/2026-12-11-1215-package-35-final-review.md) |
| Release | Windows builds are unsigned, and 0.2.0 and 0.3.0 go to outside playtesters that way; Smart App Control refuses it | (2026-12-11) | [decision](decisions/2026-12-11-unsigned-playtest-build.md) |
| Release | The Linux zip needs glibc 2.39 or newer, as it was built on Ubuntu 24.04 | (2026-12-12) | [record](releases/0.3.0.md) |
| Dependencies | Unused dependencies stay, pinned by section 5.1's tests (G33-1): cargo reports three, a search finds up to eleven | (2026-12-12) | [log](log/2026-12-11-0800-package-33-performance-pass.md) |
| Session | With three or more players, a client told `Gone` naming itself stays in the match | (2026-12-11) | [log](log/2026-12-11-0500-online-match-fixes.md) |
| Feedback | The Feedback screen's look, F8 on screen, and a real browser and file manager starting from it have not been seen (AC69 to AC71 are playtest checks) | (2026-12-11) | [log](log/2026-12-11-1500-package-36-feedback.md) |
| Units guide | The guide's and the shop stat block's look on screen have not been seen; AC72 is a playtest check | (2026-12-12) | [log](log/2026-12-12-0020-units-guide.md) |
| Larger battles | The second milestone's screens and board camera have not been seen on screen; the four-machine review (AC81), budgets 11 to 13 on the reference machine and Windows runs are not done (`final-review.md` section G); a replay can differ when a player went out mid-round (`SPECS.md` 16.9) | (2026-12-13) | [log](log/2026-12-13-0415-package-44-harness-bench-golden.md) |
| Licence | None chosen | (2026-12-11) | `DEVELOPING.md`, "Licence" |

## Open questions

No row of the Open table in [open-questions.md](open-questions.md) waits on treemom (2026-12-12).

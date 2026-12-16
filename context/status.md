# Status

The state of the default branch, `main`.
Each item ends with `(YYYY-MM-DD)`, the UTC date it was last seen true; re-date an item only after checking it.
Edit this file when what works, the current release, a known problem or an open question changes.
Work in flight belongs in [work/](work/README.md), the plan in [todo.md](todo.md).

## Works

FR is the Results section of [final-review.md](deliverables/final-review.md).

| What | Command | Seen |
| --- | --- | --- |
| The game starts from its release zip, Linux and Windows | `cargo run --release -p game` | FR (2026-12-11) |
| Two Windows PCs play online to Game over; fault injection shows "Results differ" | `mech-game --debug-corrupt 30` on the host | FR (2026-12-11) |
| Harness lists the golden scenarios; their digests match the base's | `python3 context/golden_digests.py` | golden digests branch, Linux (2026-12-15) |
| Harness `play`, `run` (byte-identical twice), `verify` | `cargo run -p harness -- play ...` | FR, Linux (2026-12-11) |
| Harness `balance`: matrix, techs, mixes and the counter suite, same output twice | `cargo run --release -p harness -- balance matrix` | run on the balance branch, Linux (2026-12-12) |
| Harness `compare` | `cargo run -p harness -- compare A B` | ? not run since it was built; a run on two mismatch reports would confirm it (2026-12-11) |
| `mech-bench`: budgets 1 to 4 and 10 within limits | `cargo run --release -p bench` | FR, Linux (2026-12-11) |
| Test gate passes, 0 failed; each branch's log entry has its counts | `SPECS.md` 13.8 | host match settings branch (A142), Linux (2026-12-15) |
| Release workflow builds, packs and starts both zips; publishing waits for a tag | Actions, Release, Run workflow | dry run on PR 137, Windows and Linux; not yet run on a tag (2026-12-16) |
| CI on Windows and Ubuntu with the golden scenarios, on pull requests and pushes to `main`, with a build cache | `.github/workflows/ci.yml` | passed at `58a35d3`, same code as `main` (2026-12-11) |

## Current release

| Version | Commit | Platforms | Given to players |
| --- | --- | --- | --- |
| 0.5.0 | in the [record](releases/0.5.0.md): the release pull request's build commit | Windows, Linux zips on [GitHub Releases](https://github.com/Sun-flow/mech-game-ddev/releases/tag/v0.5.0) | not yet: larger arenas, wider zoom, Ranger armour 0, host match settings; 0.4.0 was given to players on 2026-12-14 (2026-12-16) |

Each released build gets a record in [releases/](releases/README.md); player-facing changes go in `PATCH_NOTES.md` at the repository root.

## Next

The first unticked box of [todo.md](todo.md).

## Known problems

| Area | Problem | Seen | Where recorded |
| --- | --- | --- | --- |
| Tests, Windows | Linking every test at once runs the linker out of memory (LNK1102); use `-j 2` | (2026-12-11) | FR, A5 |
| Rendering | The OpenGL fallback's memory saws up to 737 MB on integrated graphics, over budget 7's 500 MB; Vulkan is flat | (2026-12-11) | FR |
| Performance | No budget run on a reference-class machine | (2026-12-11) | FR, Not run |
| Final review | Not run: a life-point ending between two machines, joins and both clients' logs (B7.3, B7.5), B7.4 on Windows, B7.6, reduced motion; nine look and focus defects from the virtual-screen run wait on treemom | (2026-12-16) | [log](log/2026-12-16-0400-virtual-screen-review.md) |
| Release | Windows builds are unsigned, and 0.2.0 to 0.5.0 go to outside playtesters that way; Smart App Control refuses it | (2026-12-11) | [decision](decisions/2026-12-11-unsigned-playtest-build.md) |
| Release | The Linux zip needs glibc 2.39 or newer, as it was built on Ubuntu 24.04 | (2026-12-12) | [record](releases/0.3.0.md) |
| Session | With three or more players, a client told `Gone` naming itself stays in the match | (2026-12-11) | [log](log/2026-12-11-0500-online-match-fixes.md) |
| Feedback | The Feedback screen's look, F8 on screen, and a real browser and file manager starting from it have not been seen (AC69 to AC71 are playtest checks) | (2026-12-11) | [log](log/2026-12-11-1500-package-36-feedback.md) |
| Units guide | The guide's and the shop stat block's look on screen have not been seen; AC72 is a playtest check | (2026-12-12) | [log](log/2026-12-12-0020-units-guide.md) |
| Larger battles | A free-for-all of four people seen on one Windows machine (A137); round robin screens not seen; the four-machine review (AC81), budgets 11 to 13 on the reference machine and Windows runs are not done (`final-review.md` section G) | (2026-12-13) | [log](log/2026-12-13-0415-package-44-harness-bench-golden.md) |
| Licence | None chosen | (2026-12-11) | `DEVELOPING.md`, "Licence" |

## Open questions

No row of the Open table in [open-questions.md](open-questions.md) waits on treemom (2026-12-13).

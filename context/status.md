# Status

The state of the default branch, `main`.
Each item ends with `(YYYY-MM-DD)`, the UTC date it was last seen true; re-date an item only after checking it.
A branch edits an item only when what it says changes, never just to re-date it: the release re-dates what it checks ([setup.md](setup.md), "Parallel branches").
Edit this file when what works, the current release or a known problem changes.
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
| CI on Windows and Ubuntu with the golden scenarios, on pull requests and pushes to `main`, with a build cache | `.github/workflows/ci.yml` | passed at `58a35d3`, same code as `main` (2026-12-11) |

## Current release

| Version | Commit | Platforms | Given to players |
| --- | --- | --- | --- |
| 0.7.0 | tagged `v0.7.0` ([record](releases/0.7.0.md)) | Windows, Linux zips on [GitHub Releases](https://github.com/Sun-flow/mech-game-ddev/releases/tag/v0.7.0) | once published (2026-12-27) |

Each released build gets a record in [releases/](releases/README.md); player-facing changes wait in `patch-notes/` until the release writes them into `PATCH_NOTES.md`.

## Next

The first unticked box of [todo.md](todo.md).

## Known problems

| Area | Problem | Seen | Where recorded |
| --- | --- | --- | --- |
| Tests, Windows | Linking every test at once runs the linker out of memory (LNK1102); use `-j 2` | (2026-12-11) | FR, A5 |
| Rendering | The OpenGL fallback's memory saws up to 737 MB on integrated graphics, over budget 7's 500 MB; Vulkan is flat | (2026-12-11) | FR |
| Performance | No budget run on a reference-class machine; `summoners-200` is near its slowest-tick limit | (2027-01-01) | [log](log/2027-01-01-0955-benchmark-runs-of-60-seconds.md) |
| Final review | Not run: a life-point ending between two machines, joins and both clients' logs (B7.3, B7.5), B7.4 on Windows, B7.6, reduced motion | (2026-12-18) | [log](log/2026-12-18-2330-virtual-screen-fixes.md) |
| Release | Windows builds are unsigned, and 0.2.0 to 0.7.0 go to outside playtesters that way; Smart App Control refuses it | (2026-12-11) | [decision](decisions/2026-12-11-unsigned-playtest-build.md) |
| Release | The Linux zip needs glibc 2.39 or newer (Ubuntu 24.04) | (2026-12-12) | [record](releases/0.3.0.md) |
| Session | With three or more players, a client told `Gone` naming itself stays in the match | (2026-12-11) | [log](log/2026-12-11-0500-online-match-fixes.md) |
| Feedback | The three forms' look and F8 on screen have not been seen; "Send on GitHub" through its new crate not seen on Windows; a Send behind a proxy reads "Could not send it" | (2026-12-23) | [log](log/2026-12-22-0610-package-60-feedback-forms-and-upload.md) |
| Units guide | The guide's and the shop stat block's look on screen have not been seen; AC72 is a playtest check | (2026-12-12) | [log](log/2026-12-12-0020-units-guide.md) |
| Larger battles | A free-for-all of four people seen on one Windows machine (A137); round robin screens not seen; the four-machine review (AC81), budgets 11 to 13 on the reference machine and Windows runs are not done (`final-review.md` section G) | (2026-12-13) | [log](log/2026-12-13-0415-package-44-harness-bench-golden.md) |
| Cards | Screens not seen with three or more players | (2026-12-22) | [log](log/2026-12-22-2125-package-71-card-screens.md) |
| Licence | None chosen | (2026-12-11) | `DEVELOPING.md`, "Licence" |

## Open questions

`python3 context/check.py` prints how many rows of [open-questions/](open-questions/README.md) wait on treemom.

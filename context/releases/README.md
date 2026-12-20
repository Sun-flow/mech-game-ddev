# Releases

One record per build given to players: what was built, from which commit, by whom, with which checks, and what was known to be wrong.
No record is written for a build that players did not get.

- **Name:** `<version>.md`, the version of the `game` package (`version` in `[workspace.package]` of the root `Cargo.toml`), for example `0.2.0.md`.
- **Added** in the pull request that sets the version and gathers the rows of `patch-notes/` under that version's heading in PATCH_NOTES.md; `python3 context/release.py prepare VERSION` makes that pull request.
  From the release after 0.5.0 the zips are built by the Release workflow from the merge commit on `main` that the tag `vVERSION` names, and the SHA-256 of each zip is in the release's `SHA256SUMS.txt`, which the record points to.
  The record is complete before the build goes out: the workflow publishes nothing unless CI and its own start check pass, so the record says `pass` for them when it is written.
- **Never edited once players have the build,** except to add one line at the end: `Withdrawn: <UTC date>, <why>, <what replaces it>`.
- **Built by** is `treemom`, `agent` (a cloud session of an agent) or `CI`, never a machine name.
  Releases up to 0.5.0 were built by hand; from the next, by the Release workflow (`CI`, `SPECS.md` 13.9).
- **Signing:** Windows builds are unsigned in the first milestone, and signing is decided before a build goes to playtesters beyond treemom's own machines (`SPECS.md` 2.3, Q28).
- How to make a release, and to build a zip by hand, is in `DEVELOPING.md`, "Making a release"; what the player reads is `release/README.txt`.
  `release.py prepare` changes the version shown in `release/README.txt` and in the zip names of the root `README.md`.

## Checks

| Check | What it is |
| --- | --- |
| Test gate | `SPECS.md` 13.8, on the release commit, on each platform built |
| CI | Both jobs of `.github/workflows/ci.yml` (rule-book check, format, lints, build, tests, golden scenarios) on the release pull request |
| Final review | The sections of [../deliverables/final-review.md](../deliverables/final-review.md) that the changes since the last release touch; name them |
| Zip starts | Each zip unpacked and started; the events file holds `app_started` with this version (`SPECS.md` 13.2); the workflow runs `release.py smoke` |
| Two-machine match | An online match between two machines, hosted to Game over, in sync (final review C1) |

Result is one of `pass`, `fail` or `not run`.
A `fail` at release is also a row of the known problems.

## Format

    # <version>

    | Field | Value |
    | --- | --- |
    | Version | <version> |
    | Commit | <full hash> |
    | Date | <UTC date the build was given to players> |
    | Patch notes | PATCH_NOTES.md, section "<version> (<date>)" |

    | Platform | Built by | Zip | SHA-256 | Signed |
    | --- | --- | --- | --- | --- |
    | Windows | <treemom, agent or CI> | mech-game-<version>-windows-x86_64.zip | <hash, or "in `SHA256SUMS.txt` of the release"> | <yes or no> |
    | Linux | <treemom, agent or CI> | mech-game-<version>-linux-x86_64.zip | <hash, or "in `SHA256SUMS.txt` of the release"> | <yes or no> |

    | Check | Result | Where recorded |
    | --- | --- | --- |
    | <check> | <pass, fail or not run> | <PR, CI run, final-review section, or log entry> |

    | Known problem | Platform | Since | Tracked in |
    | --- | --- | --- | --- |
    | <one sentence> | <Windows, Linux or both> | <version> | <playtest finding, question or PR> |
